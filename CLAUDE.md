@AGENTS.md

## Claude-specific

- `rust-review` skill: use ONLY when the user explicitly asks for an unsafe/FFI/security audit.
- `ponytail`: use ONLY when the user explicitly invokes it (applies to all code and shaders).
- `systematic-debugging`: default for any bug before editing.
- `agent-browser` CLI: runtime checks of the UI (`npm --prefix apps/flowscale-ui run dev`).
- At each task boundary, remind the user to run `/clear` before starting unrelated work.
