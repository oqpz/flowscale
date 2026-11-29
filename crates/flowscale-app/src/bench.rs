//! `flowscale.exe --bench`: times the frame-generation cost ladder on this PC's GPU and replays
//! the runtime cost guard to predict which rung each game FPS settles on. Writes
//! `flowscale-bench.txt` next to the exe (or `%LOCALAPPDATA%\FlowScale` if that is read-only).

use std::fmt::Write as _;
use std::path::PathBuf;

use flowscale_abi::FrameGenerationSize;
use flowscale_config::{is_integrated_gpu, AppSettings, FgBudgetGuard};
use flowscale_gpu::{measure_fg_stages, search_radius_for_fg_size, D3d11Context, LOW_END_SEARCH_RADIUS};

/// Mirrors the core auto-degrade ladder (`budget_flow_pct` / `budget_search_radius`); rung 4 = passthrough.
const LADDER: [(&str, i32, i32); 4] = [
    ("rung 0  Balanced 100%", 100, 8),
    ("rung 1  Balanced 50%", 50, 8),
    ("rung 2  Balanced 25%", 25, 8),
    ("rung 3  Low 25% (single-pass)", 25, LOW_END_SEARCH_RADIUS),
];
const PASSTHROUGH: u8 = 4;

/// Replays `FgBudgetGuard` for 30 s on steady per-rung work (ms) at `slot_ms` per output frame.
/// Passthrough measures nothing, so it keeps the last generated rung's cost (stale, as in core).
/// Returns the deepest rung reached in the final 10 s (a passthrough that keeps probing counts).
fn settled_rung(work_ms: &[f64; 4], slot_ms: f64) -> u8 {
    let mut guard = FgBudgetGuard::new(PASSTHROUGH);
    let (mut t, mut deepest) = (0.0, 0);
    while t < 30.0 {
        let work = work_ms[usize::from(guard.level().min(3))];
        let level = guard.update(t, work / 1e3, slot_ms / 1e3);
        if t >= 20.0 {
            deepest = deepest.max(level);
        }
        t += slot_ms / 1e3;
    }
    deepest
}

fn rung_label(rung: u8) -> &'static str {
    match rung {
        PASSTHROUGH => "passthrough (real frames only)",
        r => LADDER[usize::from(r)].0,
    }
}

pub fn run_bench() -> Result<PathBuf, String> {
    let ctx = D3d11Context::new(-1).map_err(|e| e.to_string())?;
    let caps = &ctx.caps;
    let mut out = String::new();
    let _ = writeln!(out, "FlowScale {} bench", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(out, "Adapter: {} (vendor 0x{:04x}), dedicated VRAM {} MB, integrated: {}",
        caps.adapter_name, caps.vendor_id, caps.dedicated_vram_mb, if is_integrated_gpu(caps.dedicated_vram_mb) { "yes" } else { "no" });
    if let Ok(v) = std::env::var("FLOWSCALE_EMULATE_IGPU") {
        let _ = writeln!(out, "FLOWSCALE_EMULATE_IGPU={v} (dispatches repeated: numbers are NOT real)");
    }
    let preset = AppSettings::load_or_default().profiles.into_iter().find(|p| p.id == "default").map_or(100, |p| p.lsfg_flow_scale);
    let _ = writeln!(out, "Default profile flow scale: {preset}%");
    for (w, h) in [(1920u32, 1080u32), (1280, 720)] {
        let _ = writeln!(out, "\n== {w}x{h}: median GPU ms per generated frame (motion + interpolation + upscale copy) ==");
        let mut work = [0.0f64; 4];
        for (i, (label, flow, radius)) in LADDER.iter().enumerate() {
            let t = measure_fg_stages(&ctx, w, h, *flow, *radius, 64).map_err(|e| format!("{label}: {e}"))?;
            work[i] = f64::from(t.motion_ms + t.interpolation_ms + t.upscale_ms);
            let _ = writeln!(out, "  {label:<32} {:>7.2} ms  (motion {:.2}, interp {:.2}, upscale {:.2}; {} samples)",
                work[i], t.motion_ms, t.interpolation_ms, t.upscale_ms, t.samples);
        }
        let perf = search_radius_for_fg_size(FrameGenerationSize::Performance);
        let t = measure_fg_stages(&ctx, w, h, 25, perf, 64).map_err(|e| format!("Low-end preset: {e}"))?;
        let _ = writeln!(out, "  {:<32} {:>7.2} ms", "preset  Low-end laptop (Perf 25%)", t.motion_ms + t.interpolation_ms + t.upscale_ms);
        let _ = writeln!(out, "  Fixed x2, runtime guard replay (starting at rung 0):");
        for fps in [30.0, 45.0, 60.0] {
            let slot = 1000.0 / (fps * 2.0);
            let rung = settled_rung(&work, slot);
            let output = if rung == PASSTHROUGH { fps } else { fps * 2.0 };
            let _ = writeln!(out, "    game {fps:>2} FPS (slot {slot:>5.2} ms): {:<32} -> output ~{output:.0} FPS", rung_label(rung));
        }
    }
    let _ = writeln!(out, "\nOutput is never planned below the game's FPS: when no rung fits, FlowScale shows real frames only.");
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from));
    let fallback = AppSettings::default_settings_path().with_file_name("flowscale-bench.txt");
    for path in exe_dir.map(|d| d.join("flowscale-bench.txt")).into_iter().chain([fallback]) {
        if std::fs::write(&path, &out).is_ok() {
            return Ok(path);
        }
    }
    Err("could not write flowscale-bench.txt".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_replay_picks_cheapest_fitting_rung() {
        let slot = 1000.0 / 60.0; // 30 FPS game, x2
        assert_eq!(settled_rung(&[2.0, 1.5, 1.0, 0.5], slot), 0, "fast GPU keeps full quality");
        assert_eq!(settled_rung(&[40.0, 15.0, 9.0, 5.0], slot), 2, "25% Balanced fits under 70%");
        assert_eq!(settled_rung(&[40.0, 30.0, 20.0, 10.0], slot), 3, "only single-pass fits");
        assert_eq!(settled_rung(&[60.0, 40.0, 30.0, 20.0], slot), PASSTHROUGH, "nothing fits: real frames");
        assert_eq!(rung_label(PASSTHROUGH), "passthrough (real frames only)");
        let balanced = search_radius_for_fg_size(FrameGenerationSize::Balanced);
        assert!(LADDER[..3].iter().all(|r| r.2 == balanced), "ladder radius must track Balanced");
    }
}
