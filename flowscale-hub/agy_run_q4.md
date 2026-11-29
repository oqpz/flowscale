agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background. Waiting for it to complete before running `fg_real` and writing [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
Completed both benchmark runs and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (19 lines). No source files were modified.

- **`loop.ps1 -Quick`**: Exited `0` with verdict `PASS vs baseline` and wrote [20261122-042909.json](file:///D:/flowscale/flowscale-hub/bench/20261122-042909.json).
  - `gpu_ms`: `1.702` vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json) `1.703`
  - `psnr`: `scene` `24.92`, `hud_box` `99`, `hud_panel` `22.93`, `crosshair` `23.59`, `hud_slight` `32.4` (identical to baseline)
  - `task4` and `jitter`: skipped because `-Quick` skips the `if (-not $Quick)` block in [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1#L49-L80) (and `baseline.json` has no `jitter` block; baseline `task4` values are included in the report).
- **`cargo run --release --bin fg_real`**: Exited `0`:
  - `repeat` `30.98`, `crossfade` `33.63` (ref `33.63`), `b100` `37.24` (ref `37.24`), `b50` `37.13` (ref `37.12`), `b25` `36.65` (ref `36.44`), `perf25` `36.75` (ref `36.54`), `low25` `35.01` (ref `35.01`).

**Skipped / remaining**: `task4` pacing and `jitter` runs were skipped by `-Quick`.

