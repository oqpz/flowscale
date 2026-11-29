# h21: Adversarial Review of h17 Pacer Late-Reanchor (`pacer.rs`)

**Verdict:** h17 does *not* actually re-anchor phase to availability; it sets `deadline = earliest` while flooring `phase` backwards to `slot` (`pacer.rs:568-577`) and pinning `phase = target` on spacing clamps (`:565`). Because `deadline` can lead `phase` by up to `1.0T`, **3 HIGH and 1 MEDIUM regressions** break even pacing, p99, no-burst, and VSync.

## 1. [HIGH] 2–5 frame `0.75T` catch-up bursts & `0.75T->1.25T/2.20T` sawtooth
- **Refs:** `pacer.rs:562-578` (root: `:565` `phase = target`, `:569-577` floor `slot`). Codex's test (`:976`) only checked `f = 0.1T`, missing `f > 0.25T` (75% of late arrivals).
- **Timeline A (ready queue / catch-up burst, 120 Hz `T=8.333 ms`):** `last_phase=0, last_sub=0`. Frame N ready at `24.17 ms` (`2.90T`, `f=0.90`) -> `deadline=24.17`, `phase=16.67` (`2T`). Ready N+1..N+4 land at `30.42, 36.67, 42.92, 50.00 ms` -> **4 short gaps: `6.25, 6.25, 6.25, 7.08 ms`** (`0.75T x3, 0.85T`; 160 FPS burst). Old pacer: N held `0.83 ms` to `25.00`, then `8.33 ms` (`1.00T`) every frame.
- **Timeline B (single late submission, NO multi-slot stall):** `last_phase=0`, Frame 0 submitted late at `10.00 ms` (`1.20T`). Frame 1 ready at `10.17 ms`: `earliest=16.25 < 16.67` -> `:565` pins `phase=8.33 ms` (`0.95T` deficit) -> **5 short gaps: `6.25, 6.25, 6.25, 6.25, 6.67 ms`** (4 extra vs old pacer). Cliff: `10.50 ms` (`1.26T`) submission sets `phase=16.67 ms` -> 0 extra short gaps.
- **Timeline C (steady 60->120 after hitch & repeated `2.95T` slow source):** Source 1 `a=0.5` at `24.58 ms` (`2.95T`, `phase=16.67`), `a=1.0` at `30.83 ms` (`6.25 ms=0.75T`). Next steady source (`+2T`) at `41.25 ms` -> **`10.42 ms` (`1.25T`)** judder doublet (and `phase` re-anchors to `41.25` anyway). Under repeated `2.95T` source intervals (`49.17, 73.75 ms`), h17 oscillates **`6.25 -> 18.33 ms`** (`0.75T / 2.20T`) vs old pacer & true re-anchor **`8.33 -> 16.25 ms`** (`1.00T / 1.95T`, **+2.08 ms worse p99**).
- **Timeline D (fractional `60->165`, `2.75x`, `T=6.061 ms`):** 3-step source late at `slot+0.85T` compresses steps 0->1->2 to **`4.55, 4.55 ms`** (`0.75T, 0.75T`), then waits for next source (`+2.75T`) at **`7.58 ms`** (`1.25T`) — 1.67x velocity snap. Same 2x `0.75T` burst on `48->120` 3-step sources.
- **Minimal tweak:** Truly re-anchor: in `:568-577` return `(earliest, earliest)`; in `:565` set `phase = deadline` (or if keeping grid-pull only for small `f<=0.25`, cap `phase = target.max(deadline - JITTER_FRACTION * interval)`).

## 2. [HIGH] Upscaling-only (`FG Off`) drops `0.75T` floor -> `<1 ms` catch-up bursts
- **Refs:** `pacer.rs:546-548, 569-577`; `crates/flowscale-core/src/lib.rs:2981-2983`.
- **Cause:** `core` only calls `timeline.record_submission` when `fg_requested` is true; with `FG Off`, `last_submission` stays `None` so `:546` disables the `0.75T` clamp.
- **Timeline (60 Hz upscaling-only, `T=16.67 ms`):** `last_phase=0`. Frame 1 late at `49.00 ms` (`2.94T`) -> `deadline=49.00`, `phase=33.33`. Frame 2 arrives on grid at `50.00 ms` (`3.0T`): `target=50.00`, `earliest=50.00` -> **gap = `1.00 ms` (`0.06T`; down to `0.01 ms` as `f->1`)** vs old pacer `16.67 ms` (`1.00T`).
- **Minimal tweak:** Remove `if fg_requested` guard at `core/src/lib.rs:2981` + apply Finding 1 (`phase = earliest`).

## 3. [HIGH] VSync divisors (`max_frame_latency=1`) hit `LatencyBackpressure` drops
- **Refs:** `pacer.rs:565, 577`; `crates/flowscale-core/src/lib.rs:1359, 1371, 2946`.
- **Cause:** `prepare_output` waits on DXGI's waitable object with `timeout = ceil((deadline - wait_start).max(0) * 1000).clamp(1, 16)`. (a) On late re-anchor (`deadline == available <= wait_start`), timeout collapses to **`1 ms`** (old pacer gave up to `T`), dropping the frame if the prior flip is `>1 ms` away while still mutating `last_phase`. (b) During Finding 1's `0.75T` burst, `deadline - wait_start ≈ 0.75T < 1 VSync period`, guaranteeing timeouts at `max_frame_latency=1`.
- **Timeline (120 Hz, `Vsync2` 60 Hz output, `T=16.67 ms`, `max_frame_latency=1`):** Frame 0 flips at `16.67`. Frame 1 at `48.33` (`2.9T`) -> `deadline=48.33, phase=33.33`, flips at `50.00` (next VSync2 signal at `66.67`). Frame 2 ready at `49.00`: h17 gives `deadline=60.83` -> `wait_for_frame_latency(12 ms)` times out at `61.00` (`5.67 ms` early) -> **dropped**. Old pacer held Frame 1 to `50.00`, gave Frame 2 `deadline=66.67` (`16 ms` wait) -> 0 drops.
- **Minimal tweak:** Apply Finding 1 (no `0.75T` burst) and floor `core/src/lib.rs:1359` timeout to `(interval * 1000.0).ceil().clamp(1.0, 16.0)` (or commit `last_phase` only after wait succeeds).

## 4. [MEDIUM] False `ExpiredDeadline` on healthy frames & `generate: false->true`
- **Refs:** `pacer.rs:562, 569-577, 581-583`; `crates/flowscale-core/src/lib.rs:2749-2757, 2979`.
- **Timeline (120 Hz `T=8.333 ms`):** Frame N at `24.58 ms` (`2.95T`) sets `phase=16.67` (`expired_slots += 1`). Healthy Frame N+1 `8.75 ms` (`1.05T`) later at `33.33 ms` hits `earliest >= target + T` -> falsely adds `expired_slots += 1` (`ExpiredDeadline`). Same after `should_skip_fg_for_gap` (`interval=2T=16.67 ms`): a `48.33 ms` real frame floors `phase=33.33` (`1.8*T_fg` behind), making the next on-time FG frame (`65.00 ms`) log `expired_slots += 2`.
- **Minimal tweak:** Fixed automatically by Finding 1 (`phase = earliest`).

## Non-issues / Checked Clean
- **Removed `phase_ready` push (`pacer.rs:552-558`):** Net win — eliminates `1.25T` post-interpolant stalls; positive jitter still self-ratchets headroom without drift. (Minor: `:552` seed headroom is unreachable after `timeline.reset()` because Frame 1 is `alpha=1.0`, harmless since `interval=dt` gives `>=1T` margin.)
- **`SupersededExpiredSource` (`core/src/lib.rs:2895`):** Immediate presentation helps avoid cascading drops vs old `ceil` hold; the only harm after a drop is Finding 1's `0.75T` burst when `f > 0.25`.
