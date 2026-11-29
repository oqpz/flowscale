Analysis complete. Report written to [agy_30fps_report.md](file:///D:/flowscale/flowscale-hub/agy_30fps_report.md) (40 lines) using scripts [analyze_30fps.py](file:///D:/flowscale/flowscale-hub/analysis/analyze_30fps.py) and [deep_dive.py](file:///D:/flowscale/flowscale-hub/analysis/deep_dive.py).

### Key Takeaways
- **Hypothesis verdict:** **Confirmed for jumps and pacing drift; nuanced for long display stalls.**
  - **Jumps (`disp > 25 ms` or `cont > 25 ms`):** DXGI has 24 jumps (22 `cont > 25 ms`, 4 `disp > 25 ms`); **20/24 (83.3%)** occur within ±3 outputs of a PHANTOM/AFTER-SKIP capture (**23/24 = 95.8%** when also anchoring on `superseded > 0`).
  - **Content-vs-display mismatch (`> 2 ms`):** DXGI has **2,067** mismatches vs **6** in WGC. Only **52.2%** (1,080/2,067) sit within ±3 outputs of PHANTOM/AFTER-SKIP because 1 Hz PHANTOM bursts pull the pacer's smoothed `interval` down to a median of **15.4 ms** (~64.8 FPS output vs 60 FPS), causing downstream drift on REAL-NEW outputs.
  - **Periodicity:** **No ~3 s period** — DXGI PHANTOM (227 total, WGC: 0) and `superseded > 0` (198 events / 199 sum, WGC: 3) occur in **1.0 s periodic bursts** (~0.4 s active burst, ~0.6 s quiet gap).
  - **Timestamp quality (`captured - game present_end`):** DXGI REAL-NEW is tighter than WGC (p50 **1.75 ms** vs **5.73 ms**), whereas DXGI PHANTOM spans the full 33.3 ms game-frame period (p50 **18.10 ms**, max **33.17 ms**).

**Skipped / Remaining risk:** Only the 6 trials in `D:\flowscale-task4-evidence\p30-120022\` were analyzed; the root cause of the 1.0 s DXGI dirty-rect/re-acquisition trigger (e.g., taskbar clock or compositor repaint) was not traced in source code because `D:\flowscale\crates` was read-only/untouched.

