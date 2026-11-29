# h12 — C21 outline cost (design only)

**Recommendation:** Use a conservative 16×16 source-pixel tile mask to reject impossible enclosures
*before either warp-leg walk*. Keep C21 as the exact refinement for mask hits. Do not tie mask pitch
to flow scale, threshold or quantize the final blend, or replace diagonal leg walks with a grid trace.

## Algorithm
- In `frame_interp.hlsl`, keep `UiThreshold > 0`, `!scrollActive`, `staticDiff > .02`, and
  `gridVariation > 16 || supportError > 2 || |mvPx|² > 64`. Add one point `Load` at `tid.xy / 16`;
  when enabled, a zero result skips `StaticOutline`. On a hit, call it unchanged (same legs, alpha, and order).
  Keep the final `layerFront` veto. Do not use a leg hit alone to authorize a blend.
- **Classify:** one 16×16 group/tile, cooperatively stage Prev/Curr luma and a 2px axial halo in LDS.
  For both signs of each axis, OR a bit if any arrival could score >0 for a directed 2px step:
  `g0*g1 > 0`, `abs(p-c) < .02`, `min(abs(g0),abs(g1)) > .08`, with C21's luma weights.
  Test every arrival, not tile-average luma; same-sign alone is not a stationary edge.
- Make classification conservative: for matching-size SDR UNORM inputs, include a bound on
  sample-coordinate/filter and luma rounding error. For per-luma error ε, widen stillness to
    .02+2ε and test whether both gradient intervals (±2ε) can exceed +.08 or both fall below −.08.
  If unsupported or unbounded (e.g. HDR), use C21 unchanged. Force the matching axis bits
  in outermost rows/columns of tiles to cover Clamp's partial border steps. No false negatives.
- **Reach:** for each tile and directed bit, OR its own bit and the bits from up to three tiles
  along the ray (48px). AND the four results into one 0/1 texel. Ignore out-of-grid neighbors.
  Both 2px phases are represented; tile overlap only yields extra C21 calls, never extra blends.
  A true C21 enclosure implies all four mask tests pass. C21's axial max strengths and strict
  leg `> .5` test remain authoritative, including partial strengths and leg overshoot/cap.

## D3D11 contract
- Two `DXGI_FORMAT_R32_UINT` SRV/UAV pairs, each `ceil(W/16) × ceil(H/16)` (input, not output
  or flow size). Classify: existing Prev/Curr `t0/t1`, `InterpParams b0`, flags `RWTexture2D<uint> u0`.
  Reach: flags `Texture2D<uint> t0`, result `RWTexture2D<uint> u0`; dimensions from the texture.
  Interp: result `Texture2D<uint> t6`. Reuse b0's first padding word (byte 20) as `UseOutlineMask`
  in HLSL and Rust; keep b0 at 32 bytes. Existing interp `t0–t5`, `u0/u1`, and `s0` stay put.
- In `crates/flowscale-gpu/src/lib.rs`, allocate both pairs at pipeline creation, create both CSOs
  (register new shader files in `build.rs`), dispatch in `dispatch_frame_interp_ex` on eligible
  interior-alpha invocations only. Set the flag only when both passes run; legacy C21 for
  unsupported SRVs or size mismatch. Force the flag off for the `UiThreshold=-1` projection.
  Unbind each UAV before its SRV use, clear reach t0 before restoring Prev/Curr, and clear t6 at exit.
  Keep projection bindings separate. No cache by SRV identity: callers can update contents in place.
- Include both passes in interp timing, not motion timing. If skipping work for fitted scroll,
  bind `GlobalModel` at `t5` in both passes and use the shared texel-1 predicate; no CPU readback.

## Cost and acceptance
- Old worst case: 6 walks × (24+1) × 2 = **300** bilinear frame samples per eligible pixel;
  short legs, early failed directions and saturated edges lower the average. New rejects: **1** uint load + branch;
  hits pay that plus C21. Most benefit comes from rejecting background before the leg walks.
- 1920×1080: 8,160 tiles; ~6.53M source texel loads with a 20×20 footprint, 16.6–26.1 MB
  of BGRA8 source reads (ideal reuse to none), up to 13 uint reads/tile for reach, 65,280 B
  of mask storage. Estimate **~0.08–0.20 ms per generated frame** for the two passes on a discrete
  GPU, not measured (200–300 GB/s effective traffic assumption plus ALU/barriers/launch overhead).
- Target fast b100: save >0.22 ms of C21's +0.44 ms. Medium b100 (+0.15) and low25 (+0.10–0.25)
  need net savings >0.075 and >0.05–0.125 ms respectively to recover most of C21.
  Fixed mask cost doesn't shrink with flow scale; dense static edges also raise
  refinement traffic. Break-even: avoided C21 time > both passes + mask lookup time.
  Compare total ORBIT_TIME at each tier; don't ship a tier that loses time.
- Recheck `translucent_outlined_hud_box_over_fast_pan_falls_back_to_crossfade` at both pixel phases
  and borders, and compare the C21 blend weight on identical inputs (including odd sizes/alpha).
  Keep fg_orbit HUD gains vs 20261124-222956 and parity with C21 20261127-095935. Watch fg_menu
  body/vgrad (scroll exclusion) and fg_quality crosshair (no crossing-only fade). Any quality
  change means a mask/binding error; expected changes are timing only. No build or bench run.
