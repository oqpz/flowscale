# h22: conservative C21 outline mask

## What the reported delta isolates

The saved A/B was not mask-only. The fgbench metadata and source SHA-256
prefixes agree: 210630 (exp45) is 5C7E5FD9C560; 221343 (main/current) is
43C50F2B2DE7. Exp45 also used an intermediate C22 tint-toggle shader.

Exp45 averages all four shape taps for weak.y; current main trims the
strongest tap in each frame. For tap magnitudes [0.32, 0, 0, 0], weak.y is
0.08 vs 0, crossing flatToggle's 0.06 cutoff. Exp45 also vetoes flatToggle
using flow coherence and a 0.3 color gap; main uses a 0.5 gap without that
coherence gate. Those differences can select or bypass an in-place
crossfade that returns before StaticOutline. The two orbit reports do not
establish a mask false negative or identify the changed pixels.

## What the patch changes

The rebase preserves current tint code and C21's exact gate, leg search,
axis search and blend. Only a proven-zero outline can be skipped. A
positive result requires all four axial edges, even when a leg is required.
Each arrival is within 48 source pixels (three 16-pixel tiles); both
direction bits on the corresponding frame borders cover partial clamp
steps. Neither quarter-resolution flow nor odd sizes change that reach.

h14 could compare the wrong mip on a resource with a dynamic LOD clamp:
Load at mip zero can return zero while SampleLevel selects a coarser mip.
h22 bypasses the mask there. The UNORM8 bound is 0.03 luma per sample,
with a 4096-texel cap per axis: budget 0.006 texel per axis for coordinate
math and snapping, plus four UNORM8 steps for filtering. Two samples differ
by twice that bound. See [D3D11 sampling and LOD](https://microsoft.github.io/DirectX-Specs/d3d/archive/D3D11_3_FunctionalSpec.htm#TextureSamplingPrecision).

Patch application and CPU geometry/threshold checks passed (1,587,312
axial steps, including tiny, odd and partial-tile extents). No FXC, Clippy,
GPU parity or timing run. A mask-on/off byte comparison on the same current
shader is needed to attribute any remaining delta and certify bit parity.
