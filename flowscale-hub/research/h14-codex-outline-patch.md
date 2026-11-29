# h14: C21 outline mask

- Two R32_UINT SRV/UAV textures, each Tx x Ty, where Tx = ceil(W/16) and
  Ty = ceil(H/16) in source pixels. Allocated with ComputePipeline; the
  host replaces the pipeline cache when source size changes.
- Classify: Prev/Curr t0/t1, FrameSize prefix of InterpParams b0,
  flags u0. Dispatch (Tx, Ty, 1), 16x16 threads per group.
- Reach: flags t0, mask u0. Dispatch (ceil(Tx/8), ceil(Ty/8), 1),
  8x8 threads per group. Flags and mask UAVs are unbound before SRV use.
- Interp: mask t6; UseOutlineMask at byte 20 of b0 (still 32 bytes).
  Interp dispatch is unchanged: (ceil(W/8), ceil(H/8), 1).
  At 1920x1080 the three grids are 120x68, 15x9 and 240x135.
  iGPU emulation repeats the new passes like the existing FG passes.
- On for positive UI threshold, interior alpha, and matching-size mip-0
  BGRA8/RGBA8 UNORM views. HDR, sRGB, size mismatches, and projection
  retain the old path. No cache between interpolations.
- Classification widens both tests by twice 0.025 luma for sampling error;
  see [D3D11 sampling precision](https://microsoft.github.io/DirectX-Specs/d3d/archive/D3D11_3_FunctionalSpec.htm#TextureSamplingPrecision).
  Outer tiles force both bits of the matching axis for clamp.
  Reach ORs each direction over self plus three tiles, then ANDs the four
  results. Hits still run C21 verbatim. Tint toggle and layer-front veto
  are untouched.

git apply --check --whitespace=error passed against the current tree.
CPU self-check covered tile reach, halo indices, and widened thresholds.
FXC, Clippy, GPU parity, and timing remain for Claude. In particular,
check the sampling margin on hardware and measure net cost on dense edges
and scroll-heavy input: the mask passes still run on eligible scroll frames.
