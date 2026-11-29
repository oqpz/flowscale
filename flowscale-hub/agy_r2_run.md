agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:25 char:15
+ ...   $prompt | agy --model $(if ($env:FLOWSCALE_AGY_MODEL) { $env:FLOWSC ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Running the full Q1–Q4 metrics script across all 6 orbitdump cases (`slow`/`medium`/`fast` × `b100`/`perf25`). I'll analyze the results and generate the 3 `slow-b100` crops once it completes.
Running the deep-dive analysis script (`orbit_deep_dive.py`) to test world-space stud lattice aliasing, the vertical failure cliff at `y=540..900`, grey-mush mechanics, and clean avatar halo bleed direction. I'll proceed to generating the 3 `slow-b100` crops and writing the final report once it finishes.
Completed the computer-vision analysis of `D:\flowscale-ab\orbitdump\{slow,medium,fast}-{b100,perf25}` with zero edits under `D:\flowscale\crates`.

### Deliverables
- **Report (62 lines, ≤ 80):** [r2-gemini-orbit.md](file:///D:/flowscale/flowscale-hub/research/r2-gemini-orbit.md)
- **3 `slow-b100` visual crops (`truth | out | |out-truth|x4 | (a+b)/2`):**
  - [r2-slow-b100-worst-outer.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-worst-outer.png) (`320,672`, 256×256, `r ≥ 0.70`, `27.2` vs `34.0 dB` crossfade)
  - [r2-slow-b100-worst-ctr-mush.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-worst-ctr-mush.png) (`512,640`, 256×256, `r < 0.55`, 19.8% grey-mush blocks, `26.7` vs `34.8 dB` crossfade)
  - [r2-slow-b100-avatar-halo.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-avatar-halo.png) (`816,408`, 288×340, `33.2` vs `31.2 dB` crossfade)
- **Analysis scripts:** [orbit_metrics.py](file:///D:/flowscale/flowscale-hub/analysis/orbit_metrics.py), [orbit_deep_dive.py](file:///D:/flowscale/flowscale-hub/analysis/orbit_deep_dive.py), [orbit_verify_and_crops.py](file:///D:/flowscale/flowscale-hub/analysis/orbit_verify_and_crops.py)

### Key Findings Summary
1. **Hypothesis verdict:** **Confirmed for wrong-period aliasing; contradicted for zero vectors.** Unprojecting `mv − true` into world space proves **84.7%** of `slow-b100` `err > 5 px` ground cells (**89.9%** in `y = 540–810`, **71.2%** on the immediate ±1-stud ring; random baseline `25.1%`) land dead-on a periodic stud-lattice shift (`(±0.5,±0.5)`, `(±1,0)`, `(0,±1)` world units). Meanwhile, near-zero vectors on textured ground are only **0.8%** (`0.1%` of MSE); `mv ~ 0` occurs almost exclusively in flat `fog/sky` (`95.4–98.1%`, `0.0%` MSE).
2. **Perspective cliff at `y = 540`:** Perspective shrinks the identical-tile lattice period from **73.4 px** (`y = 100`) to **26.6 px** (`y = 500`), **15.8 px** (`y = 650`), and **7.6 px** (`y = 800`). Fixed `11–15 px` only captures the `y ≈ 700–830` slice (`4.4%` overall), while **89.0% of total `slow-b100` MSE** concentrates in `y = 540–900` once the period drops below ~25 px into the search window.
3. **Synthesis vs. vectors:** When local vectors are right (`≤ 1 px`, `45.4%` of frame), `slow-b100` hits **47.2 dB** (**49.9 dB** when 3×3 neighbors agree), contributing only **1.9%** of MSE. Wrong vectors (`> 1 px`, `36.5%` of frame) drop to **29.3 dB** (vs **38.2 dB** crossfade) and cause **93.7% of total MSE**.
4. **Grey mush is anti-phase warp cancellation, not crossfade fallback:** In `slow-b100` contrast-loss blocks (`5.6%` of textured ground), **92.4%** have `err > 2 px`, **92.2%** have mixed 3×3 neighbors, **0.0%** are zero vectors, and `out` (`std 5.10`) is flatter than `(a+b)/2` (`std 7.05`, `RMSE(out, mix) = 8.87` vs `RMSE(mix, truth) = 3.54`) because `warp_a` and `warp_b` (`std 7.4`) average out-of-phase.
5. **Avatar halo:** On `b100`, **background vectors bleed into the static avatar edge** (`24.4%–39.5%` with `|mv| > 1 px` vs `4.8%–8.1%` on `perf25`), while **avatar zero vectors do not bleed out** (`0.0%–1.2%` when `|true| ≥ 1.5 px`). Static torso/head edges are clean (`43.7 dB`); visible halo error is concentrated in swinging-arm edges (`0–4 px`, `28.3 dB`).

**Implied fix:** Add periodic-ambiguity tie-breaking (prefer minimum displacement / spatially smooth neighbor when multiple cost minima tie), stronger cross-cell spatial regularization/median filtering (explaining why coarser `perf25` beats `b100` by `+0.9 dB` on slow), and confidence-gated fallback when `|warp_a − warp_b|` or 3×3 MV variance spikes.

**Skipped / remaining risk:** Analysis was run on the dumped `f = 10` frame pair per case (matching benchmark PSNRs within ~0.4 dB); multi-frame temporal feedback across consecutive frames (`f = 1..N`) was not present in the dump and could amplify or propagate wrong-period locks if FlowScale uses temporal MV priors.

