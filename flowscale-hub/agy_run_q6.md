agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-neon-medium --dangerously-skip-permi ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `loop.ps1 -Quick` (running in the background) and loaded [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json). Waiting for it to finish before running `fg_real` and writing the report.
Completed both benchmark runs and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (17 lines).

- **Loop verdict**: `PASS vs baseline` — [20261122-123755.json](file:///D:/flowscale/flowscale-hub/bench/20261122-123755.json) vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)
- **`gpu_ms`**: `1.723` vs `1.726` (`-0.003`)
- **`psnr`**: exact match across all 5 cases (`scene` 24.92, `hud_box` 99, `hud_panel` 22.93, `crosshair` 23.59, `hud_slight` 32.4)
- **`fg_real` vs ref**: `b100` `37.61` (+0.37), `b50` `37.13` (+0.01), `b25` `36.65` (+0.21), `perf25` `36.75` (+0.21), `low25` `35.01` (+0.00), `crossfade` `33.63` (+0.00), `repeat` `30.98`
- **Skipped / remaining risk**: Foreground `task4` pacing tests and `jitter` were skipped by `-Quick` (and `jitter` is not present in `baseline.json`). No source files were modified.

