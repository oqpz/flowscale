agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background (`task-2`). Waiting for it to finish before running `fg_real`.
Completed the benchmark run and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (20 lines).

### Summary
- **Loop verdict**: `REGRESSION:` (`  step failed: test`, exit code `1`) — JSON at [20261122-051051.json](file:///D:/flowscale/flowscale-hub/bench/20261122-051051.json)
- **Test failure**: `stage2_tests::low_end_single_pass_matches_balanced_within_radius` in `-p flowscale-gpu --lib` ([test.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-051051/test.log#L231-L243)); last 15 lines of [test.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-051051/test.log#L314-L328) are included in the report.
- **Metrics vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)**:
  - `gpu_ms`: `1.727` vs `1.702`
  - `psnr`: `scene 24.92` (`24.92`), `hud_box 99` (`99`), `hud_panel 22.93` (`22.93`), `crosshair 23.59` (`23.59`), `hud_slight 32.4` (`32.4`)
  - `task4` / `jitter`: skipped due to `-Quick` (`jitter` is not present in `baseline.json`).
- **`fg_real` vs reference**: `repeat 30.98`, `crossfade 33.63` (ref `33.63`), `b100 37.61` (ref `37.24`), `b50 37.13` (ref `37.12`), `b25 36.65` (ref `36.44`), `perf25 36.75` (ref `36.54`), `low25 35.01` (ref `35.01`).

