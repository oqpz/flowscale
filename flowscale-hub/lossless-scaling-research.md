# Lossless Scaling 3.2.2.0 frame-generation research

## Scope and reproducibility

Task 1 examined the installed Steam build at `D:\SteamLibrary\steamapps\common\Lossless Scaling`. ILSpy 11.1 mapped the managed boundary. Ghidra 12.1.4 decompiled 13 requested native addresses, including an interior address in the WGC consumer. REA 6.9.0 independently queried the pacing helper through its Ghidra provider. PE metadata and independent x64 decoding checked the important branches and callsites against the file bytes. The earlier scratch disassembly report was used as an index of leads. Findings below refer to relative virtual addresses in `Lossless.dll`, whose preferred image base is `0x180000000`. The Ghidra project and full tool output are in the local temp directory `flowscale-lsfg-research`.

| Version 3.2.2.0 file | SHA-256 |
| --- | --- |
| `LosslessScaling.exe` | `CF02E1CAD47E220B6FA24D05689356D70173C86BE10E3E213E8E90E859C3A542` |
| `LosslessScaling.dll` | `E4EA2DBB1371EA1920D73C87202F19B6F095EF6F521A8A7A139D19F34F1FE866` |
| `Lossless.dll` | `626B196D799606CD4250B7B29E04228692AB70CF56A5D1BBB56D748C8219F0EB` |

The managed profile apply path calls `Core.ApplySettings` with the FG mode, multiplier, target, flow scale, capture API, queue target, sync mode and maximum latency. The native export is at `0x2be80`. The PE has 11 exports and 705 exception-directory function records. These records help locate functions and can omit leaf functions or split a function across multiple ranges. Confidence is **high** for the boundary.

## 1. Capture handoff and queue pressure

**Evidence.** The WGC producer at `0x33790` locks queue state, takes or reclaims a slot, copies the cropped texture, enqueues it and signals the ready event at `0x33b09`. The consumer at `0x33c30` removes the oldest ready slot. Its branch at `0x33d7f–0x33d96` shortens that slot's delta by a configured fraction when ready depth exceeds the target. A later comparison within the same function resets the delta history when the sample and stored average diverge beyond the configured multiplier. The DXGI path has a separate producer at `0xd080` and consumer at `0xdd80`. Calls at `0xd618` and `0xd625` have the keyed-mutex shape of acquire with key 1 and a finite timeout, then release with key 0. Confidence is **high** for WGC ordering and delta handling, **medium** for the DXGI interface attribution from the indirect calls.

**FlowScale.** `CaptureProducer::poll_latest` consumes the latest mailbox frame. `should_skip_fg_for_gap` and the capture tracker respond to supersession. Fixed WGC FG already applies a queue-draining pressure term when configured. The material difference is which frames reach interpolation and which timing sample survives supersession. See [capture gap logic](../crates/flowscale-core/src/lib.rs#L1171) and [mailbox](../crates/flowscale-core/src/lib.rs#L1756).

**Task 2 spec.** Replay identical timestamped captures through the existing mailbox and a bounded ordered candidate that keeps only the newest useful adjacent pair and expires aged slots. Preserve source timestamps. Apply any pressure adjustment to pacing only. Test bursts, duplicate desktop updates, gaps, resize and capture restart. Compare eligible pairs, expired output slots, source age p95 and displayed cadence when available. Adopt the candidate only if it reduces the cadence error without increasing p95 source age by more than one source interval.

## 2. Fractional output phase and real endpoints

**Evidence.** At `0x15820–0x1598a`, the render loop advances fractional phase by the fixed or adaptive step, passes the requested phase and endpoint tolerance to `0x21940`, and carries the residual into the next capture interval. A slow-source branch resets phase and sets the step to one. At `0x2196a–0x219ae`, the dispatcher selects one of two endpoint textures for phase at or below tolerance and at or above `1 − tolerance`. Interior phases enter the compute path. Confidence is **high**.

**FlowScale.** `InterpolationScheduler::plan_interval` snaps phases near the current endpoint. The interpolation shader has exact endpoint exits at zero and one. Trace which planned steps represent a source frame, which are synthetic, and which actually submit. See [scheduler](../crates/flowscale-config/src/pacer.rs#L306) and [interpolation](../crates/flowscale-gpu/shaders/frame_interp.hlsl).

**Task 2 spec.** Test endpoint identity on both sides of the configured tolerance for fixed 2× and 2.5× and adaptive 144 Hz. Assert byte-exact copied endpoints, no interpolation dispatch for an endpoint step, and continuous monotonic source/output IDs without duplicate real frames. Verify phase reset after a capture gap and verify an interval either side of the slow-source threshold. Keep current scheduling until a trace demonstrates a real mismatch.

## 3. Temporal resources, HUD and occlusion

**Evidence.** `0x21940` binds several SRV/UAV/constant-buffer sets and dispatches multiple compute stages. Several bindings index auxiliary banks modulo three, alongside the two endpoint textures. Native UI-detection settings have string references at `0x112fa`, `0x113bb`, `0x114dc` and `0x115a1`. The shader setup at `0x1fe10` contains a sequence of resource-loader calls. A header scan found 202 structurally valid compute DXBC containers across the whole DLL. That count covers the full library. Confidence is **high** for the bindings and resource structure, **medium** for the semantic roles of auxiliary banks. The shader arithmetic, per-variant pass counts, HUD mask lifetime and occlusion model remain unverified. The earlier claim of exactly 48 shaders loaded by one routine was not established by the inspected direct calls.

**FlowScale.** The existing interpolation kernel combines motion warps, visibility fallback, stationary-boundary samples and a chroma guard. The 0.45-opacity diagonal fixture still reports **23.506%** of pixels above the error threshold, with **17.285%** even under oracle motion and confidence. This makes reconstruction with good motion a useful first isolation test. See [interpolation](../crates/flowscale-gpu/shaders/frame_interp.hlsl) and [Stage 2 results](.sol_stage2_summary.md).

**Task 2 spec.** Prototype a persistent screen-space confidence mask as an independent FlowScale algorithm. Gate updates on corroborated stationary structure and invalidate history on scene cut, resize, focus discontinuity, or capture restart. Run oracle flow first, then estimated flow, across the existing three opacities and pan directions. Retain the <1% error target, the moving-object negative control, and the recorded CS2 guard of fewer than 150 missing tint pixels and 300 spill pixels. This candidate tests whether temporal support helps FlowScale. Static inspection has not established that LSFG uses the same mask.

## 4. Presentation and backpressure

**Evidence.** Swapchain setup at `0x12770` uses the HWND path, flip discard, a buffer count derived from the latency setting, and conditional tearing flags. The render loop calls the timer/QPC pacing helper at `0x15911`, then the swapchain Present slot at `0x15923`. The helper at `0x14b80` waits coarsely, spins to a QPC threshold and stores its last pacing checkpoint before returning to the caller. That checkpoint precedes Present and is separate from any displayed-frame timestamp. REA recorded the helper's four indirect callsites in evidence `ev_6e6a65f179c9d0c954f8f2acfbb804d6327d94ea4381db7fbd349d431eefd313`. Confidence is **high** for call order and descriptor shape. The branches actually selected by a live game, compositor promotion and scanout timing remain unverified.

**FlowScale.** `prepare_output` schedules on an absolute timeline and waits on a swapchain latency object. The render loop distinguishes accepted and occluded presents, and the timeline drops deadlines that would cause short catch-up gaps. The earlier DXGI fixture had many expired deadlines with zero wait timeouts or occlusion reports, so the first investigation should trace capture age and scheduling pressure. See [output preparation](../crates/flowscale-core/src/lib.rs#L1227), [timeline](../crates/flowscale-config/src/pacer.rs#L378) and [swapchain](../crates/flowscale-gpu/src/lib.rs#L492).

**Task 2 spec.** Instrument capture ID and timestamp, pair IDs, target deadline, wait result, submission start/end, and drop reason in the same clock domain. Reproduce 71 FPS into 144 Hz on a foreground source and feed the same scripted stalls and bursts through both pacing policies. Require monotonic IDs, no short catch-up pulse and explicit accounting for expired or superseded output. Preserve FlowScale's swapchain flags until a trace associates a specific flag or wait policy with a reproduced defect. Task 4 should compare displayed cadence separately from submission FPS.

## Handoff

Start Task 2 with the capture/pacing trace and the oracle-flow HUD fixture. They isolate the two remaining problem classes with existing tests. This was static research. Runtime comparison, scanout tearing, exact LSFG shader semantics, the JSON config screen and resource optimization remain outside Task 1. The Steam files and FlowScale source were left intact.
