agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `D:\flowscale\flowscale-hub\loop.ps1` in the background (`task-2`). Waiting for it to finish before running `fg_real` and writing the report.
Completed both benchmark runs without editing any source files and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (20 lines).

### Summary
- **`loop.ps1` verdict:** `REGRESSION:` ([20261122-014916.json](file:///D:/flowscale/flowscale-hub/bench/20261122-014916.json) vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json))
  - `step failed: task4-71-dxgi`
  - `step failed: task4-71-wgc`
  - `step failed: task4-60-dxgi`
  - `step failed: task4-60-wgc`
  - `gpu_ms 1.548 -> 1.67`
- **Other `loop.ps1` metrics vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json):**
  - `psnr`: `scene` `22.77` (`19.23`), `hud_box` `99` (`74.28`), `hud_panel` `22.94` (`22.57`), `crosshair` `23.01` (`19.42`), `hud_slight` `32.4` (`31.75`)
  - `task4` & `jitter`: failed (`fixture did not receive foreground focus` in [fixture.err](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-014916/task4/71-dxgi-1/fixture.err), [task4.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-014916/task4.log), [jitter.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-014916/jitter.log))
- **`fg_real` vs pre-change reference:**
  - `repeat` `30.98`, `crossfade` `33.63` (ref `33.63`), `b100` `37.24` (ref `37.24`), `b50` `37.13` (ref `37.12`), `b25` `36.65` (ref `36.44`), `perf25` `36.75` (ref `36.54`), `low25` `35.01` (ref `35.01`)

