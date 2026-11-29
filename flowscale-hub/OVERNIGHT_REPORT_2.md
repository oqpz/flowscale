# Overnight run 2 (2026-11-22 22:30 -> 2026-11-23) — pacing + avatar edges

## RESULT
- Shipped **C14** = C13 + synthesis visibility gate (GPT h5). In D:\flowscale, release exe built, clippy clean, all tests pass except pre-existing `stage2_dark_pill_midpoint`. Snapshot `D:\flowscale-snapshots\c14-uncovered`.
- Flick avatar (new Roblox flick bench) b100 21.69 (accepted-7) -> 22.83 (C13) -> **23.95** (C14); fast-orbit avatar 28.27 -> 31.56. No regression vs C13 beyond 0.10 dB.
- Pacing: scoped (see below), no code change. Avatar edges: improved, not solved (target 26 dB not reached).
- GPT reset: 5h window reset 22:07 (was 83%); now 31% used, next reset **03:43**; weekly 58% used, resets **Sat 2026-11-28 17:34**.

## Problems -> mechanism -> fix
1. **Flick motion beyond search range.** Ground motion at a 12 deg/frame flick: median 139 px, p90 254 px. Wide search covers +-68 px (+-104 axial). Only 0.5% of ground cells within 2 px of truth (fast orbit: 0% beyond 68 px). On a uniform stud baseplate low frequencies barely change under yaw, so a coarser pyramid level would also see little; wrong ground vectors pick small lattice aliases that still look like studs. Not fixed (open; big change).
2. **Avatar ghosting on flicks** (your 120 fps A/B: head/torso vertical ghosting). Repro: avatar moves with pitch (Roblox camera pivots at head). Flat-shaded avatar = aperture problem; boundary cells mix ground and avatar layers; head cells -51..-70 px vs true -37.
   Main defect (GPT h5): `frame_interp.hlsl` treated flow *disagreement* (`supportError`) as visibility evidence and snapped agreeing warped colours to one endpoint -> doubled edges. **Fix:** uncovered fallback only when warped colours also disagree (`diff > 0.025`). Flick avatar +1.1 dB, 0/334 regressions (GPT), confirmed by Gemini full run.
3. **"Pacing" jumps at flick entry.** Gemini's metric is frame-difference steps; worst pacing timestamps = the ghosting frames -> mostly bad generated frames (fixed partly by #2). GPU time at fast motion is ~3x slow motion (b100 fast 4.6 ms vs slow 1.6 ms), same on accepted-7 (coherence adds ~0.2-0.3 ms); flick timings swing 2-4x between identical runs on both builds (laptop GPU clocks). No pacer change justified; live flick pacing trace would need a flick fixture in task4.
4. **Rejected: layer-seed on guide path + relaxed layer SAD (GPT h5 variant).** Flick avatar 24.28 but vs C14: slow b50 HUD -6.6, spikes perf25 worst -5.8, medium HUD -2.7. Revealed that baseline-only gating hides losses of newer gains -> added `-Ref <accepted stamp>` (REFREG lines) to fgbench.
5. **Rejected: flat-colour boundary search (GPT h5).** +0.39 dB flick avatar for ~60 lines special-case search + cost.
6. **Bench bug (GPT):** flick log's "overall" block overwrote orbit.* keys -> fixed in fgbench_compare.py.

## Roblox-parity bench (built)
`fg_orbit` + `ORBIT_FLICK=<deg>`: yaw 0 -> peak -> 0 over frames 8..20 (sin^2), pitch dip, avatar shifts 110 px per tilt unit, 7 samples (entry/peak/exit), per-sample PSNR all/outer/halo/avatar + step ratio. `ORBIT_DUMP_SAMPLE=<i>` dumps any sample. fgbench runs it as `fg_flick.log` (keys `orbit_flick.*`; accepted-7 values merged into baseline.json). Full outputs: fgbench\20261122-233322 (C14), 20261122-235718 (C15, rejected).

## Baseline vs new (PSNR dB, higher = better)
| metric | accepted-7 | C13 | C14 |
|---|---|---|---|
| orbit slow b100 | 32.95 | 38.26 | 38.56 |
| orbit medium b100 | 31.27 | 34.22 | 34.34 |
| orbit fast b100 | 27.84 | 28.47 | 28.51 |
| orbit fast avatar / halo / HUD b100 | 28.27 / 26.63 / 24.64 | 29.25 / 27.00 / 26.57 | 31.56 / 27.03 / 26.56 |
| flick all / avatar / halo b100 | 26.18 / 21.69 / 26.02 | 26.39 / 22.83 / 26.08 | 26.50 / 23.95 / 26.09 |
| flick avatar perf25 | 22.91 | 23.62 | 23.78 |
| spikes 4 px b100 | 31.42 | 36.46 | 36.46 |
| ship b100 | 28.18 | 28.70 | 28.86 |
| crosshair b100 | 24.45 | 24.40 | 24.61 |
| real CS2 b100 | 37.61 | 37.86 | 37.88 |
| orbit contrast b100 (1.0 = all texture) | 0.982 | 0.954 | 0.953 |
GPU (RTX 4060 Laptop, motion+interp median): b100 slow 1.6 / fast 4.5-5.0 ms; low25 0.8-1.5 ms.

## Perf verdict vs Lossless Scaling
- Quality: matched 120 fps slow-mo A/B (C13): FlowScale 33 vs LS 28 (studs 6/3, flick 5/4, HUD 6/5, contrast 6/4; LS won avatar 6/5, pacing 6/5). C14 targets exactly the two LS wins; needs your re-record to confirm.
- Speed: LS GPU cost not measured (no access to its internals); FS b100 is 1.6 ms slow / ~4.6 ms fast motion at 1080p, perf25 1.2-2.3 ms.
- Flaws left: flick motion > 100 px (ground aliases, still studded), flat-avatar boundaries (23.95 dB, 26 target), generated-frame contrast 0.95, dark translucent panels under big motion (dark_pill test).

## Usage
| model | runs | note |
|---|---|---|
| GPT codex gpt-6.1-sol (high) | 1 (h5, ~55 min) | 5h window 31% now, weekly 58% |
| Gemini neon-4 medium (agy) | 2 full bench runs (~8-9 min each) | C14 accept, C15 reject |
| Claude | this session | flick bench, analysis, 1 shader line, bench tooling |
Details: usage_log.md. Skills (BugHunter/superpowers/plannotator/firecrawl) not invoked: no big-issue triage needed.

## C16 big flicks (2026-11-23 morning) — SHIPPED (main + release exe, snapshot c16-global; pre-c16 kept)
- **Root cause.** Flick ground motion is 100–450 px/frame (camera orbits the avatar: near ground moves most). Local search reach ±68 px (±104 axial). On the stud grid only v mod period is observable, so the fine pass picked near-zero aliases: 1% of ground cells within 2 px of truth. The truth-flow oracle gives 30.3 dB on flick ground vs FS 25.7 (crossfade 26.5).
- **Why not simpler.** Scaled history alone has a 15 px residual. Constant acceleration has 15–30 px. A coarser pyramid level sees a featureless baseplate.
- **What works.** One frame-wide model `v = s·v_prev + t` (scale = turn-rate change, t = pitch/pivot) predicts the field within 2–6 px, under half a stud period. Searched globally it cannot alias, because the stud period varies with depth.
- **Fix: `shaders/global_motion.hlsl` (new).** Jittered 512-sample grid. Coarse grid of 56 s × 13×13 t (on quarter-res luma), then a fine grid of 11×9×9 at full res. Each hypothesis is split over 8 lanes; atomic-min votes. The model is active only if it beats zero by 20% AND the plain history by 10%, i.e. a changing turn (steady motion stays with the existing history predictor; this guard removed HUD losses in steady orbits).
- **Fine-pass use: `motion_est.hlsl`.** Candidate `s·hist+t` (≥24 px) with a ±4/±1 search. It wins on a near-tie (aliases tie too) unless standing still matches as well (HUD/static).
- **Wiring:** `lib.rs` `GlobalMotion`, pyramid + history only (not low radius-4 rung).
- **Test:** `accelerating_pan_past_local_search_follows_global_turn_model_on_gpu` (60→120 px pan): 0/1536 cells without the model, ≥90% with it.
- **Bench change:** the flick warm chain now starts at rest (frame 7), as a live flick does. C14 re-measured on it: ref `20261123-071519`.
- **Results (vs C14, same bench):**
  - flick b100 all 26.50 → 27.77, outer 26.87 → 27.89, avatar 23.96 → 24.44, halo 26.08 → 27.60.
  - flick perf25 26.51 → 27.38; flick b50 26.51 → 27.77.
  - All flick b100 samples beat crossfade now.
  - Orbit/ship/spikes/quality/real are unchanged. Gemini full run `20261123-082932`: 0 REFREG apart from 4 low25 flick keys, which are identical on C14 with the new bench (bench change).
- **Cost (RTX 4060 laptop, interleaved runs):** about +0.16 ms motion. The full-res coarse variant gave +1.68 dB for +1.3 ms and was rejected on cost.
- **Tests:** clippy clean; tests green except the pre-existing dark_pill (unchanged 31.9%).
- **Open:**
  - Flick avatar 24.4 (target 26).
  - Bootstrap needs a flick that starts below ~70 px/frame.
  - low25/iGPU rung has no model.
  - Not live-tested in Roblox yet.

## Next
1. You: re-record 120 fps A/B (same framing, HUD in frame) on the C16 exe (`target\release\flowscale.exe`).
2. Flick avatar edges (24.4 dB) — boundary cells now see correct ground vectors, re-check halo/limb doubling on the new field.

## GPT h6 (C16 avatar edges)
- ~10 min xhigh, no tested diff. Verdict: avatar loss is multi-cause (boundary-cell flow, ambiguous boundary SAD, visibility, arm rotation), not flick-only; f=19 (camera nearly still) avatar is 24.3 too. Claude crop f=17: outline lines, head-top bite (ground vectors crossing the edge), rotated arms offset (translation-only blocks). Nonlinear midpoint timing checked: 0.8 px at f=17, negligible.


## Flick bench truth fix (09:00)
- The flick truth used the curved in-between pose; any two-frame interpolator (LS too) then has 0.7-2.7 px of unavoidable avatar offset (f=19: 2.7 px gave avatar 24.3 at near-still camera). fg_orbit flick pose is now piecewise-linear between captured frames, and the samples are integer frames 9,11,12,14,15,17,19.
- Same bench: C14 20261123-090117 vs C16 20261123-090123: flick b100 all 26.87->28.26, avatar 25.06->25.72, halo 26.43->27.89, perf25 26.79->28.54.
- C16 avatar per sample: 26.8/24.6/26.9/27.5/26.1/22.6/28.5. It is >=26 in 5/7; the real remaining loss is at f=11 and f=17 (avatar moves 41 px: rotating arms, head-top edge vs fast ground).
- New flick ref for -Ref = 20261123-090123.


## Matched 120 fps A/B, C16 (user clip VID_20261123_143455 vs LS VID_20261122_200705, Gemini verdict)
- FS **36/60** vs LS **28/60** (C13 was 33). Studs 6/3, flick 6/4, avatar 6/6 (tie, was 5/6), HUD 7/5, contrast 6/4, pacing 5/6 (LS).
- Left: 8 motion-step jumps at flick entries (00.43, 08.96, 15.62 s); 45-55% diagonal wash on hard flicks (08.96, 15.65, 19.98 s).

## C17 flick-entry "pacing" (2026-11-23 afternoon) — SHIPPED (snapshot c17-geo-s)
- Live trace (new `fg_session_sim --attach simflick`: 1080p panning stud texture, 2->300 px/frame flick every 2 s): presents 120.0, p99 8.51 ms, 0 drops, generated frames have 8.2 ms GPU slack vs 4.0 ms gen. Timing is not the fault on RTX.
- Root cause: flick entry accelerates 4-9x per frame, global turn model scale capped at s<=2.5 -> entry frames fall back to aliased local vectors (wash = "step jump"). Bench `step` metric can't see it (crossfade also 1.01).
- Fix `global_motion.hlsl`: s geometric 0.3..16 (72 coarse steps, 5.8%), fine step relative +-3%; lib.rs coarse dispatch 72x13x13.
- vs C16 ref 20261123-090123 (run 20261123-162935): flick b100 all 28.26->29.64, avatar 25.72->26.31, halo 27.89->30.00, worst 26.80->27.73; entry f=9 29.92->34.56. Steady orbits/ship/real identical. 1 REFREG: flick b25 hud -0.23. GPU +0.03 ms.
- Open: instant flick from rest (ORBIT_FLICK_RAMP=4, f=9 25.1 vs crossfade 24.9) needs a from-scratch translation search.

## D3 avatar design round (09:20)
Claude proposal + GPT xhigh + Gemini neon-high critiques -> agreed 2 steps (research/d3-consensus.md). Both measured and rejected (tie gate: flick -1.1 dB; colour-gated coherence: avatar -0.2..-0.7 across orbits). Main unchanged = C16.


## C18 (2026-11-24) — Roblox Settings menu: scroll doubling, slicing, hover tearing
Trigger: Gemini review of 120 fps Roblox clips on C17 (fast-scroll blend doubling, `<` `>` zig-zag, thin horizontal slicing, highlight-row tearing, 9->14 jumps + 18 holds). Roles: Claude code/bench, GPT 6.2 SOL high h7/h8/h10 (read-only root cause + review).
- **Root causes:** (1) block ME gives menu text zero/aliased vectors (translucent static backdrop dominates the cell) -> 50/50 blend = doubled rows; (2) per-pixel fallbacks flip row to row on scrolled glyphs -> slicing + hold frames; (3) a highlight row toggling under a still cursor: ME tracks the band and drags backdrop tiles in -> scrambled band (present in C17).
- **Fix (crates/flowscale-gpu):** `global_motion.hlsl` new scroll entry points (`scroll_coarse`/`scroll_fine`, Votes row 1, Model texel 1): translation-only fit on changed samples, +-48 px grid + vertical-only +-56..536 px, two fine seeds (coarse winner + best vertical), w = 1 tight / 2 loose + changed share, active only when >= 50% of changed samples are textured; camera model (texel 0, motion_est seed) unchanged from C17. `frame_interp.hlsl`: two-layer resolve (still / scroll / cursor third vector / one-sided tap) gated by changed share < 85%, vertical dominance, still witnesses (ME zero cells or still-only pixels); body lock (unverified list pixels follow the scroll vector, list-side pick at the bars); tint-toggle crossfade on mostly still frames. `lib.rs`: scroll dispatches, model SRV t5. Test `stage2_scrolling_menu_text_lands_on_the_midpoint` (24 / 120 px full-screen list, Performance radius 5).
- **fg_menu bench (perf100 = live Performance @100%), body dB C17 -> C18:** scroll8 21.5->28.2, scroll24 18.5->26.5, scroll60 17.1->23.8, scroll120 17.9->23.7, wheel 18.6->25.7, start24 19.0->28.5, hover 29.2->29.4. vgrad (slicing) ~21 -> ~27; phase (holds) 0 -> 100 up to 60 px. **0 REFREG** vs C17 ref 20261123-162935 (orbit/flick/ship/spikes/quality/real/breakdown).
- **Rejected:** shared camera+scroll model (6 gameplay REFREG), coherence centre veto (orbit_slow -12 dB), contrast tie rule / no bad-warp fade when locked (scroll -1..2 dB), tint rule without stillness gate (ship -1.1, avatar/crosshair -0.2..-0.5).
- **Open:** scroll >= 200 px/frame (+1 dB only), low25 has no scroll model, pacer unchanged (holds were visual; no PresentMon trace yet), real F9 Roblox dumps not yet replayed. Bench additions: fg_menu perf100/scroll200/wheel + vgrad/phase metrics; fgbench `-Only` array fix, unique stamp dirs.
