# C1 consensus plan (Claude draft, 2026-11-22) — from d1 (GPT design) + d2 (Gemini critique) + r1/r2/r3 evidence
Status: Claude AGREES with Gemini's amended order. Pending GPT sign-off (objections recorded below if any).

## Agreed root cause (all three)
Wrong motion vectors on the distant/foreshortened ground (projected stud period < ~25 px): 84.7% of >5 px errors are exact
stud-lattice shifts; ~94% of slow-orbit MSE comes from wrong vectors; synthesis is accurate where vectors are right
(49.9 dB). Grey mush = anti-phase cancellation of warp_a/warp_b under mixed/aliased neighbour vectors.
Supporting clue: low25 (small search) beats b100 on slow orbit 35.14 vs 32.95 dB and on spikes 4 px 36.76 vs 31.42.

## Agreed amendments to D1
- Synthesis gate: blend both warps when (U > 0.65 OR high spatial/temporal support) AND patch agreement — exact periodic flow has U ~ 0.
- Pyramid needs 2D structure-tensor observability + anchor propagation from observable (near, period > 27 px) ground;
  5x5 affine alone cannot bridge 270 px of blind ground. Piecewise (banded) affine, not global.
- min|v| tie-break ONLY for unanchored ambiguous cells (U < 0.25, no history/neighbour support).
- fp32 symmetric luma cache (fp16 CurrentTile vs fp32 Prev flips periodic ties).
- Keep frame_interp late generic pin until estimation is fixed (A1 showed removing it early costs 0.6 dB).
- H+T*B translucent HUD fit deferred; first explicit persistent-structure HUD gating; fit only if ship HUD < 27.5.

## Implementation order + gates (fgbench.ps1; non-regression rule: every other metric within -0.10 dB of baseline.json)
1. Ambiguity U (2nd distinct basin, normalized cost) + fixed temporal history (no SAD>0.005 / 10% gates; transported)
   + fp32 cache + U-weighted medoid in motion_smooth (remove +0.002 allowance) + min|v| for unanchored U<0.25
   + unlock subpixel (drop SAD<0.025 integer lock). Files: motion_est.hlsl, motion_smooth.hlsl (+lib.rs if needed).
   Gate: orbit_slow.b100.all >= 37.5, orbit_slow.perf25.all >= 37.5, spikes.b100.4 >= 36.0, spikes 16/32 non-regressed; GPU <= +0.05 ms.
2. Synthesis anti-phase guard: when corner/neighbour MVs disagree by >~ a period, pick ONE consistent vector
   (lowest patch residual / medoid) instead of bilinear MV interpolation; amended blend gate. File: frame_interp.hlsl.
   Gate: orbit_slow.b100.contrast >= 0.970, orbit_slow.b100.all >= 38.5, orbit_medium.b100.all >= 32.5; GPU <= +0.02 ms.
3. Pyramid s=4..32 + 2D observability + s=16 anchor propagation (replaces the shared 35x35 wide seed for radius >= 5).
   Gate: orbit slow/medium/fast b100 >= 40.0/34.5/29.0 (perf25 39.5/34.0/28.5), spikes non-regressed; GPU b100 <= 1.95, perf25 <= 1.40 ms.
4. Boundary-aware motion_refine (same-side taps + zero challenger; GN only if needed) + reverse validation; then retire late pin.
   Gate: orbit_slow.b100 >= 40.5, contrast >= 0.975, fast avatar/halo +0.5 dB, ship lines >= 21.5; GPU b100 <= 2.15, perf25 <= 1.48, low <= 0.75.
5. Persistent-structure HUD gating (+ conditional H+T*B). Gate: ship.b100.hud >= 27.5, lines >= 22.0, quality hud_panel >= 23.0.
