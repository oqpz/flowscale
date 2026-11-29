<p align="center">
  <img src="assets/flowscale-banner.png" width="520" alt="FlowScale upside-down pixel goose banner" />
</p>

# FlowScale

FlowScale is a clean-room, open-source Windows display scaling, frame-generation, and frame-pacing application written in Rust, dual-licensed under [MIT OR Apache-2.0](LICENSE).

It targets Windows 10 and Windows 11, pairing a D3D11 compute and frame-pacing engine with a standalone WebView2 desktop GUI (`flowscale.exe`).

## Features

- Capture backends cover DXGI Desktop Duplication (with optional duplicate-frame filtering when `LastPresentTime == 0 && AccumulatedFrames == 0`), Windows.Graphics.Capture (`WGC`), and GDI (`PrintWindow` / `BitBlt`) routed through a bounded dual-queue `FrameRingQueue`.
- Compute upscalers (`cs_5_0`) implement 9 spatial kernels covering Nearest, Integer step snapping, Sharp Bilinear, Bicubic CAS, Spatial EASU (FSR-style), NIS-style sharpening, LS1 detail enhancement, Anime4K restoration (`S`/`M`/`L`/`VL`/`UL` with optional VRS toggle), SGSR mobile upscaling, and xBR pixel-art scaling, plus `Off` passthrough and `AspectRatio` or `Fullscreen` `DstRect` fit.
- Frame generation performs block-matching optical-flow motion estimation at a configurable `FlowScale` grid percentage (`25%` to `100%`) with Fixed or Adaptive scheduling (`LSFG1`, `LSFG2`, and `LSFG3`).
- Presentation and pacing combine moving-average input frametime smoothing, queue draining, `WaitableTimerEx` + QPC spin-wait pacing, HDR10/scRGB (`R16G16B16A16_FLOAT`) or SDR (`B8G8R8A8_UNORM`) `FLIP_DISCARD` overlay swapchains, `ALLOW_TEARING` or VSync `1..4`, software cursor capture/scaling, cursor clip/speed control, and a DirectWrite FPS overlay.
- The standalone Windows desktop binary (`flowscale.exe` in `crates/flowscale-app`) embeds the `apps/flowscale-ui` frontend built with `@astryxdesign/core` inside a Win32 + WebView2 host with a tray icon (`assets/flowscale.ico`), global hotkey hook (`Ctrl+Alt+S` default), foreground auto-scale countdown with glob matching, `%LocalAppData%\FlowScale\settings.json` persistence, Lossless Scaling `Settings.xml` import, `config.ini` tuning, and UAC elevation support.

## Repository layout

- `apps/flowscale-ui`: React + TypeScript + Astryx desktop frontend compiled into `dist/` and embedded into `flowscale.exe`.
- `crates/flowscale-app`: Native Windows WebView2 host (`flowscale.exe`), single-instance lock, system tray, native file pickers, and IPC bridge.
- `crates/flowscale-core`: Engine runtime and `cdylib` (`flowscale_core.dll`) C ABI exports (`Init`, `UnInit`, `Activate`, `ApplySettings`, adapter/display/DWM helpers).
- `crates/flowscale-gpu`: D3D11 context, 9 spatial + 2 optical-flow `cs_5_0` compute shaders, overlay swapchain, software cursor, and DirectWrite FPS counter.
- `crates/flowscale-capture`: `DxgiDuplicationCapture`, `WgcCapture`, `GdiCapture`, and bounded `FrameRingQueue`.
- `crates/flowscale-overlay`: Transparent click-through overlay + backdrop window, WinEvent/foreground watchers, `WH_KEYBOARD_LL` hotkey hook, cursor clip/speed helpers, and DXGI enumeration.
- `crates/flowscale-config`: `config.ini` and `settings.json` persistence, Lossless Scaling `Settings.xml` importer, glob matcher, startup registry helpers, frametime tracker, and `HybridPacer`.
- `crates/flowscale-abi`: Shared `#[repr(i32)]` C ABI enums, `ScalingProfile`, and `StatusCallback`.
- `crates/flowscale-cli`: Command-line runner and diagnostics (`adapters`, `displays`, `dwm-rate`, `check-gpu`, `bench-pacing`, `scale`).

## Build and run (Windows)

Build the embedded UI bundle first whenever frontend files change:

```powershell
cd apps/flowscale-ui
npm install
npm run build
npx astryx doctor --built .
npx astryx doctor --built dist
```

Then build and test the Rust workspace (requires Rust MSVC toolchain and Windows SDK `fxc.exe`):

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo test --workspace
cargo build --workspace --release
```

Launch the desktop GUI (`target\release\flowscale.exe`) or inspect hardware capabilities via `target\release\flowscale-cli.exe adapters`.

## Documentation

- [Architecture overview](docs/ARCHITECTURE.md)
- [Native C ABI and config schema](docs/NATIVE_ABI.md)
- [Capture, compute pipeline, and frame pacing](docs/PIPELINE_AND_PACING.md)
- [WebView2 IPC contract](apps/flowscale-ui/IPC_CONTRACT.md)
- [Contributing guide](CONTRIBUTING.md)
