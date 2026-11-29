# FlowScale Project Quick-Access Hub

Workspace root: `D:\flowscale`
Live user settings: `%LOCALAPPDATA%\FlowScale\settings.json`

## Workspace Map (9 Crates, HLSL Shaders, React UI)

| Area | Entry / Key Files | Responsibility |
|---|---|---|
| `flowscale-abi` | `crates/flowscale-abi/src/lib.rs` | C-ABI / core shared structs & error codes |
| `flowscale-config` | `crates/flowscale-config/src/{lib.rs,app_settings.rs,ini.rs,pacer.rs}` | `AppSettings`, `EngineConfig`, `GameProfile`, INI/XML import, `HybridPacer`, `FrametimeProfiler` |
| `flowscale-capture` | `crates/flowscale-capture/src/lib.rs` | `WgcCapture`, `DxgiDuplicationCapture`, `GdiCapture`, `FrameRingQueue`, `QueueDrainingController` |
| `flowscale-gpu` | `crates/flowscale-gpu/{src/lib.rs,build.rs}` | `D3d11Context`, `ComputePipeline`, `OverlaySwapChain`, DXGI tearing/latency waitable object |
| `flowscale-vulkan` | `crates/flowscale-vulkan/{src/lib.rs,build.rs}` | Experimental CPU Vulkan processing and Win32 presentation through the bundled SwiftShader runtime |
| HLSL Shaders | `crates/flowscale-gpu/shaders/*.hlsl` | Compiled with `fxc.exe /nologo /WX /T cs_5_0 /E main /O3` (NOT indexed by Graphify AST; read directly) |
| `flowscale-overlay` | `crates/flowscale-overlay/src/{lib.rs,window.rs,cursor.rs,dxgi_info.rs,hotkey.rs}` | Transparent DCOMP/layered topmost window, cursor hooks, display info, low-level keyboard hotkey hook |
| `flowscale-core` | `crates/flowscale-core/src/lib.rs` | `EngineRuntime`, `CaptureProducer`, `render_loop`, step scheduling, frame generation pacing |
| `flowscale-cli` | `crates/flowscale-cli/src/main.rs` | CLI harness / headless capture & scaling runner |
| `flowscale-app` | `crates/flowscale-app/src/{main.rs,bridge.rs,win_host.rs}` | Windows tray host, `AppController`, `HostWebView` IPC |
| `flowscale-ui` | `apps/flowscale-ui/src/{App.tsx,ipc.ts,types.ts}`, `components/*` | Vite + React + TypeScript UI (`IPC_CONTRACT.md` defines host/UI messages) |

### HLSL Shaders (`crates/flowscale-gpu/shaders/`)
- **Optical Flow & FG:** `motion_luma.hlsl`, `motion_est.hlsl`, `motion_smooth.hlsl`, `frame_interp.hlsl`
- **Spatial Scaling:** `nearest.hlsl`, `bilinear_sharp.hlsl`, `bicubic_cas.hlsl`, `spatial_easu.hlsl`, `nis_sharpen.hlsl`, `ls1_detail.hlsl`, `anime4k_restore.hlsl`, `sgsr_mobile.hlsl`, `xbr_pixel.hlsl`
- **Composition:** `overlay_blend.hlsl`

## Quick Tools & Commands

- **Knowledge Graph (Graphify 0.9.111):** `graphify-out/{graph.json,graph.html,GRAPH_REPORT.md}`
  - Query: `.\flowscale-hub\graph.ps1 query "<question>"`
  - Path: `.\flowscale-hub\graph.ps1 path "<NodeA>" "<NodeB>"`
  - Explain: `.\flowscale-hub\graph.ps1 explain "<Node>"`
  - Refresh after edits: `.\flowscale-hub\graph.ps1 update . --force`
- **Decision Model (OpenRouter `perplexity/pplx-decider-flash-v1.3:free` + local `jevk5-9b` fallback):**
  - `.\flowscale-hub\decide.ps1 -Prompt "<context>" [-QuestionsJson '<json>']`
- **Verification & Benchmarks:**
  - `.\flowscale-hub\verify.ps1 -Mode test` (runs workspace unit tests)
  - `.\flowscale-hub\verify.ps1 -Mode gpu` (runs release `balanced_1080p_motion_interp_timing` + GPU suite)
  - `.\flowscale-hub\verify.ps1 -Mode bench` (runs `flowscale-bench` + `swapchain_probe`)
  - `.\flowscale-hub\verify.ps1 -Mode clippy` (`cargo clippy --workspace --all-targets`)
  - `.\flowscale-hub\verify.ps1 -Mode ui` (`tsc --noEmit && npm run build`)
  - `.\flowscale-hub\verify.ps1 -Mode release` (stops `flowscale.exe` and builds `--release --workspace`)
- **RTK Token Compression (`rtk 1.2.0`):**
  - Installed in `%USERPROFILE%\.local\bin\rtk.exe` with `.codex\hooks.json`. Use `rtk` directly on noisy commands (`rtk cargo ...`, `rtk git ...`, `rtk rg ...`).
- **Windows Kits `fxc.exe`:**
  - `C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe`
