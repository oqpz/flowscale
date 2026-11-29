agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Launched `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 -Quick` (`task-2`) and read [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json). Waiting for the benchmark loop to complete before running `fg_real` and writing [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
Completed both benchmark runs without editing any source files and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (18 lines).

- **`loop.ps1 -Quick` verdict:** `PASS vs baseline` (`fail: []`), saved to [20261122-065533.json](file:///D:/flowscale/flowscale-hub/bench/20261122-065533.json)
- **`gpu_ms` vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json):** `1.726` vs `1.702`
- **`psnr` vs baseline:** `scene` `24.92` vs `24.92`, `hud_box` `99` vs `99`, `hud_panel` `22.93` vs `22.93`, `crosshair` `23.59` vs `23.59`, `hud_slight` `32.4` vs `32.4`
- **`task4` & `jitter`:** skipped by `-Quick` (and `jitter` is absent from [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json))
- **`fg_real` vs pre-change reference:** `repeat` `30.98`, `crossfade` `33.63` vs `33.63`, `b100` `37.61` vs `37.24`, `b50` `37.13` vs `37.12`, `b25` `36.65` vs `36.44`, `perf25` `36.75` vs `36.54`, `low25` `35.01` vs `35.01`

**Skipped / remaining:** `task4` and `jitter` foreground pacing benchmarks were skipped per `-Quick` (and `stage2_dark_pill_midpoint` is excluded inside [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1)).

