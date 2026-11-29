# h31: Translucent HUD fringe

The saved h30-relative F8 replay reproduces 0 / 233 / 737 outliers in the requested
band. In pair 2, the agreeing sky taps bypass both the h30 tap veto and the
unreliable-warp pin; the destination RGB changes slightly because the HUD is translucent.

Pin to the in-place blend only after foreground recovery has had its normal chance.
Require a broadly changing frame, valid agreeing fast taps, small **nonzero** endpoint
change, and >0.30 RGB separation from both endpoints. Reuse the four bilinear flow
cells for a <=2 px still witness; only on a miss, check four cells two steps away.
This uses at most four added texture loads and leaves scrolling and accepted moving
foreground untouched. No patch-error scan, new resource, or layout change.

CPU check on the saved pair-2 pixels: 626/737 have a <=2 px witness in the original
four cells. Using saved output RGB as a proxy for resolved RGB, 617/737 pass the
static-change and contrast gates; the four fallback taps cover all 50 of those
that lack an immediate witness. These are candidate counts, not corrected replay
counts; they do not account for per-pixel tap validity, agreement, or ownership.

Expected, not measured:
- fg_orbit: can help a screen-fixed avatar fringe with small but nonzero endpoint
  changes and still support. Exactly opaque, unchanged avatar pixels are excluded.
- fg_quality: fast, high-contrast hud_panel fringes can benefit; slower CS2 text
  stays below the motion gate. Coherent scrolling content keeps its existing path.
- fg_menu: scroll-owned pixels are excluded. A cursor on the unchanged menu
  backdrop fails the nonzero-change gate; verified moving foreground still wins.
- fg_spikes: fast motion alone cannot pin. Check disocclusions for false positives
  where changed scenery happens to agree and the nearby flow is nearly still.
- Static camera, fast object: identical uncovered background fails the nonzero
  change gate even if both taps hit the object. The frame-share gate also screens
  sparse movement; noisy backgrounds and large moving objects are residual risks.

The GPU test now composites 93%-opaque icons and checks the inner 6 px fringe
against the midpoint crossfade (<=12 luma). The final on-disk exp51 shader matches
the saved relative-h30 shader. This patch leaves its tap veto unchanged.
No cargo, fxc, GPU replay, or benchmark run; compile and pre/post quality are unverified.
