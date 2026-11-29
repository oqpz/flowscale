---
name: flowscale-abi-ipc
description: Invariants for FlowScale's C ABI exports and the WebView2 host<->UI IPC contract. Use when editing crates/flowscale-abi, crates/flowscale-app, crates/flowscale-config, apps/flowscale-ui/src/ipc.ts or IPC_CONTRACT.md.
paths:
  - "crates/flowscale-abi/**"
  - "crates/flowscale-app/**"
  - "crates/flowscale-config/**"
  - "apps/flowscale-ui/src/ipc.ts"
  - "apps/flowscale-ui/IPC_CONTRACT.md"
---

# FlowScale ABI / IPC invariants

1. **IPC stays in sync.** Any message `type`/`payload` change in the host (`flowscale-app`) updates `apps/flowscale-ui/IPC_CONTRACT.md`, `src/ipc.ts` (including its browser mock) and the config serde types in the same change. Unknown fields must not crash either side.
2. **ABI exports stay in sync.** `#[no_mangle] extern "C"` signatures in `flowscale-abi` match every consumer/header; changing one means updating all callers in the same change.
3. **FFI pointer lifetimes.** Document who owns every pointer crossing the boundary and for how long; never return pointers into Rust temporaries; pair every allocation export with a free export from the same allocator; check null.
4. **Calling conventions.** Use `extern "C"` (or `"system"` for Win32 callbacks) consistently; `#[repr(C)]` for every struct crossing the boundary.
5. **Panic boundaries.** No panic may unwind across `extern` — wrap bodies in `std::panic::catch_unwind` (or make them infallible) and map failures to error codes/HRESULTs.

Validate: `cargo check|clippy -D warnings|test -p <crate> --all-targets`; if IPC changed, also UI typecheck. For an explicit unsafe/FFI audit request, use the `rust-review` skill.
