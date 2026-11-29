# Low-end iGPU bench log

## GPU stage timing (step 2) — RTX 4060 Laptop, 1080p, motion + interpolation median
`FLOWSCALE_BENCH_PRESET=<p> FLOWSCALE_BENCH_FLOW_SCALE=<pct> cargo test --release -p flowscale-gpu --lib balanced_1080p_motion_interp_timing -- --ignored --nocapture`

| Preset (radius) | Flow | Median ms | Motion | Interp | Est. Iris Xe (×10) |
|---|---|---|---|---|---|
| Balanced (8) | 100% | 3.97 | 3.66 | 0.31 | ~40 |
| Balanced (8) | 50% | 1.51 | 1.21 | 0.30 | ~15 |
| Performance (5) | 25% | 1.08 | 0.77 | 0.31 | ~11 |
| **Low (4, 2-dispatch)** | **25%** | **0.53** | 0.32 | 0.21 | **~5** |
| Low (4, 2-dispatch) | 100% | 0.96 | 0.70 | 0.27 | ~10 |

- Pyramid (luma + coarse + 35×35 wide search) dominates motion cost; radius < 5 skips it.
- Iris Xe ×10 is the plan's conservative factor, not measured. Real numbers come from `flowscale.exe --bench` (step 5).
- 30 FPS game, x2 → 16.7 ms output slot, guard budget 70% = 11.7 ms: only Low fits with margin.
- R16 flow formats skipped (decide.ps1 proceed 0.92): ~2 MB/frame of ~26 MB traffic.

## `flowscale.exe --bench` (step 5)
Standalone exe (no other files needed). Runs ~4 s on RTX 4060, writes `flowscale-bench.txt` next to the exe
(fallback `%LOCALAPPDATA%\FlowScale\`) and opens it in Notepad. Uses the Auto (high-performance) adapter.
Measures the 4 ladder rungs + Low-end preset at 1080p and 720p, then replays the real `FgBudgetGuard`
for 30/45/60 FPS x2 games to show the rung it settles on and the expected output FPS.

RTX 4060 native 1080p: rung0 3.87, rung1 1.35, rung2 1.25, rung3 0.48, preset 0.98 ms → rung 0 everywhere.
RTX 4060 emulated ×10 1080p: rung0 35.1, rung1 13.4, rung2 12.1, rung3 4.5 ms → rung 3 at 30/45/60 FPS, 2× kept.
- Rung 2 (Balanced 25%) ≈ rung 1 (50%) at 1080p and costs more at 720p: the pyramid's wide search is a
  fixed cost, so lowering flow below 50% barely helps. Candidate ladder simplification once real Iris Xe data exists.
- Timing needs a busy GPU: 30 ms idle gaps let clocks drop and inflated results up to 3×; now ≥4 ms gaps, 64 frames.

## Session sim (step 4) — `FLOWSCALE_EMULATE_IGPU=1` (10× FG dispatches), RTX 4060 host
`fg_session_sim.exe --lowend <fps> <default|lowend>`: 1080p borderless game, LSFG3 Fixed x2, scaling Off, DXGI.
Phases steady 10 s → 6 hitch bursts → 2 s loading → back 8 s; scored on settled half.
Pass rule: presented ≥ captured in every phase. "before" = guard disabled (`FG_BUDGET_MAX_LEVEL=0`, temp build).

| Game FPS | Preset | Run | steady ×cap | burst ×cap | back ×cap | Guard end state | Result |
|---|---|---|---|---|---|---|---|
| 30 | default (100%, Balanced) | before | 2.00 | 1.76 | 2.00 | — | PASS |
| 30 | default | after | 1.95 | 1.83 | 2.00 | rung 3 (single-pass) | PASS |
| 30 | lowend (25%, Performance) | before | 2.00 | 1.82 | 2.00 | — | PASS |
| 30 | lowend | after | 2.00 | 1.83 | 1.01 / 2.00* | passthrough / rung 3* | PASS |
| 45 | default | before | 1.02 | 1.03 | 1.04 | — | PASS |
| 45 | default | after | 1.99 | 1.28 | 1.81 | rung 3 | PASS |
| 45 | lowend | before | 2.00 | 1.84 | 1.99 | — | PASS |
| 45 | lowend | after (pre-fix) | 2.00 | 1.28 | 0.97 | passthrough | FAIL |
| 45 | lowend | after (fixed) | 2.00 | 1.82 | 1.02 | rung 3 | PASS |

\* two runs of the same config; passthrough vs rung 3 is noise at ~0.60–0.67 load vs the 0.70 trip line.

Findings
- **Guard fix found by the sim:** budget interval used the fast pacing EMA; hitch bursts shrank it and read as overload (45/lowend FAIL). Now budgets against the rolling-average cadence (`budget_interval`, core).
- **45 FPS default: before 1.02× → after 1.99×.** Without the guard, Balanced 100% can't fit and generated frames are dropped; the guard steps down to rung 3 and restores 2×.
- **Emulation limit:** before passes every config here. The sim game renders trivial clears, so FG never steals GPU time from the game. On real Iris Xe the game shares the GPU; that contention (game FPS itself dropping) is the likely cause of "output below game FPS" and is **not reproduced** here. Real proof needs `flowscale.exe --bench` + a game on the laptop (step 5).
- Measured emulated rung-3 work in-session: ~10–11 ms (motion 5.9–6.8, interp 4.0–4.3) per 16.7 ms slot at 30 FPS ×2.
- Original `verify.ps1 -Mode sim` (60 FPS, 540p windowed, FSR 1.5×): WGC PASS; DXGI FAIL with capture 66–82 vs game 60 (raw DXGI 60.5 without FlowScale). Guard never acted; likely DXGI over-capture under the upscaled overlay, unrelated to this work. Logged for follow-up.

## DXGI over-capture (fixed)
- Root cause: overlay presents (excluded from capture) still raise DXGI desktop frames with dirty rects over the game (~20/s phantoms). `pixels_changed` probe catches them, but its staging readback queues behind FG/FSR work on the shared immediate context (1–11 ms measured); `PROBE_READBACK_BUDGET` = 1 ms timed out ~25/s and fail-open kept phantoms → cap 66–85.
- Fix: `PROBE_READBACK_BUDGET` 1 → 12 ms (`flowscale-capture/src/lib.rs`) + test `probe_readback_budget_outlasts_fg_gpu_backlog`.
- `verify.ps1 -Mode sim`: DXGI PASS all phases (cap 59.9–60.3, pres ~120), WGC PASS.
