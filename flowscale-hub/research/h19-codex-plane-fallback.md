# h19: Validate plane edges; fade periodic motion when it loses coherence

The patch targets today's `frame_interp.hlsl`, including projected foreground and
Performance endpoint recovery. It does not replace either recovery path.

## A. Validate the plane

- Each regular fit scores the stronger axial edge from the 1/8 luma pair on a
  16 px grid. Both taps must move. Both warped taps must have valid sample
  footprints to enter the denominator. The match allowance grows with contrast.
- Require 48 in-frame anchors, with at least 12 in each of two horizontal thirds.
  This scales h11's per-third floor of 16 to Gemini's smaller total; without
  a per-third floor one stray anchor could make a localized foreground look wide.
- Keep C20's original travel/history tie-break band. Use Gemini's wider band only
  to arbitrate edge support among candidates that already pass the plane gates.
  Sparse evidence is unknown and does not change the winner. Write rejection to
  `Model[4,0].w` only if a would-be active plane fails the edge gate.

## B. Fall back to an in-place crossfade

- At the final coherence jump, cap confidence at 0.25 if no two motion clusters
  cover seven of nine cells. This also covers a chaotic stencil whose medoid
  agrees with the center. Keep stationary-edge and Low exact-match vetoes, and
  skip the cap on active planes to preserve C20 confidence and history.
- Interpolation keeps pre-repair evidence so a repair cannot hide the ambiguity.
  Without plane rejection, demand two distinct matching warps and a third local
  vector: two matching warps alone can be a real pillar/avatar edge. Rejection
  still requires local disorder but bypasses the photometric tie. Apply the fade
  after repairs, leaving scroll, recovered foreground/endpoints and HUD outline
  priority intact. Active planes and unchanged endpoints do not fade.

## Replay and bench risks (unmeasured; gates: 0.10 dB / 0.010 contrast)

- **dump4:** Expect 0→1 and 1→2 to reject or switch to an edge-supported start,
  with fewer hard floor/building tears where incoherent; 2→3 should keep a solid
  plane. The old 9/23/67% are h11 estimates under different scoring, not new
  pass/fail counts. Coherent but wrong alias blocks may remain; fade can ghost.
- **fg_orbit:** Watch outer/contrast/worst and avatar/halo/HUD. Main risk is
  rejecting a good flick plane at b25/perf25, especially RAMP=4 at frame 9.
- **fg_spikes:** Check 4/8/16/32 px/f overall/worst. A coherent pan keeps its warp;
  three real estimator aliases on a uniform pan could still trigger the new cap.
- **fg_quality:** Check scene/pillars and box/panel/crosshair/slight HUD; a false
  plane rejection can still expose an unstable real multilayer edge to the fade.
- **fg_menu / fg_ship / ORBIT_TIME:** Check menu body/bars/vgrad/cursor, ship edges,
  and motion/interp ms. Added plane luma taps and final cluster checks cost GPU time.

Apply-check only. The focused GPU test seeds equal-cost 13 px alias phases and
a rejected model, then runs real coherence/interpolation against analytic
midpoints. It does not exercise fitting; the uniform-pan control uses the same
texture with coherent vectors. Claude to compile, run regressions and replay.
