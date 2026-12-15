//! Adaptive frame-generation cost guard against an absolute GPU-time target (all GPUs).
//! Level 0 = the user's settings; 1-3 cap flow scale at 75/50/35% (3 adds the low-end motion
//! search); 4 = passthrough. Steps down after 0.45 s of EMA above target, back up after 3 s below
//! target - 0.70 ms (2.30 ms at 3 ms); the band in between holds the level (no flapping). Hold
//! timers only advance on fresh samples, so a stale reading can never trigger a step.

use flowscale_gpu::{GpuTimingSample, LOW_END_SEARCH_RADIUS};

pub const MAX_LEVEL: u8 = 4;
const EMA_ALPHA: f32 = 0.2;
const RECOVER_MARGIN_MS: f32 = 0.70;
const STEP_DOWN_HOLD_SEC: f64 = 0.45;
const STEP_UP_HOLD_SEC: f64 = 3.0;
/// Passthrough generates nothing to measure, so it probes one level up after this long.
const PASSTHROUGH_PROBE_SEC: f64 = 10.0;

#[derive(Debug, Clone)]
pub struct AdaptiveGpuBudgetGuard {
    pub target_gpu_ms: f32,
    pub enabled: bool,
    level: u8,
    ema_ms: Option<f32>,
    last_generation: Option<u64>,
    since: Option<(bool, f64)>,
    last_sample_sec: Option<f64>,
}

impl Default for AdaptiveGpuBudgetGuard {
    fn default() -> Self {
        Self {
            target_gpu_ms: 3.0,
            enabled: true,
            level: 0,
            ema_ms: None,
            last_generation: None,
            since: None,
            last_sample_sec: None,
        }
    }
}

impl AdaptiveGpuBudgetGuard {
    pub fn new(enabled: bool) -> Self {
        Self { enabled, ..Self::default() }
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn is_passthrough(&self) -> bool {
        self.level == MAX_LEVEL
    }

    /// Levels 1-3 run on the pre-allocated interpolation ring's spare slots.
    #[cfg(test)] // Not yet consumed by render_loop.
    pub fn ring_slack_active(&self) -> bool {
        (1..MAX_LEVEL).contains(&self.level)
    }

    pub fn flow_pct(&self, user_pct: i32) -> i32 {
        match self.level {
            0 => user_pct,
            1 => user_pct.min(75),
            2 => user_pct.min(50),
            _ => user_pct.min(35),
        }
    }

    pub fn search_radius(&self, user_radius: i32) -> i32 {
        if self.level >= 3 { user_radius.min(LOW_END_SEARCH_RADIUS) } else { user_radius }
    }

    pub fn reason(&self) -> &'static str {
        match self.level {
            0 => "Auto: restored full frame generation (GPU within 3 ms budget)",
            1 => "Auto: lowered Flow scale to 75% + ring slack (GPU over 3 ms budget)",
            2 => "Auto: lowered Flow scale to 50% + ring slack (GPU over 3 ms budget)",
            3 => "Auto: Flow scale 35% + low-end motion search (GPU over 3 ms budget)",
            _ => "Auto: frame generation paused, real frames only (GPU over 3 ms budget)",
        }
    }

    /// Feeds the latest resolved timing sample (repeats and non-generated frames are ignored);
    /// returns the (possibly new) level.
    pub fn update(&mut self, now_sec: f64, sample: Option<GpuTimingSample>) -> u8 {
        if !self.enabled || !now_sec.is_finite() {
            return self.level;
        }
        let new = sample.filter(|s| s.interpolation_ms.is_some() && self.last_generation != Some(s.generation));
        if let Some(s) = new {
            self.last_generation = Some(s.generation);
        }
        // A NaN/Inf/negative sample counts as no sample: it must not advance the hold timer on old EMA.
        let fresh = new
            .map(|s| s.motion_ms.unwrap_or(0.0) + s.interpolation_ms.unwrap_or(0.0) + s.upscale_ms.unwrap_or(0.0))
            .filter(|ms| ms.is_finite() && *ms >= 0.0);
        if let Some(ms) = fresh {
            self.ema_ms = Some(self.ema_ms.map_or(ms, |ema| ema + EMA_ALPHA * (ms - ema)));
            // A >1 s sample gap breaks the streak, so isolated spikes never add up to a step.
            if self.last_sample_sec.is_some_and(|prev| now_sec - prev > 1.0) {
                self.since = None;
            }
            self.last_sample_sec = Some(now_sec);
        }
        let passthrough = self.is_passthrough();
        // Passthrough has no samples by design; its probe stays time-based.
        if fresh.is_none() && !passthrough {
            return self.level;
        }
        let over = match self.ema_ms {
            _ if passthrough => false,
            Some(ms) if ms > self.target_gpu_ms => true,
            Some(ms) if ms < (self.target_gpu_ms - RECOVER_MARGIN_MS).max(0.5) => false,
            _ => {
                self.since = None;
                return self.level;
            }
        };
        if (over && self.level == MAX_LEVEL) || (!over && self.level == 0) {
            self.since = None;
            return self.level;
        }
        let start = match self.since {
            Some((was_over, t)) if was_over == over => t,
            _ => {
                self.since = Some((over, now_sec));
                now_sec
            }
        };
        let hold = if over { STEP_DOWN_HOLD_SEC } else if passthrough { PASSTHROUGH_PROBE_SEC } else { STEP_UP_HOLD_SEC };
        if now_sec - start >= hold {
            self.level = if over { self.level + 1 } else { self.level - 1 };
            self.since = None;
            // The old EMA measured the previous level's workload.
            self.ema_ms = None;
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 1.0 / 72.0;

    fn sample(generation: u64, total_ms: f32) -> GpuTimingSample {
        GpuTimingSample {
            generation,
            // Binary fractions keep the f32 sum exact (3.0 ms must not read as 3.0000002).
            motion_ms: Some(total_ms * 0.5),
            interpolation_ms: Some(total_ms * 0.25),
            upscale_ms: Some(total_ms * 0.25),
        }
    }

    /// Feeds one new sample per source interval for `secs`; returns the level history.
    fn run(guard: &mut AdaptiveGpuBudgetGuard, t: &mut f64, generation: &mut u64, secs: f64, ms: f32) -> Vec<u8> {
        let mut levels = Vec::new();
        let end = *t + secs;
        while *t < end {
            *t += TICK;
            *generation += 1;
            levels.push(guard.update(*t, Some(sample(*generation, ms))));
        }
        levels
    }

    #[test]
    fn stays_at_level_zero_within_budget() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        for ms in [1.2, 2.5, 2.99, 3.0] {
            assert!(run(&mut g, &mut t, &mut gen, 20.0, ms).iter().all(|&l| l == 0), "{ms} ms");
        }
        assert_eq!(g.flow_pct(100), 100);
        assert_eq!(g.search_radius(8), 8);
        assert!(!g.ring_slack_active() && !g.is_passthrough());
    }

    #[test]
    fn steps_down_over_budget_and_engages_ring_slack() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        assert_eq!(*run(&mut g, &mut t, &mut gen, 0.40, 4.0).last().unwrap(), 0, "not before 0.45 s");
        assert_eq!(*run(&mut g, &mut t, &mut gen, 0.10, 4.0).last().unwrap(), 1);
        assert!(g.ring_slack_active());
        assert_eq!((g.flow_pct(100), g.flow_pct(60), g.search_radius(8)), (75, 60, 8));
        run(&mut g, &mut t, &mut gen, 0.6, 4.0);
        assert_eq!((g.level(), g.flow_pct(100)), (2, 50));
        run(&mut g, &mut t, &mut gen, 0.6, 4.0);
        assert_eq!((g.level(), g.flow_pct(100)), (3, 35));
        assert_eq!(g.search_radius(8), LOW_END_SEARCH_RADIUS);
        run(&mut g, &mut t, &mut gen, 0.6, 4.0);
        assert!(g.is_passthrough() && !g.ring_slack_active());
    }

    #[test]
    fn recovers_to_level_zero_after_three_seconds_under_recovery_line() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        run(&mut g, &mut t, &mut gen, 1.3, 5.0);
        assert_eq!(g.level(), 2);
        assert_eq!(*run(&mut g, &mut t, &mut gen, 2.8, 2.0).last().unwrap(), 2, "holds for 3 s");
        let levels = run(&mut g, &mut t, &mut gen, 0.5, 2.0);
        assert_eq!(*levels.last().unwrap(), 1);
        assert!(levels.windows(2).all(|w| w[1] <= w[0]), "one step at a time, never back down");
        run(&mut g, &mut t, &mut gen, 3.5, 2.0);
        assert_eq!(g.level(), 0);
        assert!(!g.ring_slack_active());
    }

    #[test]
    fn dead_band_never_flaps() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        run(&mut g, &mut t, &mut gen, 0.5, 4.0);
        assert_eq!(g.level(), 1);
        for ms in [2.35, 2.6, 2.99, 3.0] {
            assert!(run(&mut g, &mut t, &mut gen, 30.0, ms).iter().all(|&l| l == 1), "{ms} ms");
        }
        // Short spikes above budget (< 0.45 s) inside the band do not step down either.
        for _ in 0..20 {
            run(&mut g, &mut t, &mut gen, 0.3, 3.4);
            run(&mut g, &mut t, &mut gen, 1.0, 2.7);
        }
        assert_eq!(g.level(), 1);
    }

    #[test]
    fn recovery_line_is_2_30_ms_at_default_target() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        run(&mut g, &mut t, &mut gen, 0.5, 4.0);
        assert_eq!(g.level(), 1);
        assert!(run(&mut g, &mut t, &mut gen, 10.0, 2.32).iter().all(|&l| l == 1), "2.32 ms is inside the band");
        run(&mut g, &mut t, &mut gen, 3.5, 2.28);
        assert_eq!(g.level(), 0, "2.28 ms is under the 2.30 ms recovery line");
    }

    #[test]
    fn single_stale_sample_never_steps_down() {
        let (mut g, mut t) = (AdaptiveGpuBudgetGuard::default(), 0.0);
        let spike = sample(1, 4.0);
        assert_eq!(g.update(t, Some(spike)), 0);
        for _ in 0..(1.0 / TICK) as usize {
            t += TICK;
            assert_eq!(g.update(t, Some(spike)), 0, "repeated generation is not fresh");
            assert_eq!(g.update(t, None), 0);
        }
    }

    #[test]
    fn non_finite_sample_does_not_advance_hold_timer() {
        let mut g = AdaptiveGpuBudgetGuard::default();
        assert_eq!(g.update(0.0, Some(sample(1, 4.0))), 0, "starts the over-budget hold");
        for (generation, bad) in [(2, f32::NAN), (3, f32::INFINITY), (4, -1.0)] {
            let s = GpuTimingSample { generation, motion_ms: Some(bad), interpolation_ms: Some(0.5), upscale_ms: None };
            assert_eq!(g.update(0.5 + generation as f64 * 0.1, Some(s)), 0, "{bad} must not step on old EMA");
        }
    }

    #[test]
    fn isolated_spikes_far_apart_do_not_step_down() {
        let mut g = AdaptiveGpuBudgetGuard::default();
        for i in 0..5u64 {
            assert_eq!(g.update(i as f64 * 10.0, Some(sample(i + 1, 4.0))), 0, "spike {i}");
        }
    }

    #[test]
    fn ignores_repeats_non_generated_samples_and_disabled_guard() {
        let (mut g, mut t) = (AdaptiveGpuBudgetGuard::default(), 0.0);
        let upscale_only = GpuTimingSample { generation: 2, motion_ms: None, interpolation_ms: None, upscale_ms: Some(9.0) };
        for _ in 0..200 {
            t += TICK;
            g.update(t, Some(upscale_only));
            g.update(t, None);
        }
        assert_eq!(g.level(), 0, "real-frame-only samples are not FG cost");
        let mut off = AdaptiveGpuBudgetGuard { enabled: false, ..Default::default() };
        let (mut t, mut gen) = (0.0, 0);
        assert!(run(&mut off, &mut t, &mut gen, 5.0, 10.0).iter().all(|&l| l == 0));
    }

    #[test]
    fn passthrough_probes_back_up() {
        let (mut g, mut t, mut gen) = (AdaptiveGpuBudgetGuard::default(), 0.0, 0);
        run(&mut g, &mut t, &mut gen, 2.5, 8.0);
        assert!(g.is_passthrough());
        for _ in 0..(9.0 / TICK) as usize {
            t += TICK;
            assert_eq!(g.update(t, None), MAX_LEVEL);
        }
        for _ in 0..(1.5 / TICK) as usize {
            t += TICK;
            g.update(t, None);
        }
        assert_eq!(g.level(), MAX_LEVEL - 1);
    }
}
