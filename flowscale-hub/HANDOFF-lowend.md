# Handoff: Low-end iGPU optimization (paste the prompt at the bottom into a new chat)

## Where we left off
- **Problem:** on a school laptop (i5-1334U, Intel Iris Xe iGPU, 128 MB dedicated VRAM, 16 GB DDR4), frame generation on "low" settings shows **fewer output FPS than the game's real FPS**.
- **Approved plan:** `C:\Users\garvana\.claude\plans\okay-then-lets-continue-swirling-map.md`. Read this first.
- **Status:** exploration is done. **No code has been changed yet.** We were about to start step 1, the cost guard.
- **Dev box:** Ryzen 7435HS + RTX 4060, with no iGPU. Iris Xe has to be emulated (`FLOWSCALE_EMULATE_IGPU`), and the user runs `flowscale.exe --bench` on the real laptop.

## Root cause (from exploration)
- **Presets never lower the cost settings.**
  - No preset sets `flow_scale` or `lsfg_performance`, so they default to 100% and Balanced (`apps/flowscale-ui/src/components/ProfileEditor.tsx:225-290`, `src/types.ts:433`, `crates/flowscale-abi/src/lib.rs:353,357`).
  - Performance only changes the search radius from 8 to 5. It still runs 4 motion-estimation dispatches (`crates/flowscale-gpu/src/lib.rs:1288,1769-1890`).
  - Luma is always full resolution in R32G32_FLOAT (`gpu/lib.rs:1556`).
- **No safeguard when the GPU is too slow.**
  - Fixed x2 always plans 2 steps (`crates/flowscale-config/src/pacer.rs:314-330`, `plan_interval`).
  - Steps that can't be generated in time are dropped as ExpiredDeadline, LatencyBackpressure or SupersededExpiredSource (`crates/flowscale-core/src/lib.rs:1277-1310, 2733-2741`). Those drops are counted in telemetry only.
- **No integrated-GPU detection.** `D3d11Context::new` (`gpu/lib.rs:161-244`) keeps only the adapter name. `pick_hardware_adapter` is at `gpu/lib.rs:2000`.

## Key code anchors
- `FgWorkEstimate` (per-stage GPU ms): `core/lib.rs:1236-1260`. The live instance is `fg_work` (~L2110). It's updated at ~L2742 via `pipeline.last_gpu_timing_sample()`.
- **Generation loop:** `sched.plan_interval(schedule_dt)` at `core/lib.rs:2707`. The step loop is at 2723-2760, and `prepare_output` at 1277.
- **Flow-scale rebuild path** (reuse for auto-degrade): `core/lib.rs:2156-2163`. It calls `invalidate_render_resources` and resets the sched and timeline. The pipeline is built at L2577 with `ComputePipeline::new_with_flow_scale`.
- **GPU timing test:** `gpu/lib.rs:2849-2905` (env `FLOWSCALE_BENCH_HEIGHT`, `FLOWSCALE_BENCH_FLOW_SCALE`, `FLOWSCALE_BENCH_PRESET`).
- **Simulator:** `C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_session_sim.rs` (also `eval_pair.rs` for PSNR). Run it via `flowscale-hub/verify.ps1 -Mode sim|bench|gpu`.

## Work order (from the plan)
1. **Cost guard** (`pacer.rs`): a pure `FgBudgetGuard` with Full, Degrade and Passthrough states.
   - Thresholds are 70% and 50% of the budget, with 0.5 s and 3 s of hysteresis.
   - `plan_interval` honours passthrough by returning one real frame.
   - **Core wiring:**
     - Feed `fg_work` plus the output interval into the guard.
     - Apply the runtime-only degrade ladder: flow 100→50→25, then Performance, then passthrough.
     - Log the reason in telemetry.
   - Add pacer tests.
2. **Cheaper low-end GPU path:**
   - Luma at flow-grid resolution.
   - R16 formats; ask `decide.ps1` whether to use them on all GPUs or only in low-end mode.
   - A 2-dispatch motion-estimation path.
   - A `FLOWSCALE_BENCH_PRESET=Low` timing variant, with a PSNR check via `eval_pair`.
3. **iGPU detection:** keep VendorId and DedicatedVideoMemory, and treat the GPU as integrated when VRAM < 512 MB.
   - New profiles get light defaults.
   - Add a "Low-end laptop" UI preset and an Information-tab hint.
   - Never silently rewrite `%LOCALAPPDATA%\FlowScale\settings.json`.
4. **Benchmarks:** `FLOWSCALE_EMULATE_IGPU=1` (10× cost by repeating dispatches).
   - Sim locked to a 30/45 FPS game, 1080p, Fixed x2, low-end preset.
   - Pass rule: presented ≥ capture in every phase.
   - Write the before/after results to `flowscale-hub/lowend_bench.md`.
5. **Real-hardware bench:** `flowscale.exe --bench` writes `flowscale-bench.txt` (adapter, VRAM, ms per stage, chosen state). The user runs it on the school laptop.
6. **Verify:** `verify.ps1 -Mode clippy` (0 warnings), then `test`, `gpu`, `sim`, `ui`, `release`.

## Rules (from AGENTS.md / MEMORY.md)
- **Graphify first:**
  - Use `.\flowscale-hub\graph.ps1 query "<question>"`, `path "<A>" "<B>"` or `explain "<Node>"` before grep or full-file reads.
  - Read `.hlsl` and `.css` directly, since graphify skips them.
  - Refresh after structural edits with `.\flowscale-hub\graph.ps1 update . --force`.
- **Skills:**
  - Use `ponytail` for the smallest root-cause diff with a focused test.
  - Prefix shell commands with `rtk`.
  - Use `unslop` only for UI polish, such as the preset button.
- **Models:**
  - **Claude:** root-cause code.
  - **`agy -p "..." --model gemini-4-hydrogen-medium`:** sim sweeps and long-log summaries, written to disk. Read at most 20 lines back. Headless runs need `--dangerously-skip-permissions`, so restrict the task to reading files and writing one output file.
  - **`flowscale-hub/decide.ps1 -Prompt "<yes/no question>"`:** returns only `"noul"` (the proceed probability). Phrase every question as yes/no.
- **Safety:**
  - Stop `flowscale.exe` before tests and release builds.
  - Keep zero compiler warnings.
  - Never print API keys.
  - Use no subagents for edits under 3 files, and pin any subagent to sonnet or haiku.

## Side notes (done, don't redo)
- **Website** https://flowscale.lol (repo `D:\flowscale-release`, deployed by a Pages workflow on `site/**`): particle ASCII headline, 2D goose and live app preview with console. Commit fe6fd77, live.
- **Optional later:** a v0.1.1 release with the summary-chip label fix (LS1 → FlowSharp).

---

## Prompt for the new chat
```
Continue the FlowScale low-end iGPU work. Read D:\flowscale\flowscale-hub\HANDOFF-lowend.md and the plan C:\Users\garvana\.claude\plans\okay-then-lets-continue-swirling-map.md first. No code was changed yet — start at step 1 (cost guard in crates/flowscale-config/src/pacer.rs + wiring in crates/flowscale-core/src/lib.rs). Use graph.ps1 before reading big files, ponytail-style minimal diffs with tests, rtk for shell, agy (gemini-4-hydrogen-medium) for sim sweeps, decide.ps1 for yes/no design gates. Goal: output FPS never below the game's FPS on an Intel Iris Xe / 128 MB VRAM laptop, proven with locked iGPU-emulated benchmarks, plus a flowscale.exe --bench I can run on the real laptop.
```
