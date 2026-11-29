# DXGI frame-gen bench (RTX 4060 laptop, 1080p borderless sim game + GPU load 150)

Harness: `fg_session_sim.exe --attach "<window title>" <b100|b50|b25|perf25> <x2|aNNN> <secs> <label>`
(any real window: Heaven, CS2, Roblox). Stats from `FLOWSCALE_OUTPUT_TRACE` after 4 s warm-up; GPU gen ms
from per-frame telemetry. Scenario script: scratchpad `ab.ps1` (game 60 → adaptive 90 "Roblox", 72 → a144 "CS2").

| Build | Scenario | out FPS | 1% low | ft p99 ms | p99−p50 spread | gen avg/p99 ms |
|---|---|---|---|---|---|---|
| v0.1.0 (release repo) | 60→a90 | 83.7 | 43.2 | 22.28 | 11.17 | 1.91 / 5.05 |
| today (pre-fix) | 60→a90 | 85.9 | 44.8 | 22.27 | 11.16 | 1.73 / 2.94 |
| today, probe 1 ms | 60→a90 | 84.2 | 43.1 | 22.29 | 11.18 | 1.98 / 5.60 |
| **pacing fix** | 60→a90 | **88.0** | 37.6 | **18.14** | **7.02** | 1.89 / 5.15 |
| v0.1.0 | 72→a144 | 137.7 | 68.5 | 13.92 | 6.98 | 1.75 / 4.03 |
| today (pre-fix) | 72→a144 | 137.8 | 60.7 | 13.93 | 6.99 | 2.49 / 6.10 |
| **pacing fix** | 72→a144 | **142.3** | **78.2** | **10.54** | **3.60** | 1.82 / 5.38 |

Findings
- The 90→84 shortfall predates today (v0.1.0 = 83.7): `OutputTimeline::schedule` skipped a whole slot when a
  frame was ready even slightly late (61 skips/15 s, 44 under half a slot) → missing frame = double gap.
  Fix: < 1 slot late → present at ready and re-anchor (`pacer.rs`). 144 case: spread halved, 1% low +29%.
- 60→90 1% low is bounded by capture: on a 144 Hz panel a 60 FPS game's frames land on alternating
  vblanks (capture dt 13.9/20.8 ms); the worst 1% (13 of 1313 frames) are game-side capture gaps.
- Probe readback budget 1 vs 12 ms: no measurable effect here. Guard never acted on dGPU; now iGPU-only.
- Gen time on RTX is 1.7–1.9 ms avg: not the bottleneck for stability.
- Full `verify.ps1 -Mode sim` after fix: DXGI PASS, WGC PASS.

## Quality bench (no install, exact ground truth): `fg_quality.exe [configs]`
Bench crate `src/scene.rs` + `src/bin/fg_quality.rs`: renders 1080p scene frames f, f+1 and the true midpoint
f+0.5 (panning smooth-noise background, 2x-speed occluding pillars, opaque HUD box, 50% translucent HUD panel
with text, crosshair) at 8/16/48 px/frame; PSNR of FlowScale output vs truth per region. ~7 s.
Env: `SCENE_PLAIN=1` background only; `MV_CHECK=1` vector accuracy; `DUMP=b100:16` writes a panel crop BMP.

Overall PSNR dB (higher = better):
| config | scene | hud_box | hud_panel | crosshair |
|---|---|---|---|---|
| repeat (no FG) | 13.05 | 99 | 20.81 | 13.47 |
| crossfade | 14.62 | 99 | 22.33 | 15.16 |
| b100 | 18.94 | 50.18 | **18.58** | 18.36 |
| b50 | 19.14 | 61.30 | 18.78 | 18.91 |
| b25 | 18.51 | 59.69 | 17.82 | 17.84 |
| low25 (single-pass r4) | 14.75 | 67.66 | 22.27 | 15.24 |

Findings
- Motion estimation itself is accurate on game-like texture: background-only pan → 99%+ vectors within 0.5 px,
  32–36 dB at 8–16 px/frame (crossfade 17–20).
- **HUD smear root cause (CS2):** inside the translucent HUD panel only ~5% of vectors are correct — static
  text dominates the 9-tap block SAD and pulls vectors to ~0, so the panel scores *below crossfade*
  (18.6 vs 22.3 dB). Crop dump shows torn panel edges and smeared interior.
- Tried: masking static taps (Prev==Curr) in fine + wide SAD. Vectors 5%→9–33% correct but panel PSNR fell to
  16.7 (half-right vectors warp more). Reverted. Next approach: layer separation at interp time
  (static-overlay estimate from Prev∩Curr, warp only the residual) — needs its own iteration.
- low25 (radius 4) cannot track > ~4 px/frame (vectors ~0 at 8+ px) — keep it iGPU-last-resort only.
- Flat-cell textures expose a tie-break bias (shorter vector wins on equal SAD) — minor on real content.
