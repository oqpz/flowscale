ROLE: design + root-cause, READ-ONLY. Final message only (<=60 lines, caveman terse, ranked, exact HLSL for top fixes).
Rules: `rtk` for shell, `D:\flowscale\flowscale-hub\graph.ps1 query` before big reads (graphify skips .hlsl: read shaders with line ranges). Never print API keys.

REPO: D:\flowscale-ab\exp8 (candidate). Shipped C17 = D:\flowscale. Bench src: C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_menu.rs
exp8 vs C17: global_motion.hlsl (changed-sample fit; s=0 slice t +-48; 18 vertical-only hyps +-56..120; w=0/1+changed share(tight)/1.99 loose), frame_interp.hlsl (GlobalModel t5, PairError w/ border reject, two-layer resolve: still/layer/third-vector(3x3 cell vote>=3)/one-sided tap, layerFront skips pins+separation), lib.rs (model SRV t5, Votes width 5, dispatch +18 hyps).
Bench fg_menu b100 body dB C17->exp8: scroll8 21.3->27.1, scroll24 18.4->23.9, scroll60 17.1->21.4, scroll120 17.8->18.5 (barely), hover 29.2->28.8 (-0.4). Cursor fixed.

REAL ROBLOX (user clip, C17 exe, 2x, 100% flow, Performance mode = radius 5 @ flow 100, 120 fps output), Gemini findings:
1. Fast wheel scroll: generated frames still 50/50 blend old+new rows (doubled headings, '+' icons), '<' '>' arrow columns -> vertical zig-zag chains.
2. NEW thin horizontal raster slicing / blocky row seams tearing across characters of fast-moving rows (instead of soft blur).
3. Pacing: >2x motion-step jumps 9->14 in 8.7 s, 18 low-delta HOLD frames during scroll bursts.
Roblox Settings menu: list fills most of the screen; dimmed translucent panel over live 3D scene (idle anim, maybe moving).

QUESTIONS (file:line, mechanism, smallest fix, risk):
a) Scroll estimator with NO fixed range. Proposal: 1-D row-profile correlation (per-row sum of |horizontal luma gradient| over changed columns, Prev vs Curr, full-height search, coarse at 1/4 res then refine) -> inject the best vertical translation as an extra hypothesis into global_motion fine pass (and/or replace the 18 fixed ones). Find flaws (static rows bias to 0, periodic rows alias to row pitch, list majority). Better alternative? Give exact HLSL + dispatch sizes.
b) Slicing: which per-pixel decision flips row-to-row on fast scroll in C17 AND exp8: still/layer/one-sided/static-edge pin (frame_interp ~:403-473), white-spill pin, layer separation (~:631-693), bilinear mixing of 4x4 flow cells (d00..d11), repair loop. Give a fix that makes the decision coherent per cell row / glyph.
c) Do exp8 gates (layer.w < 1.5 minority, tight ratio <0.3, s<0.01, stillCells>=2 at stride 3) fail when the list is the majority of changed pixels and the 3D scene behind moves slightly? Propose a gate that holds for a full-screen menu but stays off in gameplay pans.
d) HOLD frames: which fallback outputs a frame ~= a real frame (one-sided tap, still pick, static pins, repeat) during fast scroll -> phase hold then 2x jump? Fix = clean phase or consistent cut, never a hold-then-jump pattern.
e) Wheel scroll with no tween (300+ px jump in one source frame): what should FG output (cut vs blend)? Where to detect.
Rank by (expected real-Roblox gain)/(diff size).
