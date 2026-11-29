# FlowScale Pacing & Latency Audit (h15, Gemini)

Ranked by **likelihood x visible stutter** (all findings backed by `file:line`; verified read-only).

## 1. DXGI `ReleaseFrame()` held across GPU `Flush()` + up-to-12 ms `Map` spin on shared context
- **Evidence:** `crates/flowscale-capture/src/lib.rs:1026,1085-1107,644-650,657-674,854-868,987-989`; `crates/flowscale-gpu/src/lib.rs:235-240`; `crates/flowscale-core/src/lib.rs:970,1694`.
- **Why it hitches:** `queue_probe()` (32 row copies + `context.Flush()`) and `finish_probe()` (up to `12 ms` `Map(DO_NOT_WAIT)` + `yield_now()` loop at MMCSS `Games` priority) execute *before* `dupl.ReleaseFrame()` (`1107`). This holds the DXGI desktop surface across GPU execution, flushes mid-pass FG commands, and hammers the `ID3D11Multithread` lock against `render_loop`. On timeout (`688`), the *next* `acquire_frame()` stalls again in `finish_probe()` (`987-989`) without acquiring a new frame.
- **Smallest fix:** Drop `src_tex`/`resource` and call `dupl.ReleaseFrame()` right after `CopySubresourceRegion` (`1095`), before probing; pipeline probe readback 1 frame behind without mid-frame `Flush()` or shared-context spin.

## 2. `poll_dxgi_frame` calls `thread::sleep(1 ms)` with no `timeBeginPeriod(1)` (15.6 ms Win11 tick)
- **Evidence:** `crates/flowscale-capture/src/lib.rs:944-959` (`954`); `crates/flowscale-config/src/app_settings.rs:142` (DXGI default); `crates/flowscale-config/src/pacer.rs:762-770` (no `timeBeginPeriod` in workspace).
- **Why it hitches:** On Win10 2004+/Win11 timer resolution is per-process, so another app's timer does not raise `flowscale.exe`'s resolution. Every `DXGI_ERROR_WAIT_TIMEOUT` sleeps up to `15.6 ms`, injecting massive capture jitter and multi-frame gaps that disable FG (`flowscale-core/src/lib.rs:1222-1238,2749-2756`). `HybridPacer`'s fallback timer (`pacer.rs:769`) has the same 15.6 ms hazard.
- **Smallest fix:** Wait with a `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` timer (~0.5 ms) in `poll_dxgi_frame`, or move DXGI duplication onto its own D3D11 device so blocking `AcquireNextFrame(timeout)` cannot stall render.

## 3. Overlay flags block Independent Flip/VRR; `SyncMode::Vsync*` stacks full QPC sleep before `Present`
- **Evidence:** `crates/flowscale-overlay/src/window.rs:142,235-237,344-345`; `crates/flowscale-core/src/lib.rs:1167-1175,1468-1477,2206`; `crates/flowscale-gpu/src/lib.rs:611-627,686-693`; `crates/flowscale-config/src/app_settings.rs:137,139`.
- **Why it hitches:** `WDA_EXCLUDEFROMCAPTURE` is forced on (`lib.rs:2206`) even under WGC (where unnecessary), plus `WS_EX_LAYERED`/`LWA_ALPHA` (`window.rs:142,344`), disqualifying DWM Independent Flip/VRR (+1-2 VBlanks latency; `SyncMode::Default` `Present(0,0)` mailbox drops/holds frames as QPC drifts across VBlanks). For `Vsync1..4`, `draw_and_present` sleeps to full `ticket.deadline` (`1468`) without `cpu_pacer_target()`'s half-refresh headroom (`1167-1175`, dead in `render_loop`; `gsync_support` is unused), causing periodic VBlank misses (2x-interval hitches).
- **Smallest fix:** Call `set_exclude_from_capture(false)` under WGC and omit `WS_EX_LAYERED` when opaque; skip/pull back QPC wait by ~0.45 refresh before `Present(sync>=1,0)` and wire `gsync_support`/`ALLOW_TEARING`.

## 4. `SetGPUThreadPriority(7)` + disabled dGPU `FgBudgetGuard` starves GPU-bound games
- **Evidence:** `crates/flowscale-gpu/src/lib.rs:241-245`; `crates/flowscale-core/src/lib.rs:1287-1289,2256`; `flowscale-hub/STATE.md:10-11` (motion 5.2-6.4 ms + interp ~1.1 ms).
- **Why it hitches:** Max WDDM priority `+7` preempts priority-`0` games every generated pair, while `budget_max_level()` returns `0` for all dGPUs (>512 MB VRAM), disabling auto-degrade completely. Under 95-99% GPU load, FG steals game GPU budget, creating irregular source cadence and input lag.
- **Smallest fix:** Lower GPU priority to `0..2` (make configurable) and enable a dGPU budget threshold (e.g. step down flow scale when FG work >60% of slot or game capture cadence degrades).

## 5. Late-frame handling: 3-slot `ceil` holds, 1.25x phase creep, and 1 ms `LatencyBackpressure` drops
- **Evidence:** `crates/flowscale-config/src/pacer.rs:484-494,545-575`; `crates/flowscale-core/src/lib.rs:1345-1373,2894-2909,2946,2981-2983,3017`; `crates/flowscale-config/src/app_settings.rs:138`.
- **Why it hitches:** (a) When `earliest >= target + interval` (even 0.1 ms past 2 slots), `present_deadline` (`pacer.rs:493,566`) `ceil`-rounds to the next slot, holding an already-late frame up to +0.99 slot (3-slot freeze). (b) A slightly late `alpha<1` sets `phase = available + 0.25*interval` (`551-564`), stretching Step 1 to `1.25*interval` and triggering `SupersededExpiredSource` (`lib.rs:2895-2903`), which drops Step 1 (the real frame) while still overwriting `previous` (`3017`). (c) `prepare_output` mutates `timeline` (`1345`) *before* `wait_for_frame_latency` and clamps timeout to `1 ms` when `deadline <= now` (`1359`), dropping late/VSync frames on `Timeout` (`1371`); default `max_frame_latency=3` (`app_settings.rs:138`) buffers up to 3 frames in DXGI.
- **Smallest fix:** Re-anchor late `earliest >= target + interval` to `earliest` (no extra-slot hold) and don't push `phase` past `deadline` on late frames; wait on frame-latency *before* advancing `timeline` with `>= interval` timeout; default `max_frame_latency` to `1..2`; `break` on superseded source.

## 6. Hot-path CPU spin (1.5 ms at MMCSS `Games`) + per-frame UAV/D2D/GDI churn
- **Evidence:** `crates/flowscale-config/src/pacer.rs:774,816-818`; `crates/flowscale-core/src/lib.rs:1425,1450-1462,2083`; `crates/flowscale-gpu/src/lib.rs:960,1193-1224`; `crates/flowscale-overlay/src/cursor.rs:30-116`.
- **Why it hitches:** `1.5 ms` spin tail burns ~22% of a core at 144 Hz at MMCSS `Games` priority, starving CPU-bound games; `draw_fps` (default on) creates a new backbuffer UAV every frame (`gpu/src/lib.rs:960`) and runs D2D `EndDraw` on digit ticks (`1223`); `scale_cursor` runs `GetIconInfo`/`CreateCompatibleDC`/`GetDIBits` every output frame even when `hCursor` is unchanged.
- **Smallest fix:** Lower `spin_threshold_sec` to `0.0005` (with high-res timer); reuse `sc.back_buffer_uav(ctx)` in `FpsOverlay` and cap FPS text redraws to ~4 Hz; cache cursor bitmap by `hCursor`.

## 7. Synchronous `ACCESS_LOST` backoff (up to 785 ms) & DXGI↔WGC cursor-toggle churn
- **Evidence:** `crates/flowscale-capture/src/lib.rs:786,992-1037`; `crates/flowscale-core/src/lib.rs:1204,1954,2356-2364,2429-2455,2678-2696,1471-1476,1540-1558`.
- **Why it hitches:** `ACCESS_LOST` always sleeps `10 ms` before retry 0 (`786,998`) and blocks synchronously up to `785 ms`, also stalling `producer.stop()` `join()` (`1954`). Cursor show/hide tears down and restarts DXGI↔WGC every 2 s (`2356,2678`), wiping `previous`/`tracker`/`timeline`. `GpuError::DeviceLost` kills the session (`1540-1558`) without restart.
- **Smallest fix:** Attempt 1 immediate `DuplicateOutput` before interruptible backoff; debounce DXGI cursor-hide retry; restart session on `DeviceLost` (bounded retries).
