# FlowScale Frame Generation: Deep Bug Hunt and Major Quality Upgrade

You are GPT 6.1 SOL (`high`) working in `d:\unlossless scale` (not a git repo). Work as long as you need, until you run out of usage. Do not stop early.

## Goal
Review the **current** code and find as many real bugs as you can in the **frame generation (FG) pipeline only**. Fix them at the root cause and make FG much better: sharper, no tearing or strips, no HUD shredding, stable pacing, and close to Lossless Scaling quality. Spatial upscalers, UI polish and unrelated settings are out of scope unless they directly affect FG.

## Read first (mandatory)
1. `AGENTS.md`, `RTK.md`, `flowscale-hub/INDEX.md`, `flowscale-hub/SHADER_MAP.md`, `flowscale-hub/AUDIT_LOG.md`.
2. `flowscale-hub/.sol_stage1_report.md`: your earlier forensics. It has findings S01 to S17, GPU repro fixtures (Appendix A), and the Stage 2 plan.
3. `flowscale-hub/.sol_stage2_mission.md`. **Stage 2 was interrupted mid-run** (the helper agent ran out of quota). The source tree may be half-edited. Your first job is to run `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast`. Diff-review what Stage 2 changed (`flowscale-hub/.stage2_*.log`, `.sol_stage2.jsonl`, `crates/flowscale-gpu/src/stage2_tests.rs`, `shaders/sdr_to_scrgb.hlsl`). Finish, fix or revert broken partial work. Known state at interruption: the `stage2_translation_range_and_grid_phases` test had 30 failures in 672 cases (a ±65 px wrap-around/aliasing vector band), and the 1080p Balanced 50% timing median was 2.107 ms against the 1.80 ms budget. Both must be resolved.
4. User evidence: the CS2 and Roblox recordings and the screenshot in `C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\.user_uploaded\` and `...\scratch\vid_analysis\` frames. Symptoms: top/bottom half of the image appears cut, enemies cut, translucent HUD pills and icons shred into strips during fast mouse pans, block artifacts, and ~71 fps feeling like ~90 fps instead of ~120+.

## Skills and tools you must use
- **ponytail**: smallest complete root-cause diff, grep callers before changing shared code, no wrapper bloat or dead fallbacks, a focused test for every non-trivial fix, and a final list of what was skipped and what risk remains.
- **rtk** (`rtk 1.2.0`): use `rtk <cmd>` for noisy commands (`rtk cargo test`, `rtk rg`). Use `rtk bypass <cmd>` if output hides failure detail.
- **graphify**: query `graphify-out/` before reading big files (`.\flowscale-hub\graph.ps1 query|path|explain ...`). Refresh after structural edits with `.\flowscale-hub\graph.ps1 update . --force`. HLSL and CSS are not indexed, so read shaders directly.
- **Decision model**: `.\flowscale-hub\decide.ps1 -Prompt "<context>"` (OpenRouter `perplexity/pplx-decider-flash-v1.3:free`, local `jevk5-9b` fallback). Set `$env:CUDA_VISIBLE_DEVICES="-1"` for the call. Consult it before every non-trivial algorithm, pacing or sync decision, and include **measured numbers** in the prompt. It returns a score only, so treat it as a signal and not proof. Never print or echo API keys. Do not touch `%LOCALAPPDATA%\FlowScale\settings.json`.
- Verification: `.\flowscale-hub\verify.ps1 -Mode clippy|test|gpu|bench|probe|ui|release|all`. Stop `flowscale.exe` first (`Stop-Process -Name flowscale -ErrorAction SilentlyContinue`). Keep `$env:USERPROFILE\.cargo\bin` on PATH.
- Run `codex exec`-style commands with stdin closed (`< NUL`) so nothing hangs.

## Scope: frame generation files
- `crates/flowscale-gpu/shaders/`: `motion_luma.hlsl`, `motion_est.hlsl`, `motion_smooth.hlsl`, `frame_interp.hlsl`
- `crates/flowscale-gpu/src/lib.rs`: `ComputePipeline` motion/interp dispatch, resource allocation, binding, timing queries, `OverlaySwapChain` present/wait
- `crates/flowscale-core/src/lib.rs`: `render_loop`, `draw_and_present`, capture producer/mailbox, history (`previous`), resource rebuilds, step scheduling
- `crates/flowscale-config/src/pacer.rs`: `HybridPacer`, `FrametimeTracker`, `InterpolationScheduler`, `QueueDrainingController`, `FrametimeProfiler`, deadline helpers
- `crates/flowscale-capture/src/lib.rs`: only the paths that feed FG (timestamps, mailbox, supersession, dedup, discontinuity)
- The FG-relevant fields of the profile/config (`frame_generation_*`, `lsfg.*`, flow scale, queue target, sync mode) through ABI, config, bridge and UI

## Known problems to fix (from the Stage 1 report; verify each against current code)
1. **Motion range (S01/S04):** vertical and diagonal fast pans of 48 to 64 px fail (0% good vectors). Needs a properly low-passed pyramid and a symmetric 2D coarse-to-fine search covering ±64 px or more on both axes, with no vector wrap/aliasing and no grid-phase bands. Keep the 1080p Balanced 50% GPU time at or below ~1.8 ms (hard limit 1.95 ms).
2. **HUD/translucent UI (S02):** the static-UI classifier flips per pixel inside one element, which shreds dark translucent pills and icons under camera pans. Build a consistent, spatially regularized structural boundary confidence without pinning moving world geometry and without hardcoded HUD rectangles.
3. **Occlusion and fallback (S03):** single forward flow, a photometric-only confidence, and a hard snap from `linearPrev` to `linearCurr` at alpha 0.5 create temporal jumps and repeated frames. Add in-bounds validity, correct source-coordinate advection, edge-aware neighbor choice and phase-continuous fallback.
4. **Pacing (S05):** the render loop retains stale deadlines (10.9 ms / 2.9 ms gaps at 144 Hz), skips interpolated steps and shows old real frames early whenever a fresh capture is waiting, and ignores the frame-latency wait result. Build one explicit absolute output timeline with deadline/age-aware step retention, a reset on discontinuity, distinct Presented/Occluded/Timeout outcomes, and no spurious sub-millisecond pulses. Preserve fractional (adaptive) and fixed multiplier semantics.
5. **Lifecycle (S06):** live flow-scale or FG-type changes clear `resources` while `previous` is still held, then unwrap `None` on an empty poll and panic. Fix coherently and add tests (pause, restart, static source).
6. **Capture and format for FG (S07/S08/S09):** HDR is only an output toggle (capture, history and interpolation are BGRA8). Handle FP16 end to end, or reject honestly. Surface the requested vs actual capture backend and fallback reason, and handle rotated DXGI outputs.
7. Anything else you find: races, handle/COM leaks, NaN/Inf, wrong barriers or bindings, constant-buffer size mismatches, off-by-one flow-grid mapping, odd resolutions, resize, device loss, stale SRV/UAV hazards, groupshared limits, uninitialized reads.

## Go beyond bug fixes: make FG much better
- Study how Lossless Scaling LSFG 3 behaves (adaptive mode, flow scale, performance mode, UI-detection behavior) and reproduce the user-visible quality: crisp edges, no ghosting, no doubled images, clean HUD, stable under mouse flicks.
- Consider: multi-level pyramid flow with temporal-style refinement, bilateral/guided flow upsampling, forward/backward consistency check at low resolution, motion-compensated disocclusion filling, per-block confidence-weighted blending, adaptive alpha shaping, gradient-aware sharpening of generated frames. Measure each candidate's GPU cost and quality and keep only what wins. Do not leave dead fallback code.
- Quality oracles: build permanent GPU tests with true composited midpoint ground truth (translation matrix both axes and diagonals, pan + translucent dark pill with white icons, moving foreground over background, thin revealed details, alpha sweep 0.25/0.49/0.50/0.51/0.75, scene cut, odd sizes, 25/50/75/100% flow, Balanced and Performance). Report PSNR/MAE and the percent of pixels with large error before and after.
- Pacing oracles: deterministic replay of 60/71/72/90 fps sources onto 144 Hz (fixed 2x and adaptive 144) with ±0.5/1/4 ms jitter, stalls, bursts and GPU work 0.5/1.8/4 ms. Assert monotonic source time, bounded output gaps, and no early old-real pulses.
- Tearing: determine and test whether any present/wait/overlay-style choice (`Present(0,0)`, tearing flag, layered/no-redirection window, HWND vs composition swapchain) contributes to a top/bottom mismatch. Check pre-Present texture vs scanout. Only change what measurement supports and justify it with the decision model.

## Rules
- Do not weaken or delete existing tests. Add failing tests first, then fix.
- Keep zero warnings: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, release GPU suite plus `balanced_1080p_motion_interp_timing -- --ignored --nocapture` (8+ samples), `fxc /WX /O3` via the normal build, and the UI build if you touch frontend code (`npx tsc --noEmit && npm run build`). Finish with `cargo build --release --workspace`.
- Record every confirmed bug and fix (severity, `file:line`, root cause, fix, test) in `flowscale-hub/AUDIT_LOG.md`, and decision-model consultations with their IDs and scores. Refresh Graphify.
- State only what you observed. Separate "proven by a test" from "needs live play-testing". The live CS2/Roblox, displayed-cadence and PresentMon results cannot be verified from here, so list them as remaining checks.
- At the end, write `flowscale-hub/CODEX_FRAMEGEN_RESULT.md` with before/after metrics, what changed, what was skipped, and remaining risks.
