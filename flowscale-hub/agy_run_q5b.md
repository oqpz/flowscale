agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background and loaded [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json). Waiting for the loop run to finish before running `fg_real` and writing the report.
Completed both benchmark runs without editing any source files and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (13 lines).

### Summary
- **Loop (`loop.ps1 -Quick`)**: `PASS vs baseline` (exit code 0) -> [20261122-055756.json](file:///D:/flowscale/flowscale-hub/bench/20261122-055756.json) vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)
  - `gpu_ms`: `1.752` vs `1.702` (`+0.050`, `+2.94%`)
  - `psnr`: `scene` `24.92`, `hud_box` `99`, `hud_panel` `22.93`, `crosshair` `23.59`, `hud_slight` `32.4` (all unchanged vs baseline)
  - `task4` & `jitter`: skipped because `-Quick` was passed (`baseline.json` has `task4` for `71-dxgi`, `71-wgc`, `60-dxgi`, `60-wgc` and no `jitter` block).
- **`fg_real` (`cargo run --release --bin fg_real`)**:
  - `b100`: `37.61` vs `37.24` (`+0.37`)
  - `b50`: `37.13` vs `37.12` (`+0.01`)
  - `b25`: `36.65` vs `36.44` (`+0.21`)
  - `perf25`: `36.75` vs `36.54` (`+0.21`)
  - `low25`: `35.01` vs `35.01` (`0.00`)
  - `crossfade`: `33.63` vs `33.63` (`0.00`)
  - `repeat`: `30.98` (no pre-change reference)
- **Skipped / remaining risk**: Foreground `task4` pacing and `jitter` runs were skipped by `-Quick` (per [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1#L49-L80)) and remain unverified in this run; `test` inside `loop.ps1` also skips `stage2_dark_pill_midpoint` as configured in the script.

