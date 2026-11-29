---
name: flowscale-engine-gpu
description: Invariants for FlowScale capture, session engine, D3D11 GPU pipeline, HLSL shaders and overlay output. Use when editing crates/flowscale-core, flowscale-capture, flowscale-gpu, flowscale-overlay, flowscale-vulkan or any .hlsl file.
paths:
  - "crates/flowscale-core/**"
  - "crates/flowscale-capture/**"
  - "crates/flowscale-gpu/**"
  - "crates/flowscale-overlay/**"
  - "crates/flowscale-vulkan/**"
  - "**/*.hlsl"
---

# FlowScale engine / GPU invariants

1. **No capture locks across Present or pacing sleeps.** Release DXGI Desktop Duplication frames (`ReleaseFrame`) and WGC frame/surface borrows before `Present`, before any pacing `sleep`/wait, and on every early-return/error path.
2. **HLSL <-> Rust layout in one change.** Any change to a cbuffer field, register slot (`b#`/`t#`/`u#`/`s#`), or texture/UAV format updates the matching Rust `#[repr(C)]` struct, binding code and format constants in the same change. Respect 16-byte cbuffer packing; add/adjust size asserts.
3. **Read full diagnostics.** Decode every HRESULT (e.g. `DXGI_ERROR_ACCESS_LOST`, `DXGI_ERROR_WAIT_TIMEOUT`, `E_INVALIDARG`) and read complete rustc and `fxc` output before editing. Shaders must compile with `fxc /WX /O3`.
4. **Device-lost / access-lost are normal paths.** Recreate duplication/device state; never `unwrap()` on D3D/DXGI calls in the frame loop.
5. **Validate:** stop `flowscale.exe`, then `cargo check|clippy -D warnings|test -p <crate> --all-targets`. GPU quality/perf changes: compare against bench refs in `flowscale-hub/STATE.md` via `flowscale-hub/loop.ps1`.
