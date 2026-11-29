# H26 — Keep a flat icon on its motion path

**Recommendation:** add a narrow flat-patch exception to the medoid veto in `motion_coherence.hlsl`. Leave C18 and the HUD pins alone for the first A/B.

## What fails
- The supplied repro scores 21.12 dB vs 18.76 dB for crossfade (target 24.76 dB). Only 119/2400 pixels hit special paths: 88 C18, 27 C21, 4 C22. The trace shows where synthesis ends up, not which pass lost the vector.
- At scale 100/radius 8, estimation, smoothing and coherence run on the **8 px guide**; `motion_refine` upsamples it to a 4 px field (`lib.rs:1779,1797,2128–2131,2314–2334`). Diagnose the guide before tuning the dense pass.
- `motion_est.hlsl:415–419,546,807–832` starts with zero, prefers shorter vectors on equal SAD, and disables the in-group tie break on near-zero SAD. Its confidence measures fit, not uniqueness. `motion_smooth.hlsl:112–127` only tries a 3×3 majority outlier; `motion_refine.hlsl:51–66` never challenges a good fit (SAD ≤ 0.015). Neither can rescue a tied pocket reliably.
- Coherence already has the larger SAD and ping-pong stencils, but returns when own is near the all-vector medoid, including a zero medoid (`motion_coherence.hlsl:117–136`); even past that return, candidate filtering rejects alternatives that don't approach the medoid (193–201).
- CPU check of the fixture's grayscale taps, **not** a shader replay: guide cell (220,308) has SAD9 0 for both (0,0) and (+12,0), but SAD25 2.812 vs 0.259; (220,316) gives 2.604 vs 0.110. The wider taps pick up the right edge. It isn't necessary to give all exact matches a moving bias.

## Minimal change
1. Keep the spread/bounds checks, stationary-edge veto and low-path exact-match protection. Just before the medoid early return, let a near-flat, already well-matched center run the existing tap/veto block only at radius 8 on the last two jumps (16/8 px reach on this guide) even when own agrees with the medoid. Keep the medoid path unchanged on failure.
2. Try distinct existing nonzero stencil vectors (positive Prev→Curr, no hard-coded direction/speed). Require a near-flat Prev central 5×5 at the same tap spacing as `SadPair`; require candidate SAD9 no worse than **both** own and zero (roundoff only). Rank by SAD25, without the medoid penalty; require a clear SAD25 win over both (e.g. ≥0.10 summed normalized luma as a starting margin). Keep the existing layer-edge guard. That wider edge evidence is what lets a moving minority win; a stationary textured pixel, random flat coincidence or a pure 25-tap tie is not enough.
3. Write the winning vector and the cell's original confidence, then return. Don't refine this rescue unless the refined vector also passes those gates; don't change bindings, dispatches or other modes' ordinary scoring. Check actual ±12 seeds at the guide stencil first; if none reach the failed cells, a tie-break can't invent them. A larger truly featureless 9×9 tie would need corroboration from opposite moving boundaries, not another relaxation of the zero bias.

## C18 (88 pixels)
- `frame_interp.hlsl:612–615` **already** requires the selected warp to lose on color (`diff > 0.04`) and shape (`still.x + 0.02 < warpShape`). A genuinely matching selected warp automatically vetoes C18. A wrong selected warp can still classify a bright moving edge as a tint; the count alone doesn't justify changing the rule.
- Recount after the flow-only change. If C18 still catches the edge and a different local/regular-projected vector explains it, verify that nonzero alternate with in-bounds `PairError`, matching displaced shape and endpoint change relative to the same screen coordinates (not just a color match). Select it through the existing warp update **before** tint classification. Don't just suppress C18 while retaining the bad warp. Leave C22, C21 and static HUD pins alone.

## Acceptance (not run)
- Read vectors at the 8 px estimate/smooth/coherence stages and after 4 px refine; confirm seeded edges and the formerly tied interior carry +12, while unchanged textured backdrop stays at zero. Run `flat_icon_moving_on_still_screen_keeps_its_motion` on D3D11 and require ≥ crossfade +6 dB; inspect both arrival/departure edges, then remove the ignore only on a pass.
- Same-build A/B versus current: `fg_menu` hover body/borders/cursor and slow/fast scroll; `fg_quality` pinned HUD/crosshair; `fg_spikes` stud aliasing/contrast; `fg_orbit` ground motion and HUD. Include radius 4 as an unchanged control; require no new REFREG and check GPU cost of the extra tap path.
- No shader patch or cargo/fxc/GPU run. Actual stencil seeds, final PSNR and regression gates are unverified.
