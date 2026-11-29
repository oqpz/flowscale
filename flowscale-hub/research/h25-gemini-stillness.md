# H25 Design — Stillness Share & Tint-Toggle Scroll Rejection (`global_motion.hlsl`)

## 1. Root Cause & `Votes` Layout (`7x2` `R32_UINT`, `lib.rs:1822`)
Row 1 (`scroll`): texel **8** `Votes(1,1)` = fine `cost<<15|h`, **9** `(2,1)` = `still<<15`, **10** `(3,1)` = **unused** (cleared `0xFFFFFFFF`, `lib.rs:2188`), **11** `(4,1)` = changed share (`/512`), **12** `(5,1)` = textured share of changed (`/512`); read at `L895-913`, logged at `stage2_tests.rs:823`.
1. **Stillness asymmetry (`L112-119`, `L233`)**: `ChangedCount` counts flat+textured changes while `StillCount` drops flat unchanged strata (`S_f = SAMPLES - ChangedCount - StillCount`). On a flat/blurred pause screen, 1 toggled row (`C~55, S_t~105, S_f~352`) gives `C/(C+S_t)=0.35` (`layer.x=1.35 >= 1.25`, disabling `frame_interp.hlsl:607`). Naive `C/SAMPLES` breaks flat-sky pans (`fg_orbit` ~40% sky drops `layer.x < 1.85` at `frame_interp.hlsl:942`; 80%-sky pan drops `< 1.25`).
2. **In-place tint counted as moving texture (`L107-116`, `L900-913`)**: `detail` only inspects `Prev` (`LumaPair.x`), so static labels and 1D horizontal highlight borders push texel 12 `>= 37.5%`, while flat tint dominance gives `cost < 0.3*still` (`tight=true`, `layer.w=3.35` -> `scrollActive`/`layerFront`).

## 2. Design
- **Bayesian flat-stillness weighting**: `S_f` carries no motion evidence alone; weight it by `pStill^2`, where `pStill = StillCount / max(1, ChangedTextured + StillCount)` uses **displaced-texture** `ChangedTextured`. Pause/hover (`ChangedTextured << StillCount`): `pStill^2 -> 1`, `layer.x -> 1 + C/SAMPLES` (`~1.12 < 1.25`). Flat-sky pan/orbit (`StillCount << ChangedTextured`): `pStill^2 < 0.02`, `S_f` weight `~0` (`fg_orbit` stays `~1.94 >= 1.85`; 85%-sky+10%-ground+5%-HUD pan stays `1.39 >= 1.25`). C19 blurred-bg scroll stays in `[0.46, 0.72]` (`wholeList >= 0.40`, `scrollActive < 0.85`).
- **Displaced-texture classifier (`L105-120`, `!luma` only)**: 4-tap cross `±4 px` on `LumaPair` (`c0,cR,cL,cD,cU`, 2 extra cached taps, symmetric Prev+Curr). Per tap `d = c_k - c0`: score `e = abs(d.y - d.x)` only if `e > 0.55 * max(|d.x|, |d.y|)` (rejects additive tints `0.0`, translucent washes `<=50%`, opaque text beside dark/light tint `0.20..0.42`). Take **2nd-largest** tap `top2 > 0.03f` (rejects 1D highlight borders where 1 tap crosses the row edge; keeps 2D glyphs/chevrons in both Prev and Curr).
- **Textured-only scroll fit gate (`L128-161`, `L231-239`, `L895-913`)**: Compute `texCost` on `SampleMovingTex` inside `Cost()` (`!luma && scroll`, floor `max(16u, ChangedTextured/4u)`). Pack 8-bit `texCost` in free bits `7..14` of `Votes(1,1)` (`SCROLL_FINE=98 <= 127` uses bits `0..6`; bits `15..31` keep `allCost` for `stage2_tests.rs:823`) and `Pack(texStill, ChangedTextured)` in unused `Votes(3,1)` (texel 10). Require `texFit = texCount >= 24u && texStill > 0.02f && texCost < (tight ? 0.5f : 0.65f) * texStill`.

## 3. Exact Changes (`crates/flowscale-gpu/shaders/global_motion.hlsl`)
- **`L52-55`, `L129`**: add `groupshared bool SampleMovingTex[SAMPLES];` and `groupshared float PartTexSum[256]; groupshared uint PartTexCount[256];`.
- **`L105-120` (`LoadSamples`)**:
```hlsl
if (scroll) {
    if (moved) InterlockedAdd(ChangedCount, 1u);
    if (!luma) { // scroll_coarse only needs ChangedCount
        SampleMovingTex[i] = false;
        float2 at = (float2(p) + 0.5f) / float2(FrameSize), step = 4.0f / float2(FrameSize);
        float2 c0 = LumaPair.SampleLevel(LinearClamp, at, 0);
        float2 cR = LumaPair.SampleLevel(LinearClamp, at + float2(step.x, 0), 0), cL = LumaPair.SampleLevel(LinearClamp, at - float2(step.x, 0), 0);
        float2 cD = LumaPair.SampleLevel(LinearClamp, at + float2(0, step.y), 0), cU = LumaPair.SampleLevel(LinearClamp, at - float2(0, step.y), 0);
        if (moved) {
            float2 d[4] = { cR - c0, cL - c0, cD - c0, cU - c0 };
            float top1 = 0.0f, top2 = 0.0f;
            [unroll] for (uint t = 0u; t < 4u; ++t) {
                float e = abs(d[t].y - d[t].x), s = e > 0.55f * max(abs(d[t].x), abs(d[t].y)) ? e : 0.0f;
                if (s > top1) { top2 = top1; top1 = s; } else if (s > top2) top2 = s;
            }
            if (top2 > 0.03f) { SampleMovingTex[i] = true; InterlockedAdd(ChangedTextured, 1u); }
        } else if (abs(cR.x - c0.x) + abs(cD.x - c0.x) > 0.03f) InterlockedAdd(StillCount, 1u);
    }
}
```
- **`L131-161` (`Cost`)**: add `out float texCost` (init `1.0f`); when `scroll && !luma && SampleMovingTex[i]`, accumulate `abs(curr - SamplePrev[i])` into `texSum`/`texCount`, reduce via `PartTexSum`/`PartTexCount`, set `texCost = texCount >= max(16u, ChangedTextured / 4u) ? texSum / float(texCount) : 1.0f;` (`Coarse` at `L207` passes dummy `tc`).
- **`L231-239` (`Fine`)**:
```hlsl
if (scroll && tid.x == 0u) {
    float pStill = float(StillCount) / float(max(1u, ChangedTextured + StillCount));
    float effStill = float(StillCount) + pStill * pStill * float(SAMPLES - ChangedCount - StillCount);
    InterlockedMin(Votes[uint2(4, 1)], (uint)(float(ChangedCount * SAMPLES) / max(1.0f, float(ChangedCount) + effStill) + 0.5f));
    InterlockedMin(Votes[uint2(5, 1)], ChangedTextured * SAMPLES / max(1u, ChangedCount));
}
float texCost; float cost = Cost(s, t, false, lane, live, scroll, texCost);
uint slot = h < count ? 1u : h - count + 2u;
if (live && lane % SPLIT == 0u) {
    uint idx = h < count ? (scroll ? (min((uint)(texCost * 255.0f), 255u) << 7) | h : h) : 0u;
    InterlockedMin(Votes[uint2(slot, scroll ? 1u : 0u)], Pack(cost, idx));
    if (scroll && h == count) InterlockedMin(Votes[uint2(3, 1)], Pack(texCost, ChangedTextured));
}
```
- **`L895-913` (`resolve`)**: `FineHypothesis(best & 127u, true, s, t);`, `float texCost = float((best >> 7) & 255u) / 255.0f;`, `uint texVote = Votes[uint2(3, 1)]; float texStill = float(texVote >> 15) / COST_SCALE; uint texCount = texVote & 32767u;`; `bool texFit = texCount >= 24u && texStill > 0.02f && texCost < (tight ? 0.5f : 0.65f) * texStill;`; gate `layer.w` on `cost >= 0.8f * still || !content || !texFit`.

## 4. Risks per Bench & Mitigation
- **`fg_menu` (`scroll8..200`, `wheel`, `start24/60`, `hover`)**: Low. Symmetric Prev+Curr `top2` catches vacated+arrived 10x16 glyphs/chevrons (`texCount ~95..140 >> 24`, `texCost/texStill ~0.05..0.25 << 0.5`). Risk: thin/dim glyphs trimmed by `top2 > 0.03` -> relax to `0.025f`. `hover` gets `layer.x ~1.11`, `layer.w = 0`.
- **C19 fast scroll (sparse dark list)**: Low-Med. Curr-arrived text offsets `top2` dropping 1D borders (`textured >= 25%`, `changedShare ~0.68..0.72` stays inside `[0.40, 0.85)`). Risk: chrome clipping at 100+ px/f pushing `texCost/texStill` near `0.5` -> bump tight cap `0.5f -> 0.55f` if needed.
- **`fg_orbit` / `fg_quality` / `fg_spikes`**: Negligible. Plane & camera untouched; `pStill^2` keeps `fg_orbit` `layer.x >= 1.90` (`frame_interp.hlsl:942` intact) and `fg_quality`/`fg_spikes` `~1.96`; horizontal motion already fails `scrollActive`.
- **Edge note**: 100%-flat frame with 1 toggled bar & zero static text (`StillCount==0`) yields `pStill=0` (indistinguishable from smooth-gradient pan); `ChangedCount==0` still emits `layer.x==1.0f` (separate `frame_interp.hlsl:607` `>=1.0f` item).
