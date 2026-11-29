agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background. Waiting for it to complete before running `fg_real` and writing [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
Completed both test runs without modifying any source files and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).

- **Loop verdict:** `PASS vs baseline` ([20261122-025737.json](file:///D:/flowscale/flowscale-hub/bench/20261122-025737.json) vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json))
- **`gpu_ms`:** `1.674` vs `1.67`
- **`psnr`:** `scene` `22.83` (`22.77`), `hud_box` `99` (`99`), `hud_panel` `22.98` (`22.94`), `crosshair` `23.03` (`23.01`), `hud_slight` `32.4` (`32.4`)
- **`fg_real`:** `b100` `37.24` (`37.24`), `b50` `37.13` (`37.12`), `b25` `36.65` (`36.44`), `perf25` `36.75` (`36.54`), `low25` `35.01` (`35.01`), `crossfade` `33.63` (`33.63`), `repeat` `30.98` (no reference)

**Skipped / remaining risk:**
- `task4` and `jitter` pacing suites were skipped because [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1) ran with `-Quick` (`jitter` is also absent in [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)).
- [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1) skips the pre-existing `stage2_dark_pill_midpoint` test in `cargo test`.
- Foreground frame-pacing regressions are unverified until the full `task4` / `jitter` run completes.

