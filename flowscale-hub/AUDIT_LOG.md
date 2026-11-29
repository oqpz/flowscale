# FlowScale Deep Research & Bug-Fix Audit Log

**Team Roles**
- **Leader:** GPT 6.1 SOL (`high` reasoning via Codex CLI) — full codebase research, root-cause diagnosis, surgical bug fixes
- **Coordinator:** Gemini 4 Hydrogen (`XHigh`) — cross-tool wiring, verification orchestration, visual checks, release gating
- **Support Subagent (1x):** Gemini 4 Hydrogen (`Medium`) — bounded helper lookups, isolated parallel reads/diffs/checks
- **Decision Model:** OpenRouter `perplexity/pplx-decider-flash-v1.3:free` (`.\flowscale-hub\decide.ps1`) with local `jevk5-9b-v0.3.3-Q5_K_M.gguf` fallback

## Active Deep Audit Objectives
1. Scan all 8 Rust crates, 14 HLSL shaders, Win32 overlay/hotkey/capture layers, and React/WebView2 IPC UI for real bugs (correctness, race conditions, COM/Win32 handle leaks, error handling, silent fallbacks, numeric edge cases, DXGI/WGC resource management, pacing edge cases, UI/config desyncs, security/IPC boundary issues).
2. Fix confirmed bugs cleanly from root cause (Ponytail rules: zero bloat, reuse shared paths, update tests).
3. Update `graphify-out/` after structural code changes and verify cleanly across all targets (`verify.ps1`).

## Audit execution — 2026-11-16

Scope: the eight Rust crates, all fourteen HLSL shaders, React sources and the IPC contract, plus the hub verification scripts. Graphify was queried before tracing the capture, render, pacing and presentation paths. The React source and JSON wire format did not require changes. Existing comments and the original objectives above are preserved. The engine-source backup is `.audit_source_backup.zip`; this workspace has no Git history.

### Confirmed bugs fixed

Paths below are relative to the repository root; line numbers refer to the final source of this audit.

| ID / severity | Location | Root cause and fix | Focused verification |
|---|---|---|---|
| F01 / High | `crates/flowscale-gpu/src/lib.rs:166` | `ID3D11Multithread` was queried from the device, and failure was ignored. DXGI/GDI producer and render threads consequently shared an unprotected immediate context. Query the context, propagate interface failure, and enable protection before any backend starts. WGC now observes protection already enabled and leaves it enabled on stop. | `d3d11_context_and_compute_pipeline_smoke` asserts `GetMultithreadProtected`; capture and lifecycle suites also pass. |
| F02 / High | `crates/flowscale-gpu/src/lib.rs:354` | A safe generic upload accepted data larger than its constant buffer and copied through a possibly over-aligned `T` pointer. Validate `ByteWidth` before mapping, then copy bytes. | The same GPU smoke rejects an oversized upload, successfully uploads afterward, and accepts an aligned-64 payload. |
| F03 / High | `crates/flowscale-core/src/lib.rs:1310`, `:1813`, `:1966` | Live capture API/crop/queue/capture-config and GPU/HDR/backdrop changes updated the profile without replacing the resources using it. Restart the render session on its existing worker, release old resources, and recompute physical geometry. Initial settings inspection also catches updates received during startup. Shader/pacing-only edits remain live. | `live_session_temp_disables_when_unfocused_and_stops_on_destroy` applies crop and queue changes while paused, verifies physical input dimensions shrink by the requested crop, then destroys the target and verifies shutdown. Its original lifecycle assertions remain. |
| F04 / Medium | `crates/flowscale-capture/src/lib.rs:99` | Inward offsets and rectangle subtraction used `i32` arithmetic, allowing panic/wrap for extreme imported offsets. Compute with `i64`, reject invalid or unrepresentable dimensions, and preserve negative desktop origins. | `capture_region_rejects_extreme_offsets_without_overflow`; existing crop/offset tests. |
| F05 / Medium | `crates/flowscale-capture/src/lib.rs:1431`, `:1614` | GDI pixel-buffer length multiplied in `u32` before validating dimensions; partial `GetDIBits` reads were treated as complete frames. Reject zero/oversized D3D11 dimensions before allocating, multiply as `usize`, and accept only the complete requested row count. | GDI/WGC smoke now checks zero, over-limit and `u32::MAX` dimensions in addition to real capture/readback. Partial-read acceptance is a one-line API-contract correction; no forced partial-read driver fixture. |
| F06 / Medium | `crates/flowscale-app/src/main.rs:227`, `:281`, `:426`, `:1210`, `:1441` | Activation waited for engine startup and stop joined workers inside the WebView owner window procedure. Move lifecycle operations to workers; use nonblocking owner access and cached telemetry, replay exact deferred profile/config intents, honor stop during startup, and complete shutdown even when the message loop exits before `WM_DESTROY` cleanup. COM initialization failures are reported. | `owner_runtime_access_and_stop_request_do_not_wait_for_worker` holds the runtime lock on a worker and verifies owner telemetry/config access returns promptly and stop is deferred. Workspace app tests compile the Windows worker path. Actual WebView interaction was not exercised. |
| F07 / Medium | `crates/flowscale-app/src/main.rs:603`, `:824` | Global selection edits and XML imports could change persisted selected-profile state while leaving the runtime profile stale. Both apply through the shared runtime update path, including deferred intent during startup. | Existing settings/import/IPC tests; owner-lock regression. No real settings file was opened or written for verification. |
| F08 / Medium | `crates/flowscale-config/src/app_settings.rs:651`, `:658` | XML float parsing accepted NaN/infinity for LSFG multiplier/target; clamping retained NaN. Ignore nonfinite imported values, retaining defaults. | `xml_import_ignores_nonfinite_frame_generation_values` covers NaN and both infinities for both fields. |
| F09 / Low | `crates/flowscale-config/src/pacer.rs:46`, `:432` | Rejected invalid/backward timestamps replaced the previous timestamp and contaminated the next interval. Validate before replacing timestamp state. | `rejected_timestamps_do_not_corrupt_the_next_interval` checks NaN, infinity, backward and duplicate timestamps, followed by a valid measured interval. |
| F10 / Low | `crates/flowscale-config/src/pacer.rs:326` | A nonfinite fixed scheduler multiplier could produce nonfinite interpolation phase/output deltas. Invalid multipliers now produce finite real-frame passthrough. | `invalid_fixed_multiplier_never_emits_nan_frames`, repeated intervals for NaN and both infinities. |
| F11 / Medium | `crates/flowscale-gpu/shaders/bicubic_cas.hlsl:84`, `spatial_easu.hlsl:110`, `nis_sharpen.hlsl:106`, `ls1_detail.hlsl:121` | Multiplicative sharpen bounds could reverse for negative-only scRGB neighborhoods. Expand bounds away from their extrema using absolute magnitudes. | `upscale_kernels_preserve_negative_scrgb_channels` uploads negative RGBA32F samples and checks GPU readback. |
| F12 / Medium | `crates/flowscale-gpu/shaders/bilinear_sharp.hlsl:58`, `bicubic_cas.hlsl:87`, `spatial_easu.hlsl:113`, `nis_sharpen.hlsl:109`, `ls1_detail.hlsl:124`, `anime4k_restore.hlsl:97`, `sgsr_mobile.hlsl:78` | Seven processed RGB output paths floored valid negative scRGB to zero. Remove the floors; explicit black padding remains. | The same readback regression dispatches all seven kernels. This proves individual shader handling, not end-to-end HDR capture/color accuracy. |
| F13 / Medium | `crates/flowscale-gpu/shaders/anime4k_restore.hlsl:83` | The exposed VRS performance flag had no effect. Use one restoration iteration when enabled, with existing preset iteration counts otherwise. This is software iteration reduction, not hardware VRS. | `anime4k_vrs_flag_reduces_restoration_iterations` checks GPU output changes for a nontrivial preset. Visual quality/performance tradeoff still needs interactive review. |

### Warning cleanup and defensive corrections

- Added all eleven C-ABI `# Safety` contracts, including callback lifetime/reentrancy and BSTR ownership. Removed the identity cast/map; parenthesized the five packed-pixel expressions; used standard `div_ceil`, range predicates and direct fixture initializers; simplified the INI/window-event matches. No assertions were weakened or existing tests disabled.
- Boxed the large app command/event/auto-scale payloads and updated their callers. `boxed_profile_command_keeps_flat_ipc_payload` verifies Serde retains the wire shape.
- Kept narrow, documented lint exceptions for explicit shader/state-machine argument lists and the pair of screen rectangles. These avoid an unrelated parameter-object refactor. The Win32 icon ID pointer is deliberately `MAKEINTRESOURCE(1)`, not a dereferenced dangling pointer: substituting `ptr::dangling::<u16>()` would change the resource ID. It has a narrow documented exception.
- Aligned the unused `motion_smooth.hlsl:7` `BlockRadius` declaration to `uint`; its prior signedness did not alter layout or observed behavior.
- Hardened `overlay_blend.hlsl:50` against the proposed zero-input `pow` driver issue, retaining exact zero with a nonpositive-channel mask. The original NaN hypothesis was **not reproduced** and is not counted as a confirmed bug. `hdr_overlay_preserves_exact_finite_black` verifies actual R16G16B16A16_FLOAT cursor composition/readback is finite and exactly black.
- `verify.ps1 -Mode gpu` previously ran only the ignored timing case. It now runs the complete release GPU unit/integration suite before timing.

### Presentation, capture and pacing findings

`SyncMode::Off` deliberately uses `Present(0, DXGI_PRESENT_ALLOW_TEARING)` when supported; creation and resize retain the matching swapchain flag. Default uses `Present(0, 0)`, and explicit VSync modes use intervals 1–4 without the tearing flag. The current chain is created with `CreateSwapChainForHwnd`, not DirectComposition. Overlay windows combine layered, click-through and no-redirection styles. The API/flag tests pass; compositor promotion, scanout timing and visible tearing were not measured.

DXGI copies acquired frames into owned textures before releasing duplication frames; WGC copies its frame surface before closing it. The producer mailbox retains whole latest frames, recycles superseded textures, and preserves discontinuity/drop metadata. No additional confirmed partial-frame-read defect was found in these paths. F01 fixes a real shared-context threading defect, but it does not prove that it caused the reported CS2 image split.

Existing tests cover translation recovery, large shifts, motion smoothing, disocclusion, HUD stability, fractional adaptive cadence, capture pause/recovery, resize and cursor fallback. No additional confirmed motion-estimation root cause was found. The subjective 71–90 FPS judder, fast-pan blur, real-game latency, secure-desktop recovery, multi-adapter behavior and full HDR capture remain unverified. Capture currently uses BGRA8 sources; scRGB shader tests do not establish a complete HDR capture pipeline. `hide_cursor`/`scale_cursor` native-pointer behavior needs interactive validation.

Microsoft contracts consulted: [ID3D11Multithread](https://learn.microsoft.com/en-us/windows/win32/api/d3d11_4/nn-d3d11_4-id3d11multithread), [D3D11 threading](https://learn.microsoft.com/en-us/windows/win32/direct3d11/overviews-direct3d-11-render-multi-thread-intro), [DXGI presentation flags](https://learn.microsoft.com/windows/win32/direct3ddxgi/dxgi-present). The first confirms that the interface must be queried from the immediate context. Runtime/visual claims above are limited to observed checks.

### Decision consultations

The OpenRouter decision gate returned numerical proceed scores without rationale; these were treated as consultation signals, not correctness evidence. No local model was loaded; `CUDA_VISIBLE_DEVICES=-1` guarded the fallback to preserve the 2 GiB VRAM reserve.

| Change | Decision ID | Proceed score | Evidence |
|---|---|---|---|
| Shared immediate-context protection | `gen-dec-1794779244-s3Rne0eI6Xg1VPL6YlcB` | 0.9659093733891021 | `.decision_context.log` |
| Shader scRGB/gamma/VRS math | `gen-dec-1794779187-lqe9wPI9BNMD1Te3BDVH` | 0.7802776899379475 | `.shader_audit_notes.md` |
| Same-thread resource restart | `gen-dec-1794779488-280NoBEI4x9YJ36CdkMK` | 0.7046248099797353 | `.decision_restart.log` |

### Verification state

Individual clippy, test, GPU, UI and release modes were invoked, followed by `verify.ps1 -Mode all`. The individual release mode initially reported an unused-mut warning after the last shutdown edit; that binding was corrected before the final `all` pass. The results below were observed after the final source edit. Full final command output: `.verify_all.log`.

| Check | Observed result |
|---|---|
| `verify.ps1 -Mode all` | Exit 0; completed clippy, workspace tests, full release GPU suite, ignored timing test, scratch benchmark, swapchain probe, UI typecheck/build and release workspace build. |
| Workspace clippy | `cargo clippy --workspace --all-targets -- -D warnings` passed, zero Rust warnings/errors in the final log. |
| Workspace tests | 115 passed, 0 failed; one explicitly ignored timing test subsequently executed separately. Counts: ABI 3, app 10, capture 20, CLI 4, config 22, core 26, GPU unit 14, shader integration 3, overlay 13. |
| Release GPU | 14 unit + 3 integration passed; ignored 1080p Balanced 50% timing passed. Final median motion+interpolation **1.815 ms**, range **1.576–1.905 ms**, 8 samples, NVIDIA GeForce RTX 4060 Laptop GPU. Earlier individual GPU-mode median was 1.589 ms; different runs, no before/after speedup claim. |
| Shader compiler | All fourteen shaders rebuilt successfully through `fxc /WX /O3`, both debug and release build paths. |
| UI | TypeScript no-emit check and Vite production build passed. Existing large-chunk advisory: main JS 1,136.53 kB, gzip 363.46 kB. No threshold was raised to hide it. |
| Astryx built-output check | `npm run astryx -- doctor --built dist`: exit 0, 19 pass, 0 fail, 3 warnings, 10 informational checks. Warnings concern theme/font proof and the local CLI shim on PATH. Built CSS/JS contains Astryx. This check did not inspect source JSX or establish visual/accessibility correctness. `.verify_astryx.log`. |
| Scratch benchmark | Accessible and completed. Cargo dependencies were checked to point to this workspace. Fence-measured 1080p Balanced 50% motion+interp: 1.494 ms. Synthetic translation recovered (6,-4) at 50/75/100% flow; HUD MAE 0 in that fixture. Pacer realized 60/120/144 Hz with p95 errors 0.3 microseconds. These are synthetic compute/pacer measurements. |
| Live-window benchmark limits | Foreground HWND was 0. Direct WGC failed `0x80070057`; direct DXGI failed `0x80070005`. Engine cases remained TempDisabled with 0 capture/present FPS. Therefore those rows do **not** validate active WGC/DXGI capture or on-screen smoothness, despite benchmark process exit 0. GDI direct capture worked; resize restored 800x450 after 1280x720. |
| Direct GDI pipeline | 45 source frames, 89 successful presents, 0 errors, 767.46 ms; average capture 15.90 ms, GPU+two presents 1.13 ms; measured 58.6 source / 116.0 output submissions per second. Texture nonzero checks passed. Submission/readback success does not prove displayed cadence. |
| Swapchain probe | Completed all six Default/Off and latency/wait combinations. Submission rates were 1497.5–2194.8 FPS on this inactive desktop, so they are not monitor scanout rates or evidence of VSync/VRR behavior. |
| Release artifact | `target/release/flowscale.exe`, SHA-256 `D0A72A9D7C648EEB30794C98A1B2C95B0C2E6E40F21C4A69182ADF65D7753DDF`. Built, not deployed or launched. |
| Graphify | `graph.ps1 update . --force` exit 0; 1805 nodes, 3869 edges, 100 communities. JSON integrity check: 0 dangling endpoints, 0 self loops. `graph.json`, `graph.html`, `GRAPH_REPORT.md` refreshed. Update used code AST extraction, **no LLM/token cost**; semantic docs were not refreshed. |

Graph coverage warnings are retained in `.verify_graph.log`: 38 of 129 seen files (29%) lacked supported extractors, including audit logs and HLSL/CSS; 17 code/data/declaration files yielded no symbols; community labels were regenerated heuristically rather than semantically curated. These warnings limit the map, not the source audit: shaders were read directly. No graph-integrity defect was found.

Live `%LOCALAPPDATA%\FlowScale\settings.json` was not read or modified. No installed app deployment, real-game play test, audible test, heavy local decision model, security-policy change or forced GPU reset was performed. There is no claim of full Lossless Scaling parity or exhaustive absence of other bugs.

## 17 November 2026 DXGI frame-generation stall

Blocking `AcquireNextFrame` on the shared D3D11 device stalled rendering. Zero-timeout acquisitions with bounded waiting outside DXGI removed the measured contention. Four short DXGI trials improved from 17–21 output submissions per second to 120/142, and the final 18-trial ETW matrix measured median DXGI displayed rates of 120.00/142.00 FPS from 60/71 source FPS. Matched WGC displayed 119.57/140.30 FPS. Workspace check, strict Clippy and release build passed. Workspace tests retained the known translucent-pill shader failure. Minimize/restore briefly fell back to WGC on both the preserved and corrected builds. Full measurements and limits are in `fg-task4-benchmark.md`, with raw evidence and rollback copies at `D:\flowscale-dxgi-fix-20261117`.
