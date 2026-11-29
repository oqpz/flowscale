# Task 4 frame generation benchmark

## DXGI repair on 17 November 2026

The new baseline reproduced the DXGI stall in four short 3-second-warmup, 8-second-measurement trials. DXGI submitted 17.00–20.50 FPS at 60/71 source FPS. Its median CPU time between render start and Flush was 27.924–33.005 ms. WGC submitted 119.62–141.50 FPS with 0.014–0.020 ms in that stage.

The DXGI capture producer passed a blocking timeout of up to 16 ms into `AcquireNextFrame` on the same D3D11 device used by rendering. The repair uses zero-timeout DXGI calls and waits outside the driver between attempts until the caller's original timeout expires. Duplication errors continue through the existing recovery path. This removes the measured blocking interaction while preserving nonblocking calls and bounded waits. The decision consultation scored the experiment 0.8881, evidence ID `gen-dec-1794938084-m446nI39aD8DBQahmS3a`.

All four corrected DXGI short trials submitted 119.88–142.00 FPS. Median render-stage CPU time fell to 0.012–0.014 ms. The four WGC controls submitted 120.00–142.00 FPS. These short runs used the app trace. The final matrix measures displayed frames separately through ETW.

The diagnostic DXGI runs captured exactly 480 source frames per eight-second window at 60 FPS, and 568 at 71 FPS. Each source interval had one interpolation. All reported candidate backends were DXGI for those trials.

### Final displayed-frame comparison

All 18 final trials passed source cadence, focus, actual-backend identity and ETW coverage validation. Each used a 10-second warmup and 30-second scored window. Values below are medians of three trials per case.

| Source FPS | Case | Submitted FPS | Displayed FPS | p50 interval | p95 interval | p99 interval | Gaps above 1.5× nominal interval |
|---:|---|---:|---:|---:|---:|---:|---:|
| 60 | Fixture only | 60.00 | 60.00 | 16.667 ms | 16.979 ms | 18.105 ms | 0 |
| 60 | Corrected DXGI 2× | 120.00 | 120.00 | 8.325 ms | 8.647 ms | 8.954 ms | 1 |
| 60 | WGC 2× | 120.00 | 119.57 | 8.300 ms | 9.164 ms | 9.527 ms | 13 |
| 71 | Fixture only | 71.00 | 71.00 | 14.083 ms | 16.606 ms | 17.086 ms | 0 |
| 71 | Corrected DXGI 2× | 142.00 | 142.00 | 7.024 ms | 7.387 ms | 7.864 ms | 1 |
| 71 | WGC 2× | 141.87 | 140.30 | 6.936 ms | 7.926 ms | 13.284 ms | 51 |

DXGI passed both throughput targets at both rates, at least 95% of ideal 2× and 95% of matched WGC. Its p99 intervals passed the limit of 125% of matched WGC. WGC displayed FPS increased slightly relative to the previous matrix. Relative to the earlier unmodified DXGI matrix below, displayed throughput increased from 12.33 to 120.00 FPS at 60 source FPS and from 18.47 to 142.00 FPS at 71 source FPS.

The collector closed its own ETW session successfully after all trials. Per-trial metadata, CSV and validated summaries are in `D:\flowscale-dxgi-fix-20261117\final`. The rebuilt workspace and measured candidate executables have matching SHA-256 `7B0B876A09375F34B6C3FDF964481F51785C109CDCA24A8C7B10B88EDB358F09`.

The regression checks zero-timeout behavior, timeout duration, eventual acquisition, immediate recovery-error propagation, and that every driver acquisition receives a zero timeout. Workspace check, strict Clippy and the workspace release build passed. Workspace tests reproduced `stage2_dark_pill_midpoint` as their only failing test, including the previously recorded 23.506% estimated-flow and 17.285% oracle-flow worst cases. The FG shaders have an outstanding translucent-HUD defect.

Lifecycle fixtures exercised minimize/restore, resize to 960 × 540, restore to native size, target closure and app shutdown. The corrected build resumed submissions after each transition and returned to DXGI at native size. A brief WGC fallback occurred around minimize/restore. The preserved original build also fell back to WGC in that test. The first lifecycle assertion requiring DXGI throughout transitions failed, and the repeat checked recovery to DXGI while retaining that fallback evidence. The performance matrix required DXGI throughout every scored DXGI trial.

The runner now supports short trials and checks actual capture backends to reject fallback. The collector waits for runner completion before closing its ETW session. Raw before/candidate/final evidence and the original source/executable backup are in `D:\flowscale-dxgi-fix-20261117`.

Real-game visuals, a separate Alt-Tab sequence, HDR, additional GPUs and Vulkan were outside this verification. Frame slicing and HUD quality require visual capture, and remain subject to the existing shader-test failure.

## Setup

The source is a standalone D3D11 fixture at 1920 × 1080 on a 144 Hz display. The system ran Windows 11 Pro build 26200 on an RTX 4060 Laptop GPU with driver 616.56. Four deterministic scenes repeat every 16 seconds. They include fast horizontal and diagonal pans, a thin moving foreground, a translucent HUD pill and icons, a crosshair, and a binary frame ID.

| Build | Version or SHA-256 |
|---|---|
| FlowScale release | `DE78DD5BC8DE12A0B1B0F29E772E53CE5BFCE91B81BEBD2A4606AC8570A429AB` |
| Lossless Scaling Steam build | 3.2.2.0, `CF02E1CAD47E220B6FA24D05689356D70173C86BE10E3E213E8E90E859C3A542` |
| PresentMon portable console | 2.6.0, GitHub release SHA-256 verified |

Each trial uses a 10-second warmup and a 30-second measurement window. The harness rotates the baseline, WGC, and DXGI cases over three rounds at 60 and 71 source FPS. FlowScale uses fixed 2×, 100% flow resolution, Balanced, default sync, native resolution, and SDR. Each FlowScale process reads a new `LOCALAPPDATA` directory. The harness rejects trials with focus loss or source submission cadence outside ±2% and retries once.

PresentMon measures presented and displayed frames through ETW. A displayed timestamp is the present QPC timestamp plus `MsUntilDisplayed`. The pilot found a median 0.0033 ms difference between the fixture’s Present start timestamp and its nearest ETW timestamp. Pacing percentiles are measured between successive displayed frames. The gap threshold is 1.5 times the nominal output interval, 12.50 ms at 120 FPS and 10.56 ms at 142 FPS. The baseline uses its own nominal source interval. [PresentMon console documentation](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md)

## Restarted run results

Sixteen of the 18 planned trials produced usable measurements. Values are medians of the per-trial metrics. All accepted trials met the configured source submission rate.

| Source FPS | Case | Trials | Submitted FPS | Displayed FPS | p50 interval | p95 interval | p99 interval |
|---:|---|---:|---:|---:|---:|---:|---:|
| 60 | Fixture only | 2 | 60.00 | 60.00 | 16.660 ms | 17.027 ms | 17.890 ms |
| 60 | FlowScale WGC 2× | 3 | 119.83 | 118.67 | 8.308 ms | 9.273 ms | 10.183 ms |
| 60 | FlowScale DXGI 2× | 3 | 17.47 | 12.33 | 50.045 ms | 116.151 ms | 169.371 ms |
| 71 | Fixture only | 3 | 71.00 | 71.00 | 14.081 ms | 16.580 ms | 17.427 ms |
| 71 | FlowScale WGC 2× | 2 | 141.89 | 139.60 | 6.941 ms | 7.986 ms | 13.776 ms |
| 71 | FlowScale DXGI 2× | 3 | 19.57 | 18.47 | 42.537 ms | 103.861 ms | 161.303 ms |

The two valid 71 FPS WGC trials displayed 139.50 and 139.70 FPS. Their median was 71 gaps above 10.56 ms per 30-second trial. DXGI output was slower than the fixture alone in all six trials.

The first 60 FPS baseline lost focus on both attempts. The first 60 FPS WGC trial recovered on retry. PresentMon ended 8.85 seconds before the last 71 FPS WGC score window ended. The revised analyzer verifies ETW coverage against the fixture PID and excludes unaddressed `Other` rows with swap chain `0x0`. Each accepted WGC trial had one addressed DXGI output swap chain. [PresentMon event defaults](https://github.com/GameTechDev/PresentMon/blob/main/PresentData/PresentMonTraceConsumer.cpp)

Raw data and the reprocessed results are in `D:\flowscale-task4-evidence\restart-20261117-172857`. The validated per-trial summary is `matrix-results-validated.jsonl`.

## ETW calibration

The elevated PresentMon pilot measured 60.00 submissions and 60.00 displayed frames per second across nine seconds of the fixture alone. The p50, p95, and p99 displayed intervals were 16.665, 17.009, and 17.908 ms. All 540 displayed frames used hardware independent flip. No intervals exceeded 25 ms.

## Separate FlowScale WGC trace

At 71.000 source FPS, the fixed 2× WGC pilot recorded 4,241 successful submissions over 30 seconds (141.37 per second), including 2,121 interpolated frames. All 4,241 frame-latency waits signaled, and the expired-slot counter did not increase. Present started a median 0.0002 ms after its scheduled deadline, with a p99 of 0.0009 ms and a maximum of 0.1388 ms. Intervals between successful submissions were 6.930 ms at p50, 7.835 ms at p95, and 8.253 ms at p99. These are app trace measurements from a separate run.

## Lossless Scaling and visual verification

The installed Lossless Scaling 3.2.2.0 resolves its `Settings.xml` path with `Environment.GetFolderPath(LocalApplicationData)`. A child with a temporary `LOCALAPPDATA` variable still resolved the active Windows profile’s Local AppData folder via that API. Lossless Scaling needs a separate signed-in Windows profile before this comparison can run under the settings-isolation requirement. Its Steam installation and settings were left alone.

The synthetic scene makes HUD shredding, object slicing, and frame strips easy to look for. A matched frame-by-frame recording of the final overlays is required to measure those artifacts. ETW alone provides pacing and display events.

## Reproduce

- Fixture and tools live in `D:\flowscale\flowscale-hub\task4-benchmark`. Build `fixture.cpp` from an x64 Visual Studio Developer Command Prompt with `cl /std:c++17 /O2 /W4 /WX fixture.cpp /Fe:fg-fixture.exe /link d3d11.lib d3dcompiler.lib dxgi.lib user32.lib winmm.lib`.
- Run a timed elevated PresentMon capture with `--qpc_time --no_console_stats --process_name fg-fixture.exe --process_name flowscale.exe --output_file matrix-etw.csv`. In the regular Windows session, immediately start `python run.py <fg-fixture.exe> <flowscale.exe> <new-trial-directory>`. The measured matrix runs without `--trace`. Use `--pilot --trace` for the separate WGC diagnostic.
- Run `python summarize.py <trial-directory> <matrix-etw.csv>`. It uses the recorded PIDs to check ETW coverage and rejects cases with no attributable output swap chain or competing addressed swap chains.
- Raw logs and CSVs are in `D:\flowscale-task4-evidence`.
