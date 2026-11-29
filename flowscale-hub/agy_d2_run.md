Critical review written to [d2-gemini-critique.md](file:///D:/flowscale/flowscale-hub/research/d2-gemini-critique.md) (40 lines, <= 70-line limit; no source files edited).

### Summary of Verdicts & Key Disagreements
- **Part 1 (Pyramid `s=4..32`): AGREE-WITH-CHANGES** — At `s=16/32`, studs with `P_min = 8–25 px` (`y=540–900`, `89%` of `slow-b100` MSE) average away and yaw-symmetric fog leaves `∂I/∂x ≈ 0`, while the static avatar (`v=0`) dominates horizontal structure. Needs 2D structure-tensor observability, coarse-level (`s=16`) anchor propagation from `y<540`, a `min |v|` tie-break for unanchored `U<0.25` cold/uniform cells, and a check that `fg_spikes` `16/32 px` pans don't regress.
- **Part 2 (Ambiguity `U`, medoid/affine, history): AGREE-WITH-CHANGES** — `5×5` affine windows (`40–80 px`) have no `U>=0.6` anchors inside `270 px` of uniformly aliased `y=540–810`; propagate at `s=16` instead, and edge-stop against `bg→av` bleed (`24–40%` on `b100` vs `0–1.2%` `av→bg`).
- **Part 3 (Dense 4px Gauss-Newton): AGREE-WITH-CHANGES** — Defer full 2-step GN (`+0.08–0.14 ms`); first unlock `SAD<0.025` subpixel and fix `motion_refine.hlsl` boundary selection (same-side taps + zero challenger).
- **Part 4 (Reverse validation & single-source synthesis): AGREE-WITH-CHANGES (split)** — Ship the anti-phase / consistent-MV guard early (before reverse pass) to kill `92.2%`-mixed-MV grey mush; fix D1's `U>0.65` blend veto bug (repeating studs have `U≈0` even with exact flow → use `(U>0.65 || highSupport) && patchAgreement`).
- **Part 5 (HUD `H+T*B` fitting): DISAGREE on bundling now** — Ship persistent-structure HUD protection + unwarped fallback first; only build `hud_layer.hlsl` if `ship.b100.hud < 27.5 dB` afterward.

### Recommended Order
1. Ambiguity `U` + fixed history transport + symmetric fp32 `CurrentTile` + `U`-weighted medoid + unlock subpixel (smallest high-gain step: expected `orbit_slow` `32.95 → >=37.5 dB`, `spikes.4` `31.42 → >=36.0 dB`).
2. Synthesis anti-phase guard & consistent-MV picker (keep late pin until estimation is fixed).
3. 4-level pyramid (`s=4..32`) + 2D observability + `s=16` coarse anchor propagation.
4. Boundary-aware `motion_refine` + guide reverse validation + retire generic late pin (`frame_interp.hlsl:566-567`).
5. Explicit HUD protection (+ conditional `H+T*B` fit only if `ship.b100.hud < 27.5 dB`).

Skipped: no builds, tests, or GPU runs (read-only design review). Remaining risk: unmeasured whether `fg_spikes` `16/32 px` has usable low-frequency structure at `s=16/32` or needs `s=8` fallback acquisition.

