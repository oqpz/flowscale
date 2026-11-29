# FlowScale HLSL Shader Map (`crates/flowscale-gpu/shaders/*.hlsl`)

All 14 shaders compile as `cs_5_0` with `[numthreads(8, 8, 1)]` (dispatched via `div_ceil(8)` in `crates/flowscale-gpu/src/lib.rs`).

## 1. Upscale Shaders (`UpscaleParams` @ `b0`)

Shared `cbuffer UpscaleParams : register(b0)` (48 bytes, matches Rust `UpscaleParams` in `lib.rs:1230`):
- `uint2 InputSize` (offset 0)
- `uint2 OutputSize` (offset 8)
- `uint4 DstRect` (offset 16: `x, y, dst_w, dst_h`)
- `float Sharpness` (offset 32)
- `uint ModeFlags` (offset 36: bit 0 = integer-centered sampling)
- `uint Subtype` (offset 40)
- `uint VrsFlag` (offset 44)

Shared slots (bound by `dispatch_upscale_ex` in `lib.rs:1589`):
- SRV: `t0` = `InputTex` (`Texture2D<float4>`)
- UAV: `u0` = `OutputTex` (`RWTexture2D<float4>`)
- Sampler: `s0` = `LinearClamp` (bound for all; unused in `nearest`, `bicubic_cas`, `sgsr_mobile`, `xbr_pixel`)

| Shader | `ScalingType` | `s0` Used | Notes / Subtypes |
|---|---|---|---|
| `nearest.hlsl` | `Nearest`, `Integer` | No | `ModeFlags & 1`: integer-centered scale with black letterbox/pillarbox |
| `bilinear_sharp.hlsl` | `Off`, `SharpBilinear` | Yes | Sharp-bilinear + 5-tap CAS (`Sharpness > 0.001`) |
| `bicubic_cas.hlsl` | `BicubicCas` | No | 4x4 Catmull-Rom + neighborhood clamp + CAS |
| `spatial_easu.hlsl` | `Fsr` | Yes (decl only) | Edge-directed Lanczos2; `Subtype == 0`: 16-tap, `!= 0`: 12-tap cross |
| `nis_sharpen.hlsl` | `Nis` | Yes | 6-tap 1D directional bicubic + edge-gated unsharp mask |
| `ls1_detail.hlsl` | `Ls1` | Yes | `Subtype == 0`: 4x4 Catmull-Rom + 2-band detail; `!= 0`: bilinear + 1-band |
| `anime4k_restore.hlsl` | `Anime4k` | Yes | Sobel 3x3 gradient line thinning; `Subtype` 0..4 (`S`..`UL`) |
| `sgsr_mobile.hlsl` | `Sgsr` | Yes (decl only) | 4-tap edge-steepened bilinear + 2x2 unsharp |
| `xbr_pixel.hlsl` | `Xbr` | No | 6-tap diagonal pixel-art AA |

## 2. Motion & Frame Interpolation Shaders

### `motion_luma.hlsl` (`MotionParams` @ `b0`)
- **cbuffer `b0` (`MotionParams`, 32B):** `uint2 FrameSize`, `uint2 FlowSize`, `int SearchRadius`, `uint BlockRadius`, `uint PassMode`, `uint CoarseStride`.
- **SRV:** `t0` `PrevFrame`, `t1` `CurrFrame`. **UAV:** `u0` `LumaPair` (`float2`). **Sampler:** `s0` `LinearClamp`.
- **Dispatch:** `dispatch_motion_est` (`lib.rs:1688`, `search_radius >= 5`), 4x downsampled luma pair.

### `motion_est.hlsl` (`MotionParams` @ `b0`)
- **cbuffer `b0` (`MotionParams`, 32B):** same as `motion_luma.hlsl`.
- **SRV:** `t0` `PrevFrame`, `t1` `CurrFrame`, `t2` `CoarseMotion` (`PassMode == 1`), `t3` `LumaPair` (`PassMode == 0`).
- **UAV:** `u0` `MotionVectors` (`PassMode != 0`), `u1` `OcclusionMask` (`PassMode != 0`), `u2` `CoarseOutput` (`PassMode == 0`).
- **Sampler:** `s0` `LinearClamp`.
- **Notes:** Uses ~18.4 KB `groupshared` (`CurrentTile[4608]`, `WideSeeds[16]`, `GroupIntMv[8][8]`). `PassMode`: `0` = coarse pyramid, `1` = fine w/ pyramid seed, `2` = single-pass fine.

### `motion_smooth.hlsl` (`MotionParams` @ `b0`)
- **cbuffer `b0` (`MotionParams`, 32B):** `BlockRadius` declared as `int` (vs `uint` in `motion_luma`/`motion_est` and `u32` in Rust `MotionParams`).
- **SRV:** `t0` `RawMotion`, `t1` `RawOcclusion`, `t2` `PrevFrame`, `t3` `CurrFrame`.
- **UAV:** `u0` `OutMotion`, `u1` `OutOcclusion`. **Sampler:** `s0` `LinearClamp`.

### `frame_interp.hlsl` (`InterpParams` @ `b0`)
- **cbuffer `b0` (`InterpParams`, 16B, `lib.rs:1253`):** `uint2 FrameSize`, `float Alpha`, `float UiThreshold`.
- **SRV:** `t0` `PrevFrame`, `t1` `CurrFrame`, `t2` `MotionVectors`, `t3` `OcclusionMask`.
- **UAV:** `u0` `OutputFrame`. **Sampler:** `s0` `LinearClamp`.

## 3. Overlay Composite Shader

### `overlay_blend.hlsl` (`OverlayBlendParams` @ `b0`)
- **cbuffer `b0` (`OverlayBlendParams`, 48B, `lib.rs:611`):** `uint DstX, DstY, DstW, DstH, SrcW, SrcH`, `float SrcScaleX, SrcScaleY, SrcOffX, SrcOffY, HdrWhiteScale`, `uint _Pad`.
- **SRV:** `t0` `OverlayTex`. **UAV:** `u0` `BackBuffer`. **Sampler:** `s0` `LinearClamp`.

## 4. Findings / Potential Bugs

1. **`anime4k_restore.hlsl` dead `VrsFlag`:** Header comment states `VrsFlag != 0 skips heavy restoration on 2x2 coarse quads`, but `VrsFlag` is never referenced in `main()`.
2. **`overlay_blend.hlsl:50` `pow(max(straight, 0.0f), 2.2f)` in `cs_5_0`:** When `HdrWhiteScale > 1.0` and a channel of `straight` is `0.0`, D3D11 `pow(0, y)` compiles to `exp2(y * log2(0))` which can yield `NaN` on some drivers unless floored (e.g. `max(straight, 1e-6f)`).
3. **Negative-range clamp in `bicubic_cas.hlsl:84`, `nis_sharpen.hlsl:106`, `ls1_detail.hlsl:121`, `spatial_easu.hlsl:110`:** `clamp(..., minC * 0.95f, maxC * 1.05f)` assumes non-negative RGB; on negative scRGB HDR values, `minC * 0.95f > minC` and can invert `[min, max]` bounds.
4. **`motion_smooth.hlsl:7` signedness mismatch:** `int BlockRadius` vs `uint BlockRadius` in `motion_luma.hlsl` / `motion_est.hlsl` and `u32` in Rust `MotionParams` (layout-compatible, currently unused in `motion_smooth.hlsl`).
5. **No slot or cbuffer size mismatches** found against `crates/flowscale-gpu/src/lib.rs`; all dispatches match `[numthreads(8, 8, 1)]`.
