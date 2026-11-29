agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Launched `D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background and waiting for it to finish before running `fg_real` and writing the report.
Completed both runs without editing any source files and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (20 lines).

- **Loop verdict:** `PASS vs baseline` (`fail: []`) — [20261122-035156.json](file:///D:/flowscale/flowscale-hub/bench/20261122-035156.json) vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)
- **`gpu_ms`:** `1.703` vs `1.674` (`+0.029`)
- **`psnr`:** `scene` `24.92` vs `22.83` (`+2.09`), `hud_box` `99` vs `99` (`0`), `hud_panel` `22.93` vs `22.98` (`-0.05`), `crosshair` `23.59` vs `23.03` (`+0.56`), `hud_slight` `32.4` vs `32.4` (`0`)
- **`fg_real`:** `repeat` `30.98`, `crossfade` `33.63` vs `33.63`, `b100` `37.24` vs `37.24`, `b50` `37.13` vs `37.12` (`+0.01`), `b25` `36.65` vs `36.44` (`+0.21`), `perf25` `36.75` vs `36.54` (`+0.21`), `low25` `35.01` vs `35.01`

**Skipped / remaining risk:** `-Quick` skipped `task4` and `jitter` (and [loop.ps1](file:///D:/flowscale/flowscale-hub/loop.ps1) always skips `stage2_dark_pill_midpoint`), so foreground pacing and jitter behavior remain untested in this run.

