# Experimental CPU Vulkan frame generation

Implemented on 17 November 2026 in `D:\flowscale`. Evidence and rollback copies are in `D:\flowscale-cpu-vulkan-20261117`.

## Enable and package

Run `dist\FlowScale\flowscale.exe`, select a game profile, and choose **Frame generation processing → CPU Vulkan · Experimental**. Keep the adjacent `runtime` directory. The selector applies SDR, scaling Off, cropping Off and fixed 2×. CPU mode captures with GDI. The GPU capture preference is retained for switching back.

The warning explains that CPU/RAM processing can lower game FPS and add input delay. GPU remains the default. Older JSON profiles default to GPU. Portable config import/export preserves `cpu_vulkan`.

The app loads the software driver by an absolute package-relative path and requires a Vulkan physical device of type CPU. It does not install a driver or change system Vulkan settings. CPU frame generation and presentation initialize independently of FlowScale's D3D11 device.

SwiftShader source is pinned to `708e9e77773860bbb2ad9bb2d61b451de4b84e31`, built Release with Subzero. The package contains the DLL, source provenance, executable/DLL SHA-256 values, Apache license and third-party notices. Repackage after building with:

```powershell
.\flowscale-hub\package-cpu-vulkan.ps1 `
  -Source D:\flowscale-cpu-vulkan-20261117\SwiftShader `
  -RuntimeDll D:\flowscale-cpu-vulkan-20261117\swiftshader-ninja\vk_swiftshader.dll
```

Building FlowScale now requires DXC with SPIR-V support. `DXC_PATH` or `VULKAN_SDK` selects it. Running the packaged app does not require the Vulkan SDK or a hardware Vulkan driver.

## Implementation and corrections

- `flowscale-vulkan` compiles the existing motion shaders to SPIR-V and adds CPU-specific interpolation. Host-visible buffers use system RAM. Motion analysis is capped at about 160×90 and output retains the target's native dimensions. The cheaper interpolation path sacrifices some boundary/HUD repair.
- GDI CPU pixels are shared with the existing GDI GPU capture adapter. CPU mode consistently uses PrintWindow. Mixing PrintWindow and desktop BitBlt initially created false capture changes, measuring roughly 48/58 captures from 24/30 FPS sources. Consistent acquisition removed that alternating-image defect.
- A dedicated worker holds one pending newest pair and one completed output. Source presentation continues during shader compilation. Late or mismatched generated frames are discarded. Three consecutive compute-budget misses trigger one second of source passthrough before another attempt.
- The software overlay supports SwiftShader's Win32 presentation. A visible-window readback verified actual BGRA output and capture exclusion. Minimize/focus changes hide the overlay. Resize recreates capture/presentation resources while retaining the watched HWND.
- Shader entry points are explicitly renamed to `main` in SPIR-V. The initial coarse entry name mismatch caused a SwiftShader illegal-instruction crash and was corrected.
- Profile changes restart the required backend. Global engine settings preserve the active profile's processing selection. Missing runtime and unsupported combinations return actionable CPU-specific errors.
- Benchmark failure handling returns a nonzero exit code when both attempts fail. CPU trace reporting labels rates as submissions and rejects invalid trials.

## Validation

Strict workspace Clippy and release build passed. TypeScript and the production UI build passed. The CPU selector, warning and GPU switch-back were checked through the supported browser controls. Unsupported CPU controls are disabled.

The explicit software-driver fixture tests uniform static images, endpoints, a unique-texture 8-pixel translation, scene-cut output validity and invalid inputs. Translation midpoint error was 0.000 versus 54.901 for a crossfade on that fixture. A repeating checkerboard was ambiguous and failed the earlier diagnostic. That case remains a quality limitation.

The compute fixture and visible Win32 presenter passed with the Khronos validation layer requested through the system loader and the pinned software ICD. Workspace tests retain the pre-existing GPU `stage2_dark_pill_midpoint` failure. The CPU work does not repair that shader quality failure.

CPU trace rates measure successful app submissions. They do not establish scanout cadence, real-game smoothness or end-to-end input latency.

## CPU live measurements

Each valid trial used ten seconds of warmup and thirty scored seconds. Rates and interpolation costs below are medians across valid attempts. RAM columns show the largest one-second sample from the main FlowScale process, excluding WebView child processes, the source game, Windows and the compositor.

| Target size | Source FPS | Valid trials | Captured FPS | Output submissions/s | Generated frames/s | Median interpolation ms | Resident RAM MiB | Private bytes MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 320×180 | 24 | 2 | 23.97 | 36.45 | 12.48 | 17.41 | 203.2 | 1033.8 |
| 320×180 | 30 | 2 | 29.90 | 31.05 | 1.15 | 17.52 | 184.0 | 943.5 |
| 640×360 | 24 | 1 | 23.97 | 23.97 | 0 | 28.07 | 158.2 | 738.9 |
| 640×360 | 30 | 1 | 30.00 | 30.00 | 0 | 27.68 | 159.3 | 745.2 |
| 1280×720 | 24 | 1 | 23.47 | 23.47 | 0 | 67.63 | 230.6 | 822.1 |
| 1920×1080 | 24 | 1 | 21.90 | 21.90 | 0 | 133.28 | 324.1 | 870.7 |

The 320×180, 24 FPS case provided about 1.52× submissions. Thirty FPS has only a 16.67 ms midpoint budget, which this live CPU workload usually exceeded. At larger sizes the fallback dominated, and at 1080p even capture/output fell below the 24 FPS source. This implementation is not a practical 1080p real-time CPU FG replacement on the tested processor.

Four attempts in the final 320×180 matrix failed foreground checks and are excluded explicitly. The two repeated valid trials per source rate are insufficient for broad hardware claims. Initial interrupted and mixed-acquisition trials are preserved separately and were not used in this table. Reproduce the scored CPU summary with `python -B flowscale-hub/task4-benchmark/summarize_cpu.py <trial-directory>`.

## Remaining limits

The development machine has a Ryzen 7 7435HS, 16 logical processors, RTX 4060 Laptop GPU and a 1920×1080 144 Hz display. CPU device selection is enforced and checked, but a machine with its display GPU physically absent, a Microsoft Basic Display Adapter VM, older CPUs and real-game capture compatibility have not been validated. Windows still needs a working display path. The benchmark source itself uses D3D11 hardware rendering.

CPU mode supports SDR, native-size GDI capture and fixed 2× only. It has no CPU upscaling, HDR, cropping, adaptive mode, neural model or hardware-compute fallback. Some games do not provide useful PrintWindow pixels. Fast pans, disocclusion, periodic textures and translucent HUDs remain experimental. Initial shader compilation takes several seconds. High resolutions can exceed the CPU budget and mainly show source passthrough. No steady 30→60 FPS, low-end CPU coverage or Lossless Scaling parity claim is made.

Live `%LOCALAPPDATA%\FlowScale\settings.json` was not modified. Benchmark profiles and logs use isolated application-data directories.
