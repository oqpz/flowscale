ROLE: root-cause bug hunter, READ-ONLY. Do not edit files. Output = final message only (<=60 lines, caveman terse, ranked).
Rules: use `rtk` for shell, `D:\flowscale\flowscale-hub\graph.ps1 query` before big reads (graphify skips .hlsl: read shaders directly with line ranges). Never print API keys.

REPO: D:\flowscale-ab\exp (candidate C18). Baseline C17 = D:\flowscale. Diff the 3 files:
- crates/flowscale-gpu/shaders/frame_interp.hlsl (new: GlobalModel t5, PairError, two-layer resolve block, layerFront gate)
- crates/flowscale-gpu/shaders/global_motion.hlsl (fit on changed samples, s=0 translation slice t +-48, w = 0 / 1+changed share (tight) / 1.99 (loose))
- crates/flowscale-gpu/src/lib.rs (Votes width 5, model cleared when unused, model SRV bound at t5 for frame_interp)

SYMPTOMS (real Roblox 120 fps capture, 2x, 100% flow, Performance mode, no upscale):
1. Settings menu vertical scroll: generated frames ~50/50 blend of old+new -> doubled text, '+' icon doubling, row erasure, '<' '>' arrow columns zig-zag.
2. Static/translucent overlay (menu open, no scroll, mouse moving): jagged horizontal tearing on semi-transparent highlight row, white speckle on text, doubled cursor, doubled '>'.
3. Gameplay pans: mid-ground avatars, nametags, speech bubbles, horizon walls smear horizontally; foreground locks fine.
4. Pacing: 5-9 jumps >2x frame delta per 6-7 s clip during turns/scrolls.

KNOWN: block ME (4x4 cells, 9-tap sparse SAD) gives text cells zero (static translucent bg dominates) or aperture-aliased vectors -> blend fallback doubles. C18 two-layer resolve fixes small scroll (bench fg_menu b100: scroll8 21.3->25.3 dB, scroll24 18.4->23.3, start24 18.8->24.1) but not scroll60/120 (> model reach), not low25 (no model), hover static cursor doubling (cursor 14.6 dB).

QUESTIONS (answer each with file:line, mechanism, smallest fix, risk):
a) Remaining doubling sources for symptom 1+2: fast scroll >48 px/frame, low25 path, highlight band appear/disappear, static-menu doubled cursor. Which code path produces the 50/50 blend in each?
b) Tearing + speckle on translucent highlight rows: HUD static-mask/edge pin (3x3 static-edge pinning |mv|<=8) vs layer separation vs bright-border pin - which fires and why.
c) Flaws in the new tie rule / one-sided rule / layerFront in frame_interp.hlsl (false positives on gameplay?).
d) Symptom 3: why mid-ground/small/high-parallax objects take the dominant vector: motion_coherence.hlsl medoid/consensus, global seed in motion_est.hlsl, cell aperture. Point to exact gate.
e) Symptom 4: crates/flowscale-core pacer.rs OutputTimeline::schedule / budget / re-anchor: any path that drops or doubles a present under load spikes? Or are jumps purely visual?
Rank fixes by (expected gain on Roblox) / (diff size). Include exact proposed code for top 3.
