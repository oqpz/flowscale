# h30: HUD warp-tap veto

- Real F8 replay, 1920x939, radius 5: supplied main counts are 0 / 4,302 / 786.
  CPU readback of the existing files with fractional Rec.709 luma gave 0 / 4,300 / 786.
  Pair 1 has 3,914 outliers in rows 0–20; an off-screen Prev tap leaves Curr carrying the HUD.
  Pair 2 can mix a stationary Prev tap with a valid Curr tap; the soft blend is not a veto.
- On UI-enabled, non-scroll-owned pixels with motion >=12 px, check only valid taps.
  A tap must match its opposite-frame sample at that screen coordinate within 0.004 RGB
  and differ by >0.22 RGB from both unwarped endpoints and the other tap, if valid.
  Use the clear tap when available; otherwise crossfade in place. The hard result skips
  soft layer separation and endpoint repair; destination HUD pinning and verified
  moving-foreground recovery stay in place. No coherentWarp dependency or ABI change.
- The 960x540 GPU fixture checks both source geometries in estimated flow, all icon pixels
  against their fixed value, and <1% of the supplied combined main count (at most 50
  outliers). This is an absolute budget from the real replay, not a measured synthetic
  baseline. Background values span <40 luma so motion of the texture alone isn't an outlier.
- Expected benchmark effects (not measured):
  - fg_quality: hud_panel's translucent blend and static pins remain; exact, high-contrast
    fixed taps can stop bleeding into adjacent scenery. CS2 slight-motion text is below
    the motion gate; fast opaque text can benefit, but blended edges may not qualify.
  - fg_orbit: agreeing sky/floor taps pass unchanged; disocclusions with a coincidentally
    stationary, strongly mismatched tap remain a regression risk.
  - fg_menu: verified scrolling layers and in-place hover handling stay on their paths.
    Moving cursor taps usually change at the source and coherent matching taps pass.
  - fg_spikes: large motion alone is insufficient; check one-sided frame edges and
    fast disocclusions specifically for excess in-place crossfade.
- Equal destination pixels do not veto an object crossing them: the comparison is at
  the source, not the destination, and independently verified moving foreground can still
  win. A repeated or quantized source color can still look fixed; requiring contrast
  against both endpoints and any valid peer makes this narrower, not impossible.
- No cargo, fxc, replay rerun, or GPU execution. Compile cleanliness and the fixture's
  pre/post counts still need verification.
