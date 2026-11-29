---
name: flowscale-ui-web
description: Rules for FlowScale's React/TypeScript settings UI (Vite, WebView2-hosted). Use when editing anything under apps/flowscale-ui.
paths:
  - "apps/flowscale-ui/**"
---

# FlowScale UI rules

1. **Modular React/TS.** Small focused components and hooks; typed props; no `any`; keep IPC calls behind `src/ipc.ts` — components never call `window.chrome.webview` directly.
2. **Typecheck every change:** `node apps/flowscale-ui/node_modules/typescript/bin/tsc -p apps/flowscale-ui --noEmit` (strict, `noUnusedLocals`). Build: `npm --prefix apps/flowscale-ui run build`.
3. **Runtime checks with the `agent-browser` CLI skill:** run `npm --prefix apps/flowscale-ui run dev` (browser preview uses the mock IPC in `src/ipc.ts`) and drive/inspect the page with agent-browser before reporting UI work done.
4. **IPC shape changes** follow the `flowscale-abi-ipc` skill (update `IPC_CONTRACT.md` + host together).
5. Never read `node_modules/` or `dist/`. `ponytail` passes only on explicit user invocation.
