# Task 2 frame-generation results

## Changes

- Set `FLOWSCALE_OUTPUT_TRACE` to an output path to append a QPC-clock trace. The trace records source and pair identifiers, gaps, queue supersession, deadlines, latency wait results, render-stage boundaries, and Present outcomes. The existing frametime CSV format remains compatible.
- Added an endpoint-tolerance and fractional-phase regression for fixed 2.5× and adaptive 144 Hz, including slow-source passthrough and phase reset. Existing tests cover fixed 2×.

## Findings

- In the initial synthetic-window trace, the two DXGI sessions submitted 3 and 15 outputs and recorded 32 and 161 expired slots. All 18 latency waits signaled. Present started up to 367.5 ms and 328.1 ms after the requested deadlines, respectively. Capture supersession followed the long delays. These observations do not establish pair loss as the cause. The mailbox and swapchain policy remain unchanged.
- The 71 FPS WGC target lacked foreground focus and produced no submissions. Repeating with finer stage timestamps also produced no submissions in the three test cases. The first trace still establishes lateness before Present, and the specific source of that delay remains open. Displayed frame intervals were unavailable.
- The production translucent-pill gate reproduced the known worst case of 23.506% large-error pixels with estimated flow and 17.285% with oracle flow. In a separate three-pair hardware replay using identical inputs for each candidate, the worst case started at 23.662% estimated and 17.393% oracle. The best boundary-history variant reached 23.535% estimated and 17.393% oracle. Static-pin and combined history did not improve that oracle result. The small estimated-flow change did not justify persistent GPU state. The shader candidate was discarded and the existing under-1% gate remains active.

The OpenRouter decision consultation used the measured baseline above, with CUDA disabled. Evidence ID `gen-dec-1794855641-n7QBM3gV8a6C1wH6lGUI`.

## Verification and rollback

- The isolated workspace check, strict Clippy and release build passed. Workspace and release GPU suites reproduced the existing translucent-pill failure as their only failure. The translation and workgroup-phase tests passed. The recorded CS2/Roblox replay passed, with 86 missing tint pixels and 266 spill pixels on the CS2 fixture. The 1080p median was 1.641 ms against a 1.80 ms budget.
- After checking the original hashes, only the trace and endpoint test were brought into the main workspace. Workspace check, strict Clippy, all 32 config tests, all 31 core tests and the release rebuild passed. Windows initially denied removal of the old executable. Moving it into the backup allowed the normal release build to complete.
- The rebuilt `D:\flowscale\target\release\flowscale.exe` has SHA-256 `85DE6AA46D3BB9F636B6F46E1A8918211824DF81D3A34445A3C1DC7862E8D724`. Graphify and the Obsidian vault were refreshed.
- Original source and release executable hashes are recorded in `D:\flowscale-task2-backup-20261116-205836\manifest.json`. That backup also contains the initial DXGI trace and the HUD experiment inputs and results.
