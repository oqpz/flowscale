# H29 — Rescue flat icon motion before the medoid veto

Radius 8 only, jumps 2 and 1 (16/8 px on the fixture's 8 px guide).
A nearly flat Prev centre with a good own match can borrow a nonzero stencil vector.
Its SAD9 must tie or beat both own and zero, allowing only roundoff. Its SAD25
must beat both by at least 0.10 summed normalized luma. The best eligible vector
keeps the cell's confidence and skips the medoid penalty and one-pixel refinement.
Spread, bounds and stationary edges still veto rescue. The centre test is stricter
than the layer-edge guard, and the wider margin rules out displacing an exact
SAD25 match. On a miss the original medoid path decides.

The icon slides 12 px, but the central taps can be identical at zero and +12.
At (220,308), H26's CPU tap check found SAD9 = 0 for both and SAD25 = 2.812
at zero vs 0.259 at +12, so a +12 seed in reach can win. A denser coherent
warp should carry the icon to its midpoint instead of blending the two endpoints.
The enabled regression demands crossfade +6 dB (about 24.8 dB vs the old 21.1).
That gain depends on the actual stencil seeds and the downstream resolve.

- **fg_menu:** Expect less cursor breakup where a flat body has a nearby moving
  edge. Hover should stay an in-place fade; today's displaced-texture scroll
  gate and pure-tint/ghost checks in `global_motion` and `frame_interp` are unchanged.
  A hover border that mimics translation locally remains worth comparing.
- **fg_quality:** HUD must stay pinned. Stationary-edge veto and interpolation
  pins are unchanged; compare flat translucent interiors as well as glyph edges.
- **fg_spikes:** Studs should still use normal medoid scoring; check aliasing and
  contrast on distant low-contrast studs that might qualify as flat.
- **fg_orbit:** Expect no broad flow change; check smooth ground near layer
  boundaries and HUD pinning.
- **Radius 4/5:** Both skip rescue. Radius 4 keeps its exact-match guard;
  radius 5 keeps its existing pyramid and ordinary coherence path.

No fxc, cargo, or GPU runs; compile cleanliness, fixture PSNR and bench effects are unverified.
