# FlowScale overnight improvement run — 2026-11-22

Goal: "at least 2x better for stability and overall". Every number below is measured on this PC
(RTX 4060 Laptop, 144 Hz). No numbers are estimated. Snapshot of the pre-run source:
`D:\flowscale-snapshots\pre-goal-20261122` (exact revert point; no git in this repo).

## RESULT (final state = snapshot `D:\flowscale-snapshots\accepted-5-q5c`, exe `target\release\flowscale.exe` 06:29)
All numbers re-measured by Claude (not taken from Codex/Gemini reports). "x" = error ratio (10^(dB/10)).

| What | Before (pre-run) | After | Gain |
|---|---|---|---|
| Image quality, your setting (Balanced 100%) scene | 19.03 dB | 25.20 dB | 4.1x less error |
| Image quality Balanced 50% | 19.23 | 24.92 | 3.7x |
| Image quality Performance 25% | 18.62 | 23.99 | 3.4x |
| Image quality Low-end rung | 14.76 | 17.09 | 1.7x; breakdown frames 36/48 -> 0/48 |
| Worst generated frame (smear bursts), Balanced 100% | 14.86 dB | 20.98 dB | 4.1x |
| Crosshair region Balanced 100% | 18.48 | 24.45 | 4.0x |
| Opaque HUD box Balanced 100% | 67.40 | 99.00 (exact) | — |
| Real CS2 footage (skip-frame), Balanced 100% | 37.24 | 37.61 | 1.09x (others equal) |
| GPU time Balanced 100% 1080p | 3.96 ms | 1.70 ms | 2.3x faster (= lower latency) |
| Pacing 71 FPS on 144 Hz, hitches per 90 s (DXGI / WGC) | 3 / 3 (old exe, same night) | 0 / 0 | — |
| Real-frame latency 71 FPS DXGI / WGC (vs q4 build) | 21.5 / 20.2 ms | 19.4 / 18.7 ms | -2 ms |
| Game-like jittery source: hitches / skipped frames / FG gaps (2 runs) | 143 / 42 / 17 | 65 / 13 / 7 | 2.2x / 3.2x / 2.4x |
| Jittery source p99 output interval | ~16.0 ms | 12.3 ms | — |
| Steady 60 FPS | 0 hitches | 0 hitches | already ideal |

Costs: GPU time at Balanced 50% 1.55 -> 1.73 ms (+11%), Performance 25% 1.14 -> 1.29 ms (+12%),
Low-end rung 0.58 -> 0.70 ms (+20%) on the RTX 4060 (more work per frame for the quality gains).

Honest limits:
- Quality numbers are from the synthetic ground-truth scene; real-game evidence is only 2 CS2 frame pairs
  (mild motion): +0.37 dB at your setting, no regression anywhere. Nobody has looked at it in a real game yet.
- PresentMon (needs admin) and the phone/Gemini visual test were not re-run tonight.
- WGC animation-error metric proved unreliable (capture->frame mapping artifact) and is not used for decisions.
- `stage2_dark_pill_midpoint` test still fails as before the run (pre-existing, excluded as before).
- 71 FPS results vary by time of night; every decision used interleaved old-vs-new A/B in the same session.

How to test (5 min): run CS2 as usual with FlowScale (your profile is unchanged), watch HUD text over
motion, fast turns, and smoothness. To roll back: copy `D:\flowscale-snapshots\pre-goal-20261122\crates`
over `D:\flowscale\crates` and rebuild (`cargo build --release -p flowscale-app`).

## How "2x" is measured
- Quality: fg_quality (exact ground-truth midpoint). 2x = half the error (MSE) = +3.0 dB PSNR.
- Visual stability: generated frames that break down (worse than a plain crossfade) — what the
  phone/Gemini test called "global smear bursts".
- Pacing stability: task4 in-app trace (hitches, superseded, FG gaps) + new animation error
  (`task4-benchmark/anim.py`: displayed time vs true game time of each output, from the fixture's own log).

## Findings (before any change)
| Area | Measurement | Result |
|---|---|---|
| Steady 60/71 FPS, DXGI, sync Default (your config) | hitches / anim error p99 | 0 / 0.12-0.22 ms — already near-ideal |
| Steady, sync Off | hitches | 0 (in-app trace) |
| WGC 71 FPS | hitches / 30 s | ~4 — caused by WGC vblank-quantized delivery (source frame genuinely late); fixing needs ~4.5 ms extra latency, not done |
| Game-like jitter (+-20%, 2x spike / 30 frames), DXGI 60 | hitches, superseded, gaps, anim>2ms | 69-78, 21-29, 7-13, 274-317 |
| Quality b50 scene (8/16/48 px/f) | PSNR | 27.19 / 24.12 / 15.22, overall 19.23 dB |
| Quality, background only | PSNR | 38.1 / 33.4 / 23.8 -> moving-object edges cost 9-11 dB |
| Low-end rung (radius 4) | vectors correct at 8 px/f | 0% (scene 17.7 dB vs crossfade 17.1) |

## Pacing experiments (all rejected, data kept)
1. Re-anchor margin after a late source: hitches 69 -> 111/118 (worse: delays capture pickup).
2. Drop the real frame when a new source is waiting: superseded 29 -> 0, gaps 13 -> 0, but p99 16.9 -> 25.3 ms, anim>2ms 295 -> 335 (trade, not a win).
3. Latency phase hypothesis: capture path is 1.24 ms, mailbox wait 0.1-8.5 ms is vblank quantization, phase already locked — nothing to reclaim.
Conclusion: pacing on steady sources is already optimal; jitter handling at zero added latency has no free win.

## Changes kept
### q1 — midpoint flow projection (Codex, verified by Claude) — PENDING q1b real-content fix
Root cause fixed: motion vectors live on the previous frame's grid but were read at the
in-between frame's position (half a vector off at moving edges -> double edges / halos / smear).

| Metric (independently re-measured) | Before | q1 |
|---|---|---|
| fg_quality b50 scene overall | 19.23 dB | 22.84 dB (+3.61 = 2.3x less error) |
| b50 scene 8 / 16 / 48 px/f | 27.19 / 24.12 / 15.22 | 29.04 / 25.61 / 19.36 |
| b100 scene overall (your 100% flow) | 19.03 | 22.66 |
| b50 hud_box / hud_panel / crosshair / hud_slight | 74.28 / 22.57 / 19.42 / 31.75 | 99.00 / 22.98 / 23.11 / 32.44 |
| Worst generated frame (b50, 48 frames) | 14.88 dB | 18.76 dB (2.4x less error) |
| p10 generated frame (b50) | 15.21 | 19.15 |
| GPU 1080p Balanced 50% | 1.556 ms | 1.68 ms (+8%) |
| Real CS2 skip-frame (fg_real) b100 / b50 | 37.24 / 37.12 | 37.03 / 37.00 (REGRESSION -> q1b) |

Not covered by q1: 25% flow / Performance / low-end rungs are bit-identical to before.

### q1b — real-content fix (Codex) + 25% flow extension (Claude) — verified
Codex root cause: false projected matches could override a good local warp; local repair now runs
first and projected matches must improve colour agreement. Claude: projection enabled from 25% flow
(Performance preset) but skipped after the radius-4 low-end search (cost without benefit on the budget rung).

| Metric (re-measured by Claude) | Pre-run | Now |
|---|---|---|
| fg_quality b50 scene overall | 19.23 | 22.77 (+3.54 dB = 2.26x less error) |
| fg_quality b100 scene overall (your setting) | 19.03 | 22.58 (+3.55 dB) |
| fg_quality perf25 scene overall | 18.62 | 19.01 |
| b50 hud_box / hud_panel / crosshair / hud_slight | 74.28 / 22.57 / 19.42 / 31.75 | 99.00 / 22.94 / 23.01 / 32.40 |
| Worst generated frame b50 / b100 | 14.88 / 14.86 | 18.74 / 18.84 |
| Real CS2 fg_real b100 / b50 / perf25 / low25 | 37.24 / 37.12 / 36.54 / 35.01 | 37.24 / 37.13 / 36.75 / 35.01 |
| GPU 1080p Balanced 50% / Performance 25% / Low 25% | 1.554 / 1.144 / 0.581 ms | 1.673 / 1.228 / 0.608 ms |
New test: `low_end_motion_search_skips_midpoint_projection`; Codex test `moving_bar_leading_edge_follows_projected_flow`.

Verification: clippy -D warnings + workspace tests green (Gemini loop run `bench/20261122-014916.json`).
Pacing with the new exe (task4, 3 rounds): 60 FPS DXGI 0 hitches, anim p99 0.02-0.2 ms; WGC hitches
71/60 FPS 11/4 -> 4/0. 71 FPS DXGI showed 0-4 hitches tonight, but the pre-run exe did the same in an
interleaved A/B at the same time (old 3 hitches / 58 anim>2ms vs new 6 / 50) -> system state, not this change.
Jitter workload A/B (2 runs each): superseded 42 -> 26, gaps 17 -> 8, hitches 143 -> 136 (within noise).
Accepted. Snapshot: `D:\flowscale-snapshots\accepted-1-q1b`. Loop baseline updated (old kept as baseline-20261121-210807.json).
Note: Gemini (agy) cannot run foreground tests (Windows focus lock) — it runs `loop.ps1 -Quick`, Claude runs task4.

### q2 — temporal motion predictors (Codex, verified by Claude) — accepted
Each frame pair's motion search now also tries last frame's vector (and 4 neighbours) for each cell,
so motion found once keeps being found at any speed; the low-end radius-4 search was blind beyond 4 px.
fg_quality/fg_breakdown now warm the pipeline with the previous pair (as a live session does).

| Metric (re-measured by Claude) | Before q2 | After q2 |
|---|---|---|
| Low-end (low25) breakdown frames (worse than crossfade) | 36 / 48 | 0 / 48 |
| low25 scene overall | 14.76 | 17.01 (+2.25 dB) |
| low25 worst / median generated frame | 12.54 / 15.20 | 13.80 / 18.43 |
| perf25 / b25 scene overall | 19.01 / 18.98 | 19.33 / 19.30 |
| b50 / b100 scene overall | 22.77 / 22.58 | 22.83 / 22.60 |
| Real CS2 fg_real (all configs) | unchanged | unchanged |
| GPU Balanced 50% / Low 25% | 1.67 / 0.61 ms | 1.67 / 0.67 ms |
Gemini loop: PASS (clippy, tests, gpu, quality) `bench/20261122-025737.json`. Pacing (Claude, 3 rounds):
60 FPS 0 hitches both backends; 71 FPS DXGI 7 / WGC 5 (tonight's band; interleaved old-vs-new WGC A/B:
old 3 hitches / 449 anim>2ms, new 2 / 465 — equal). Snapshot `accepted-2-q2`.

### q3 — rigid moving objects + occlusion strips (Codex, root cause found by Claude's error maps) — accepted
Claude measured (new `fg_errmap` bench bin): inside moving pillars the vectors were 96% correct, yet the output
was 26.6 dB vs 34.9 dB for an ideal warp. Codex traced it: the stationary-layer separation / HUD anchoring
treated parts of rigid moving objects as static (pillar interior 64 -> 27 dB). Fixed, plus covered/revealed
strips now rewarp from the frame where the content is actually visible.

| Metric (re-measured by Claude) | Before q3 | After q3 |
|---|---|---|
| b50 / b100 scene overall | 22.83 / 22.60 | 24.92 / 24.51 |
| b50 scene 8 / 16 / 48 px/f | 28.68 / 25.74 / 19.35 | 30.24 / 28.33 / 21.40 |
| Worst generated frame b50 / b100 | 18.97 / 18.85 | 20.80 / 20.72 |
| b50 crosshair / hud_panel / hud_box / hud_slight | 23.03 / 22.98 / 99 / 32.40 | 23.59 / 22.93 / 99 / 32.40 |
| Real CS2 fg_real | 37.24 / 37.13 / 36.65 / 36.75 / 35.01 | identical |
| GPU Balanced 50% / Low | 1.674 / 0.666 ms | 1.703 / 0.671 ms |
Gemini loop PASS `bench/20261122-035156.json`; pacing (Claude): 60 FPS 0 hitches both backends, 71 FPS
DXGI 6 / WGC 3 (previous 7 / 5). Snapshot `accepted-3-q3`.

### q4 — fast motion at 25% flow (Performance preset / iGPU rung 2) (Codex, verified by Claude) — accepted
Root cause: at 25% flow the shared wide seed reached only 72 px and missed 96 px/frame objects; a per-cell
axial search now covers them (Performance pillar vectors at 48 px/f: 0/168 -> 150/168 correct).

| Metric (re-measured by Claude) | Before q4 | After q4 |
|---|---|---|
| perf25 / b25 scene overall | 19.55 / 19.53 | 23.99 / 23.93 (+4.4 dB) |
| perf25 worst generated frame | 15.27 | 19.85 |
| b50 / b100 / low25 | 24.92 / 24.51 / 17.09 | unchanged |
| Real CS2 fg_real | unchanged | unchanged |
| GPU Performance 25% / Balanced 50% / Low | 1.256 / 1.704 / 0.675 ms | 1.264 / 1.703 / 0.676 ms |
Gemini loop PASS `bench/20261122-042909.json`; pacing (Claude): 60 FPS 0 hitches both backends, 71 FPS DXGI 5 /
WGC 3. Snapshot `accepted-4-q4`.

### q5 — your setting (Balanced, 100% flow): better and half the GPU cost — IN PROGRESS
Before: 100% flow was worse than 50% at every speed AND cost 3.4-4.0 ms GPU (vs 1.7 ms) -> ~2 ms extra
latency per generated frame for you. Codex: run the expensive search at 8 px pitch, then a new refine pass
(`motion_refine.hlsl`) resolves the real 4 px field (still a genuine 100% field, not a remap).
Codex hit its usage limit mid-run (05:05); Claude parked the work-in-progress, restored the accepted tree, measured it:
b100 scene 24.51 -> 25.20, crosshair 21.48 -> 24.45, real CS2 b100 37.24 -> 37.61, GPU 100% 3.4-4.0 -> 1.70 ms.
One existing test fails (`low_end_single_pass_matches_balanced_within_radius`, 100% flow mixed radius) ->
not accepted yet; Codex relaunched at 05:38 to fix the root cause (brief `briefs/q5b-finish.txt`).
q5b (05:54): test fixed for real (radius-4 search at 100% flow now checks the odd-pixel offsets its
2-px step skipped); all tests + clippy PASS (Gemini loop `bench/20261122-055756.json`).
BUT pacing A/B (Claude, interleaved q4 vs q5 exe, 3 runs, 71 FPS on 144 Hz): WGC hitches 3 -> 16, DXGI
3 -> 7, max interval 11.5 -> 13.1 ms (p99 better). Interval distributions identical; only the GPU-work hint
dropped 4.74 -> 3.65 ms. => latent pacing bug: faster GPU work = more hitches. q5 NOT accepted on its own;
candidate snapshot `q5-candidate`; Codex q5c root-causing the pacing (brief `briefs/q5c-pacing.txt`).

### q5c — pacing fix (Codex root cause, Claude A/B) — accepted with q5
Mechanism (trace q52/71-wgc-1 lines 5630, 5863-5870): a smaller GPU-work hint re-anchored the output clock
earlier, leaving less slack for the next vblank-late capture. Fix: pacing uses observed availability; a
quarter-slot capture allowance shifts future deadlines while a late midpoint submits as soon as its work is
queued. New pacer unit test fails before / passes after. Interleaved A/B q4 vs q5c (3 runs each):
71 FPS DXGI hitches 12 -> 0, WGC 3 -> 0, max interval 11.1 -> <=9.1 ms, WGC p99 9.4 -> 8.6 ms, real-frame
latency 71 DXGI 21.5 -> 19.4 ms, WGC 20.2 -> 18.7 ms; DXGI anim>2ms 63 -> 1. Jitter workload (2 runs):
hitches 135 -> 65, superseded 43 -> 13, gaps 18 -> 7, p99 16.4 -> 12.3 ms. Gemini loop PASS
`bench/20261122-065533.json`, verify -Mode release PASS, graph refreshed. Snapshot `accepted-5-q5c`.

## Recommendation you can apply yourself
- Flow scale 50% instead of 100%: higher quality on every fg_quality speed (b50 19.23 vs b100 19.03 dB)
  and ~2.5 ms less GPU time per frame at 1080p (1.51 vs 3.97 ms) = lower latency. Not changed silently.

## Roblox goal: coherence pass (C11, ported to main 2026-11-22 ~18:50)
Root cause (measured): on ~13 px stud texture 44-74% of far-ground cells take period-alias vectors (84.7% exact lattice aliases, ~94% of MSE); neighbouring cells pick different periods and synthesis cancels studs to grey.
Fix: `shaders/motion_coherence.hlsl` + `dispatch_motion_coherence` (lib.rs), 4 jump-flood passes (8/4/2/1) after smoothing, all paths:
- arbitration only on alias-level disagreement (> max(2 px, 15% |v|)), cost SAD25 (9x9) + 0.04*min(|v-medoid|,6), +-1 px refine of adopted vectors, own confidence kept;
- guards: grid/frame/interior-border support (GPT h1/h2), stationary-edge HUD veto (GPT h1), medoid-basin gate + central SAD9 layer guard (GPT h2), consensus rule = candidate must be closer to the medoid than own (Claude; fixed translucent-panel outlier spreading, stage2_dark_pill 48.6% -> 31.9% bad);
- low path: `full_low` odd-parity search at all flow scales (radius<5); low25 test wrong cells 15 -> 0.
- guide refine dispatch binds its own constant buffer (stale coherence_cb bug).
fgbench vs baseline (fgbench/20261122-181417): 154 improved / 22 regressed. Orbit b100 slow/medium/fast 32.95/31.27/27.84 -> 38.25/34.16/28.40; perf25 slow 33.89 -> 39.29; spikes 4 px 31.42 -> 36.46; real CS2 b100 37.61 -> 37.86.
Open regressions: orbit contrast retention -0.03..-0.07, fast HUD -0.18, medium b25 HUD -0.46, low25 spikes ~-0.2 (GPT h3 hunting). stage2_dark_pill still fails (pre-existing on accepted-7). Snapshot D:/flowscale-snapshots/c11-gatefix.
### C12 (GPT h3 fixes, in main + release built ~19:30) — fgbench/20261122-190637: 166 improved / 16 regressed
- frame_interp.hlsl: bright fixed HUD border carried into translucent interior by agreeing warp taps -> pin near-white warped pixels whose endpoints are static (fast HUD b100 24.46 -> 26.57, medium b25 HUD 31.33 -> 35.12).
- motion_coherence.hlsl: low path (Radius==4, new CoherenceParams.radius) keeps numerically exact own matches (medoid penalty preferred an alias); spikes low25 28.33 -> 28.49.
- Orbit b100 slow/medium/fast 38.26/34.22/28.47 (baseline 32.95/31.27/27.84); real CS2 37.86; ship 28.70.
- Open: contrast retention -0.03..-0.07 = bilinear resampling limit (cubic endpoints restore contrast but cost ~0.1-0.2 dB, rejected); low25 fast outer -0.16.
- GPU (RTX 4060 Laptop, idle, motion+interp median): b100 slow/medium/fast 1.57/4.3/3.5-3.8 ms; low25 1.7-2.3 ms (> perf25: coherence + full_low now on radius-4 path) -> iGPU cost to cut next (GPT h2: R16 luma texture ~-20% coherence cost).
Snapshot D:/flowscale-snapshots/c12-h3.
### C13 (~20:10, in main + release built) — fgbench/20261122-195615: 166 improved / 16 regressed
- motion_est.hlsl: odd-parity scan (full_low) only scans cand0 +-2 when the group tile is uncached (25% flow: every tap was a full-res fetch). low25 motion 1.0-1.3 -> 0.59-0.82 ms (baseline 0.36-0.75), quality same/better (slow low25 38.47 -> 38.66).
- Rejected: Catmull-Rom endpoints (GPT h3): contrast back to baseline (fast b100 0.968 -> 0.993) but orbit -0.08..-0.18, crosshair -0.25, perf25 hud_slight -0.45, +0.1 ms. Tree kept: D:/flowscale-ab/expcubic.
- Roblox phone A/B (user, Gemini judge, 2026-11-22 19:35, C12 build, 30 fps HDR capture): FlowScale 35 vs Lossless Scaling 22, won all 6 categories (studs ~40% vs ~80-85% worst loss). Caveats: 30 fps not slow-mo, LS clip cropped HUD. FS weakest: fast flicks (10.52s), 4 pacing catch-ups.
Snapshot D:/flowscale-snapshots/c13-ring.
- Roblox 120 fps slow-mo A/B (user, Gemini judge, 2026-11-22 20:05, C13 build): FlowScale 33 vs Lossless Scaling 28. FS wins studs 6/3 (LS melts 80-85%), fast flick 5/4, HUD 6/5, contrast 6/4 (FS hf 17-28 vs LS 5-9). LS wins avatar edges 6/5 (FS vertical ghosting head/torso on peak flicks 13.48-13.65 s) and pacing 6/5 (FS 9 catch-up jumps >2x step at fast-flick entries). Caveat: LS clip again partly cropped the HUD.
