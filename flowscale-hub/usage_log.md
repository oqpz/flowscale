# Usage log — overnight 2026-11-22/23
GPT (codex plus, read 22:31 from last session 20:02): 5h window was 83% used, reset 2026-11-22 22:07 -> now fresh; weekly 53% used, resets 2026-11-28 17:34. Budget: weekly is the cap -> max 2 GPT rounds tonight.
| time | model | effort | task | duration | outcome |
|---|---|---|---|---|---|
| 22:42 | codex gpt-6.1-sol | high | h5 avatar flick ghost hunt | superseded below | - |
| 23:32 | codex gpt-6.1-sol | high | h5 avatar flick | ~55 min | uncovered-fallback gate (+1.1 dB flick avatar), parser bug |
| 23:32 | agy gemini-4-neon-medium | medium | full fgbench C14 | ~8 min | 198 impr / 21 reg (known) |
| 23:56 | agy gemini-4-neon-medium | medium | full fgbench C15 layer | ~9 min | rejected: HUD -6.6, spikes perf25 -5.8 vs C14 |
| 07:49 | agy gemini-4-neon-medium | medium | full fgbench C16e global turn model | running | - |
| 07:50 | agy gemini-4-neon-medium | medium | full fgbench C16e (first try denied: headless perms) | ~10 min | 209 impr / 23 reg vs baseline; 4 REFREG = low25 flick bench-change only |
| 08:29 | agy gemini-4-neon-medium | medium | full fgbench C16h (final candidate) | ~10 min | 210 impr / 23 reg vs baseline; 4 REFREG = low25 flick bench-change only -> SHIPPED |
| 06:50-08:45 | Claude | - | C16 big-flick global turn model (research, prototype, 8 bench iterations) | ~2 h | shipped C16h; GPT not used (no regression needing a hunt) |
| 08:47 | codex gpt-6.1-sol | xhigh | h6 avatar edges on C16 (5h window reset, weekly 58%) | ~10 min | no tested fix; verdict: avatar loss = boundary-cell flow + ambiguous boundary cost + visibility + arm rotation; 5h 8%, weekly 59% |
| 09:11 | codex gpt-6.1-sol + agy neon | xhigh / high | d3 avatar flat-segment design critique (parallel) | ~25 min each | both rejected Claude's pass and proposed vote gating; GPT 5h 17% / weekly 61%; steps benched + rejected |
| 15:28 11-24 | codex gpt-6.2-sol | high | h7 menu/overlay/midground/pacing root cause (read-only, exp) | running | 5h 17% / weekly 61% before |
| 11-24 | codex gpt-6.2-sol | high | h7 done | 7 min | 6 ranked causes (fast-scroll vertical slice, coherence center veto, PairError exact taps, layerFront pin/tearing, low25 model, pacer late rounding) |
| 17:12 11-24 | codex gpt-6.2-sol | high | h8 design: unbounded scroll, slicing, gates, holds (read-only, exp8) | running | - |
| 11-24 | codex gpt-6.2-sol | high | h8 done | ~10 min | scroll-phase lock, signed row search, cut policy, hold attribution |
| 18:08 11-24 | codex gpt-6.2-sol | high | h10 adversarial review exp13 (read-only) | running | - |
| 11-24 | codex gpt-6.2-sol | high | h10 done | ~12 min | 7 findings: 6 fixed in exp14 (neg-luma sentinel, HUD-edge tie contrast, clamped votes, side pick always, in-bounds copy, no bad-warp fade when locked); #7 stale t5 model skipped (core always re-runs ME per pair) |
| 16:25 11-27 | codex gpt-6.2-sol | high | h11 Baseplate zoomed-out stud aliasing root cause (read-only) | running | - |
| 11-27 | codex gpt-6.2-sol | high | h11 done | ~10 min, 143k tok | active plane is itself misaligned (floor edge off 14-25 px 0->1, up to 64 px 1->2); C19 gate already favours plane on ties; neighbour pass can undo seed; proposed edge-support validation in global_motion resolve (rejects bad plane, no better candidate shown) |
| 17:24 11-27 | codex gpt-6.2-sol | medium | h12 C21 outline cost cut design (read-only) | running | - |
| 17:24 11-27 | agy gemini-4-neon-high | - | h13 adversarial review of exp44 hover tint rule (read-only) | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h12 done | - | 16x16 conservative tile mask before C21 walks (2 passes, R32_UINT, t6, b0 pad word); est 0.08-0.20 ms vs 0.22-0.44 saved at fast b100 |
| 11-27 | agy gemini-4-neon-high | - | h13 done | - | 6 risks; #1 applied (coherent warp must not be overridden in weak-shape branch) |
| 20:55 11-27 | codex gpt-6.2-sol | medium | h14 write C21 tile-mask patch (patch file only) | running | - |
| 20:55 11-27 | agy gemini-4-neon-high | - | h15 pacing/latency audit core/pacer/overlay/capture (read-only) | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h14 done | - | patches/h14-outline-mask.patch (15.8 KB; classify+reach passes, R32_UINT, t6, b0 byte 20); git apply --check passed |
| 11-27 | agy gemini-4-neon-high | - | h15 done | - | 7 pacing risks; top: DXGI ReleaseFrame after Flush+12 ms Map spin; 1 ms sleep w/o high-res timer |
| 21:06 11-27 | codex gpt-6.2-sol | medium | h16 verify Gemini h15 pacing #3-#7 + review capture ReleaseFrame fix (read-only) | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h16 done | - | capture fix OK; #5 confirmed (late-slot ceil hold + 1.25T stretch + 1 ms admission timeout), #7 confirmed (+patch immediate retry), #6 confirmed minor, #3/#4 partial, #2 false |
| 21:18 11-27 | codex gpt-6.2-sol | medium | h17 pacer late-frame re-anchor patch + tests | running | - |
| 21:18 11-27 | agy gemini-4-neon-high | - | h18 adversarial review of h11 plane rejection + fallback design | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h17 done | - | patches/h17-pacer-late-reanchor.patch: re-anchor multi-slot-late at earliest (min spacing 0.75T), cap interpolant phase push; tests 60->120/165 |
| 11-27 | agy gemini-4-neon-high | - | h18 done | - | plane rejection + fallback review |
| 21:24 11-27 | codex gpt-6.2-sol | medium | h19 patch: plane edge validation + periodic/incoherent crossfade fallback (per Gemini h18) | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h19 done | 131k tok | patches/h19-plane-validate-alias-fallback.patch (31 KB: global_motion +149, motion_coherence +52, frame_interp +50, lib.rs test +100) |
| 11-27 | claude | - | h19 evaluated: REJECTED | - | dump4 skip replay no gain (new4 18.98 vs main 19.38, crossfade 18.85); bench 54 REFREG (menu cursor -0.15..-1.38, spikes perf25 -0.96, orbit_fast avatar -0.40, ship -0.38) |
| 22:28 11-27 | codex gpt-6.2-sol | medium | h20 admission wait before timeline commit (patch + tests) | running | - |
| 22:28 11-27 | agy gemini-4-neon-high | - | h21 adversarial review of applied h17 pacer patch | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h20 done | 75k tok | patches/h20-admission-wait.patch: plan on timeline copy, admit before commit, wait <= 1 interval while source useful, explicit consume on timeout; CPU tests |
| 11-27 | agy gemini-4-neon-high | - | h21 done | - | review of applied h17 pacer patch |
| 11-27 | claude | - | h21 findings 1/2/4 confirmed (h17 grid floor + spacing pin caused 0.75T bursts); fixed: phase = deadline in all late branches; h20 applied for #3 |
| 11-27 | claude | - | h14 timing (ORBIT_TIME, 2 rounds): interp fast b100 1.30->0.90 ms, fast b25-perf25 -0.36, low25 -0.21, medium b100 -0.1..-0.24, slow 0; parity 279/287 (8 perf25 differ) |
| 22:52 11-27 | codex gpt-6.2-sol | medium | h22 make outline mask exact (perf25 false negatives) + rebase on main | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h22 done | - | exp45 A/B was confounded (intermediate C22 tint shader); patch rebased on main + LOD-clamp bypass + bounded sampling margin |
| 11-27 | claude | - | h22 parity: same 8 perf25 deltas; dumps byte-identical to main => output depends on allocation history (uninit/stale read on perf path) |
| 23:15 11-27 | codex gpt-6.2-sol | medium | h23 hunt perf-path uninitialized/stale GPU read | running | - |
| 11-27 | codex gpt-6.2-sol | medium | h23 done | - | uninit reads: global model (model_uav, no initial data; clear only on non-pyramid path) read before resolve on first pair; PreviousMotion bound with no history; patch zeroes both at creation |
| 11-27 | claude | - | h23 applied to main (0 REFREG vs c22-final); main+h23 vs main+h22+h23: 810/810 identical -> h22 mask exact; h22 applied to main |
| 11-27 | claude | - | final timing exact mask: fast -0.16..-0.27 ms, medium -0.03..-0.05, slow +0.05; landed |
| 00:08 11-28 | codex gpt-6.2-sol | medium | h24 FPS-overlay UAV reuse patch | running | - |
| 00:08 11-28 | agy gemini-4-neon-high | - | h25 design: stillness share counts flat strata + reject 1-row tint toggle as scroll | running | - |
| 11-28 | codex gpt-6.2-sol | medium | h24 done, applied | - | overlay reuses swapchain-cached back-buffer UAV; D2D already digit-change only |
| 11-28 | claude | - | h24 compile fix: draw_overlays_to_uav param renamed format -> uav_format (patch moved body still used uav_format; E0425) |
| 00:20 11-28 | codex gpt-6.2-sol | medium | h26 flat icon on still screen: aperture fill design/patch | running | - |
| 11-28 | agy gemini-4-neon-high | - | h25 done | - | stillness share + 1-row-toggle scroll rejection design |
| 11-28 | codex gpt-6.2-sol | medium | h26 done | - | design only: coherence medoid early-return blocks flat-interior rescue; propose radius-8 flat-patch SAD25 rescue; C18 untouched |
| 00:24 11-28 | codex gpt-6.2-sol | medium | h27 patch: Gemini h25 stillness share + textured scroll gate + test | running | - |
| 11-28 | codex gpt-6.2-sol | medium | h27 done | - | patches/h27-stillness-scroll-gate.patch (16 KB, shader-only + GPU test) |
| 11-28 | claude | - | h27 applied to main (+ test reduced to classification); bringsObject source-left guard: near-flat band 14.9 -> 23.2 dB (slide ambiguity remains) |
| 01:26 11-28 | agy gemini-4-neon-high | - | h28 design: flat bar slide vs in-place toggle discriminator | running | - |
| 11-28 | agy gemini-4-neon-high | - | h28 done | - | slide vs toggle discriminator design |
| 11-28 | claude | - | C22b landed: h27 + source-left + h28 pure-tint flag; bench 20261128-020315: hover +0.55..+0.82 body, +2.4..+3.5 vgrad; 2 REFREG -0.11 cursor |
| 02:17 11-28 | codex gpt-6.2-sol | medium | h29 patch: flat-patch SAD25 rescue in motion_coherence + un-ignore icon test | running | - |
| 11-28 | codex gpt-6.2-sol | medium | h29 done | - | patches/h29-flat-patch-rescue.patch (4.6 KB, motion_coherence radius-8 rescue + un-ignore test) |
| 11-28 | claude | - | h29 REJECTED: icon test 20.37 dB (was 21.12, target 24.8); avatar -0.21..+0.38 mixed |
| 19:55 11-28 | codex gpt-6.2-sol | medium | h30 patch: HUD ghost copies on camera tilt (blocked screen-fixed taps) | running | - |
| 11-28 | codex gpt-6.2-sol | medium | h30 done | - | patches/h30-hud-ghost.patch (HUD tap veto + 960x540 pitch test) |
| 20:27 11-28 | codex gpt-6.2-sol | medium | h31 patch: translucent HUD fringe eaten by agreeing background warp | running | - |
| 11-28 | claude | - | h30e (h30 veto + contrast-relative still test, shape check, clear-tap must match its endpoint, disocclusion guard): F8 pitch dump HUD ghost 4302 -> 280 px; fgbench vs 20261128-020315 regressed 0 |
| 11-28 | claude | - | h31 on top: translucent button fringe 738 -> 121 px; fgbench regressed 0; C23 = h30e + h31 landed in main |
