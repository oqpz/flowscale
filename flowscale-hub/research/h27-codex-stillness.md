# H27 — Stillness share and scroll gate

- Current shader anchors: sample classification 95–123, Cost 131–161, Coarse/Fine 199–241,
  resolve 895–913. The old ratio drops flat unchanged strata; its previous-only detail
  can count static glyphs as moving. The patch weights flat strata by pStill² and counts
  displaced texture only when at least two ±4 px taps clear both contrast thresholds
  (equivalent to Gemini's second-largest test). Unchanged-detail scoring is unchanged.
- Votes is still 7×2 R32_UINT (lib.rs:1847), cleared to UINT_MAX (2213).
  Scroll fine winner, texel 8: bits 15–31 all-cost, 7–14 rounded/clamped textured
  cost, 0–6 hypothesis (0–97). Only this word uses a 7-bit index; no overlap
  with camera, coarse scroll, or the scroll still word at texel 9. Equal
  quantized all-cost prefers lower textured cost, then lower index.
  Texel 10 was unused in the scroll row: bits 15–31 textured still cost, 0–14
  displaced count (0–512). Texels 11/12 remain shares in 1/512 units.
  stage2_tests.rs:823 still reads the same high bits and share; lib.rs does
  not decode Votes. No Rust binding, texture or dispatch changes.
- Instead of a shared bool array, use the unused scroll SamplePosMv.z (always
  written, zero for flat/unchanged and coarse); scroll Cost never uses it as
  velocity. Both Coarse and Fine pass the new out parameter; it defaults to 1.
  All 256 fine lanes, including inactive lanes, publish initialized partials
  before the uniform barrier; each 8-lane reduction uses only its hypothesis.
  Scroll fine uses 14,348 shared bytes, below cs_5_0's 32 KiB per entry point;
  plane/history arrays are used by separate entries, not the scroll dispatch.
- 512×384 regression: +24 px tint jump, backdrop spans 3 luma codes, static
  labels. CPU sampling estimate: old/new layer.x ≈1.48/1.15, old detail marks
  40/65 changes vs 7/65 displaced; +24 px is an exact all-cost alias in this
  fixture. The GPU test checks measured x, w=0 and ≥33 dB over both toggled rows.
- Expected fg_menu: hover improves in body/borders (less warp and slicing);
  check cursor separately. scroll8/24/60/120 and start24/60 should largely
  hold when glyphs align. scroll200 and wheel are most likely to lose scroll
  lock if clipping or sparse/dim glyphs leave insufficient textured support.
  Single-pass low25 bypasses the global fit. These are predictions, not results.
- git apply --check passed. No cargo, fxc, GPU tests or benches run; Claude
  still needs to confirm /WX /O3, the PSNR threshold and bench deltas.
