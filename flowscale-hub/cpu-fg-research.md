# CPU frame generation feasibility research

Research completed on 17 November 2026. This document evaluates a Windows CPU-processing mode for FlowScale. Recommendations are engineering judgments. Published capabilities, inspected source, proposed tests and measured FlowScale GPU results are identified separately.

**CPU-only interpolation is technically feasible.** Existing projects implement it. FlowScale's smallest initial experiment is an explicit Windows WARP device running the current D3D11 compute pipeline. A real-time product claim requires measuring capture, motion estimation, interpolation and presentation together while the source application also uses the CPU. CPU mode should be presented as experimental until that evidence exists.

**Evidence from the alternatives and related projects**

The supplied AlternativeTo page lists scaling tools, graphics injectors and frame-generation projects together. I followed the relevant entries to their own documentation. It provides discovery leads. The individual projects establish the capabilities below. [AlternativeTo list](https://alternativeto.net/software/lossless-scaling/)

| Project or technology | Verified capability | Implication for FlowScale |
|---|---|---|
| Magpie | Its FAQ says frame generation is outside its planned features. | Useful for capture and presentation ideas. It supplies no CPU FG implementation to adopt. [Project FAQ](https://github.com/Blinue/Magpie/wiki/FAQ%20%28EN%29) |
| OptiScaler | Integrates alternative upscaling and FG technologies with supported games and graphics APIs. | Its documented architecture addresses game integrations. The reviewed material supplies no demonstrated CPU-only universal desktop FG path. [Project documentation](https://github.com/optiscaler/OptiScaler) |
| SVP | Documents CPU-only FRC through `frc.gpu=0`, plus reduced-cost block-based interpolation and a no-acceleration mode. | Confirms practical CPU interpolation for video. Adapting the approach to interactive games still needs capture and latency measurements. [CPU setting](https://www.svp-team.com/wiki/Manual%3AAll_settings), [interpolation settings](https://www.svp-team.com/wiki/Manual%3AFRC) |
| RIFE-ncnn-vulkan | The CLI explicitly accepts `-g -1`. Its source disables Vulkan compute for the CPU device and dispatches CPU implementations. | A genuine CPU neural-interpolation candidate exists despite the Vulkan project name. Integrating its library or kernels would require in-memory frames, model loading and threading work. CLI image-file throughput cannot establish game FG latency. [CLI documentation](https://github.com/nihui/rife-ncnn-vulkan/blob/master/README.md), [CPU implementation dispatch](https://github.com/nihui/rife-ncnn-vulkan/blob/master/src/rife.cpp) |
| OpenCV DIS | Supplies dense optical flow with Ultrafast, Fast and Medium presets, with adjustable scales and refinement. | A candidate for an optimized CPU motion-estimation stage. Flow fields still need warping, confidence handling, HUD treatment and presentation. [API documentation](https://docs.opencv.org/4.13.0/de/d4f/classcv_1_1DISOpticalFlow.html) |
| MVTools | Provides block motion estimation, compensation and frame-rate conversion filters. | A CPU algorithm reference with an existing video-processing interface. The inspected implementation is GPL-licensed, so incorporating its code requires a deliberate licensing decision. [Project](https://github.com/dubhatervapoursynth/vapoursynth-mvtools), [filter documentation](https://github.com/pinterf/mvtools/blob/mvtools-pfmod/Documentation/mvtools2.html) |
| SwiftShader | Implements Vulkan 1.3 on the CPU and supports building for Windows. | Provides an existing software Vulkan implementation if a Vulkan backend is pursued. FlowScale would still need Vulkan shaders, resource management and Windows capture/presentation integration. [Project documentation](https://github.com/google/swiftshader) |
| Mesa Lavapipe | Mesa identifies it as a software Vulkan rasterizer using LLVMpipe. | Another software Vulkan option. Its existence establishes a CPU Vulkan route, while Windows packaging and FlowScale interoperability remain unverified here. [Mesa source-tree documentation](https://docs.mesa3d.org/sourcetree.html) |

**Why WARP is the first experiment**

Windows includes WARP, a software Direct3D implementation. Microsoft's Direct3D 11.1 documentation explicitly lists compute shaders, feature levels through 11.1 and shared surfaces for WARP. That makes reuse of FlowScale's existing Shader Model 5 compute stages plausible. Shader execution speed and every required format/UAV operation still need a probe. [WARP overview](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp), [Direct3D 11.1 WARP capabilities](https://learn.microsoft.com/en-us/windows/win32/direct3d11/direct3d-11-1-features)

This route has the smallest architectural change for the Windows application. It can reuse motion estimation, interpolation, texture abstractions and the output scheduler. The experiment should use the system WARP runtime and explicitly identify the software adapter. A dedicated Vulkan software path would add another backend and shader representation before its performance benefit is known.

Current source inspection found three integration boundaries.

- Device creation currently prefers hardware adapters and uses `D3D_DRIVER_TYPE_UNKNOWN`. Software adapters are skipped during hardware enumeration, with a final adapter-zero fallback. There is no explicit, user-selectable WARP constructor or CPU-mode calibration. The context also stores an adapter used by capture. [Device creation](D:/flowscale/crates/flowscale-gpu/src/lib.rs:161)
- DXGI capture resolves an output on that context's adapter. Microsoft's render-only WARP adapter has no display outputs. Desktop Duplication requires a device on the adapter connected to the captured output. Substituting WARP while leaving the current DXGI capture coupling intact would therefore be insufficient. [Capture setup](D:/flowscale/crates/flowscale-core/src/lib.rs:935), [WARP adapter and outputs](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/d3d10-graphics-programming-guide-dxgi), [DuplicateOutput requirements](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgioutput1-duplicateoutput)
- GDI capture already obtains CPU-accessible pixels, handles row pitch and alpha, and uploads them into D3D11 textures. It is a reusable starting point for GDI plus WARP. WGC plus WARP needs a separate compatibility probe, including operation under Microsoft Basic Display Adapter. [Existing GDI path](D:/flowscale/crates/flowscale-capture/src/lib.rs:1879)

PrintWindow is synchronous and asks the target application to render into the supplied device context. Its documentation warns that it can block. BitBlt transfers pixels between device contexts. Their documented operations do not establish successful capture of every game or presentation mode. Tests must reject black, frozen and self-captured images. [PrintWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-printwindow), [BitBlt](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-bitblt)

The proposed processing sequence is CPU-accessible capture, WARP motion estimation, WARP interpolation, and WARP-backed presentation. This is an experiment. It should verify swapchain creation and displayed frames as well as shader results. A forced WARP test on a machine containing an RTX card proves CPU processing of the selected stages. A machine or VM running Basic Display Adapter is also needed to establish operation without a usable hardware graphics driver.

**Where a dedicated CPU algorithm fits**

WARP executes a GPU-oriented shader design on the CPU. FlowScale's motion shader has shared-memory workgroups, synchronization and substantial search loops. It is reasonable to expect a CPU-specific algorithm to have different performance characteristics. That remains a hypothesis until measured.

If WARP meets correctness checks but misses the latency budget, compare low-resolution DIS and a block-motion approach on the same input pairs. Start with two endpoint frames and one interpolated midpoint. Reuse existing scheduling, source-frame handling and UI-preservation requirements. CPU motion vectors alone do not solve occlusions, scene cuts or the known translucent-HUD defect.

The DIS paper's widely quoted 300–600 Hz result measures optical flow under specified research conditions. Its full paper explicitly separates preprocessing overhead, including disk access, resizing and gradients. Those figures cannot be presented as FlowScale game-frame-generation FPS. [Original paper and timing methodology](https://arxiv.org/pdf/1603.03590)

RIFE's CPU implementation provides another comparison point. The reviewed source dispatches `process_cpu` or `process_v4_cpu` when no Vulkan device is selected. CPU model speed, model-version correctness, warmup and total latency need local tests. An embedded implementation should retain models in memory and avoid writing image files per frame. This is a candidate to evaluate, with no recommendation to add it as a production dependency yet. [CPU dispatch](https://github.com/nihui/rife-ncnn-vulkan/blob/master/src/rife.cpp)

OpenCV's main license is Apache-2.0 and the RIFE-ncnn-vulkan wrapper's license is MIT. Model assets, ncnn and any incorporated third-party components need their own version and license records if selected. [OpenCV license](https://raw.githubusercontent.com/opencv/opencv/4.x/LICENSE), [RIFE wrapper license](https://raw.githubusercontent.com/nihui/rife-ncnn-vulkan/master/LICENSE)

**Weak GPUs and CPU fallback**

An integrated or old GPU can be evaluated with the current D3D11 path when it supplies the required features. CPU mode should remain explicitly selectable even on machines with a GPU, because the user may want to reserve GPU capacity for the game. Automatic choice should be based on measured end-to-end behavior on that device.

The relevant comparisons are source application alone, hardware FG, and CPU FG. A CPU backend can finish its own work while reducing the game's original frame rate through CPU and memory-bandwidth contention. Report the source rate and displayed rate together. Compare against FG disabled, especially on CPU-limited games.

CPU processing uses system RAM and CPU cores. Total desktop memory usage can still include graphics memory when the game, capture subsystem or desktop compositor uses a hardware adapter. The product should describe which FlowScale processing stages are on the CPU.

**Performance budgets and test sequence**

The following values are arithmetic scheduling intervals. They are not measured CPU-mode results.

| Requested conversion | Source interval | Output interval |
|---|---:|---:|
| 24 → 48 FPS | 41.67 ms | 20.83 ms |
| 30 → 60 FPS | 33.33 ms | 16.67 ms |
| 60 → 120 FPS | 16.67 ms | 8.33 ms |

The pipeline must sustain its source-pair processing rate and meet each output deadline. Capture, motion estimation, interpolation, copies and presentation share that budget. Additional buffering can hide processing variability while increasing input-to-display delay.

1. Force a WARP device in an isolated probe. Verify adapter identity, compute support, formats, real changing texture results, swapchain creation and presentation. Run the existing small translation, scene-cut and HUD fixtures on this device.
2. Test GDI capture into WARP and WGC capture into WARP independently. Check frame identity, timestamps, row pitch, target resize, minimize/restore, capture exclusion and target closure. Test Basic Display Adapter in a separate VM or machine. A capability check or successful device creation alone is insufficient.
3. Measure WARP with the existing shaders at 640 × 360 and 1280 × 720, starting with 24/30 source FPS and fixed 2×. Then measure 1080p and 60 FPS if the results support it. Lower-resolution motion estimation can be evaluated while preserving the native output frame dimensions.
4. Measure CPU time and wall-clock latency for each stage, source FPS, generated frames completed before deadline, ETW displayed FPS, p95/p99 pacing, CPU load, RAM and input-to-display delay where measurable. Run both a lightly loaded source and a CPU-contention case.
5. If WARP falls short, benchmark DIS and the CPU RIFE path using the same in-memory frame pairs. Evaluate the complete interpolation path and quality. Select a CPU-specific implementation only when it improves measured outcomes.
6. Keep at most the newest pending pair. Discard stale generated work after an expired deadline. Correctly handle cancellation and resolution changes. When the configured rate cannot be sustained, report the measured limitation and preserve responsive source-frame presentation.

The existing RTX 4060 result of 120/142 displayed FPS from 60/71 source FPS provides a hardware reference. It provides no CPU-mode performance estimate. Slow-machine support needs actual low-end hardware measurements.

**Suggested feature label and warning**

Use the label **CPU frame generation · Experimental** with an explicit CPU processing selection.

> CPU mode uses your processor to generate frames. Expect lower performance than GPU mode. It can reduce game FPS, increase input delay and use more system RAM. Performance depends on your CPU, resolution and game. Try a lower resolution if playback stutters.

Keep the warning visible near the mode selector and show actual source and displayed FPS during calibration. A warning accompanies usable behavior and an honest status when the selected rate cannot be sustained.

**Research conclusion and remaining work**

The recommended next experiment is WARP with the existing FG shaders and independently tested GDI/WGC capture. SwiftShader establishes that existing CPU Vulkan implementations can be reused if Vulkan is later justified. SVP, DIS and RIFE establish CPU interpolation precedents and comparison candidates.

This research made no app implementation or settings changes. CPU benchmarks were deferred while CS2 and FlowScale were active. WARP capture interoperability, CPU throughput, old-hardware coverage, visual quality and the existing translucent-HUD failure remain unresolved. No CPU FPS, latency or hardware-support promise follows from the documentation alone.
Implementation update, 17 November 2026: the approved Vulkan implementation uses a pinned SwiftShader software driver, GDI CPU capture and a dedicated CPU scheduler. WARP remains a research alternative. See `cpu-vulkan-implementation.md` for the implemented scope, measurements and limitations.

