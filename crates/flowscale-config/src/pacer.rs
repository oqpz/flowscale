//! Frame-time tracking, queue draining, interpolation scheduling, and hybrid waitable-timer + QPC pacing.

use std::collections::VecDeque;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimerEx, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, TIMER_ALL_ACCESS,
};

/// Rolling frametime window with outlier reset detection.
#[derive(Debug, Clone)]
pub struct FrametimeTracker {
    window_size: usize,
    reset_multiplier: f64,
    samples_sec: VecDeque<f64>,
    sum_sec: f64,
    fast_ema_sec: f64,
    last_timestamp_sec: Option<f64>,
    idle_streak: u8,
    fast_outlier_streak: u8,
    /// Consecutive intervals clearly (but <reset_multiplier x) faster than the average.
    recovery_streak: u8,
    /// Signed run of consecutive samples >2% above (+) or below (-) the average.
    shift_streak: i8,
    /// Phase-locked source clock: capture timestamps with jitter filtered out.
    lock_sec: Option<f64>,
    prev_lock_sec: Option<f64>,
    /// How far the latest capture's resync moved the source clock (0 without a resync).
    lock_jump_sec: f64,
    /// Signed run of consecutive large (>30% of a frame) same-direction phase errors.
    pll_err_streak: i8,
}

/// Intervals below this fraction of the average count toward a moderate FPS recovery.
const RECOVERY_RATIO: f64 = 0.8;
/// Consecutive faster intervals that prove a recovery (DXGI jitter alternates short/long).
const RECOVERY_FRAMES: u8 = 3;
/// Same-direction samples before pacing follows the fast EMA. WGC vblank-quantized timestamps
/// (e.g. 20.8 ms then 6.9 ms at 71 FPS) alternate direction and must not stretch output intervals.
const SHIFT_FRAMES: i8 = 3;
/// An average this slow (below 10 FPS) was learned from pauses, not from the game's frame rate.
const PAUSE_FRAMETIME_SEC: f64 = 0.1;

impl FrametimeTracker {
    /// Creates a new tracker with the given rolling buffer size and spike reset multiplier.
    pub fn new(window_size: usize, reset_multiplier: f64) -> Self {
        let cap = window_size.clamp(1, 1024);
        let mult = if reset_multiplier.is_finite() {
            reset_multiplier.max(1.1)
        } else {
            6.0
        };
        Self {
            window_size: cap,
            reset_multiplier: mult,
            samples_sec: VecDeque::with_capacity(cap),
            sum_sec: 0.0,
            fast_ema_sec: 0.0,
            last_timestamp_sec: None,
            idle_streak: 0,
            fast_outlier_streak: 0,
            recovery_streak: 0,
            shift_streak: 0,
            lock_sec: None,
            prev_lock_sec: None,
            lock_jump_sec: 0.0,
            pll_err_streak: 0,
        }
    }

    /// Records a new source frame timestamp in seconds and returns the accepted delta (if any).
    pub fn record_timestamp(&mut self, timestamp_sec: f64) -> Option<f64> {
        if !self.is_new_capture_timestamp(timestamp_sec) {
            return None;
        }
        let prev = self.last_timestamp_sec.replace(timestamp_sec)?;
        let dt = timestamp_sec - prev;
        if !dt.is_finite() || dt <= 0.0 {
            return None;
        }
        self.record_delta(dt).then_some(dt)
    }

    /// Records a capture timestamp without letting a single idle gap replace the cadence estimate,
    /// while still adapting if consecutive intervals stay slow.
    pub fn record_capture_timestamp(&mut self, timestamp_sec: f64) -> bool {
        if !self.is_new_capture_timestamp(timestamp_sec) {
            return false;
        }
        let previous = self.last_timestamp_sec;
        let accepted = self.record_capture_cadence(timestamp_sec);
        // A sub-0.5 ms sample is rejected by the cadence; it must not move the phase lock either.
        if previous.is_none_or(|prev| timestamp_sec - prev >= 0.0005) {
            self.advance_lock(timestamp_sec, previous);
        }
        accepted
    }

    /// Advances the phase-locked clock: 5% correction per frame absorbs capture jitter; a dropped
    /// frame (n >= 2) or three consecutive >30% errors in one direction resync to the timestamp
    /// (two is ordinary jitter in a frame-capped game, and every resync is a visible hitch).
    /// A resync pairs it with `previous` (the measured span), never the stale predicted phase:
    /// an FPS step would otherwise invent a compressed (0.9 ms) or stretched pair span.
    fn advance_lock(&mut self, timestamp_sec: f64, previous: Option<f64>) {
        let p = self.pacing_frametime_sec();
        self.lock_jump_sec = 0.0;
        let snap = |this: &mut Self| {
            this.lock_jump_sec = previous.zip(this.lock_sec).map_or(0.0, |(previous, lock)| previous - lock);
            this.prev_lock_sec = previous;
            this.lock_sec = Some(timestamp_sec);
            this.pll_err_streak = 0;
        };
        // idle_streak > 0: this timestamp followed an idle gap, so the old phase is meaningless.
        let prev_lock = match self.lock_sec {
            Some(lock) if previous.is_some() && self.idle_streak == 0 && p > 0.0 => lock,
            _ => return snap(self),
        };
        let n = ((timestamp_sec - prev_lock) / p).round().max(1.0);
        if n >= 2.0 {
            return snap(self);
        }
        let pred = prev_lock + p;
        let err = timestamp_sec - pred;
        let new_lock = if err.abs() > 0.3 * p {
            let sign: i8 = if err > 0.0 { 1 } else { -1 };
            self.pll_err_streak = if self.pll_err_streak.signum() == sign { self.pll_err_streak.saturating_add(sign) } else { sign };
            if self.pll_err_streak.abs() >= 3 {
                return snap(self);
            }
            prev_lock + p + 0.05 * err
        } else {
            self.pll_err_streak = 0;
            pred + 0.05 * err
        };
        self.prev_lock_sec = Some(prev_lock);
        self.lock_sec = Some(new_lock.max(prev_lock + 0.0005));
    }

    /// Phase-locked time of the latest capture.
    pub fn locked_timestamp_sec(&self) -> Option<f64> {
        self.lock_sec
    }

    /// Phase-locked time of the capture before it (`None` right after a sequence (re)start).
    pub fn previous_locked_timestamp_sec(&self) -> Option<f64> {
        self.prev_lock_sec
    }

    /// How far the latest capture's resync moved the source clock; see `OutputTimeline::follow_clock_jump`.
    pub fn lock_jump_sec(&self) -> f64 {
        self.lock_jump_sec
    }

    fn record_capture_cadence(&mut self, timestamp_sec: f64) -> bool {
        let Some(previous) = self.last_timestamp_sec.replace(timestamp_sec) else {
            self.idle_streak = 0;
            self.fast_outlier_streak = 0;
            return false;
        };
        let delta = timestamp_sec - previous;
        if !delta.is_finite() || delta <= 0.0 {
            return false;
        }
        let idle_gap = if self.samples_sec.is_empty() {
            0.25
        } else {
            (self.average_frametime_sec() * self.reset_multiplier).max(0.05)
        };
        if delta > idle_gap {
            self.idle_streak = self.idle_streak.saturating_add(1);
            self.fast_outlier_streak = 0;
            // Only adapt if slow intervals persist consecutively (legitimate FPS drop).
            if self.idle_streak < 2 || delta > 1.0 {
                return false;
            }
            self.samples_sec.clear();
            self.sum_sec = 0.0;
            self.fast_ema_sec = 0.0;
        } else {
            self.idle_streak = 0;
        }
        if delta < 0.0005 {
            return false;
        }
        // Skip single fast outliers from samples_sec without returning false (which would drop FG).
        let _ = self.record_delta(delta);
        true
    }

    /// Records a timestamp that superseded `superseded` unseen frames, learning their average interval.
    /// Without this, a consumer paced slower than the source sees every frame superseded and the
    /// cadence estimate can never recover (e.g. stuck at a 20 FPS menu rate after the game returns to 60).
    pub fn record_superseded_timestamp(&mut self, timestamp_sec: f64, superseded: u32) -> bool {
        if let Some(previous) = self.last_timestamp_sec.filter(|_| self.is_new_capture_timestamp(timestamp_sec)) {
            let frames = f64::from(superseded) + 1.0;
            let average_dt = (timestamp_sec - previous) / frames;
            // Frames piling up at a clearly faster rate prove the source sped up: adopt it now
            // instead of easing the window down over ~1 s (visible stutter after loading screens).
            // The 2x margin keeps DXGI's extra desktop-update frames from triggering it during steady play.
            if superseded > 0 && average_dt < self.pacing_frametime_sec() * 0.5 {
                self.samples_sec.clear();
                self.sum_sec = 0.0;
                self.fast_ema_sec = 0.0;
            }
            self.last_timestamp_sec = Some(timestamp_sec - average_dt);
        }
        self.record_capture_timestamp(timestamp_sec)
    }

    /// Whether a frame can advance the current capture sequence.
    pub fn is_new_capture_timestamp(&self, timestamp_sec: f64) -> bool {
        timestamp_sec.is_finite()
            && self
                .last_timestamp_sec
                .is_none_or(|previous| timestamp_sec > previous)
    }

    /// Starts a new run of timestamps while retaining the measured source cadence.
    pub fn break_capture_sequence(&mut self) {
        self.last_timestamp_sec = None;
        self.idle_streak = 0;
        self.fast_outlier_streak = 0;
        self.lock_sec = None;
        self.prev_lock_sec = None;
        self.pll_err_streak = 0;
    }

    /// Records a positive frametime delta in seconds and returns whether it was accepted.
    pub fn record_delta(&mut self, dt_sec: f64) -> bool {
        if !dt_sec.is_finite() || dt_sec < 0.0005 {
            return false;
        }
        // The first normal frame replaces a pause estimate: averaging them holds that frame for 100+ ms.
        let avg = self.average_frametime_sec();
        if avg > PAUSE_FRAMETIME_SEC && dt_sec * self.reset_multiplier < avg {
            self.samples_sec.clear();
            self.sum_sec = 0.0;
            self.fast_ema_sec = 0.0;
        }
        if self.samples_sec.len() >= 3 {
            let avg = self.average_frametime_sec();
            if dt_sec > avg * self.reset_multiplier {
                self.samples_sec.clear();
                self.sum_sec = 0.0;
                self.fast_ema_sec = 0.0;
                self.fast_outlier_streak = 0;
            } else if dt_sec * self.reset_multiplier < avg {
                self.fast_outlier_streak = self.fast_outlier_streak.saturating_add(1);
                if self.fast_outlier_streak < 4 {
                    return false;
                }
                self.samples_sec.clear();
                self.sum_sec = 0.0;
                self.fast_ema_sec = 0.0;
                self.fast_outlier_streak = 0;
            } else {
                self.fast_outlier_streak = 0;
                // Moderate recovery (e.g. 40 -> 72 FPS): snap to the new cadence after a few
                // consistent frames instead of easing the window down over its full length.
                if dt_sec < avg * RECOVERY_RATIO {
                    self.recovery_streak = self.recovery_streak.saturating_add(1);
                    if self.recovery_streak >= RECOVERY_FRAMES {
                        let keep = usize::from(RECOVERY_FRAMES - 1);
                        let recent: Vec<f64> = self.samples_sec.iter().rev().take(keep).copied().collect();
                        self.samples_sec.clear();
                        self.samples_sec.extend(recent.into_iter().rev());
                        self.sum_sec = self.samples_sec.iter().sum();
                        self.fast_ema_sec = 0.0;
                        self.recovery_streak = 0;
                    }
                } else {
                    self.recovery_streak = 0;
                }
            }
        } else {
            self.fast_outlier_streak = 0;
        }
        let avg = self.average_frametime_sec();
        self.shift_streak = if avg <= 0.0 || (dt_sec - avg).abs() <= avg * 0.02 {
            0
        } else if dt_sec > avg {
            self.shift_streak.max(0).saturating_add(1)
        } else {
            self.shift_streak.min(0).saturating_sub(1)
        };
        if self.samples_sec.len() == self.window_size {
            if let Some(oldest) = self.samples_sec.pop_front() {
                self.sum_sec -= oldest;
            }
        }
        self.samples_sec.push_back(dt_sec);
        self.sum_sec += dt_sec;
        self.fast_ema_sec = if self.fast_ema_sec <= 0.0 {
            dt_sec
        } else {
            self.fast_ema_sec * 0.75 + dt_sec * 0.25
        };
        true
    }

    /// Average source frametime in seconds.
    pub fn average_frametime_sec(&self) -> f64 {
        if self.samples_sec.is_empty() {
            0.0
        } else {
            self.sum_sec / (self.samples_sec.len() as f64)
        }
    }

    /// Source frametime estimate for pacing: the rolling SMA while cadence is steady (EMA within
    /// 2%, absorbing capture-timestamp jitter), the fast EMA once cadence genuinely shifts
    /// (`SHIFT_FRAMES` consecutive samples on the same side of the average).
    pub fn pacing_frametime_sec(&self) -> f64 {
        let avg = self.average_frametime_sec();
        if self.fast_ema_sec > 0.0
            && self.shift_streak.abs() >= SHIFT_FRAMES
            && (self.fast_ema_sec - avg).abs() > avg * 0.02
        {
            self.fast_ema_sec
        } else {
            avg
        }
    }

    /// Most recently observed source timestamp in seconds, if any.
    pub fn last_timestamp_sec(&self) -> Option<f64> {
        self.last_timestamp_sec
    }

    /// Estimated source FPS from the rolling average.
    pub fn estimated_fps(&self) -> f64 {
        let avg = self.average_frametime_sec();
        if avg > 0.0 {
            1.0 / avg
        } else {
            0.0
        }
    }

    /// Number of samples currently in the rolling buffer.
    pub fn len(&self) -> usize {
        self.samples_sec.len()
    }

    /// Returns `true` if no frametime deltas have been recorded.
    pub fn is_empty(&self) -> bool {
        self.samples_sec.is_empty()
    }

    /// Clears all recorded samples and timestamp state.
    pub fn reset(&mut self) {
        self.samples_sec.clear();
        self.sum_sec = 0.0;
        self.fast_ema_sec = 0.0;
        self.last_timestamp_sec = None;
        self.idle_streak = 0;
        self.fast_outlier_streak = 0;
        self.recovery_streak = 0;
        self.shift_streak = 0;
        self.lock_sec = None;
        self.prev_lock_sec = None;
        self.pll_err_streak = 0;
    }
}

/// Smooths capture queue draining using exponential momentum toward `queue_target`.
#[derive(Debug, Clone)]
pub struct QueueDrainingController {
    momentum: f64,
    target_depth: f64,
    smoothed_error: f64,
}

impl QueueDrainingController {
    /// Creates a controller with `queue_draining_momentum` and `queue_target`.
    pub fn new(momentum: f64, target_depth: usize) -> Self {
        let m = if momentum.is_finite() {
            momentum.clamp(0.0, 1.0)
        } else {
            0.05
        };
        Self {
            momentum: m,
            target_depth: target_depth as f64,
            smoothed_error: 0.0,
        }
    }

    /// Updates smoothed queue depth error and returns a fractional pacing multiplier
    /// (`< 1.0` drains slightly faster when queue is overfull; `> 1.0` slows slightly when empty).
    pub fn update(&mut self, current_depth: usize) -> f64 {
        let error = (current_depth as f64) - self.target_depth;
        self.smoothed_error = self.smoothed_error * (1.0 - self.momentum) + error * self.momentum;
        // Clamp pacing adjustment to +/-15% so frame pacing remains smooth.
        (1.0 - self.smoothed_error * 0.05).clamp(0.85, 1.15)
    }

    /// Returns the current smoothed queue error.
    pub fn smoothed_error(&self) -> f64 {
        self.smoothed_error
    }
}

/// Interpolation scheduling mode (Fixed multiplier or Adaptive target FPS).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InterpolationMode {
    Fixed { multiplier: f64 },
    Adaptive { target_fps: f64 },
}

/// Scheduled output frame decision for a single interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduledStep {
    /// Interpolation phase in `[0.0, 1.0]`. `1.0` denotes presenting the real source frame.
    pub alpha: f32,
    /// `true` if this output frame is an interpolated frame, `false` if it is a real frame.
    pub is_interpolated: bool,
    /// Target presentation delta from the previous output frame in seconds.
    pub output_dt_sec: f64,
}

/// Computes interpolation phases (`alpha`) for Fixed and Adaptive LSFG modes.
#[derive(Debug, Clone)]
pub struct InterpolationScheduler {
    mode: InterpolationMode,
    base_framerate_threshold: f64,
    real_timestamp_tolerance: f64,
    accumulator: f64,
    passthrough: bool,
    /// The latest anchored pair was below the base rate threshold.
    slow_pair: bool,
}

impl InterpolationScheduler {
    /// Creates a new scheduler.
    pub fn new(
        mode: InterpolationMode,
        base_framerate_threshold: f64,
        real_timestamp_tolerance: f64,
    ) -> Self {
        Self {
            mode,
            base_framerate_threshold: base_framerate_threshold.max(0.0),
            real_timestamp_tolerance: real_timestamp_tolerance.max(0.0),
            accumulator: 0.0,
            passthrough: false,
            slow_pair: false,
        }
    }

    /// Forces one real frame per interval (GPU cannot afford generation).
    pub fn set_passthrough(&mut self, passthrough: bool) {
        self.passthrough = passthrough;
    }

    /// Generates the sequence of output frame steps for one source frame interval `source_dt_sec`.
    /// Passes through one real frame below the base rate threshold, at the adaptive target,
    /// or while `set_passthrough(true)` is active.
    pub fn plan_interval(&mut self, source_dt_sec: f64) -> Vec<ScheduledStep> {
        if !source_dt_sec.is_finite() || source_dt_sec <= 0.0 {
            return Vec::new();
        }
        let source_fps = 1.0 / source_dt_sec;
        // 0.5% hysteresis prevents oscillating between passthrough and 2-step pulses near target_fps.
        if self.passthrough
            || source_fps < self.base_framerate_threshold
            || matches!(self.mode, InterpolationMode::Adaptive { target_fps }
                if !target_fps.is_finite() || target_fps <= source_fps * 1.005)
        {
            self.reset_phase();
            return vec![ScheduledStep {
                alpha: 1.0,
                is_interpolated: false,
                output_dt_sec: source_dt_sec,
            }];
        }

        let ratio = match self.mode {
            InterpolationMode::Fixed { multiplier } => {
                if multiplier.is_finite() {
                    multiplier.clamp(1.0, 20.0)
                } else {
                    1.0
                }
            }
            InterpolationMode::Adaptive { target_fps } => {
                (target_fps / source_fps).clamp(1.0, 20.0)
            }
        };

        let phase = self.accumulator;
        self.accumulator += ratio;
        let total_frames = (self.accumulator + 1e-9).floor().max(1.0) as usize;
        self.accumulator = (self.accumulator - (total_frames as f64)).max(0.0);

        let out_dt = source_dt_sec / ratio;
        let mut steps = Vec::with_capacity(total_frames);
        for i in 1..=total_frames {
            let alpha = ((i as f64 - phase) / ratio).clamp(0.0, 1.0);
            let is_real = (1.0 - alpha) <= self.real_timestamp_tolerance;
            steps.push(ScheduledStep {
                alpha: if is_real { 1.0 } else { alpha as f32 },
                is_interpolated: !is_real,
                output_dt_sec: out_dt,
            });
        }
        steps
    }

    /// Adaptive mode on a continuous visual clock: every output slot `d` (from `next_deadline`,
    /// spaced `1 / target_fps`) shows source time `d - latency`, so visual steps stay uniform
    /// across source pairs. Emits the slots whose visual time falls in `(t_prev, t_curr]` (locked
    /// timestamps), so every alpha is in `(0, 1]`. Returns the plan and step 0's slot (`>=
    /// next_deadline`; leading slots at or before `t_prev` are skipped). When no slot falls in the
    /// pair, the real frame is shown at the first slot so the pair is never dropped. Other modes,
    /// passthrough and invalid input fall back to `plan_interval(t_curr - t_prev)` at `next_deadline`.
    /// So does a second pair in a row below the base rate threshold; a single one is only a pause.
    pub fn plan_anchored(&mut self, t_prev: f64, t_curr: f64, next_deadline: f64, latency: f64) -> (Vec<ScheduledStep>, f64) {
        let dt = t_curr - t_prev;
        let target_fps = match self.mode {
            InterpolationMode::Adaptive { target_fps } => target_fps,
            InterpolationMode::Fixed { .. } => return (self.plan_interval(dt), next_deadline),
        };
        let slow = self.is_pause(dt);
        let was_slow = std::mem::replace(&mut self.slow_pair, slow);
        if self.passthrough
            || !(dt.is_finite() && dt > 0.0 && next_deadline.is_finite() && latency.is_finite())
            || !target_fps.is_finite()
            || slow && was_slow
            || target_fps <= 1.005 / dt
        {
            return (self.plan_interval(dt), next_deadline);
        }
        let out_dt = 1.0 / target_fps;
        // Old configs default to 0.05: snapping a 5% interpolant to the real frame is a visible pop.
        let snap_tol = self.real_timestamp_tolerance.min(0.005);
        let mut first = next_deadline;
        let behind = t_prev + 1e-9 - (first - latency);
        if behind >= 0.0 {
            first += ((behind / out_dt).floor() + 1.0) * out_dt;
            if first - latency <= t_prev + 1e-9 {
                first += out_dt; // float rounding at an exact slot boundary
            }
        }
        let mut steps = Vec::new();
        for i in 0..20 {
            let vis_t = first + i as f64 * out_dt - latency;
            if vis_t > t_curr + 1e-9 {
                break;
            }
            let raw_alpha = ((vis_t - t_prev) / dt).min(1.0);
            let is_real = (1.0 - raw_alpha) <= snap_tol;
            steps.push(ScheduledStep {
                alpha: if is_real { 1.0 } else { raw_alpha as f32 },
                is_interpolated: !is_real,
                output_dt_sec: out_dt,
            });
        }
        if steps.is_empty() {
            steps.push(ScheduledStep { alpha: 1.0, is_interpolated: false, output_dt_sec: out_dt });
        }
        (steps, first)
    }

    /// Whether a pair this long is below Adaptive's base frame rate: a game pause or a very slow source.
    pub fn is_pause(&self, dt_sec: f64) -> bool {
        matches!(self.mode, InterpolationMode::Adaptive { .. }) && 1.0 / dt_sec < self.base_framerate_threshold
    }

    /// Discards fractional output phase when the source sequence is interrupted.
    pub fn reset_phase(&mut self) {
        self.accumulator = 0.0;
    }
}

/// Runtime frame-generation cost ladder: level 0 = full quality, `max_level` = passthrough
/// (real frames only). Steps down after 0.5 s with per-output work above 70% of the output
/// interval, back up after 3 s below 50%. Passthrough measures no generation work, so it
/// probes one level up every 10 s; the 50..70% dead band holds the level (no flapping).
#[derive(Debug, Clone)]
pub struct FgBudgetGuard {
    level: u8,
    max_level: u8,
    since: Option<(bool, f64)>,
}

impl FgBudgetGuard {
    pub fn new(max_level: u8) -> Self {
        Self { level: 0, max_level, since: None }
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn is_passthrough(&self) -> bool {
        self.max_level > 0 && self.level == self.max_level
    }

    /// Feeds one interval's estimated per-output GPU work; returns the (possibly new) level.
    pub fn update(&mut self, now_sec: f64, work_sec: f64, interval_sec: f64) -> u8 {
        if !(now_sec.is_finite() && work_sec.is_finite() && interval_sec.is_finite() && interval_sec > 0.0) {
            return self.level;
        }
        let passthrough = self.is_passthrough();
        let load = work_sec / interval_sec;
        let over = if passthrough || load < 0.5 {
            false
        } else if load > 0.7 {
            true
        } else {
            self.since = None;
            return self.level;
        };
        if (over && self.level == self.max_level) || (!over && self.level == 0) {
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
        let hold = if over { 0.5 } else if passthrough { 10.0 } else { 3.0 };
        if now_sec - start >= hold {
            self.level = if over { self.level + 1 } else { self.level - 1 };
            self.since = None;
        }
        self.level
    }
}

/// Computes the next presentation deadline, absorbing jitter below one output interval
/// without accumulating phase drift, while resetting after a genuine stall (`>= interval`).
pub fn present_deadline(previous: Option<f64>, now: f64, interval: f64) -> f64 {
    let Some(previous) = previous else { return now };
    if !interval.is_finite() || interval <= 0.0 {
        return now;
    }
    let target = previous + interval;
    if target >= now {
        return target;
    }
    target + ((now - target) / interval).ceil() * interval
}

/// A single output clock; expired slots are skipped, never submitted in a catch-up burst.
#[derive(Debug, Default, Clone)]
pub struct OutputTimeline {
    last_phase: Option<f64>,
    last_submission: Option<f64>,
    last_source: Option<i64>,
    output_id: u64,
    pub expired_slots: u64,
    /// Output deadline minus the locked source time it is anchored to (`None`: unlocked).
    latency: Option<f64>,
    /// Latency removed by forward clock jumps and not given back yet.
    jump_taken: f64,
    /// Pairs in a row that ran dry and showed only their end.
    cut_pairs: u8,
}

/// How a source's first output is pinned to the output grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step0Anchor {
    /// Adaptive: the exact slot `plan_anchored` computed the alphas for; submitted at
    /// `slot.max(earliest)` (never a burst).
    Planned(f64),
    /// Fixed: locked source time; the grid slews toward `time + latency` by <= 0.2% of an interval.
    Slew(f64),
}

#[derive(Debug, Clone, Copy)]
pub struct ScheduledOutput {
    pub output_id: u64,
    pub source_id: i64,
    pub source_time: f64,
    pub alpha: f32,
    pub deadline: f64,
}

impl OutputTimeline {
    pub fn continuing_from(output_id: u64, expired_slots: u64) -> Self { Self { output_id, expired_slots, ..Self::default() } }

    pub fn reset(&mut self) {
        self.last_phase = None;
        self.last_submission = None;
        self.last_source = None;
        self.latency = None;
        self.jump_taken = 0.0;
        self.cut_pairs = 0;
    }

    pub fn record_submission(&mut self, submitted_at: f64) {
        self.last_submission = Some(submitted_at);
    }

    pub fn latency_sec(&self) -> Option<f64> {
        self.latency
    }

    /// Next output slot on the current grid, never before `available_at`.
    pub fn next_deadline_hint(&self, available_at: f64, interval: f64) -> f64 {
        self.last_phase.map_or(available_at + interval, |last| (last + interval).max(available_at))
    }

    /// Learns the latency that lets a step 0 anchored at `locked_source_sec` finish its GPU work
    /// (`ready_sec`) 0.5 ms before its slot, so VRR never flips on GPU completion. Rises at once,
    /// decays by 0.05% of `interval` per call (faster runs dry between jitter peaks: a hitch each time); capped at 1.65 intervals to stay below source expiry.
    pub fn observe_ready(&mut self, locked_source_sec: f64, ready_sec: f64, interval: f64) -> f64 {
        self.observe_ready_capped(locked_source_sec, ready_sec, interval, interval * 1.65)
    }

    fn observe_ready_capped(&mut self, locked_source_sec: f64, ready_sec: f64, interval: f64, cap: f64) -> f64 {
        let needed = (ready_sec - locked_source_sec + 0.0005).max(0.001).min(cap);
        let lat = match self.latency {
            // `min(cap)`: a shrinking interval must not keep a latency learned at the slower rate.
            Some(lat) if lat.is_finite() && needed <= lat => (lat - 0.0005 * interval).max(needed).min(cap),
            _ => needed,
        };
        self.latency = Some(lat);
        lat
    }

    /// Latency is measured against the source clock, so a resync of that clock shifts it the other way.
    /// Otherwise the next pair seems to start later (or earlier) than the picture on screen and
    /// `plan_anchored` skips slots although a picture is ready. A backward jump only gives back what
    /// forward jumps took: after a stall the clock runs ahead, and following it back would keep that delay.
    /// Call before `anchor_pair`.
    pub fn follow_clock_jump(&mut self, jump: f64) {
        if let Some(latency) = self.latency {
            let shifted = (latency - jump.max(-self.jump_taken)).max(0.001);
            self.jump_taken += latency - shifted;
            self.latency = Some(shifted);
        }
    }

    /// Adaptive pair setup on the visual clock (`visual time = deadline - latency`). Returns step 0's
    /// slot and the latency for `plan_anchored`. When step 0 would not be GPU-ready (`ready`) 0.5 ms
    /// before its slot, latency rises and the grid shifts by the same shortfall: one longer display
    /// interval, no visual jump. An expired grid (stall) reseeds at `ready` without raising latency: only the
    /// end of that pair is shown. Three such pairs in a row mean a slower source, which needs more latency;
    /// with the old one every further pair would run dry too.
    /// The grid itself only moves when step 0 is admitted (`schedule_locked` with `Step0Anchor::Planned`).
    pub fn anchor_pair(&mut self, t_prev: f64, now: f64, ready: f64, out_dt: f64, source_dt: f64, cap_age: f64) -> (f64, f64) {
        let live = self.last_phase.filter(|last| last + 2.0 * out_dt > now);
        let cut = live.is_none() && self.latency.is_some_and(|lat| ready + 0.0005 - lat > t_prev + out_dt);
        self.cut_pairs = if cut { self.cut_pairs.saturating_add(1) } else { 0 };
        // Source time step 0 shows if the grid and latency stay as they are.
        let vis0 = match (self.latency, live) {
            (Some(lat), Some(last)) => last + out_dt - lat,
            (Some(_), None) if self.cut_pairs >= 3 => t_prev + out_dt,
            (Some(lat), None) => ready + 0.0005 - lat,
            (None, _) => t_prev,
        };
        // Latency includes capture age; the source expiry window starts at arrival.
        let cap = cap_age.max(0.0) + source_dt * 1.65;
        let lat = self.observe_ready_capped(vis0, ready, source_dt, cap);
        // Expired grid: match `schedule_locked`'s `earliest` floor (`lat` may have been capped down after a rate rise).
        let earliest = if live.is_none() { self.last_submission.map_or(now, |s| now.max(s + 0.75 * out_dt)) } else { f64::NEG_INFINITY };
        (self.next_deadline_hint((vis0 + lat).max(earliest), out_dt), lat)
    }

    pub fn schedule(
        &mut self,
        available_at: f64,
        interval: f64,
        source_id: i64,
        source_time: f64,
        alpha: f32,
    ) -> Option<ScheduledOutput> {
        self.schedule_locked(available_at, interval, source_id, source_time, alpha, None)
    }

    /// `schedule` plus phase lock for a source's first output (`step0_anchor`); see `Step0Anchor`.
    pub fn schedule_locked(
        &mut self,
        available_at: f64,
        interval: f64,
        source_id: i64,
        source_time: f64,
        alpha: f32,
        step0_anchor: Option<Step0Anchor>,
    ) -> Option<ScheduledOutput> {
        let lock = match step0_anchor {
            Some(Step0Anchor::Slew(anchor)) => self.latency.map(|lat| anchor + lat),
            _ => None,
        }
        .filter(|t| t.is_finite());
        let planned = match step0_anchor {
            Some(Step0Anchor::Planned(d)) if d.is_finite() => Some(d),
            _ => None,
        };
        if !available_at.is_finite()
            || !source_time.is_finite()
            || !interval.is_finite()
            || interval <= 0.0
            || self.last_source.is_some_and(|last| source_id < last)
        {
            return None;
        }
        // Keep the same jitter allowance on either side of the nominal slot.
        const JITTER_FRACTION: f64 = 0.25;
        let earliest = self.last_submission.map_or(available_at, |last| {
            available_at.max(last + (1.0 - JITTER_FRACTION) * interval)
        });
        // The planned slot is the one the pair's alphas were computed for: submit exactly there
        // (on a live grid it already continues `last_phase`; after a stall it re-anchors the grid).
        let (deadline, phase) = if let Some(d) = planned {
            let d = d.max(earliest);
            (d, d)
        } else {
            self.last_phase.map_or_else(
                || {
                    if let Some(target) = lock {
                        let first = earliest.max(target).max(available_at + JITTER_FRACTION * interval);
                        return (first, first);
                    }
                    // Reserve capture headroom when seeding the clock.
                    let headroom = if alpha < 1.0 && self.last_source != Some(source_id) {
                        JITTER_FRACTION * interval
                    } else {
                        0.0
                    };
                    let first = earliest.max(available_at + headroom) + interval;
                    (first, first)
                },
                |last| {
                    let nominal = last + interval;
                    let max_slew = 0.002 * interval;
                    let nominal = lock.map_or(nominal, |target| nominal + (target - nominal).clamp(-max_slew, max_slew));
                    // A late output (even several slots late) is shown when ready and re-anchors the grid there:
                    // holding it for the next slot adds latency, and keeping the old grid makes the following
                    // outputs catch up at the 0.75-slot spacing floor (a burst).
                    let deadline = nominal.max(earliest);
                    (deadline, deadline)
                },
            )
        };
        if let Some(last) = self.last_phase {
            self.expired_slots += (((deadline - last) / interval + 1e-6).floor() as u64).saturating_sub(1);
        }
        self.last_phase = Some(phase);
        self.last_source = Some(source_id);
        self.output_id += 1;
        Some(ScheduledOutput {
            output_id: self.output_id,
            source_id,
            source_time,
            alpha,
            deadline,
        })
    }
}

/// Computes a capture-timestamp-anchored presentation deadline for `step_idx` of `total_steps`
/// spaced by `interval`, locking `Step 0` to `captured_at + lead_sec` and centering later steps
/// between the previous presentation and the next expected capture anchor.
pub fn anchored_present_deadline(
    captured_at: f64,
    lead_sec: f64,
    step_idx: usize,
    total_steps: usize,
    interval: f64,
    last_present: Option<f64>,
    now: f64,
) -> f64 {
    if !captured_at.is_finite() || !interval.is_finite() || interval <= 0.0 {
        return present_deadline(last_present, now, interval);
    }
    let anchor_base = captured_at + lead_sec.max(0.0);
    let ideal = anchor_base + (step_idx as f64) * interval;
    if step_idx == 0 || total_steps <= 1 {
        return ideal.max(now);
    }
    let next_capture_anchor = anchor_base + (total_steps as f64) * interval;
    let remaining_steps = total_steps.saturating_sub(step_idx).max(1) as f64;
    let target = if let Some(prev) = last_present {
        let balanced = prev + (next_capture_anchor - prev) / (remaining_steps + 1.0);
        balanced.max(ideal).min(prev + interval)
    } else {
        ideal
    };
    target.max(now)
}

/// Fixed-capacity frame-time and GPU profiler computing rolling `1% low` FPS with zero per-frame allocations.
#[derive(Debug, Clone)]
pub struct FrametimeProfiler {
    intervals_sec: [f64; 128],
    gpu_window_ms: [f32; 128],
    head: usize,
    len: usize,
    last_present_sec: Option<f64>,
    cap_ms: f32,
    gpu_ms: f32,
    present_ms: f32,
}

impl Default for FrametimeProfiler {
    fn default() -> Self {
        Self::new()
    }
}

impl FrametimeProfiler {
    /// Creates a new zero-allocation profiler with a 128-frame rolling window.
    pub fn new() -> Self {
        Self {
            intervals_sec: [0.0; 128],
            gpu_window_ms: [0.0; 128],
            head: 0,
            len: 0,
            last_present_sec: None,
            cap_ms: 0.0,
            gpu_ms: 0.0,
            present_ms: 0.0,
        }
    }

    /// Records a presented frame timestamp in seconds alongside `cap_ms`, `gpu_ms`, and `present_ms`.
    /// Returns the measured output interval in seconds when a previous timestamp was present.
    pub fn record_present_timestamp(
        &mut self,
        now_sec: f64,
        cap_ms: f32,
        gpu_ms: f32,
        present_ms: f32,
    ) -> Option<f64> {
        if !now_sec.is_finite()
            || self
                .last_present_sec
                .is_some_and(|previous| now_sec <= previous)
        {
            return None;
        }
        if cap_ms.is_finite() && cap_ms >= 0.0 {
            self.cap_ms = cap_ms;
        }
        if gpu_ms.is_finite() && gpu_ms >= 0.0 {
            self.gpu_ms = gpu_ms;
        }
        if present_ms.is_finite() && present_ms >= 0.0 {
            self.present_ms = present_ms;
        }
        let prev = self.last_present_sec.replace(now_sec)?;
        let dt = now_sec - prev;
        if !dt.is_finite() || dt <= 0.0 {
            return None;
        }
        self.intervals_sec[self.head] = dt;
        self.gpu_window_ms[self.head] = self.gpu_ms;
        self.head = (self.head + 1) % self.intervals_sec.len();
        self.len = (self.len + 1).min(self.intervals_sec.len());
        Some(dt)
    }

    /// Breaks the active timestamp run (e.g. on pause/resize) without counting the gap as a frame spike.
    pub fn break_sequence(&mut self) {
        self.last_present_sec = None;
    }

    /// Computes rolling realized output FPS from measured presentation intervals.
    pub fn average_fps(&self) -> f32 {
        if self.len < 4 {
            return 0.0;
        }
        let sum: f64 = self.intervals_sec[..self.len].iter().sum();
        if sum > 0.0 {
            ((self.len as f64) / sum) as f32
        } else {
            0.0
        }
    }

    /// Computes `1% low` presented FPS from the worst 1% of recorded output intervals.
    pub fn one_percent_low_fps(&self) -> f32 {
        if self.len == 0 {
            return 0.0;
        }
        let mut sorted = [0.0f64; 128];
        sorted[..self.len].copy_from_slice(&self.intervals_sec[..self.len]);
        sorted[..self.len].sort_by(|a, b| b.total_cmp(a));
        let worst_count = (self.len / 100).max(1);
        let avg_worst = sorted[..worst_count].iter().sum::<f64>() / (worst_count as f64);
        if avg_worst > 0.0 {
            (1.0 / avg_worst) as f32
        } else {
            0.0
        }
    }

    /// Latest source capture interval/latency in milliseconds.
    pub fn cap_ms(&self) -> f32 {
        self.cap_ms
    }

    /// Latest GPU compute duration (motion + interp + upscale) in milliseconds.
    pub fn gpu_ms(&self) -> f32 {
        self.gpu_ms
    }

    /// Latest swapchain `Present` duration in milliseconds.
    pub fn present_ms(&self) -> f32 {
        self.present_ms
    }

    /// Fastest and slowest GPU generation time (ms) across the rolling window; `(0, 0)` when empty.
    pub fn gpu_ms_range(&self) -> (f32, f32) {
        self.gpu_window_ms[..self.len]
            .iter()
            .fold(None, |range: Option<(f32, f32)>, &ms| {
                Some(range.map_or((ms, ms), |(lo, hi)| (lo.min(ms), hi.max(ms))))
            })
            .unwrap_or((0.0, 0.0))
    }
}

/// Hybrid frame pacer combining `SetWaitableTimerEx` coarse sleep with QPC spin-wait.
pub struct HybridPacer {
    timer: HANDLE,
    qpc_freq: i64,
    spin_threshold_sec: f64,
}

impl HybridPacer {
    /// Creates a new high-resolution waitable timer + QPC pacer.
    pub fn new() -> windows::core::Result<Self> {
        let mut freq = 0i64;
        unsafe { QueryPerformanceFrequency(&mut freq)? };
        let timer = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS.0,
            )
            .or_else(|_| CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0))?
        };
        Ok(Self {
            timer,
            qpc_freq: freq.max(1),
            spin_threshold_sec: Self::spin_threshold_for_cpu_allowance(2),
        })
    }

    /// Returns the current QPC timestamp in seconds.
    pub fn now_sec(&self) -> f64 {
        let mut count = 0i64;
        unsafe {
            let _ = QueryPerformanceCounter(&mut count);
        }
        self.qpc_seconds(count)
    }

    /// Converts a source timestamp from performance-counter ticks to QPC seconds.
    pub fn qpc_seconds(&self, ticks: i64) -> f64 {
        ticks as f64 / self.qpc_freq as f64
    }

    /// Returns the QPC spin-wait tail threshold in seconds.
    pub fn spin_threshold_sec(&self) -> f64 {
        self.spin_threshold_sec
    }

    pub fn set_spin_threshold_sec(&mut self, sec: f64) {
        self.spin_threshold_sec = sec.clamp(0.0, 0.005).max(0.0);
    }

    pub fn spin_threshold_for_cpu_allowance(level: u8) -> f64 {
        match level {
            0 => 0.0,
            1 => 0.00045,
            _ => 0.0015,
        }
    }

    /// Sleeps until `target_sec` (in QPC seconds) using `SetWaitableTimerEx` + QPC spin-wait.
    pub fn wait_until_sec(&self, target_sec: f64) {
        let now = self.now_sec();
        let remaining = target_sec - now;
        if remaining <= 0.0 {
            return;
        }

        if remaining > self.spin_threshold_sec {
            let coarse_sec = remaining - self.spin_threshold_sec;
            // Relative due time in negative 100-nanosecond intervals.
            let due_100ns = -((coarse_sec * 10_000_000.0) as i64).max(1);
            unsafe {
                if SetWaitableTimerEx(self.timer, &due_100ns, 0, None, None, None, 0).is_err()
                    || WaitForSingleObject(self.timer, INFINITE) != WAIT_OBJECT_0
                {
                    std::thread::sleep(std::time::Duration::from_secs_f64(coarse_sec));
                }
            }
        }

        if self.spin_threshold_sec == 0.0 {
            return;
        }
        while self.now_sec() < target_sec {
            std::hint::spin_loop();
        }
    }
}

impl Drop for HybridPacer {
    fn drop(&mut self) {
        if !self.timer.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.timer);
            }
        }
    }
}

// SAFETY: `HANDLE` is a kernel waitable timer owned exclusively by `HybridPacer` and closed on drop.
unsafe impl Send for HybridPacer {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_allowance_sets_the_spin_tail() {
        let mut pacer = HybridPacer::new().unwrap();
        for (level, expected) in [(0, 0.0), (1, 0.00045), (2, 0.0015)] {
            pacer.set_spin_threshold_sec(HybridPacer::spin_threshold_for_cpu_allowance(level));
            assert_eq!(pacer.spin_threshold_sec(), expected);
        }
        pacer.set_spin_threshold_sec(0.01);
        assert_eq!(pacer.spin_threshold_sec(), 0.005);
        pacer.set_spin_threshold_sec(-0.001);
        assert_eq!(pacer.spin_threshold_sec(), 0.0);
        let target = pacer.now_sec() + 0.002;
        pacer.wait_until_sec(target);
        assert!(pacer.now_sec() >= target);
    }

    fn run_guard(guard: &mut FgBudgetGuard, t: &mut f64, secs: f64, work: f64, interval: f64) -> u8 {
        let end = *t + secs;
        while *t < end {
            guard.update(*t, work, interval);
            *t += interval;
        }
        guard.level()
    }

    #[test]
    fn budget_guard_overloaded_igpu_reaches_passthrough_and_output_matches_source() {
        let (source_dt, interval) = (1.0 / 30.0, 1.0 / 60.0);
        let (mut guard, mut t) = (FgBudgetGuard::new(4), 0.0);
        // 20 ms per generated frame against a 16.7 ms output slot: every rung stays over budget.
        assert_eq!(run_guard(&mut guard, &mut t, 0.4, 0.020, interval), 0, "0.5 s hold before degrading");
        run_guard(&mut guard, &mut t, 3.0, 0.020, interval);
        assert!(guard.is_passthrough());
        let mut sched = InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.0 }, 10.0, 0.05);
        sched.set_passthrough(guard.is_passthrough());
        for _ in 0..30 {
            let steps = sched.plan_interval(source_dt);
            assert_eq!(steps.len(), 1);
            assert!(!steps[0].is_interpolated && (steps[0].output_dt_sec - source_dt).abs() < 1e-12);
        }
        sched.set_passthrough(false);
        assert_eq!(sched.plan_interval(source_dt).len(), 2);
    }

    #[test]
    fn budget_guard_recovers_after_sustained_headroom_and_probes_from_passthrough() {
        let interval = 1.0 / 60.0;
        let (mut guard, mut t) = (FgBudgetGuard::new(2), 0.0);
        run_guard(&mut guard, &mut t, 0.6, 0.015, interval);
        assert_eq!(guard.level(), 1);
        assert_eq!(run_guard(&mut guard, &mut t, 2.9, 0.005, interval), 1, "needs 3 s of headroom");
        assert_eq!(run_guard(&mut guard, &mut t, 0.2, 0.005, interval), 0);
        run_guard(&mut guard, &mut t, 1.2, 0.015, interval);
        assert!(guard.is_passthrough());
        // Stale over-budget estimate in passthrough still probes up after 10 s.
        assert_eq!(run_guard(&mut guard, &mut t, 9.0, 0.015, interval), 2);
        assert_eq!(run_guard(&mut guard, &mut t, 0.9, 0.015, interval), 1);
    }

    #[test]
    fn budget_guard_dead_band_and_brief_spikes_never_flap() {
        let interval = 1.0 / 60.0;
        let (mut guard, mut t) = (FgBudgetGuard::new(4), 0.0);
        run_guard(&mut guard, &mut t, 0.6, 0.015, interval);
        assert_eq!(guard.level(), 1);
        for _ in 0..50 {
            // 0.4 s spike above 70%, then the 50..70% band resets the timer.
            run_guard(&mut guard, &mut t, 0.4, interval * 0.71, interval);
            run_guard(&mut guard, &mut t, 0.1, interval * 0.69, interval);
        }
        assert_eq!(guard.level(), 1);
        assert_eq!(guard.update(t, f64::NAN, interval), 1);
        assert_eq!(guard.update(t, 0.02, 0.0), 1);
    }

    #[test]
    fn stage2_tracker_caps_untrusted_capacity() {
        assert_eq!(FrametimeTracker::new(usize::MAX, 6.0).window_size, 1024);
        assert_eq!(FrametimeTracker::new(0, 6.0).window_size, 1);
    }

    #[test]
    fn stage2_expired_deadlines_skip_slots_without_short_catchup() {
        let dt = 1.0 / 144.0;
        for late in [0.0005, 0.001, 0.004, 0.1] {
            let deadline = present_deadline(Some(1.0), 1.0 + dt + late, dt);
            assert!(deadline >= 1.0 + dt + late);
            let next = present_deadline(Some(deadline), deadline + 0.0003, dt);
            assert!((next - deadline - dt).abs() < 1e-9);
            assert!(
                ((deadline - 1.0) / dt).fract().abs() < 1e-9
                    || ((deadline - 1.0) / dt).fract() > 0.999999
            );
        }
    }

    #[test]
    fn late_submissions_skip_the_short_catch_up_slot() {
        let mut timeline = OutputTimeline::default();
        let dt = 1.0 / 142.0;
        let first = timeline.schedule(1.0, dt, 1, 1.0, 0.5).unwrap();
        let submitted = first.deadline + 0.0064;
        timeline.record_submission(submitted);
        let next = timeline.schedule(submitted + 0.0005, dt, 1, 1.0, 1.0).unwrap();
        // No short catch-up frame: the next output waits 0.75 slot after the late submission,
        // and lands late within one slot instead of skipping it.
        assert!((next.deadline - (submitted + 0.75 * dt)).abs() < 1e-9);
        assert_eq!(timeline.expired_slots, 0);
        // A frame more than a slot late is shown when ready (no hold to the next slot); the slot it
        // could not fill is counted as expired.
        timeline.record_submission(next.deadline);
        let ready = next.deadline + 2.5 * dt;
        let late = timeline.schedule(ready, dt, 1, 1.0, 1.0).unwrap();
        assert!((late.deadline - ready).abs() < 1e-9);
        assert_eq!(timeline.expired_slots, 1);
    }

    #[test]
    fn multi_slot_late_output_reanchors_without_catch_up_burst() {
        let source_dt = 1.0 / 60.0;
        for output_hz in [120.0, 165.0] {
            for spacing_limited in [false, true] {
                let mut scheduler = InterpolationScheduler::new(
                    InterpolationMode::Fixed { multiplier: output_hz / 60.0 },
                    10.0,
                    0.05,
                );
                let mut timeline = OutputTimeline::default();
                let mut last = 1.0;
                for step in scheduler.plan_interval(source_dt) {
                    let ticket = timeline
                        .schedule(last, step.output_dt_sec, 1, 1.0, step.alpha)
                        .unwrap();
                    last = ticket.deadline;
                    timeline.record_submission(last);
                }
                let mut steps = (2..=4).flat_map(|source_id| {
                    scheduler
                        .plan_interval(source_dt)
                        .into_iter()
                        .map(move |step| (source_id, step))
                });
                let (source_id, step) = steps.next().unwrap();
                let dt = step.output_dt_sec;
                let available = last + dt + 2.1 * dt;
                let expected = if spacing_limited {
                    let submitted = available - 0.1 * dt;
                    timeline.record_submission(submitted);
                    submitted + 0.75 * dt
                } else {
                    available
                };
                let late = timeline
                    .schedule(available, dt, source_id, 1.0 + source_dt, step.alpha)
                    .unwrap();
                assert!((late.deadline - expected).abs() < 1e-9);
                assert_eq!(timeline.expired_slots, 2);

                // Outputs already queued behind the late one keep the full slot spacing from the new
                // anchor: no run of 0.75-slot catch-up gaps.
                let mut previous = late.deadline;
                for (source_id, step) in steps.take(4) {
                    timeline.record_submission(previous);
                    let captured = 1.0 + (source_id - 1) as f64 * source_dt;
                    let next = timeline
                        .schedule(previous + 0.0002, dt, source_id, captured, step.alpha)
                        .unwrap();
                    let gap = next.deadline - previous;
                    assert!((gap - dt).abs() < 1e-9, "{output_hz} Hz: {gap}");
                    previous = next.deadline;
                }
                assert!((previous - (late.deadline + 4.0 * dt)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn late_interpolant_does_not_push_the_following_slot() {
        let source_dt = 1.0 / 60.0;
        for output_hz in [120.0, 165.0] {
            let dt = 1.0 / output_hz;
            let mut timeline = OutputTimeline::default();
            let first = timeline.schedule(1.0, dt, 1, 1.0, 1.0).unwrap();
            timeline.record_submission(first.deadline);
            let available = first.deadline + 1.2 * dt;
            let late = timeline
                .schedule(available, dt, 2, 1.0 + source_dt, 0.5)
                .unwrap();
            timeline.record_submission(late.deadline);
            let next = timeline
                .schedule(late.deadline + 0.0002, dt, 2, 1.0 + source_dt, 1.0)
                .unwrap();
            assert!((late.deadline - available).abs() < 1e-9);
            assert!((next.deadline - late.deadline - dt).abs() < 1e-9);
        }
    }

    #[test]
    fn jitter_late_frame_is_presented_not_skipped() {
        let mut timeline = OutputTimeline::default();
        let dt = 1.0 / 90.0;
        let a = timeline.schedule(1.0, dt, 1, 1.0, 0.5).unwrap();
        let b = timeline.schedule(a.deadline + dt * 1.3, dt, 2, 1.0, 1.0).unwrap();
        assert!((b.deadline - (a.deadline + dt * 1.3)).abs() < 1e-9, "presented at ready, not next slot");
        assert_eq!(timeline.expired_slots, 0);
    }

    #[test]
    fn wgc_long_source_delta_does_not_turn_work_prediction_into_a_hitch() {
        let slot = 1.0 / 144.0;
        let hitch = 1.5 / (2.0 * 71.0);
        let mut results = Vec::new();
        for hint in [0.00474, 0.00365] {
            let mut timeline = OutputTimeline::default();
            let mut tracker = FrametimeTracker::new(15, 6.0);
            let captured = 1.0;
            for i in (0..=15).rev() {
                tracker.record_capture_timestamp(captured - f64::from(i) * 2.0 * slot);
            }
            let interval = tracker.pacing_frametime_sec() / 2.0;
            // Recover the observed start from the trace's predicted readiness.
            let predicted_ready = captured - 0.005 + hint;
            let start = predicted_ready - hint;
            let midpoint = timeline
                .schedule(start, interval, 1, captured, 0.5)
                .unwrap();
            timeline.record_submission(midpoint.deadline);
            let real = timeline
                .schedule(midpoint.deadline + 0.0002, interval, 1, captured, 1.0)
                .unwrap();
            timeline.record_submission(real.deadline);

            // WGC skips a vblank in its timestamps. The late capture also has a local work spike.
            let captured = captured + 3.0 * slot;
            tracker.record_capture_timestamp(captured);
            let interval = tracker.pacing_frametime_sec() / 2.0;
            let next_start = start + 0.0247;
            let next = timeline
                .schedule(next_start, interval, 2, captured, 0.5)
                .unwrap();
            timeline.record_submission(next.deadline);
            let following = timeline
                .schedule(next.deadline + 0.0002, interval, 2, captured, 1.0)
                .unwrap();
            results.push([
                midpoint.deadline,
                real.deadline,
                next.deadline,
                following.deadline,
            ]);
            assert_eq!(timeline.expired_slots, 0);
            assert!((real.deadline - midpoint.deadline - slot).abs() < 1e-9);
            assert!((next.deadline - next_start).abs() < 1e-9);
            assert!(next.deadline - real.deadline <= hitch);
            assert!(following.deadline - next.deadline <= hitch);
        }
        for (slow, fast) in results[0].iter().zip(results[1]) {
            assert!((slow - fast).abs() < 1e-9);
        }
    }


    #[test]
    fn stage2_replay_source_rates_jitter_bursts_stalls_and_gpu_work() {
        for hz in [60.0, 71.0, 72.0, 90.0] {
            for jitter in [0.0005, 0.001, 0.004] {
                for gpu in [0.0005, 0.0018, 0.004] {
                    for mode in [
                        InterpolationMode::Fixed { multiplier: 2.0 },
                        InterpolationMode::Adaptive { target_fps: 144.0 },
                    ] {
                        let mut timeline = OutputTimeline::default();
                        let mut scheduler = InterpolationScheduler::new(mode, 10.0, 0.05);
                        let mut ready: f64 = 1.0;
                        let mut last: Option<ScheduledOutput> = None;
                        for source in 1..=180 {
                            let captured = 1.0
                                + source as f64 / hz
                                + if source % 2 == 0 { jitter } else { -jitter };
                            if source == 90 {
                                ready += 0.1;
                                timeline.reset();
                                scheduler.reset_phase();
                            }
                            ready = ready.max(captured);
                            for step in scheduler.plan_interval(1.0 / hz) {
                                ready += gpu;
                                let ticket = timeline
                                    .schedule(
                                        ready,
                                        step.output_dt_sec,
                                        source,
                                        captured,
                                        step.alpha,
                                    )
                                    .unwrap();
                                if let Some(prev) = last {
                                    assert!(
                                        ticket.output_id > prev.output_id
                                            && ticket.source_id >= prev.source_id
                                    );
                                    assert!(
                                        ticket.deadline - prev.deadline
                                            >= step.output_dt_sec - 1e-9,
                                        "{hz} {jitter} {gpu}"
                                    );
                                }
                                assert!(
                                    ticket.deadline >= ready
                                        && ticket.alpha > 0.0
                                        && ticket.alpha <= 1.0
                                );
                                ready = ticket.deadline;
                                last = Some(ticket);
                            }
                            assert!(timeline
                                .schedule(ready, 1.0 / 144.0, source - 1, captured, 1.0)
                                .is_none());
                        }
                        assert!(timeline.output_id > 180);
                    }
                }
            }
        }
    }

    #[test]
    fn profiler_reports_fastest_and_slowest_generation_time_in_window() {
        let mut profiler = FrametimeProfiler::new();
        assert_eq!(profiler.gpu_ms_range(), (0.0, 0.0));
        for (i, gpu) in [2.0, 1.5, 4.0, 2.5].into_iter().enumerate() {
            let _ = profiler.record_present_timestamp(1.0 + i as f64 / 120.0, 0.0, gpu, 0.0);
        }
        // The first sample only seeds the timestamp, so its 2.0 ms never enters the window.
        assert_eq!(profiler.gpu_ms_range(), (1.5, 4.0));
    }

    #[test]
    fn rejected_timestamps_do_not_corrupt_the_next_interval() {
        let mut tracker = FrametimeTracker::new(4, 6.0);
        let mut profiler = FrametimeProfiler::new();
        assert_eq!(tracker.record_timestamp(1.0), None);
        assert_eq!(profiler.record_present_timestamp(1.0, 0.0, 0.0, 0.0), None);
        for bad in [f64::NAN, f64::INFINITY, 0.5, 1.0] {
            assert_eq!(tracker.record_timestamp(bad), None);
            assert_eq!(profiler.record_present_timestamp(bad, 0.0, 0.0, 0.0), None);
        }
        assert!((tracker.record_timestamp(1.01).unwrap() - 0.01).abs() < 1e-9);
        assert!(
            (profiler
                .record_present_timestamp(1.01, 0.0, 0.0, 0.0)
                .unwrap()
                - 0.01)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn invalid_fixed_multiplier_never_emits_nan_frames() {
        for multiplier in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut scheduler =
                InterpolationScheduler::new(InterpolationMode::Fixed { multiplier }, 10.0, 0.05);
            for _ in 0..2 {
                let steps = scheduler.plan_interval(1.0 / 60.0);
                assert_eq!(steps.len(), 1);
                assert_eq!(steps[0].alpha, 1.0);
                assert!(!steps[0].is_interpolated);
                assert!((steps[0].output_dt_sec - 1.0 / 60.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn qpc_capture_cadence_survives_an_idle_gap() {
        let pacer = HybridPacer::new().unwrap();
        let mut tracker = FrametimeTracker::new(8, 6.0);
        let period = pacer.qpc_freq / 50;
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(period)));
        for n in 2..=5 {
            assert!(tracker.record_capture_timestamp(pacer.qpc_seconds(n * period)));
        }
        assert!((tracker.estimated_fps() - 50.0).abs() < 0.01);
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(300 * period)));
        assert!(tracker.record_capture_timestamp(pacer.qpc_seconds(301 * period)));
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(299 * period)));
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(301 * period)));
        assert!(tracker.record_capture_timestamp(pacer.qpc_seconds(302 * period)));
        assert!((tracker.estimated_fps() - 50.0).abs() < 0.01);
        tracker.break_capture_sequence();
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(310 * period)));
        assert!((tracker.estimated_fps() - 50.0).abs() < 0.01);
    }

    #[test]
    fn tracker_adapts_to_persistent_slowdown_and_ignores_single_fast_burst() {
        let pacer = HybridPacer::new().unwrap();
        let mut tracker = FrametimeTracker::new(8, 4.0);
        let fast_p = pacer.qpc_freq / 120;
        for n in 1..=5 {
            tracker.record_capture_timestamp(pacer.qpc_seconds(n * fast_p));
        }
        assert!((tracker.estimated_fps() - 120.0).abs() < 0.1);

        // Single fast burst (< fast_p / 4) and NaN must not destroy 120 FPS cadence.
        tracker.record_delta(f64::NAN);
        tracker.record_delta(0.0005);
        assert!((tracker.estimated_fps() - 120.0).abs() < 0.1);

        // Persistent drop to 15 FPS (> idle_gap of ~33.3ms) adapts on consecutive slow frames.
        let slow_p = pacer.qpc_freq / 15;
        let t0 = 5 * fast_p;
        assert!(!tracker.record_capture_timestamp(pacer.qpc_seconds(t0 + slow_p)));
        assert!(tracker.record_capture_timestamp(pacer.qpc_seconds(t0 + 2 * slow_p)));
        assert!((tracker.estimated_fps() - 15.0).abs() < 0.1);
    }

    #[test]
    fn endpoint_tolerance_preserves_phase_and_slow_capture_resets_it() {
        let source_dt = 1.0 / 71.0;
        for (mode, tolerance_edge, frames) in [
            (InterpolationMode::Fixed { multiplier: 2.5 }, 0.2, 2),
            (InterpolationMode::Adaptive { target_fps: 144.0 }, 1.0 - 142.0 / 144.0, 2),
        ] {
            for margin in [-0.001, 0.001] {
                let mut scheduler = InterpolationScheduler::new(mode, 10.0, tolerance_edge + margin);
                let interval = scheduler.plan_interval(source_dt);
                assert_eq!(interval.len(), frames);
                assert!(interval[0].is_interpolated);
                let last = interval.last().unwrap();
                assert_eq!(last.is_interpolated, margin < 0.0);
                assert_eq!(last.alpha == 1.0, margin > 0.0);

                let slow = scheduler.plan_interval(1.0 / 9.9);
                assert_eq!(slow.len(), 1);
                assert_eq!(slow[0].alpha, 1.0);
                assert!(!slow[0].is_interpolated);
                assert_eq!(scheduler.accumulator, 0.0);

                let resumed = scheduler.plan_interval(1.0 / 10.1);
                assert!(resumed[0].is_interpolated);
                let mut fresh = InterpolationScheduler::new(mode, 10.0, tolerance_edge + margin);
                let expected = fresh.plan_interval(1.0 / 10.1);
                assert_eq!(
                    resumed.iter().map(|step| (step.alpha, step.is_interpolated)).collect::<Vec<_>>(),
                    expected.iter().map(|step| (step.alpha, step.is_interpolated)).collect::<Vec<_>>(),
                );
            }
        }
    }

    #[test]
    fn fixed_fractional_multiplier_uses_uniform_output_dt() {
        let mut sched =
            InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.5 }, 10.0, 0.05);
        let dt = 1.0 / 60.0;
        let s1 = sched.plan_interval(dt);
        let s2 = sched.plan_interval(dt);
        assert_eq!(s1.len(), 2);
        assert_eq!(s2.len(), 3);
        let expected_dt = dt / 2.5;
        for step in s1.iter().chain(s2.iter()) {
            assert!((step.output_dt_sec - expected_dt).abs() < 1e-9);
        }
    }

    #[test]
    fn fixed_2x_plan_interval_preserves_real_frame_and_uniform_step_dt() {
        let mut sched =
            InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.0 }, 10.0, 0.05);
        let source_dt = 1.0 / 72.0;
        let expected_out_dt = 1.0 / 144.0;
        for _ in 0..10 {
            let steps = sched.plan_interval(source_dt);
            assert_eq!(steps.len(), 2);
            assert!(steps[0].is_interpolated);
            assert!((steps[0].alpha - 0.5).abs() < 1e-6);
            assert!(!steps[1].is_interpolated);
            assert!((steps[1].alpha - 1.0).abs() < 1e-6);
            for step in &steps {
                assert!((step.output_dt_sec - expected_out_dt).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn present_deadline_absorbs_sub_interval_jitter_without_drift_and_resets_on_stall() {
        let dt = 1.0 / 144.0;
        let late = present_deadline(Some(1.0), 1.0 + dt + 0.004, dt);
        assert!((late - (1.0 + 2.0 * dt)).abs() < 1e-9);
        let next = present_deadline(Some(late), late + 0.0003, dt);
        assert!((next - late - dt).abs() < 1e-9);
    }

    #[test]
    fn frametime_profiler_computes_one_percent_low_and_timings() {
        let mut prof = FrametimeProfiler::new();
        assert_eq!(prof.one_percent_low_fps(), 0.0);

        let dt_144 = 1.0 / 144.0;
        let mut t = 1.0;
        assert!(prof.record_present_timestamp(t, 13.88, 1.1, 0.2).is_none());
        for i in 1..=100 {
            // Inject one slow 20ms frame (50 FPS) among 99 steady 144 Hz frames.
            let step = if i == 50 { 0.020 } else { dt_144 };
            t += step;
            let recorded = prof.record_present_timestamp(t, 13.88, 1.25, 0.35);
            assert!(recorded.is_some());
        }
        assert!((prof.one_percent_low_fps() - 50.0).abs() < 0.01);
        assert!((prof.cap_ms() - 13.88).abs() < 1e-4);
        assert!((prof.gpu_ms() - 1.25).abs() < 1e-4);
        assert!((prof.present_ms() - 0.35).abs() < 1e-4);

        // Breaking sequence skips the pause gap.
        prof.break_sequence();
        t += 1.0;
        assert!(prof.record_present_timestamp(t, 13.88, 1.0, 0.2).is_none());
    }

    #[test]
    fn tracker_ignores_submillisecond_clamped_bursts_and_requires_four_fast_outliers() {
        let mut tracker = FrametimeTracker::new(8, 4.0);
        let mut t = 1.0;
        assert!(!tracker.record_capture_timestamp(t));
        // Sub-0.5ms clamped-tick bursts must be rejected even before 3 samples exist.
        t += 0.0001;
        assert!(!tracker.record_capture_timestamp(t));
        assert!(tracker.is_empty());

        let dt_60 = 1.0 / 60.0;
        for _ in 0..4 {
            t += dt_60;
            assert!(tracker.record_capture_timestamp(t));
        }
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.2);

        // Even 10 consecutive sub-0.5ms deltas must not corrupt 60 FPS cadence.
        for _ in 0..10 {
            t += 0.0001;
            assert!(!tracker.record_capture_timestamp(t));
        }
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.2);

        // Up to 3 fast outliers (>= 0.5ms, < avg / 4) are skipped from samples_sec without
        // returning false from record_capture_timestamp (which would disable FG on that frame).
        let dt_500 = 0.002;
        for _ in 0..3 {
            t += dt_500;
            assert!(tracker.record_capture_timestamp(t));
        }
        assert_eq!(tracker.len(), 4);
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.2);

        // The 4th consecutive fast interval adapts the cadence.
        t += dt_500;
        assert!(tracker.record_capture_timestamp(t));
        assert!((tracker.estimated_fps() - 500.0).abs() < 1.0);
    }

    #[test]
    fn superseded_timestamp_learns_average_interval_and_keeps_fg() {
        let mut tracker = FrametimeTracker::new(8, 6.0);
        let dt = 1.0 / 60.0;
        assert!(!tracker.record_superseded_timestamp(1.0, 1));
        assert!(tracker.record_capture_timestamp(1.0 + dt));
        assert!(tracker.record_capture_timestamp(1.0 + 2.0 * dt));
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.01);

        assert!(tracker.record_superseded_timestamp(1.0 + 4.0 * dt, 1));
        assert_eq!(tracker.len(), 3);
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.01);
        assert!(tracker.record_capture_timestamp(1.0 + 5.0 * dt));
        assert!((tracker.estimated_fps() - 60.0).abs() < 0.01);
    }

    #[test]
    fn pacing_frametime_tracks_tightening_cadence_faster_than_sma() {
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let mut t = 1.0;
        let slow_dt = 1.0 / 68.0;
        let fast_dt = 1.0 / 74.0;
        for _ in 0..15 {
            t += slow_dt;
            tracker.record_capture_timestamp(t);
        }
        for _ in 0..4 {
            t += fast_dt;
            tracker.record_capture_timestamp(t);
        }
        assert!(
            tracker.pacing_frametime_sec() < tracker.average_frametime_sec(),
            "pacing_frametime_sec ({}) should respond faster than 15-frame SMA ({})",
            tracker.pacing_frametime_sec(),
            tracker.average_frametime_sec()
        );
    }

    #[test]
    fn jittered_60fps_fixed_2x_locks_to_uniform_120fps_steps() {
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let mut sched = InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.0 }, 0.0, 0.01);
        let dt = 1.0 / 60.0;
        let mut t = 1.0;
        tracker.record_capture_timestamp(t);
        for i in 0..120 {
            // Realistic +/-0.8 ms DXGI present-timestamp jitter around a steady 60 FPS source.
            t += dt + if i % 2 == 0 { 0.0008 } else { -0.0008 };
            assert!(tracker.record_capture_timestamp(t));
            if i < 15 {
                continue;
            }
            let steps = sched.plan_interval(tracker.pacing_frametime_sec());
            assert_eq!(steps.len(), 2);
            assert!(steps[0].is_interpolated && !steps[1].is_interpolated);
            for step in steps {
                assert!((step.output_dt_sec - dt / 2.0).abs() < 0.00004, "out_dt {}", step.output_dt_sec);
            }
        }
    }

    #[test]
    fn consumer_paced_at_menu_rate_recovers_when_source_returns_to_60() {
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let mut sched = InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.0 }, 0.0, 0.01);
        let source_dt = 1.0 / 60.0;
        for i in 0..=15 {
            tracker.record_capture_timestamp(1.0 + f64::from(i) / 20.0); // learned 20 FPS menu cadence
        }
        let start = 1.0 + 15.0 / 20.0;
        let (mut now, mut last_seen) = (start, start);
        // Must be back at the game's rate within 0.15 s, not ~1 s of visible stutter.
        while now - start < 0.15 {
            // The render loop spends one planned interval per source frame, then takes the newest frame.
            now += sched.plan_interval(tracker.pacing_frametime_sec()).iter().map(|s| s.output_dt_sec).sum::<f64>();
            let newest = start + ((now - start) / source_dt).floor() * source_dt;
            if newest <= last_seen {
                continue;
            }
            let superseded = (((newest - last_seen) / source_dt).round() as u32).saturating_sub(1);
            tracker.record_superseded_timestamp(newest, superseded);
            last_seen = newest;
        }
        let pacing = tracker.pacing_frametime_sec();
        assert!((pacing / source_dt - 1.0).abs() < 0.05, "stuck at {:.1} FPS", 1.0 / pacing);
    }

    #[test]
    fn tracker_and_scheduler_recover_full_rate_after_loading_stall() {
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let mut sched = InterpolationScheduler::new(InterpolationMode::Fixed { multiplier: 2.0 }, 0.0, 0.01);
        let (fast, menu) = (1.0 / 72.0, 1.0 / 18.0);
        let mut t = 1.0;
        tracker.record_capture_timestamp(t);
        for _ in 0..30 {
            t += fast;
            tracker.record_capture_timestamp(t);
        }
        // 3 s loading stall, then an 18 FPS menu.
        t += 3.0;
        assert!(!tracker.record_capture_timestamp(t));
        sched.reset_phase();
        for _ in 0..30 {
            t += menu;
            tracker.record_capture_timestamp(t);
        }
        // Back in game at 72 FPS: pacing must return to ~144 output within ~0.3 s, not stay pinned.
        for _ in 0..20 {
            t += fast;
            assert!(tracker.record_capture_timestamp(t));
        }
        assert!((tracker.pacing_frametime_sec() / fast - 1.0).abs() < 0.05, "pacing {}", tracker.pacing_frametime_sec());
        let steps = sched.plan_interval(tracker.pacing_frametime_sec());
        assert_eq!(steps.len(), 2);
        assert!(steps.iter().all(|s| (s.output_dt_sec * 144.0 - 1.0).abs() < 0.05));

        let mut timeline = OutputTimeline::default();
        timeline.schedule(t, menu, 1, t, 1.0).unwrap();
        timeline.reset();
        let a = timeline.schedule(t, fast / 2.0, 2, t, 0.5).unwrap();
        let b = timeline.schedule(a.deadline - fast / 4.0, fast / 2.0, 2, t, 1.0).unwrap();
        assert!((b.deadline - a.deadline - fast / 2.0).abs() < 1e-9);
    }

    #[test]
    fn anchored_present_deadline_locks_to_capture_timestamp_and_balances_late_step0() {
        let dt = 1.0 / 70.0;
        let out_dt = dt * 0.5;
        let lead = 0.002;

        // Normal delivery (ready 0.8ms after t[n], well inside 2ms lead):
        // Step 0 hits t[n] + 2ms, Step 1 hits t[n] + 2ms + dt/2.
        let t0 = 10.0;
        let d0 = anchored_present_deadline(t0, lead, 0, 2, out_dt, Some(t0 - out_dt), t0 + 0.0008);
        assert!((d0 - (t0 + lead)).abs() < 1e-9);
        let d1 = anchored_present_deadline(t0, lead, 1, 2, out_dt, Some(d0), d0 + 0.0002);
        assert!((d1 - (t0 + lead + out_dt)).abs() < 1e-9);
        // Next frame at t0 + dt stays uniformly spaced by out_dt.
        let t1 = t0 + dt;
        let d2 = anchored_present_deadline(t1, lead, 0, 2, out_dt, Some(d1), t1 + 0.0010);
        assert!(((d2 - d1) - out_dt).abs() < 1e-9);

        // Late Step 0 delivery (+1.6ms past lead): Step 1 centers between actual Step 0 and next anchor.
        let late_now = t0 + lead + 0.0016;
        let d0_late =
            anchored_present_deadline(t0, lead, 0, 2, out_dt, Some(t0 - out_dt), late_now);
        assert!((d0_late - late_now).abs() < 1e-9);
        let d1_bal =
            anchored_present_deadline(t0, lead, 1, 2, out_dt, Some(d0_late), d0_late + 0.0002);
        assert!(((d1_bal - d0_late) - ((t1 + lead) - d1_bal)).abs() < 1e-9);
    }

    #[test]
    fn moderate_fps_recovery_snaps_within_four_frames() {
        let mut tracker = FrametimeTracker::new(15, 2.0);
        let mut t = 0.0;
        for _ in 0..20 {
            t += 0.025; // 40 FPS
            tracker.record_capture_timestamp(t);
        }
        let mut converged_at = None;
        for frame in 1..=6 {
            t += 1.0 / 72.0;
            tracker.record_capture_timestamp(t);
            if converged_at.is_none() && (tracker.pacing_frametime_sec() - 1.0 / 72.0).abs() < 0.001 {
                converged_at = Some(frame);
            }
        }
        assert!(converged_at.is_some_and(|f| f <= 4), "converged at {converged_at:?}");
    }

    #[test]
    fn alternating_capture_jitter_does_not_trigger_recovery() {
        let mut tracker = FrametimeTracker::new(15, 2.0);
        let mut t = 0.0;
        for i in 0..60 {
            t += if i % 2 == 0 { 1.0 / 60.0 - 0.002 } else { 1.0 / 60.0 + 0.002 };
            tracker.record_capture_timestamp(t);
        }
        assert!((tracker.average_frametime_sec() - 1.0 / 60.0).abs() < 0.0005);
    }

    #[test]
    fn wgc_quantized_jitter_keeps_sma_pacing_but_real_shift_follows_ema() {
        let mut t = FrametimeTracker::new(120, 6.0);
        let src = 1.0 / 71.0;
        for _ in 0..60 {
            t.record_delta(src);
        }
        let vblank = 1.0 / 144.0;
        for dt in [3.0 * vblank, vblank, 2.0 * vblank, 3.0 * vblank, vblank] {
            t.record_delta(dt);
            assert!((t.pacing_frametime_sec() - t.average_frametime_sec()).abs() < 1e-12, "jitter switched to EMA");
        }
        for _ in 0..3 {
            t.record_delta(1.0 / 60.0);
        }
        assert!(t.pacing_frametime_sec() > t.average_frametime_sec() * 1.02, "real 71->60 shift must follow EMA");
    }

    // C53 wobble regression: deterministic render-loop simulation (mirrors flowscale-core render_loop).
    // VRR display: flip = max(deadline, gpu_done). Step 0 carries motion (2.9 ms), later interpolants 1.1 ms.

    /// One capture: game content time and its reported capture timestamp.
    struct Frame {
        content: f64,
        ts: f64,
    }

    struct WobbleRun {
        vis_saw_p90: f64,
        disp_saw_p90: f64,
        drops: u64,
        alphas: Vec<f32>,
        /// (capture index, latency) per anchored pair.
        latency: Vec<(usize, f64)>,
        /// Longest wait of a finished picture whose display skipped a slot.
        held: f64,
        /// Display times after the warm-up.
        flips: Vec<f64>,
    }

    /// Deterministic uniform noise in [-1, 1].
    fn noise(seed: &mut u64) -> f64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
    }

    fn jittered(contents: &[f64], jitter: f64) -> Vec<Frame> {
        let mut seed = 0xC53;
        contents.iter().map(|&c| Frame { content: c, ts: 1.0 + c + jitter * noise(&mut seed) }).collect()
    }

    fn uniform(fps: f64, n: usize) -> Vec<f64> {
        (0..n).map(|k| k as f64 / fps).collect()
    }

    /// p90 of |dt[i] - dt[i-1]| / mean(dt).
    fn saw_p90(times: &[f64]) -> f64 {
        let dts: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
        let mean = dts.iter().sum::<f64>() / dts.len() as f64;
        let mut saw: Vec<f64> = dts.windows(2).map(|w| (w[1] - w[0]).abs() / mean).collect();
        saw.sort_by(f64::total_cmp);
        saw[saw.len() * 9 / 10]
    }

    fn simulate(mode: InterpolationMode, frames: &[Frame]) -> WobbleRun {
        const DELIVERY: f64 = 0.001;
        const STEP0_GPU: f64 = 0.0029;
        const STEP_GPU: f64 = 0.0011;
        const REAL_GPU: f64 = 0.0004;
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let mut sched = InterpolationScheduler::new(mode, 10.0, 0.005);
        let mut tl = OutputTimeline::default();
        let (mut cpu_free, mut gpu_free, mut drops) = (0.0f64, 0.0f64, 0u64);
        let (mut outputs, mut alphas, mut latency) = (Vec::new(), Vec::new(), Vec::new());
        let (mut prev_content, mut held) = (None, 0.0f64);
        // Skip the first second: latency and grid warm-up.
        let warm = frames[0].ts + 1.0;
        for (k, f) in frames.iter().enumerate() {
            tracker.record_capture_timestamp(f.ts);
            let Some(content_prev) = prev_content.replace(f.content) else { continue };
            let now = (f.ts + DELIVERY).max(cpu_free);
            let p = tracker.pacing_frametime_sec();
            let dt = if p > 0.0 { p } else { 1.0 / 60.0 };
            let ready = now + STEP0_GPU;
            let t_curr = tracker.locked_timestamp_sec().unwrap();
            let (steps, anchor) = match (mode, tracker.previous_locked_timestamp_sec()) {
                (InterpolationMode::Adaptive { target_fps }, Some(t_prev)) if t_curr > t_prev => {
                    tl.follow_clock_jump(tracker.lock_jump_sec());
                    let (next_d, lat) = tl.anchor_pair(t_prev, now, ready, 1.0 / target_fps, dt, 0.0);
                    latency.push((k, lat));
                    let (steps, d0) = sched.plan_anchored(t_prev, t_curr, next_d, lat);
                    (steps, Some(Step0Anchor::Planned(d0)))
                }
                (InterpolationMode::Fixed { .. }, _) => {
                    let steps = sched.plan_interval(dt);
                    if let Some(first) = steps.first() {
                        latency.push((k, tl.observe_ready(t_curr, ready, first.output_dt_sec)));
                    }
                    (steps, Some(Step0Anchor::Slew(t_curr)))
                }
                _ => (sched.plan_interval(dt), None),
            };
            let (mut cpu, mut motion) = (now, false);
            for (i, step) in steps.iter().enumerate() {
                let expired = tl.expired_slots;
                let lock = anchor.filter(|_| i == 0);
                let Some(ticket) = tl.schedule_locked(cpu, step.output_dt_sec, k as i64, f.ts, step.alpha, lock) else {
                    drops += 1;
                    continue;
                };
                drops += tl.expired_slots - expired;
                let cost = if !step.is_interpolated {
                    REAL_GPU
                } else if motion {
                    STEP_GPU
                } else {
                    motion = true;
                    STEP0_GPU
                };
                let done = cpu.max(gpu_free) + cost;
                gpu_free = done;
                if tl.expired_slots > expired && ticket.deadline >= warm {
                    held = held.max(ticket.deadline - done);
                }
                cpu = ticket.deadline.max(cpu);
                tl.record_submission(cpu);
                let vis = content_prev + f64::from(step.alpha) * (f.content - content_prev);
                outputs.push((ticket.deadline.max(done), vis));
                alphas.push(step.alpha);
            }
            cpu_free = cpu;
        }
        let kept: Vec<(f64, f64)> = outputs.into_iter().filter(|(flip, _)| *flip >= warm).collect();
        let flips: Vec<f64> = kept.iter().map(|o| o.0).collect();
        let vis: Vec<f64> = kept.iter().map(|o| o.1).collect();
        WobbleRun { vis_saw_p90: saw_p90(&vis), disp_saw_p90: saw_p90(&flips), drops, alphas, latency, held, flips }
    }

    fn report(name: &str, run: &WobbleRun) {
        println!("{name}: vis_saw_p90={:.4} disp_saw_p90={:.4} drops={}", run.vis_saw_p90, run.disp_saw_p90, run.drops);
    }

    const TO_144: InterpolationMode = InterpolationMode::Adaptive { target_fps: 144.0 };

    #[test]
    fn wobble_dxgi_60_to_144_jittered() {
        let run = simulate(TO_144, &jittered(&uniform(60.0, 600), 0.0015));
        report("dxgi 60->144 +-1.5ms", &run);
        assert!(run.vis_saw_p90 < 0.03 && run.disp_saw_p90 < 0.02 && run.drops == 0);
    }

    #[test]
    fn wobble_wgc_60_to_144_vblank_quantized() {
        let vblank = 1.0 / 144.0;
        let frames: Vec<Frame> = uniform(60.0, 600)
            .into_iter()
            .map(|c| Frame { content: c, ts: 1.0 + (c / vblank - 1e-9).ceil() * vblank })
            .collect();
        let run = simulate(TO_144, &frames);
        report("wgc 60->144 vblank", &run);
        assert!(run.vis_saw_p90 < 0.04 && run.disp_saw_p90 < 0.02 && run.drops == 0);
    }

    #[test]
    fn source_clock_resync_does_not_hold_a_ready_frame() {
        // 64 FPS with the frame spacing of a live CS2 trace: the second 20.8 ms frame resyncs the clock.
        let mut contents = vec![0.0];
        for slots in [2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 2.0, 2.0].repeat(80) {
            contents.push(contents.last().unwrap() + slots / 144.0);
        }
        let run = simulate(TO_144, &jittered(&contents, 0.0));
        report("64->144 resyncing", &run);
        assert!(run.held < 0.001, "a slot was skipped although the picture was ready {:.1} ms early", run.held * 1e3);
    }

    #[test]
    fn a_slower_source_gets_the_full_output_rate_back() {
        for (from, to) in [(64.0, 30.0), (64.0, 20.0), (144.0, 45.0), (144.0, 30.0)] {
            let mut contents = uniform(from, (3.0 * from) as usize);
            let start = contents[contents.len() - 1];
            contents.extend((1..=(3.0 * to) as usize).map(|k| start + k as f64 / to));
            let run = simulate(TO_144, &jittered(&contents, 0.0));
            let end = run.flips[run.flips.len() - 1];
            let shown = run.flips.iter().filter(|flip| **flip > end - 1.0).count();
            println!("{from}->{to} FPS: {shown} pictures in the last second");
            assert!(shown >= 142, "{from}->{to} FPS: only {shown} pictures in the last second");
        }
    }

    #[test]
    fn two_pauses_in_a_row_do_not_add_delay() {
        let mut contents = uniform(64.0, 300);
        for gap in [0.04, 0.06].into_iter().chain([1.0 / 64.0; 200]) {
            contents.push(contents[contents.len() - 1] + gap);
        }
        let run = simulate(TO_144, &jittered(&contents, 0.0));
        let lat_at = |k: usize| run.latency.iter().find(|(i, _)| *i >= k).unwrap().1;
        assert!(lat_at(330) < lat_at(299) + 0.004, "{:.1} -> {:.1} ms", lat_at(299) * 1e3, lat_at(330) * 1e3);
    }

    #[test]
    fn one_long_pair_is_a_pause_not_a_low_frame_rate() {
        let mut sched = InterpolationScheduler::new(TO_144, 10.0, 0.005);
        // 125 ms is below the 10 FPS threshold; 20 ms of delay shows the end of the pair.
        let (steps, _) = sched.plan_anchored(1.0, 1.125, 1.1255, 0.02);
        assert!(steps.len() >= 2 && steps[0].alpha > 0.8, "{steps:?}");
        for k in 1..4 {
            let t = 1.0 + 0.125 * f64::from(k);
            let (steps, _) = sched.plan_anchored(t, t + 0.125, t + 0.1255, 0.02);
            assert!(steps.len() == 1 && !steps[0].is_interpolated, "a lasting 8 FPS stays real: {steps:?}");
        }
    }

    #[test]
    fn backward_clock_jump_only_gives_back_what_forward_jumps_took() {
        let mut tl = OutputTimeline::default();
        let start = tl.observe_ready(1.0, 1.015, 1.0 / 64.0);
        let after = |tl: &mut OutputTimeline, jump| { tl.follow_clock_jump(jump); tl.latency_sec().unwrap() - start };
        assert!(after(&mut tl, -0.010).abs() < 1e-9, "a clock that ran ahead must not add delay");
        assert!((after(&mut tl, 0.005) + 0.005).abs() < 1e-9);
        assert!(after(&mut tl, -0.008).abs() < 1e-9);
    }

    #[test]
    fn wobble_dxgi_64_to_144_jittered() {
        let run = simulate(TO_144, &jittered(&uniform(64.0, 640), 0.0015));
        report("dxgi 64->144 +-1.5ms", &run);
        assert!(run.vis_saw_p90 < 0.05 && run.disp_saw_p90 < 0.02 && run.drops == 0);
    }

    #[test]
    fn wobble_variable_52_to_68_ramp() {
        // Triangle ramp 52 -> 68 -> 52 FPS over 10 s.
        let mut contents = vec![0.0];
        while *contents.last().unwrap() < 10.0 {
            let c = *contents.last().unwrap();
            let fps = 52.0 + 16.0 * (1.0 - (c / 5.0 - 1.0f64).abs());
            contents.push(c + 1.0 / fps);
        }
        let run = simulate(TO_144, &jittered(&contents, 0.0));
        report("variable 52..68->144", &run);
        assert!(run.vis_saw_p90 < 0.05 && run.disp_saw_p90 < 0.02 && run.drops == 0);
    }

    #[test]
    fn wobble_fixed_2x_72_to_144() {
        let run = simulate(InterpolationMode::Fixed { multiplier: 2.0 }, &jittered(&uniform(72.0, 720), 0.0));
        report("fixed 2x 72->144", &run);
        assert!(run.alphas.chunks(2).all(|pair| pair == [0.5, 1.0]), "alphas {:?}", &run.alphas[..8]);
        assert!(run.disp_saw_p90 < 0.02 && run.drops == 0);
    }

    #[test]
    fn wobble_hitch_and_rate_step_resync_without_runaway_latency() {
        // 60 FPS, a 50 ms stall at capture 300, then 45 FPS from capture 450.
        let mut contents = uniform(60.0, 300);
        let hitch_at = contents.len();
        let mut c = contents[hitch_at - 1] + 1.0 / 60.0 + 0.05;
        for k in hitch_at..700 {
            contents.push(c);
            c += if k < 450 { 1.0 / 60.0 } else { 1.0 / 45.0 };
        }
        let frames = jittered(&contents, 0.0);
        let mut tracker = FrametimeTracker::new(15, 6.0);
        let errs: Vec<f64> = frames
            .iter()
            .map(|f| {
                tracker.record_capture_timestamp(f.ts);
                tracker.locked_timestamp_sec().unwrap() - f.ts
            })
            .collect();
        let max_err = |r: std::ops::Range<usize>| errs[r].iter().fold(0.0f64, |m, e| m.max(e.abs()));
        println!("lock error max: hitch+1..20 {:.2} ms, step+1..20 {:.2} ms, k>=500 {:.3} ms",
            max_err(hitch_at + 1..hitch_at + 20) * 1e3, max_err(451..470) * 1e3, max_err(500..700) * 1e3);
        assert_eq!(errs[hitch_at], 0.0, "hitch must resync on the hitch frame");
        assert!(errs[451..=453].contains(&0.0), "60->45 step must resync within 3 frames");
        assert!(max_err(500..700) < 0.001, "lock must settle at 45 FPS");
        let run = simulate(TO_144, &frames);
        report("hitch + 60->45 step", &run);
        let lat_at = |k: usize| run.latency.iter().find(|(i, _)| *i >= k).unwrap().1;
        let before = lat_at(hitch_at - 1);
        println!("latency: before hitch {:.2} ms, hitch+30 {:.2} ms, end {:.2} ms",
            before * 1e3, lat_at(hitch_at + 30) * 1e3, run.latency.last().unwrap().1 * 1e3);
        assert!(lat_at(hitch_at + 30) < before + 0.001, "hitch raised latency");
        assert!(run.latency.iter().all(|&(_, lat)| lat <= 1.65 / 45.0));
        assert!(run.latency.last().unwrap().1 < 1.0 / 45.0 + 0.008, "runaway latency at 45 FPS");
    }

    #[test]
    fn pll_fps_step_60_to_120_and_60_to_30_preserves_real_span() {
        for to_fps in [120.0, 30.0] {
            let mut tracker = FrametimeTracker::new(15, 6.0);
            let (mut ts, mut prev_ts) = (1.0, None::<f64>);
            let (mut min_span, mut max_span, mut snaps) = (f64::MAX, 0.0f64, 0);
            for k in 0..240 {
                ts += if k < 120 { 1.0 / 60.0 } else { 1.0 / to_fps };
                tracker.record_capture_timestamp(ts);
                if k == 60 {
                    // A rejected sub-0.5 ms sample must not move the PLL.
                    let before = (tracker.locked_timestamp_sec(), tracker.previous_locked_timestamp_sec());
                    tracker.record_capture_timestamp(ts + 0.0003);
                    assert_eq!((tracker.locked_timestamp_sec(), tracker.previous_locked_timestamp_sec()), before);
                }
                if let (Some(lock), Some(prev), true) =
                    (tracker.locked_timestamp_sec(), tracker.previous_locked_timestamp_sec(), k >= 120)
                {
                    if lock == ts {
                        snaps += 1;
                        assert_eq!(prev, prev_ts.unwrap(), "snap at {k} must pair with the measured previous capture");
                    }
                    min_span = min_span.min(lock - prev);
                    max_span = max_span.max(lock - prev);
                }
                prev_ts = Some(ts);
            }
            println!("60->{to_fps}: span min {:.2} ms max {:.2} ms, snaps {snaps}", min_span * 1e3, max_span * 1e3);
            assert!(snaps > 0, "60->{to_fps} never resynced");
            assert!(min_span >= 0.9 / to_fps.max(60.0), "60->{to_fps} compressed span {min_span}");
            assert!(max_span <= 1.05 / to_fps.min(60.0), "60->{to_fps} stretched span {max_span}");
        }
    }

    #[test]
    fn plan_anchored_never_emits_double_zero_or_empty_plan() {
        let mut sched = InterpolationScheduler::new(TO_144, 10.0, 0.005);
        let (t_prev, t_curr, lat, out_dt) = (1.0, 1.0 + 1.0 / 60.0, 0.02, 1.0 / 144.0);
        // Step 0 one slot before t_prev (old: two alpha-0 interpolants), and exactly at t_prev.
        for (early, skipped) in [(out_dt, 2.0), (0.0, 1.0)] {
            let next = t_prev - early + lat;
            let (steps, d0) = sched.plan_anchored(t_prev, t_curr, next, lat);
            assert!((d0 - (next + skipped * out_dt)).abs() < 1e-12, "first emitted slot {d0}");
            assert!(d0 - lat > t_prev);
            assert!(!steps.is_empty() && steps.iter().all(|s| s.alpha > 0.0 && s.alpha <= 1.0), "{steps:?}");
            assert!(steps.windows(2).all(|w| w[0].alpha < w[1].alpha));
        }
        // Every slot past t_curr: the real frame is still shown, at the first slot.
        let next = t_curr + lat + 0.001;
        let (steps, d0) = sched.plan_anchored(t_prev, t_curr, next, lat);
        assert_eq!(d0, next);
        assert_eq!(steps, vec![ScheduledStep { alpha: 1.0, is_interpolated: false, output_dt_sec: out_dt }]);
    }

    #[test]
    fn expired_grid_planned_slot_matches_submitted_ticket() {
        let (out_dt, src) = (1.0 / 144.0, 1.0 / 60.0);
        let mut tl = OutputTimeline::default();
        let mut sched = InterpolationScheduler::new(TO_144, 10.0, 0.005);
        for k in 1..=40i64 {
            let t_prev = 1.0 + (k - 1) as f64 * src;
            let t_curr = t_prev + src;
            // k == 20: GPU-late step 0 raises latency on a live grid; k == 30: 100 ms stall.
            let now = t_curr + 0.001 + if k == 30 { 0.1 } else { 0.0 };
            let ready = now + if k == 20 { 0.008 } else { 0.0029 };
            let phase_before = tl.last_phase;
            let (next, lat) = tl.anchor_pair(t_prev, now, ready, out_dt, src, 0.0);
            assert_eq!(tl.last_phase, phase_before, "anchor_pair moved the grid before admission");
            let (steps, d0) = sched.plan_anchored(t_prev, t_curr, next, lat);
            // A rejected admission discards its candidate; the live timeline is untouched.
            let mut rejected = tl.clone();
            rejected.schedule_locked(now, out_dt, k, t_curr, steps[0].alpha, Some(Step0Anchor::Planned(d0)));
            assert_eq!(tl.last_phase, phase_before);
            for (i, s) in steps.iter().enumerate() {
                let anchor = (i == 0).then_some(Step0Anchor::Planned(d0));
                let ticket = tl.schedule_locked(now, s.output_dt_sec, k, t_curr, s.alpha, anchor).unwrap();
                if i == 0 {
                    assert_eq!(ticket.deadline, d0, "pair {k}: planned slot != submitted slot");
                    if k == 30 {
                        assert!(ticket.deadline >= ready + 0.0005 - 1e-12, "stalled pair issued before GPU ready");
                    }
                }
                tl.record_submission(ticket.deadline);
            }
        }
    }

    #[test]
    fn latency_buffer_survives_between_jitter_peaks() {
        let (mut tl, dt) = (OutputTimeline::default(), 1.0 / 72.0);
        let peak = tl.observe_ready(1.0, 1.012, dt);
        for k in 1..=144 {
            let t = 1.0 + k as f64 * dt;
            tl.observe_ready(t, t + 0.008, dt);
        }
        let kept = tl.latency_sec().unwrap();
        assert!(peak - kept < 0.0015, "buffer lost {:.2} ms in 2 s", (peak - kept) * 1e3);
    }

    #[test]
    fn short_run_of_late_frames_does_not_resync_the_source_clock() {
        let (mut t, p) = (FrametimeTracker::new(15, 6.0), 1.0 / 72.0);
        for k in 0..60 {
            let late = if (40..42).contains(&k) { 0.45 * p } else { 0.0 };
            t.record_capture_timestamp(1.0 + k as f64 * p + late);
            let err = t.locked_timestamp_sec().unwrap() - (1.0 + k as f64 * p);
            assert!(err.abs() < 0.2 * p, "frame {k}: source clock jumped {:.2} ms", err * 1e3);
        }
    }

    #[test]
    fn first_frame_after_two_pauses_replaces_the_pause_estimate() {
        // Gaps (ms) from live CS2 traces: two pauses, then normal frames.
        for (a, b, next) in [(138.0, 391.0, 14.6), (160.0, 458.0, 41.7), (192.0, 330.0, 15.0), (114.0, 393.0, 6.7), (418.0, 841.0, 65.3)] {
            let (mut t, mut now) = (FrametimeTracker::new(15, 6.0), 1.0);
            for gap in [15.6; 30].into_iter().chain([a, b, next]) {
                now += gap / 1e3;
                t.record_capture_timestamp(now);
            }
            let got = t.pacing_frametime_sec() * 1e3;
            assert!((got - next).abs() < 0.1, "after {a} and {b} ms pauses a {next} ms frame reads as {got:.0} ms");
        }
    }

    #[test]
    fn latency_reclamps_when_interval_shrinks() {
        let mut tl = OutputTimeline::default();
        let slow = tl.observe_ready(1.0, 1.0 + 0.0174, 1.0 / 30.0);
        assert!(slow > 0.017);
        let fast = tl.observe_ready(2.0, 2.0 + 0.001, 1.0 / 240.0);
        assert!((fast - 1.65 / 240.0).abs() < 1e-12, "latency {fast} did not match the 240 FPS cap");
        assert_eq!(tl.latency_sec(), Some(fast));
    }
}
