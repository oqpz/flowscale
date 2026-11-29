# h28: Flat-Bar Slide vs In-Place Row Toggle (Gemini)

## Recommendation: (c) Frame-level pure-tint flag + free `warp.y`/source gate
- **(a) static-structure witness fails the 33 dB target:** in the near-flat test, glyphs span `x in [86,362)` (row 2) / `[97,345)` (row 3), leaving 156/432 px (36.1%) glyph-free margins. Leaving those margins half-slid (err=13) caps band PSNR at **30.3 dB** even at 0 error elsewhere, at +4–8 samples/px.
- **(b) endpoint-row flat check** cannot separate a flat bar sliding by its height from two rows toggling (+~16 samples/px).
- **(c) `global_motion` evidence + `warp.y`/source check** fixes flat gaps, margins, and static-glyph ghosts with **0 new passes, 0 Rust changes, 0 extra samples on flat gaps**. Note: raw `texCount` alone would misclassify a small 24x24 moving icon (`ChangedCount`≈2 ⇒ `texCount`≤2), so gate on **both** displaced-texture share `Votes[5,1]` (<15%) and `Votes[4,1] >= 8` (≥1.5% changed strata).

## Exact HLSL
**1. `crates/flowscale-gpu/shaders/global_motion.hlsl` (`resolve`, move `Model[4]` write after line 979; keeps `Model[1].w == 0`):**
```hlsl
// Pure-tint frame: scroll inactive, >=8 changed strata (~1.5%..25%), <16 and <15% displaced-texture strata.
bool pureTint = scrollWeight == 0.0f && Votes[uint2(4, 1)] >= 8u && Votes[uint2(4, 1)] < SAMPLES / 4u
    && texCount < 16u && textured < SAMPLES * 3u / 20u;
Model[uint2(4, 0)] = float4(planeActive ? 1.0f : 0.0f, planeCost.x, planeCost.y, pureTint ? 1.0f : 0.0f);
```
**2. `crates/flowscale-gpu/shaders/frame_interp.hlsl` (replace lines 613–631 in C22 tint block):**
```hlsl
float2 warp = StructureError(uvPrev, uvCurr, invFrame);
float warpShape = warp.x;
bool shapedToggle = diff > 0.04f && still.x < 0.25f * tint && still.y > 0.025f
    && still.x + 0.02f < warpShape;
float2 weak = InPlaceStructureError(uv, invFrame);
bool doubtfulWarp = diff > 0.025f || supportError > 1.0f || gridVariation > 4.0f || warpShape > 0.015f;
bool flatTintFrame = GlobalModel.Load(int3(4, 0, 0)).w > 0.5f;
bool farColor = diff < 0.025f
    && length(lerp(prevSample.rgb, currSample.rgb, Alpha) - lerp(linearPrev.rgb, linearCurr.rgb, Alpha)) > 0.5f;
bool sourceMoved = false;
if (farColor || (flatTintFrame && !doubtfulWarp && warp.y >= 0.06f))
    sourceMoved = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) > 0.1f
        || length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) > 0.1f;
bool bringsObject = farColor && sourceMoved;
bool flatWarp = flatTintFrame && (warp.y < 0.06f || !sourceMoved);
bool flatToggle = tint < 0.45f && weak.y < 0.06f && weak.x < 0.25f * tint && (doubtfulWarp || flatWarp)
    && !bringsObject && !(warpShape + 0.02f < weak.x);
```
Why `warp.y < 0.06f || !sourceMoved`: flat highlight gaps have `warp.y < 0.06` (crossfade); a coherent warp onto two matching static glyphs has `warp.y >= 0.06` but `!sourceMoved` (crossfade kills ghosts); a dark cursor outline crossing the toggled row has `warp.y >= 0.06 && sourceMoved` (keeps warp). Optional tightening if a horizontal flat bar must keep motion: add `&& abs(mvPx.x) <= 0.5f * abs(mvPx.y)` to `flatWarp`.

## Cost
- `global_motion`: **0 extra samples**, 4 scalar ops in 1-thread `resolve()` (reuses `Votes` already loaded + unused `Model[4].w`).
- `frame_interp`: **0 extra samples** on moving frames (`layer.x >= 1.25`), static pixels (`tint <= 0.04`), and flat highlight gaps (`warp.y < 0.06`, reusing `StructureError.y`); 1 L1 `GlobalModel.Load` on changed still-frame pixels; +2 samples only on coherent shaped-warp hits during a pure-tint frame (shared with `bringsObject`).

## Impact
- **Near-flat hover test:** `Votes[4,1]≈54`, `texCount≈0..4`, `textured<8%` ⇒ `pureTint=1`; flat gaps, 36% glyph-free margins, and static-glyph ghosts crossfade (**23.2 → ~38–45+ dB**).
- **`fg_menu hover`:** `pureTint=1` (cursor is only 1–3 strata of ~55 changed); smooth backdrop pockets in toggled rows crossfade cleanly (**body/vgrad neutral-to-up**).
- **Cursor (`fg_menu hover` & still screen):** **unchanged** — white body has `tint>=0.45` or `bringsObject`; 1 px black outline has `weak.y>=0.06` at endpoints and `warp.y>=0.06 && sourceMoved` at midpoint; cursor-only frames have `Votes[4,1]<8` & `textured≈100%` (`pureTint=0`).
- **`fg_menu scroll`, `fg_quality`, `fg_orbit` HUD:** **0 change** (bit-identical) — `scrollWeight>0` or `layer.x>=1.25` (skips tint block) and `texCount/textured` high (`pureTint=0`). `low25` zeroes `Model` (**0 change**).
- **Moving flat object on still screen (h13 #1):** **kept** on textured screens (`textured≈100%`) and small objects on flat screens (`Votes[4,1]<8`). Only theoretical tradeoff: a large (≥1.5% area) low-contrast flat bar sliding over a flat screen with zero textured motion anywhere (physically indistinguishable from a toggle).
