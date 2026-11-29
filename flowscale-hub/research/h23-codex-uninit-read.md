# h23: perf25 uninitialized reads

**Finding:** Two first-pair reads in global motion use textures with no initial data.
They can affect perf25, but source inspection does not establish that they caused the 0.09 dB delta.
`RecoverEndpoint` cannot execute in this run.

## Ranked reads

1. **Global model (`global_motion.model_uav`, `Model` at `u1`).** `global_motion.hlsl:830–847`
   reads `(4,0).x` and coefficients `(2,0)` and `(3,0)` before `resolve` writes them at 876–878.
   `lib.rs:1791` allocates [without initial data](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11device-createtexture2d) (314); the clear at 2129
   only runs on the non-pyramid path. Fresh radius 5 and 8 both take the pyramid path.
   A bogus active bit and usable coefficients can change the near-tie winner on the periodic floor.
   The first winner feeds fine motion at `motion_est.hlsl:672–689`. The second `resolve` also
   uses the first winner as its tie-break reference. Both modes share the bug, but radius 5
   uses coarse stride 3 vs. 2 at radius 8 and a different fine-search window (2033–2034).
2. **Previous smoothed motion (`motion_tex`, `PreviousMotion` at `t2`).** `lib.rs:2035–2041`
   correctly finds no history, but `2134–2145` binds `motion_srv` anyway and `2175–2176` always
   runs `plane_history`. Its `PreviousMotion.Load(int3(cell, 0))` at `global_motion.hlsl:729`
   reads in-bounds 120x67 storage before fine/smooth/coherence write it. The first history fit
   has a clear validity flag (`804–807`, `PassMode & 16u` is false); scan/refine discard that fit
   (`491–525`, `613`), making this less likely than #1. The second pair legitimately reads the
   first pair's completed field. The 100%-only refine guide is absent for both 25% modes.
3. **Candidate scratch (`PlaneCandidates[uint2(2, HIST_LAST)].w`, `u4`).** `PlaneFit:491`
   names this read before `plane_history` writes row 30. For the first nine starts the value
   has no consumer (`493–506`, `613`); later starts read the freshly written row. Move the
   read inside the scan/history-start branch if cleaning up the dead read; no clear needed.

## Projection and bindings

- 1920x1080 at 25% gives 120x67 motion and 120x134 projection (`lib.rs:1721–1763`).
  `frame_interp.hlsl:991` sits **inside** the three-band check at 936, so radius 5 only sets
  the flag; it cannot reach the endpoint load at 1009. Both radii use the two-band path.
- `lib.rs:2424–2442` clears every projection texel to `0xffffffff`, binds `u1`, dispatches
  with `UiThreshold=-1`, unbinds `u1` before binding `t4`, and restores `b0`. The writer bounds
  both destinations; readers 389 and 829 clamp cells and skip the sentinel. Packed sources
  fit 12 bits per axis. Fine/smooth/coherence write both outputs for every valid cell.
  An out-of-bounds [`Texture2D.Load`](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/dx-graphics-hlsl-to-load) returns zero, not adjacent allocation data.
- In exp47 `lib.rs:2467–2517`, the mask passes unbind `u0` and the final mask input `t0`;
  projection rebinds `t0–t3`, `s0`, `b0` and `u1`. Final interp sets `t4–t6`, `b0`, `u0`
  and clears `t0–t6`/`u0` after dispatch. No perf25-only inherited binding found.

## Minimal fix and check

`h23-zero-motion-history.patch` zeroes `motion_uav` and `model_uav` once at creation.
`fg_orbit.rs:342–376` adds the same CPU `out` with or without dumping. A dump cannot change
that sample after `Map`, but earlier dumps on the shared device can perturb later samples.
To confirm attribution, compare hashes of all four CPU outputs in main/exp47, with/without
the clears and dumps. Hash after the loop without extra GPU readbacks; isolate each clear
if both together remove the delta. No builds or GPU runs performed.
