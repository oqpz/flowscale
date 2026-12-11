<div align="center">

<img src="assets/flowscale-banner.png" width="360" alt="FlowScale goose banner" />

# FlowScale

**Upscaling, frame generation and frame pacing for Windows games.**
Open source, written in Rust, built on D3D11 compute shaders.

[![Release](https://img.shields.io/github/v/release/oqpz/flowscale?style=flat-square&color=4c9eff)](https://github.com/oqpz/flowscale/releases/latest)
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-3b3f4a?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-3b3f4a?style=flat-square)](#install)
[![Rust](https://img.shields.io/badge/Rust-2021-3b3f4a?style=flat-square)](Cargo.toml)

[Download](https://github.com/oqpz/flowscale/releases/latest) ·
[Install](#install) ·
[Features](#features) ·
[Build](#build-from-source) ·
[Docs](#documentation)

<br />

<img src="assets/screenshot-main.png" width="860" alt="FlowScale main window with the Christmas theme on" />

</div>

<br />

FlowScale captures a game window, upscales it, generates extra frames between the real ones, and presents the result on a click-through overlay at an even pace. You pick a preset, press **Scale** (or `Ctrl+Alt+S`), and click back into the game.

It is a clean-room project. The engine is a Rust workspace, the shaders are HLSL compute shaders, and the settings window is a React app hosted in WebView2.

## Why use it

- Optical-flow frame generation can turn 72 FPS into 144 without touching the game.
- Render at a lower resolution and upscale with one of ten spatial scalers.
- A hybrid pacer keeps frame times flat, so 1% lows stay close to the average.
- The current build uses about 60% less GPU time for frame generation than the previous one.
- The Stats window shows CPU, RAM, VRAM, 1% lows and GPU frame time while you play.

On an RTX 4060 in CS2 at 144 Hz, FlowScale takes roughly a quarter to a third of the GPU and holds 1% lows at 142 FPS. Your numbers will depend on your card, game and settings.

## Features

### Upscaling

Eleven spatial scalers run as compute shaders: Nearest, Integer, Sharp Bilinear, Bicubic CAS, EASU (FSR style), NIS style sharpening, LS1 detail enhancement, Anime4K (S fast pass; M, L, VL and UL use the MIT Anime4K Restore/Upscale CNNs), ArtCNN C4F16 (MIT), SGSR and xBR for pixel art. Output can fit the screen by aspect ratio or fill it.

### Frame generation

- Block-matching optical flow at a flow grid from 25% to 100%, so you can trade accuracy for speed.
- FlowGen 3 for adaptive output, FlowGen 2 for fixed 2x, 3x or 4x.
- Fast camera turns get their own rescue path, so quick flicks no longer fall back to half rate.
- A CPU backend ships in the download for machines without a usable GPU.

### Capture

DXGI Desktop Duplication, Windows.Graphics.Capture and GDI, feeding a bounded frame queue. Duplicate frames are filtered out in DXGI mode.

### Presentation and pacing

- Waitable timer plus QPC spin-wait pacing, with queue draining and frame-time smoothing.
- `FLIP_DISCARD` overlay swapchain in SDR or HDR10 (scRGB), with tearing or VSync.
- Software cursor capture and scaling, cursor clip and speed control, and a DirectWrite FPS overlay.

### The app

- Per-game profiles that switch automatically by process path or window title.
- Presets: Smooth 2x + FlowSharp, Crisp Upscale Only, Adaptive (144 FPS), Low-end laptop and Disable All.
- Tray icon, global hotkey, session log, and import from Lossless Scaling `Settings.xml`.
- A Christmas theme with snow, Santa hats and a snowman. The **Snow** button turns it off.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="assets/screenshot-stats.png" alt="Stats window" /></td>
    <td width="50%"><img src="assets/screenshot-framegen.png" alt="Frame generation settings" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Stats window. The numbers here are sample data from the UI preview.</sub></td>
    <td align="center"><sub>Frame generation settings</sub></td>
  </tr>
</table>

## Install

1. Download `FlowScale-C49-win64.zip` from the [latest release](https://github.com/oqpz/flowscale/releases/latest).
2. Unzip it anywhere and run `FlowScale\flowscale.exe`. Keep the `runtime` folder next to the exe, since CPU mode needs it.
3. Set your game to **Windowed** or **Borderless**. Exclusive fullscreen cannot be captured.
4. Pick a preset, press **Scale** or `Ctrl+Alt+S`, and click into the game.

You need Windows 10 or 11 and the WebView2 runtime, which most PCs already have. Windows SmartScreen may warn because the exe is not code-signed yet. Click "More info", then "Run anyway". Each release lists SHA-256 checksums in `SHA256SUMS.txt`.

## How it works

```mermaid
flowchart LR
    A[Game window] --> B[Capture<br/>DXGI / WGC / GDI]
    B --> C[Upscale<br/>compute shader]
    C --> D[Frame generation<br/>optical flow]
    D --> E[Pacer<br/>timer + spin-wait]
    E --> F[Overlay swapchain<br/>click-through]
```

The capture thread pushes frames into a ring queue. The render thread pops them, runs the upscaler and the motion estimator on the GPU, builds the in-between frames, and presents each one at the time the pacer picked. The UI talks to the engine over a small JSON bridge. [Architecture](docs/ARCHITECTURE.md) has the full thread and session model.

## Build from source

You need the Rust MSVC toolchain, the Windows SDK (for `fxc.exe`) and Node.js.

```powershell
# 1. Build the settings UI that gets embedded in the exe
cd apps/flowscale-ui
npm install
npm run build
cd ../..

# 2. Test and build the workspace
cargo test --workspace
cargo build --release -p flowscale-app --bin flowscale
```

The binary lands in `target\release\flowscale.exe`. To see what FlowScale detects on your machine, run `target\release\flowscale-cli.exe adapters`. To work on the UI with mock data in a browser, run `npm run dev` inside `apps/flowscale-ui`.

## Repository layout

| Path | What it does |
|---|---|
| `apps/flowscale-ui` | React + TypeScript settings UI, built with Vite and embedded into the exe |
| `crates/flowscale-app` | Windows host: WebView2 window, tray, single-instance lock, IPC bridge |
| `crates/flowscale-core` | Engine runtime and the C ABI exports |
| `crates/flowscale-gpu` | D3D11 pipeline, HLSL compute shaders, overlay swapchain, FPS counter |
| `crates/flowscale-capture` | DXGI, WGC and GDI capture backends and the frame queue |
| `crates/flowscale-overlay` | Click-through overlay window, focus watchers, hotkey hook |
| `crates/flowscale-config` | Settings, profiles, Lossless Scaling import, the pacer |
| `crates/flowscale-abi` | Shared C ABI types |
| `crates/flowscale-cli` | Command-line diagnostics and benchmarks |
| `crates/flowscale-vulkan` | Experimental Vulkan and CPU path |

## Documentation

- [Architecture overview](docs/ARCHITECTURE.md)
- [Native C ABI and config schema](docs/NATIVE_ABI.md)
- [Capture, compute pipeline and frame pacing](docs/PIPELINE_AND_PACING.md)
- [WebView2 IPC contract](apps/flowscale-ui/IPC_CONTRACT.md)
- [Contributing](CONTRIBUTING.md)

## License

Dual-licensed under [MIT or Apache-2.0](LICENSE), at your option.
