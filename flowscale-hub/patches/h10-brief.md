ROLE: adversarial reviewer, READ-ONLY. Final message only (<=50 lines, caveman terse). Report ONLY concrete bugs with file:line, failing scenario, minimal fix. No style notes. Say "no blocking bugs" if none.
Rules: `rtk` for shell; read shaders with line ranges; never print API keys.

Candidate: D:\flowscale-ab\exp13 vs shipped C17 D:\flowscale. Diff these files:
- crates/flowscale-gpu/shaders/global_motion.hlsl (camera path must be bit-identical in behaviour to C17; new scroll entry points scroll_coarse/scroll_fine, Votes row 1, Model texel 1 = (0, tx, ty, w), w = 0 | 1 tight | 2 loose + changed share)
- crates/flowscale-gpu/shaders/frame_interp.hlsl (GlobalModel t5 texel 1; PairError with border reject; gates: frac(w)<0.5 minority, vertical dominance, stillCells = ME zero cells + pixel still-only ring >= 2; two-layer resolve: still / layer / third vector (3x3 vote >= 3) / one-sided tap; bodyLock ring-evidence forces the scroll vector on unverified list pixels, one-sided chrome side pick; layerFront skips pins + layer separation)
- crates/flowscale-gpu/src/lib.rs (Votes 5x2, Model 2x1, scroll dispatch counts, model cleared when !use_global, model SRV bound t5 in dispatch_frame_interp_ex and unbound after)
- crates/flowscale-gpu/build.rs (new entries)
Bench: 0 regressions vs C17 on gameplay benches; menu scroll +4..+7 dB.

Check especially:
1. Any path where camera Model (texel 0) or motion_est seed differs from C17.
2. Resource hazards: model SRV bound at t5 while model UAV bound elsewhere next frame (D3D11 auto-unbind / stale binding), Votes clear covers row 1, dispatch group counts cover all hypotheses (8 lanes each), Pack index 15 bits.
3. Divergent groupshared barriers (GroupMemoryBarrierWithGroupSync inside `if (scroll)` – scroll is a compile-time literal per entry; confirm).
4. Gameplay false positives: vertical camera pan / pitch over HUD where the scroll model fits the pan and bodyLock drags pixels; stud floor alias; first frame without history; low25 / passthrough paths reading a stale model.
5. Out-of-bounds sampling, NaN (frac of 0, division), uninitialised variables.
