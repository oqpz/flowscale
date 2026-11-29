# FlowScale — Agent Guide

Windows frame-generation + upscaling app. Rust workspace (`Cargo.toml`) + HLSL shaders + React/TS settings UI.
Git repo (baseline tag `c23-baseline`); work on `fix/*` / `feat/*` branches. Live project state/bench refs: `flowscale-hub/STATE.md`.

## Workspace map

| Path | Role |
|---|---|
| `apps/flowscale-ui` | React 19 / TS / Vite settings UI, hosted in WebView2. IPC spec: `apps/flowscale-ui/IPC_CONTRACT.md`, client `src/ipc.ts` |
| `crates/flowscale-app` | Windows host exe (`flowscale.exe`): WebView2 UI host, tray, session wiring |
| `crates/flowscale-core` | Session engine: capture -> GPU -> pacing -> present loop |
| `crates/flowscale-capture` | DXGI Desktop Duplication / WGC / GDI capture backends |
| `crates/flowscale-gpu` | D3D11 pipeline + HLSL (`crates/flowscale-gpu/shaders/*.hlsl`) |
| `crates/flowscale-config` | Settings, per-game profiles, pacing config |
| `crates/flowscale-overlay` | Output/overlay window |
| `crates/flowscale-abi` | C ABI exports (`src/lib.rs`) |
| `crates/flowscale-cli` | CLI / bench entry points |
| `crates/flowscale-vulkan` | Vulkan path (experimental) |
| `flowscale-hub/` | Scripts (`verify.ps1`, `loop.ps1`), reports, bench baselines |

## Prerequisites

- Put `$env:USERPROFILE\.cargo\bin` on `PATH`.
- Stop the app before any cargo build/test or GPU timing: `Stop-Process -Name flowscale -ErrorAction SilentlyContinue`.
- Never print `OPENROUTER_API_KEY` / `LLM7_API_KEY`. Never modify `%LOCALAPPDATA%\FlowScale\settings.json` unless asked.

## Scoped validation (run only for crates you touched)

```powershell
cargo check -p <crate> --all-targets
cargo clippy -p <crate> --all-targets -- -D warnings
cargo test -p <crate> --no-fail-fast
```

`<crate>` is one of: `flowscale-abi`, `flowscale-config`, `flowscale-capture`, `flowscale-gpu`,
`flowscale-vulkan`, `flowscale-overlay`, `flowscale-core`, `flowscale-cli`, `flowscale-app`.

Shaders: compile with `fxc /WX /O3` (zero warnings). Full gate: `powershell -ExecutionPolicy Bypass -File flowscale-hub/verify.ps1 -Mode all`.

UI (`apps/flowscale-ui`, no `typecheck` script in package.json):

```powershell
node apps/flowscale-ui/node_modules/typescript/bin/tsc -p apps/flowscale-ui --noEmit   # typecheck
npm --prefix apps/flowscale-ui run build                                          # vite build
npm --prefix apps/flowscale-ui run dev                                            # browser preview (mock IPC)
```

Hooks: Stop runs `clippy -D warnings` (incl. `fxc /WX /O3` via build.rs) + UI `tsc --noEmit` on touched crates; the pre-commit gate (`.githooks/pre-commit`) also runs `cargo test --no-fail-fast`; `PreToolUse` `.claude/hooks/guard.mjs` blocks edits to baselines/bench scripts/hooks/settings and removal of `stage2_tests.rs` assertions. All exit 2 on failure.

## One-shot rules

1. **Prove root cause first.** For any bug, use the `systematic-debugging` skill: reproduce, isolate, state the cause with evidence before editing.
2. **Read full diagnostics.** Read the entire rustc error, HRESULT (decode it), and HLSL compiler output — never act on a truncated line.
3. **Surgical edits.** Smallest complete diff; reuse existing helpers; no unrequested abstractions, flags, or fallbacks. Zero warnings.
4. **Keep contracts in sync.** HLSL cbuffer/slot/format changes update the Rust structs in the same change; host IPC and `IPC_CONTRACT.md`/`src/ipc.ts` change together; `flowscale-abi` exports match their consumers.
5. **Don't stop early.** A task is done only when every touched crate passes check + clippy `-D warnings` + tests, and the UI typechecks if touched. Non-trivial fixes get a focused test.

## Domain skills

Project skills in `.claude/skills/` load by path: `flowscale-engine-gpu` (core/capture/gpu/overlay/shaders),
`flowscale-abi-ipc` (abi/app/IPC), `flowscale-ui-web` (UI app).

## Multi-Agent Network Rules

- Claude Code and Codex (gpt-6.2-sol) may edit files and run builds inside `D:\flowscale` on dedicated `fix/*` or `feat/*` branches or in isolated Git worktrees. Never work concurrently on the same working tree.
- Antigravity remains a read-only orchestrator and reviewer.
- At most 1 external review round-trip per task (`request -> review -> final fix`); never loop.
