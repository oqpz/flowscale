# H13 Adversarial Review — `exp44` Tint-Toggle Candidate (`frame_interp.hlsl`)

Diff reviewed: `D:\flowscale\crates\flowscale-gpu\shaders\frame_interp.hlsl:580-589` vs `D:\flowscale-ab\exp44\crates\flowscale-gpu\shaders\frame_interp.hlsl:580-594`.
Core defect: removing `diff > 0.04f` and `still.y > 0.025f` while flipping weak-shape (`still.y < 0.06f`) to `!(warpShape + 0.02f < still.x)` makes any warp **mathematically impossible to win** whenever `still.x <= 0.02f` (since `warpShape >= 0`), even on a 0-error coherent warp (`diff == 0, warpShape == 0`). Ranked by **likelihood × visibility**:

### 1. Video thumbnails, animated icons, sliding UI cards, CS2/Valorant peeking targets (still camera) — **CROSSFADED (should warp)**
- **Path**: `L580` (`1 < layer.x < 1.25`, no `diff > 0.04` gate) → `L585-586` (`tint > 0.04`) → `L589` (`still.x < 0.25*tint`, `still.y < 0.06`, `!(warpShape + 0.02 < still.x)`).
- **Why**: Any moving flat fill (`>4 px` wide: `dp = dc = 0`) or translating smooth gradient (slope `<0.03/px`: `dp == dc`) gives `still.x ≈ 0, still.y < 0.06`. `warpShape + 0.02 < still.x` can never hold (`warpShape >= 0`), so even an exact coherent warp (`diff = 0, warpShape = 0, supportError = 0`) is overwritten by `lerp(Prev, Curr, Alpha)`. Sharp borders (`still.y >= 0.06` or `still.x >= 0.25*tint`) still warp, **tearing moving objects into warped outlines + ghosted double-image interiors** (video sky/skin, peeking enemy torso, animated icon fills).
- **Minimal guard**: In the `still.y < 0.06f` branch, refuse to override a clean coherent warp: require `(diff > 0.025f || supportError > 1.0f || gridVariation > 2.0f || warpShape > 0.015f)`.

### 2. Cursor over flat panels & thick crosshairs (especially 150–200% DPI / 32–48 px cursors) — **CROSSFADED (should warp/recover)**
- **Path**: `L66-78` (`StructureError` sets `still.y` from **`PrevFrame` only**, ignoring `Curr`) → `L589` (`still.y < 0.06` weak-shape branch) → `L592` early `return` (skips `L723`/`L785` disocclusion & `L898` fast-foreground).
- **Why**: (a) Inside a cursor/icon body `>=2 px` from its outline over a flat panel, `still.x = still.y = 0` at **both** departure and arrival footprints → unconditional 50% ghost blobs at Prev & Curr (forming a triple-cursor smear when `L898` also renders the midpoint cursor). (b) At **arrival** edges (`Prev` flat → `still.y = 0`, `Curr` has edge), 1-tap AA/outline overlap gives `still.x = 0.25*|dc| < 0.25*tint` and enters the weak-shape branch instead of strong-shape, causing asymmetric arrival ghosting.
- **Minimal guard**: Make `still.y` symmetric across frames (`max(length(dp), length(dc))` in `StructureError`), plus Guard #1 so clean coherent cursor/reticle warps are not early-returned.

### 3. 2-px perimeter of hover highlight bars & fading translucent tooltips — **WARPED / SPECKLED (should crossfade)**
- **Path**: `L68-77` (`±2 px` 4-tap cross in `StructureError`) → `L589` (`still.x < 0.25f * tint`, strict `<`).
- **Why**: Within `<=2 px` of any straight highlight/tooltip boundary, 1 of the 4 taps lands outside (`Prev == Curr`) while `uv` and 3 taps shift by `ΔC` (`|ΔC| = tint`). That tap alone gives `still.x = 0.25 * tint` (`> 0.25 * tint` with any backdrop texture/AA; `0.50 * tint` at corners), deterministically failing `< 0.25f * tint` along the **entire 2-px border**—right where ME produces its strongest vertical row-jump vector and lowest `diff`.
- **Minimal guard**: Drop the single worst tap in `still.x` (`(sum - maxTap) / 3.0f`): a straight tint border (1 outside tap) drops to `still.x ≈ 0`, while a 1–2 px moving stroke/crosshair (all 4 taps outside) remains `1.0 * tint`.

### 4. Text, icons, sliders & crisp edges inside toggled hover rows or fading tooltips — **WARPED / GHOSTED (should crossfade)**
- **Path**: `L589` (`still.x < 0.25f * tint` and strong-shape branch `still.x + 0.02f < warpShape` when `still.y >= 0.06f`).
- **Why**: Translucent alpha-blending `C = (1-a)S + a*C_ov` scales local gradients by `(1-a)`, so `still.x = a*still.y` while `tint = a*|C_ov - S|`. Opacity `a` cancels, reducing `still.x < 0.25*tint` to `still.y < 0.25*|C_ov - S|`—which **fails near white-on-dark glyphs/borders** (`still.y ~ 0.5–0.8`). Where it passes (`still.y >= 0.06f`), repeated Settings-row widgets (sliders/toggles/labels) match across rows with small `warpShape`, beating `still.x + 0.02f` and warping text/widgets vertically into ghosts.
- **Minimal guard**: Compare `dc` against a shared alpha-scaled Prev gradient `s * dp` (`s = clamp(sum(dot(dp, dc)) / max(sum(dot(dp, dp)), 1e-4f), 0.4f, 2.0f)`) so pure translucent fades yield `still.x ≈ 0` on crisp text while spatial warps keep high error.

### 5. CS2/Valorant HUD & menus over blurred/flat pause scenes (`layer.x >= 1.25f`) or tiny fading crosshairs (`layer.x == 1.0f`) — **WARPED (should crossfade)**
- **Path**: `L580` (`layer.x > 1.0f && layer.x < 1.25f`, `!layerFront`), fed by `global_motion.hlsl:102-120, 233, 908-913`.
- **Why**: (a) `StillCount` (`global_motion.hlsl:118`) excludes flat unchanged strata (`detail <= 0.03`), while `ChangedCount` counts **all** changed strata—on a blurred/flat CS2/Valorant pause screen, one hover bar pushes `layer.x >= 1.25f`, disabling the block. (b) Tiny fading HUD badges/crosshairs missed by the 512 quarter-res strata yield `ChangedCount == 0` (`layer.x == 1.0f`), failing strict `layer.x > 1.0f`. (c) Textured 2-row hover swaps with tight vertical fit can set `layer.w = 3+share` (`global_motion.hlsl:908-913`), raising `layerFront = true` (`L543`) and bypassing `L580`.
- **Minimal guard**: Change `layer.x > 1.0f` to `layer.x >= 1.0f` (`0.0f` stays unmeasured), and normalize `layer.x` by `SAMPLES` (including flat still strata) so blurred pause backdrops don't inflate `layer.x >= 1.25f`.

### 6. Subtle dark-mode hover highlights & 60–120 fps multi-frame tooltip fades (`tint ∈ [0.025, 0.04]`) — **WARPED (should crossfade)**
- **Path**: `L586` (`tint > 0.04f` fails) → `L615,621` (`opaqueMask = 0` for `staticDiff >= 0.025`; `transHud = 0` on flat interiors at `L626`) → `L879` (only pins if `supportError > 2` or `diff > staticDiff + 0.04`).
- **Why**: Smooth 150 ms UI fades or subtle dark-theme highlights step by `0.015–0.023`/ch (`tint = 0.026–0.040`), falling into the `[0.025, 0.04]` dead zone where low-`diff` bogus row warps pass unblocked.
- **Minimal guard**: Lower `L586` from `tint > 0.04f` to `tint > 0.02f` (paired with Guard #1 so low-contrast moving video patches stay protected).
