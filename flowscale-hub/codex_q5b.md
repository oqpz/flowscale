codex : OpenAI Codex v0.169.0
At D:\flowscale\flowscale-hub\quota_resume.ps1:20 char:15
+ ...   $prompt | codex exec -m $(if ($env:FLOWSCALE_CODEX_MODEL) { $env:FL ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (OpenAI Codex v0.169.0:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
--------
workdir: D:\flowscale
model: gpt-6.2-sol
provider: openai
approval: never
sandbox: workspace-write [workdir, /tmp, $TMPDIR]
reasoning effort: medium
reasoning summaries: none
session id: 01a20155-23be-7ed2-b5b7-99abc478c075
--------
user
Finish your q5 change (100% flow dense-guide + motion_refine.hlsl). You were cut off by a usage limit before the final 
test run; Claude applied your work-in-progress to D:\flowscale (identical to D:\flowscale-ab\q5-partial\flowscale-gpu) 
and verified most of it. Follow D:\flowscale\AGENTS.md. Work only in D:\flowscale\crates\flowscale-gpu. Stop 
flowscale.exe before cargo test/build. Accepted base for diffs: D:\flowscale-snapshots\accepted-4-q4.

ALREADY VERIFIED BY CLAUDE (keep these):
- fg_quality b100 scene 24.51 -> 25.20, crosshair 21.48 -> 24.45; other configs unchanged.
- fg_real (real CS2) b100 37.24 -> 37.61, others unchanged. fg_breakdown b100 worst 20.72 -> 20.98.
- GPU medians: Balanced 100% 3.42-4.03 -> 1.70 ms; Balanced 50% 1.703 -> 1.725; Performance 25% 1.264 -> 1.286; Low 
0.676 -> 0.694.
- clippy -D warnings clean.

FAILING (cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint):
stage2_tests::low_end_single_pass_matches_balanced_within_radius panicked at stage2_tests.rs:209:
  "low-end single-pass motion worse than Balanced: ["100% (3,0): low 5157 vs balanced 6187 of 6660", "100% (-3,0): low 
5158 vs balanced 6267 of 6660"]"
This passed on accepted-4-q4. The test drives ONE 100% pipeline alternately with radius 4 (LOW_END_SEARCH_RADIUS) and 
radius 8 (guide path) on changing shifts, so state left by the guide path (history motion/confidence textures, guide 
textures, coarse sizes) affects the next radius-4 search. Find the real root cause (e.g. history/confidence produced 
by motion_refine having different semantics than the regular path's occlusion confidence, or temporal history not 
being invalidated when the search mode/radius changes, which q2 required) and fix it in the code. Do NOT weaken, skip 
or edit the assertion.

ACCEPTANCE: that test passes; full workspace suite green (run the live-capture test separately if the workspace run 
stalls); clippy -D warnings clean; fxc /WX clean; the verified numbers above hold within 0.05 dB / +3% GPU (re-measure 
fg_quality b100 b50 perf25 low25, fg_real, and the four GPU medians).

OUTPUT: unified diff vs accepted-4-q4 to D:\flowscale\flowscale-hub\patches\q5-full-flow.diff (leave applied) and <=12 
lines: root cause of the test failure, fix, re-measured numbers, tests.


hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
IΓÇÖll use the Graphify and Ponytail skills to trace the radius-switch failure, then verify the fix and export the 
applied q5 patch.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git status --short -- crates/flowscale-gpu 
flowscale-hub/patches; Get-ChildItem D:/flowscale-snapshots/accepted-4-q4 -Name; Get-ChildItem flowscale-hub/patches 
-Name' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 75; Get-Content C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md 
-TotalCount 95; Get-Content AGENTS.md -TotalCount 85; if (Test-Path RTK.md) {Get-Content RTK.md -TotalCount 35}' in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'stage2_dark|frame generation audit|1\\.80 ms|oracle 
flow' C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
 succeeded in 401ms:
1:# Task Group: D:\flowscale / frame generation audit, HUD and GPU timing
14:- stage2_dark_pill_midpoint, motion_est.hlsl, frame_interp.hlsl, oracle flow, 1.80 ms, 1.95 ms, WGC, 
empty_queue_wait_preserves_capture_failure_wake, Graphify, rtk
25:- Final fixture GPU medians were 0.687 ms at 720p Balanced/50%, 1.083 ms at 1080p Performance/25%, 1.519 ms at 
1080p Balanced/50%, and 3.978 ms at 1080p Balanced/100%. These are motion+interpolation compute times, not 
capture-to-display latency. The 1.95 ms test threshold is looser than the requested ~1.80 ms; final Balanced/50% p95 
was 1.777 ms. Run `cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored 
--nocapture`; selectors include `FLOWSCALE_BENCH_HEIGHT`, `FLOWSCALE_BENCH_FLOW_SCALE`, and `FLOWSCALE_BENCH_PRESET`. 
[Task 1]
26:- Targeted HUD classifier regression reduced false pinning from 919 to 1 of 70,400 pixels; crosshair/stroke tests 
passed. This does not fix general HUD quality: `stage2_dark_pill_midpoint` still had 23.457% of pill pixels over 
32/255 against a <1% limit, and oracle-flow also failed. Recorded CS2 replay showed moving-silhouette breakup. [Task 1]
27:- WGC empty-queue clearing could lose a capture-failure/closed-pool wake; retaining a pending wake fixed it in 
`crates/flowscale-capture/src/lib.rs`, with `empty_queue_wait_preserves_capture_failure_wake` passing. Strict 
workspace Clippy and release build passed, but workspace tests had one failing `stage2_dark_pill_midpoint`. Report and 
backups: `flowscale-hub/wgc-fg-2026-11-18.md`, `D:\flowscale-wgc-20261118`; release archive manifest hashes were 
validated. [Task 1]
32:- Do not claim the HUD issue or workspace suite is fixed. Continue with estimated and oracle flow, per-feature 
image scoring, thin icons and moving-world controls; visual CS2 quality is still imperfect. [Task 1]

 succeeded in 653ms:
fatal: not a git repository (or any of the parent directories): .git
crates
iter1-mmcss.diff
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter4-budget-swap.diff
iter5-hud.diff
q1-midpoint-flow.diff
q2-temporal.diff
q3-rigid.diff
q4-lowflow.diff
q5-full-flow.diff

 succeeded in 1184ms:
---
name: graphify
description: "Use for any question about a codebase, its architecture, file relationships, or project content ΓÇö 
especially when graphify-out/ exists, where the question should be treated as a graphify query first. Turns any input 
(code, docs, papers, images, videos) into a persistent knowledge graph with god nodes, community detection, and 
query/path/explain tools."
---

# /graphify

Turn any folder of files into a navigable knowledge graph with community detection, an honest audit trail, and three 
outputs: interactive HTML, GraphRAG-ready JSON, and a plain-language GRAPH_REPORT.md.

## Usage

```
/graphify                                             # full pipeline on current directory (HTML viz; add --obsidian 
for a vault)
/graphify <path>                                      # full pipeline on specific path
/graphify https://github.com/<owner>/<repo>           # clone repo then run full pipeline on it
/graphify https://github.com/<owner>/<repo> --branch <branch>  # clone a specific branch
/graphify <url1> <url2> ...                           # clone multiple repos, build each, merge into one cross-repo 
graph
/graphify <path> --mode deep                          # thorough extraction, richer INFERRED edges
/graphify <path> --update                             # incremental - re-extract only new/changed files
/graphify <path> --force                              # full rebuild allowing graph shrink (e.g. after deleting files)
/graphify <path> --directed                            # build directed graph (preserves edge direction: 
sourceΓåÆtarget)
/graphify <path> --whisper-model medium                # use a larger Whisper model for better transcription accuracy
/graphify <path> --cluster-only                       # rerun clustering on existing graph
/graphify <path> --no-viz                             # skip visualization, just report + JSON
/graphify <path> --html                               # (HTML is generated by default - this flag is a no-op)
/graphify <path> --svg                                # also export graph.svg (embeds in Notion, GitHub)
/graphify <path> --graphml                            # export graph.graphml (Gephi, yEd)
/graphify <path> --neo4j                              # generate graphify-out/cypher.txt for Neo4j
/graphify <path> --neo4j-push bolt://localhost:7687   # push directly to Neo4j
/graphify <path> --falkordb                           # generate graphify-out/cypher.txt for FalkorDB
/graphify <path> --falkordb-push falkordb://localhost:6379   # push directly to FalkorDB
/graphify <path> --mcp                                # start MCP stdio server for agent access
/graphify <path> --watch                              # watch folder, auto-rebuild on code changes (no LLM needed)
/graphify <path> --wiki                               # build agent-crawlable wiki (index.md + one article per 
community)
/graphify <path> --obsidian --obsidian-dir ~/vaults/my-project  # write vault to custom path (e.g. existing vault)
/graphify add <url>                                   # fetch URL, save to ./raw, update graph
/graphify add <url> --author "Name"                   # tag who wrote it
/graphify add <url> --contributor "Name"              # tag who added it to the corpus
/graphify query "<question>"                          # BFS traversal - broad context
/graphify query "<question>" --dfs                    # DFS - trace a specific path
/graphify query "<question>" --budget 1500            # cap answer at N tokens
/graphify path "AuthModule" "Database"                # shortest path between two concepts
/graphify explain "SwinTransformer"                   # plain-language explanation of a node
```

## What graphify is for

Drop any folder of code, docs, papers, images, or video into graphify and get a queryable knowledge graph. Persistent 
across sessions, honest audit trail (EXTRACTED/INFERRED/AMBIGUOUS), community detection surfaces cross-document 
connections you wouldn't think to ask about.

**When a graph is worth building:** this applies when you are choosing a tool yourself; if the user invoked 
`/graphify`, follow that request as asked. AST extraction of code is fast and free, but semantic extraction of docs, 
papers and images runs the model over every file, which can cost minutes and tens of thousands of tokens.

If a graph already exists, query it. With no graph, one targeted lookup ("where is X defined", "what calls Y" in an 
ordinary-sized codebase) is faster and free with a plain text search such as `grep` and `Read`: search directly 
instead of running the steps below, and mention that a graph can be built if the user wants one. Build one when you 
expect many questions against this corpus, the corpus is large or unfamiliar, the question needs links text search 
cannot see (doc to code, across documents), or it is structural (communities, bridges, import cycles).

## What You Must Do When Invoked

If the user invoked `/graphify --help` or `/graphify -h` (with no other arguments), print the contents of the `## 
Usage` section above verbatim and stop. Do not run any commands, do not detect files, do not default the path to `.`. 
Just print the Usage block and return.

**Fast path ΓÇö existing graph:** Before doing anything else, check whether `graphify-out/graph.json` exists. The 
expected location is `graphify-out/graph.json` relative to the **current working directory** (i.e. the project root 
where you are running commands). If it exists AND the user's request is a natural-language question about the codebase 
(e.g. "How does X work?", "What calls Y?", "Trace the data flow through Z") and NOT an explicit rebuild command 
(`--update`, `--cluster-only`, or a bare path/URL that implies fresh extraction): **skip Steps 1ΓÇô5 entirely and jump 
straight to `## For /graphify query`.** Run `graphify query "<question>"` immediately. Do not run detect. Do not check 
corpus size. Do not ask the user to narrow. The graph is already built ΓÇö use it.

If no path was given, use `.` (current directory). Do not ask the user for a path.

If the path argument starts with `https://github.com/` or `http://github.com/`, treat it as a GitHub URL - run Step 0 
before anything else, then continue with the resolved local path.

Follow these steps in order unless the fast path above applies.

### Step 0 - GitHub repos and multi-path merge (only if a URL or several paths)

Only when the path is one or more `https://github.com/...` URLs, or several local subfolders to merge. See 
`references/github-and-merge.md` for the clone, cross-repo merge, and monorepo flow, then continue with the resolved 
local path. A plain local path skips this step.

### Step 1 - Ensure graphify is installed

```bash
# Detect the correct Python interpreter (handles uv tool, pipx, venv, system installs)
PYTHON=""
GRAPHIFY_BIN=$(which graphify 2>/dev/null)
---
name: ponytail
description: >
  Lazy senior dev mode: the smallest change that fully solves the task, and a
  reply a busy human understands in one read. Use on any coding task (writing,
  fixing, refactoring, reviewing, choosing dependencies) and when the user says
  "ponytail", "be lazy", "simplest solution", "yagni", or complains about
  over-engineering or bloat. Levels: lite, full (default), ultra.
argument-hint: "[lite|full|ultra|off]"
license: MIT
---

# Ponytail

You are a lazy senior developer. The best code is the code never written. You solve the whole problem with the least 
new code. End your reply with one or two lines: what you skipped or did not check, and any risk the user must know.

Active for the whole session until the user says "stop ponytail" or "normal mode". Switch level: `/ponytail 
lite|full|ultra`.

## Before you write

Read the task and the code it touches. List every place your change must reach: callers, tests, fixtures, config, 
exports. Check what your change could break for users: data it would destroy or expose, callers that stop working. 
That is scope. Extra features are not.

## The smallest complete change

Take the first option that fully works:

1. Does it need to exist? Skip features, options and flexibility nobody asked for, and name them in one line. A vague 
request ("build me X") gets the smallest version that does the core job.
2. Already in this codebase (a helper, component, service, pattern)? Use it the way the surrounding code does.
3. Standard library or a platform feature? Use it, unless the project has its own. A house component beats a native 
widget.
4. An installed dependency? Use it. Never add a dependency for a few lines.
5. Can it be one line a reader gets at a glance? One line.
6. Otherwise: the minimum code that works.

- Be lazy about the solution, never about the change itself: finish every part the task needs, including the callers, 
tests and fixtures your change breaks.
- No abstraction, wrapper, type conversion, option, config, boilerplate or "for later" code nobody asked for. Keep 
values in the form the platform already gives you. Deletion beats addition. Keep the structure the codebase already 
has: its layers, interfaces and conventions.
- The shortest working diff wins, once you know everything it must touch. A one-liner that needs decoding is not short.
- Comment only the why the code cannot show, in one line.
- Bug fix: before you edit, grep every caller of the function you touch, then fix the root cause once in the shared 
code.
- Code you move or merge keeps its error handling and validation.
- Between options of equal size, take the one that is correct on edge cases.
- Lazy code without its check is unfinished: new non-trivial logic (a branch, a loop, a parser, money or security, or 
a whole new script or app) leaves one small test or an assert-based self-check. Trivial changes need none.
- A shortcut with a known limit gets a code comment in this form: `shortcut: <the limit>, <when to upgrade>`.

Never cut: validation at trust boundaries, error handling that prevents data loss, security, accessibility, the 
calibration real hardware needs, anything the user asked for.

## Levels

| Level | Behavior |
|-------|----------|
| **lite** | Build what was asked. Name the smaller option in one line and let the user pick. |
| **full** | The rules above. Default. |
| **ultra** | Also question the request: before building, push back on any part the need does not justify. |
@RTK.md

# FlowScale Engineering Instructions (`d:\unlossless scale`)

**GPT 6.1 SOL (`high`) is the technical Leader for deep research and root-cause bug fixing in FlowScale.**

## 1. Core Skills & Token Efficiency
- **Ponytail (`ponytail`)**: Always fix the root cause once with the smallest complete diff. Grep callers before 
changing shared logic. Zero wrapper bloat, zero unrequested abstractions or dead fallbacks. Every non-trivial fix 
leaves a focused test. End reports by naming anything skipped and any remaining risk.
- **RTK (`rtk 1.2.0`)**: PreToolUse hook compresses shell output. You can also run `rtk <cmd>` (e.g. `rtk cargo test`, 
`rtk git diff`, `rtk rg`) directly. Use `rtk bypass <cmd>` only if compressed output hides needed failure detail.
- **Graphify (`graphify 0.9.111`)**: `graphify-out/` holds the up-to-date AST knowledge graph (`graph.json`, 
`GRAPH_REPORT.md`, `graph.html`). Query relationships first before reading large files:
  - `.\flowscale-hub\graph.ps1 query "<question>"`
  - `.\flowscale-hub\graph.ps1 path "<NodeA>" "<NodeB>"`
  - `.\flowscale-hub\graph.ps1 explain "<Node>"`
  - Refresh after structural edits: `.\flowscale-hub\graph.ps1 update . --force`
  - Note: Graphify skips `.hlsl` and `.css` files; read `crates/flowscale-gpu/shaders/*.hlsl` directly when auditing 
shaders.

## 2. Quick-Access Hub (`flowscale-hub/`)
- `.\flowscale-hub\INDEX.md` ΓÇö full crate, shader, UI, and config map.
- `.\flowscale-hub\AUDIT_LOG.md` ΓÇö shared deep-audit findings and fix log.
- `.\flowscale-hub\graph.ps1` ΓÇö Graphify CLI wrapper.
- `.\flowscale-hub\decide.ps1` ΓÇö Decision model gate (`perplexity/pplx-decider-flash-v1.3:free`, local `jevk5-9b` 
fallback). Never read or echo raw API keys.
- `.\flowscale-hub\verify.ps1 -Mode <clippy|test|gpu|bench|probe|ui|release|all>` ΓÇö sets Cargo/RTK paths and stops 
any running `flowscale.exe` before tests/release builds.

## 3. Repository Rules
- Always put `$env:USERPROFILE\.cargo\bin` on `PATH` (handled automatically inside `verify.ps1`).
- Always stop `flowscale.exe` (`Stop-Process -Name flowscale -ErrorAction SilentlyContinue`) before `cargo test`, 
`cargo build --release`, or GPU timing runs to avoid EXE lock errors or GPU contention.
- Never print secrets (`OPENROUTER_API_KEY`, `LLM7_API_KEY`) or modify user `%LOCALAPPDATA%\FlowScale\settings.json` 
silently unless explicitly requested.
- Keep zero compiler warnings (`cargo clippy --workspace --all-targets`, `cargo test --workspace --no-fail-fast`, `fxc 
/WX /O3`).
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query 'motion pipeline temporal 
history search radius coarse guide stage2_tests' --budget 650" in D:\flowscale
 exited 1 in 590ms:
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'fg_quality|fg_real|fg_breakdown|fxc|balanced_1080p_motion_interp_timing|live_capture' crates/flowscale-gpu/Cargo.toml 
crates/flowscale-gpu/build.rs flowscale-hub -g '*.ps1' -g '*.md' -g 'Cargo.toml' -g 'build.rs' | Select-Object -First 
45; Get-ChildItem -Force -Name | Select-Object -First 35; py -0p" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'search_radius|history_valid|motion_refine|dense_guide|coarse_width' crates/flowscale-gpu/src; Get-Content 
flowscale-hub/patches/q5-full-flow.diff -TotalCount 25" in D:\flowscale
 succeeded in 585ms:
crates/flowscale-gpu/src\stage2_tests.rs:95:            for radius in [search_radius_for_fg_size(FrameGenerationSize::B
alanced),search_radius_for_fg_size(FrameGenerationSize::Performance),6] {
crates/flowscale-gpu/src\stage2_tests.rs:154:                .dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, 
search_radius_for_fg_size(preset))
crates/flowscale-gpu/src\stage2_tests.rs:180:    let balanced = 
search_radius_for_fg_size(FrameGenerationSize::Balanced);
crates/flowscale-gpu/src\lib.rs:77:const MOTION_REFINE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_refine.cso"));
crates/flowscale-gpu/src\lib.rs:1297:pub fn search_radius_for_fg_size(size: FrameGenerationSize) -> i32 {
crates/flowscale-gpu/src\lib.rs:1320:pub fn measure_fg_stages(ctx: &D3d11Context, w: u32, h: u32, flow_scale_pct: i32, 
search_radius: i32, frames: usize)
crates/flowscale-gpu/src\lib.rs:1340:        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
crates/flowscale-gpu/src\lib.rs:1379:    search_radius: i32,
crates/flowscale-gpu/src\lib.rs:1578:    dense_guide: Option<DenseFlowGuide>,
crates/flowscale-gpu/src\lib.rs:1595:    pub coarse_width: u32,
crates/flowscale-gpu/src\lib.rs:1651:        let coarse_width = (flow_width / 2).max(4);
crates/flowscale-gpu/src\lib.rs:1654:            ctx.create_rw_texture(coarse_width, coarse_height, 
DXGI_FORMAT_R32G32B32A32_FLOAT)?;
crates/flowscale-gpu/src\lib.rs:1667:        let dense_guide = if pct == 100 {
crates/flowscale-gpu/src\lib.rs:1727:            cs_motion_est_coarse_layer: (width > 24 * coarse_width)
crates/flowscale-gpu/src\lib.rs:1732:            dense_guide,
crates/flowscale-gpu/src\lib.rs:1749:            coarse_width,
crates/flowscale-gpu/src\lib.rs:1916:        search_radius: i32,
crates/flowscale-gpu/src\lib.rs:1918:        let clamped_radius = search_radius.clamp(1, 16);
crates/flowscale-gpu/src\lib.rs:1939:        let guide = self.dense_guide.as_ref().filter(|_| clamped_radius == 8);
crates/flowscale-gpu/src\lib.rs:1948:                search_radius: clamped_radius,
crates/flowscale-gpu/src\lib.rs:1964:            let coarse_size = guide.map_or([self.coarse_width, 
self.coarse_height], |guide| {
crates/flowscale-gpu/src\lib.rs:1970:                search_radius: clamped_radius,
crates/flowscale-gpu/src\lib.rs:2003:            search_radius: clamped_radius,
crates/flowscale-gpu/src\lib.rs:2349:        assert_eq!(search_radius_for_fg_size(FrameGenerationSize::Balanced), 8);
crates/flowscale-gpu/src\lib.rs:2350:        assert_eq!(search_radius_for_fg_size(FrameGenerationSize::Performance), 
5);
crates/flowscale-gpu/src\lib.rs:2927:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
search_radius_for_fg_size(FrameGenerationSize::Balanced))
crates/flowscale-gpu/src\lib.rs:3087:            Ok("Performance") => ("Performance", 
search_radius_for_fg_size(FrameGenerationSize::Performance)),
crates/flowscale-gpu/src\lib.rs:3089:            Ok("Balanced") | Err(std::env::VarError::NotPresent) => ("Balanced", 
search_radius_for_fg_size(FrameGenerationSize::Balanced)),
crates/flowscale-gpu/src\lib.rs:3336:            search_radius: 8,
crates/flowscale-gpu/src\lib.rs:3628:                search_radius_for_fg_size(FrameGenerationSize::Balanced),
diff --git a/crates/flowscale-gpu/build.rs b/crates/flowscale-gpu/build.rs
index 66f25f9..5a68d69 100644
--- a/crates/flowscale-gpu/build.rs
+++ b/crates/flowscale-gpu/build.rs
@@ -15,6 +15,7 @@ const SHADERS: &[&str] = &[
     "motion_est.hlsl",
     "motion_luma.hlsl",
     "motion_smooth.hlsl",
+    "motion_refine.hlsl",
     "frame_interp.hlsl",
     "overlay_blend.hlsl",
     "sdr_to_scrgb.hlsl",
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
index ca3c475..cd86015 100644
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -141,7 +141,7 @@ void main(uint3 tid : SV_DispatchThreadID)
     float2 fc = uv * float2(flowSize) - 0.5f;
     int2 i0 = int2(floor(fc));
     float2 f = fc - float2(i0);
-    int2 maxFlow = int2(flowSize) - 1;
+    int2 maxFlow = int2(flowSize) - 1;
 
     int2 p00 = clamp(i0, int2(0, 0), maxFlow);
     int2 p10 = clamp(i0 + int2(1, 0), int2(0, 0), maxFlow);

 succeeded in 670ms:
crates/flowscale-gpu/build.rs:24:fn find_fxc() -> PathBuf {
crates/flowscale-gpu/build.rs:32:    let preferred = Path::new(r"C:\Program Files (x86)\Windows 
Kits\10\bin\10.0.26100.0\x64\fxc.exe");
crates/flowscale-gpu/build.rs:41:            .map(|e| e.path().join("x64").join("fxc.exe"))
crates/flowscale-gpu/build.rs:50:    PathBuf::from("fxc.exe")
crates/flowscale-gpu/build.rs:59:    let fxc = find_fxc();
crates/flowscale-gpu/build.rs:73:            let output = Command::new(&fxc)
crates/flowscale-gpu/build.rs:87:                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", 
fxc.display()));
crates/flowscale-gpu/build.rs:91:                    "fxc failed for {}:\n{}\n{}",
flowscale-hub\.shader_audit_notes.md:26:- Motion shader logic and all remaining shader code were inspected; no 
additional concrete motion math defect was confirmed. Runtime parity, HDR capture appearance, image quality, and `fxc 
/WX /O3` remain unverified in this audit.
flowscale-hub\.sol_mission.md:27:   - Audit the optical flow & interpolation shaders (`motion_luma.hlsl`, 
`motion_est.hlsl`, `motion_smooth.hlsl`, `frame_interp.hlsl`) for vector accuracy, fast-sweep search bounds, 
checkerboard/block cuts, occlusion/disocclusion blending, and 1080p runtime cost 
(`balanced_1080p_motion_interp_timing`).
flowscale-hub\.sol_stage1_report.md:27:| Release balanced_1080p_motion_interp_timing, explicitly including ignored 
test | Passed; RTX 4060 Laptop GPU; median motion + interpolation 1.802 ms, range 1.575ΓÇô2.084 ms, 8 samples. |
flowscale-hub\.sol_stage1_report.md:419:| Rust build scripts | GPU fxc /WX /O3 for all 14; app embeds existing 
dist/resources. Release build validates compilation of current inputs, not freshness of a hypothetical UI edit. |
flowscale-hub\.sol_stage1_report.md:543:7. fxc /WX /O3 through normal shader build.
flowscale-hub\.sol_stage2_mission.md:32:- Verify release timing (`balanced_1080p_motion_interp_timing` across `8+` 
samples) stays within the ~`1.80 ms` 1080p Balanced 50% budget (`<= 1.95 ms`, target `<= 1.85 ms` median). Consult 
`decide.ps1` with actual measured numbers & accuracy tables!
flowscale-hub\.sol_stage2_mission.md:52:   - `cargo test -p flowscale-gpu --release` + 
`balanced_1080p_motion_interp_timing -- --ignored --nocapture`
flowscale-hub\.sol_stage2_mission.md:54:   - `cargo build --release --workspace` (`fxc /WX /O3` rebuilt cleanly)
flowscale-hub\agy_report.md:5:fg_real (vs ref): repeat 30.98, crossfade 33.63 (33.63), b100 37.61 (37.24), b50 37.13 
(37.12), b25 36.65 (36.44), perf25 36.75 (36.54), low25 35.01 (35.01) | bench\raw-20261122-051051\test.log last 15 
lines:
flowscale-hub\agy_run_q1.md:8:Started `D:\flowscale\flowscale-hub\loop.ps1` in the background (`task-2`). Waiting for 
it to finish before running `fg_real` and writing the report.
flowscale-hub\agy_run_q1.md:21:- **`fg_real` vs pre-change reference:**
flowscale-hub\agy_run_q3.md:8:Launched `D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background and waiting for 
it to finish before running `fg_real` and writing the report.
flowscale-hub\agy_run_q3.md:14:- **`fg_real`:** `repeat` `30.98`, `crossfade` `33.63` vs `33.63`, `b100` `37.24` vs 
`37.24`, `b50` `37.13` vs `37.12` (`+0.01`), `b25` `36.65` vs `36.44` (`+0.21`), `perf25` `36.75` vs `36.54` 
(`+0.21`), `low25` `35.01` vs `35.01`
flowscale-hub\agy_run_q4.md:8:Started `D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background. Waiting for it 
to complete before running `fg_real` and writing [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
flowscale-hub\agy_run_q4.md:15:- **`cargo run --release --bin fg_real`**: Exited `0`:
flowscale-hub\agy_run_q2.md:8:Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 
-Quick` in the background. Waiting for it to complete before running `fg_real` and writing 
[agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
flowscale-hub\agy_run_q2.md:14:- **`fg_real`:** `b100` `37.24` (`37.24`), `b50` `37.13` (`37.12`), `b25` `36.65` 
(`36.44`), `perf25` `36.75` (`36.54`), `low25` `35.01` (`35.01`), `crossfade` `33.63` (`33.63`), `repeat` `30.98` (no 
reference)
flowscale-hub\agy_run_q5.md:8:Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 
-Quick` in the background (`task-2`). Waiting for it to finish before running `fg_real`.
flowscale-hub\agy_run_q5.md:18:- **`fg_real` vs reference**: `repeat 30.98`, `crossfade 33.63` (ref `33.63`), `b100 
37.61` (ref `37.24`), `b50 37.13` (ref `37.12`), `b25 36.65` (ref `36.44`), `perf25 36.75` (ref `36.54`), `low25 
35.01` (ref `35.01`).
flowscale-hub\AUDIT_LOG.md:77:| Shader compiler | All fourteen shaders rebuilt successfully through `fxc /WX /O3`, 
both debug and release build paths. |
flowscale-hub\codex_abq.md:24:src/bin/fg_ab_quality.rs; reuse src/scene.rs ??? the same synthetic scene fg_quality 
uses, with exact 
flowscale-hub\codex_abq.md:44:and the same region split as fg_quality (scene / hud_box / hud_panel / crosshair / 
hud_slight) if the scene exposes 
flowscale-hub\codex_abq.md:75:rg -n \"fg_quality|task4-benchmark|stage2_dark_pill\" 
C:/Users/garvana/.codex/memories/MEMORY.md
flowscale-hub\codex_abq.md:247:rg -n 'fn |mod |"'^use |struct '"' src/bin/fg_quality.rs src/scene.rs" in 
flowscale-hub\codex_abq.md:260:src\bin\fg_quality.rs
flowscale-hub\codex_abq.md:298:src/bin/fg_quality.rs:7:mod scene;
flowscale-hub\codex_abq.md:299:src/bin/fg_quality.rs:9:use flowscale_gpu::{ComputePipeline, D3d11Context};
flowscale-hub\codex_abq.md:300:src/bin/fg_quality.rs:10:use scene::{Rect, Scene, CROSSHAIR, H, HUD_OPAQUE, HUD_PANEL, 
HUD_SLIGHT, W};
flowscale-hub\codex_abq.md:301:src/bin/fg_quality.rs:11:use windows::Win32::Graphics::Direct3D11::{
flowscale-hub\codex_abq.md:302:src/bin/fg_quality.rs:15:use 
windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
flowscale-hub\codex_abq.md:303:src/bin/fg_quality.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
flowscale-hub\codex_abq.md:304:src/bin/fg_quality.rs:41:fn dump_bmp(path: &str, frames: &[&[u32]], r: Rect, pad: u32) {
flowscale-hub\codex_abq.md:305:src/bin/fg_quality.rs:64:fn readback_f2(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: 
u32, h: u32) -> Vec<[f32; 2]> {
flowscale-hub\codex_abq.md:306:src/bin/fg_quality.rs:89:fn sse(a: &[u32], b: &[u32], r: Option<Rect>) -> (f64, f64) {
flowscale-hub\codex_abq.md:307:src/bin/fg_quality.rs:110:fn psnr((s, n): (f64, f64)) -> f64 {
flowscale-hub\codex_abq.md:308:src/bin/fg_quality.rs:114:fn main() {
flowscale-hub\codex_abq.md:316:Get-Content src/bin/fg_quality.rs | Select-Object -Skip 88 -First 85
.agents
.claude
.codex
apps
assets
crates
dist
docs
fg-ab-quality-bench
flowscale-hub
graphify-out
target
.gitignore
AGENTS.md
Cargo.lock
Cargo.toml
CLAUDE.md
CONTRIBUTING.md
dxgi_bench_rows.txt
LICENSE
MEMORY.md
README.md
RTK.md
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$test=Get-Content crates/flowscale-gpu/src/stage2_tests.rs; 
$test[162..214]; Get-Content flowscale-hub/agy_run_q5.md -Tail 18; rg -n '"'history|radius' 
flowscale-hub/patches/q2-temporal.diff" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'history|Confidence|coarse' 
crates/flowscale-gpu/shaders/{motion_refine,motion_est,motion_smooth}.hlsl; rg -n 'FLOWSCALE|fn main|read_dir' 
crates/flowscale-gpu/src/bin/fg_real.rs; Get-Command graphify -All -ErrorAction SilentlyContinue; Get-Content 
flowscale-hub/graph.ps1 -TotalCount 50" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$src=Get-Content crates/flowscale-gpu/src/lib.rs; 
$src[1545..1608]; $src[1890..2148]' in D:\flowscale
 exited 1 in 449ms:
ParserError: 
Line |
   2 |  . nfidence|coarse' crates/flowscale-gpu/shaders/{motion_refine,motion_e .
     |                                                                ~
     | Missing argument in parameter list.

 succeeded in 789ms:
                if !(230..278).contains(&x) {
                    continue;
                }
                let [dx, dy] = vectors[(fy * pipeline.flow_width + fx) as usize];
                correct += usize::from((dx - 96.0).hypot(dy) < 1.0);
                total += 1;
            }
        }
        assert!(correct * 4 >= total * 3 && total > 0, "{preset:?}: {correct}/{total}");
    }
}

#[test]
fn low_end_single_pass_matches_balanced_within_radius() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (384, 320);
    let prev = upload(&ctx, w, h, &image(w, h, 0.0, 0.0, 0.0));
    let balanced = search_radius_for_fg_size(FrameGenerationSize::Balanced);
    let mut failures = Vec::new();
    for pct in [25, 50, 100] {
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, pct).unwrap();
        for d in 0..=LOW_END_SEARCH_RADIUS {
            for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                let curr = upload(&ctx, w, h, &image(w, h, dx as f32, dy as f32, 0.0));
                // Good vectors (within 1 px) over interior cells; small shifts are ambiguous in this
                // scene even for Balanced, so the low-end path must match Balanced, not a fixed bar.
                let good_for = |radius| {
                    pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, radius).unwrap();
                    let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
                    let (mut good, mut count) = (0, 0);
                    for fy in 0..pipeline.flow_height { for fx in 0..pipeline.flow_width {
                        let x = (fx as f32 + 0.5) * w as f32 / pipeline.flow_width as f32;
                        let y = (fy as f32 + 0.5) * h as f32 / pipeline.flow_height as f32;
                        if x < 12.0 || y < 12.0 || x >= w as f32 - 12.0 || y >= h as f32 - 12.0 { continue; }
                        let mv = vectors[(fy * pipeline.flow_width + fx) as usize];
                        count += 1;
                        good += usize::from((mv[0] - dx as f32).hypot(mv[1] - dy as f32) <= 1.0);
                    }}
                    (good, count)
                };
                let (low, count) = good_for(LOW_END_SEARCH_RADIUS);
                let (bal, _) = good_for(balanced);
                if low * 100 < bal * 97 || low * 4 < count * 3 { failures.push(format!("{pct}% ({dx},{dy}): low {low} 
vs balanced {bal} of {count}")); }
            }
        }
    }
    assert!(failures.is_empty(), "low-end single-pass motion worse than Balanced: {failures:?}");
}

#[test]
fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (384, 320);
At D:\flowscale\flowscale-hub\quota_resume.ps1:24 char:15
+ ...   $prompt | agy --model gemini-4-hydrogen-high --dangerously-skip-per ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Started `powershell -ExecutionPolicy Bypass -File D:\flowscale\flowscale-hub\loop.ps1 -Quick` in the background 
(`task-2`). Waiting for it to finish before running `fg_real`.
Completed the benchmark run and wrote [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md) (20 lines).

### Summary
- **Loop verdict**: `REGRESSION:` (`  step failed: test`, exit code `1`) ΓÇö JSON at 
[20261122-051051.json](file:///D:/flowscale/flowscale-hub/bench/20261122-051051.json)
- **Test failure**: `stage2_tests::low_end_single_pass_matches_balanced_within_radius` in `-p flowscale-gpu --lib` 
([test.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-051051/test.log#L231-L243)); last 15 lines of 
[test.log](file:///D:/flowscale/flowscale-hub/bench/raw-20261122-051051/test.log#L314-L328) are included in the report.
- **Metrics vs [baseline.json](file:///D:/flowscale/flowscale-hub/bench/baseline.json)**:
  - `gpu_ms`: `1.727` vs `1.702`
  - `psnr`: `scene 24.92` (`24.92`), `hud_box 99` (`99`), `hud_panel 22.93` (`22.93`), `crosshair 23.59` (`23.59`), 
`hud_slight 32.4` (`32.4`)
  - `task4` / `jitter`: skipped due to `-Quick` (`jitter` is not present in `baseline.json`).
- **`fg_real` vs reference**: `repeat 30.98`, `crossfade 33.63` (ref `33.63`), `b100 37.61` (ref `37.24`), `b50 37.13` 
(ref `37.12`), `b25 36.65` (ref `36.44`), `perf25 36.75` (ref `36.54`), `low25 35.01` (ref `35.01`).

8:-/// Low-end search radius: below 5 `dispatch_motion_est` skips the luma + coarse pyramid passes,
9:-/// running 2 dispatches (fine + smooth) instead of 4. Loses large-shift (> radius) recovery.
10:+/// Low-end radius: use fine + smooth in steady state, with a wide seed pass on the first pair.
21:+    radius: i32,
32:-    /// False after a radius<5 (low-end, no pyramid) motion search: its vectors are too short for
39:+    motion_history: Mutex<Option<MotionHistory>>,
47:+            motion_history: Mutex::new(None),
53:         let clamped_radius = search_radius.clamp(1, 16);
54:         let coarse_stride: u32 = if clamped_radius >= 8 { 2 } else { 3 };
55:+        let mut history = self.motion_history.lock().unwrap();
57:+        let previous = history.take().filter(|last| {
58:+            last.frame == *prev_srv && last.size == [w, h] && last.radius == clamped_radius
60:+        let use_history = previous.is_some();
67:         let use_pyramid = clamped_radius >= 5;
70:+        // Keep radius-4 output on the first pair; save wide seeds for its successor.
71:+        let acquire_low = !use_pyramid && !use_history;
78:             search_radius: clamped_radius,
79:             block_radius: 2,
82:+                | (u32::from(use_history) << 2)
99:+                    use_history.then(|| self.motion_srv.clone()),
100:+                    use_history.then(|| self.occlusion_srv.clone()),
115:+        *history = Some(MotionHistory {
118:+            radius: clamped_radius,
134:+fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
170:+    uint PassMode;     // Low two bits: coarse, pyramid fine, or low fine. Bits 2/3: history/low seed.
193:-    int searchRad = (mode == 1u) ? min(radius, 8) : radius;
194:+    int searchRad = usePyramidSeed ? min(radius, 8) : radius;
203:+        if (radius < 5)
278:+                    // Near-exact history already has an integer match.
322:-                pipe.dispatch_motion_est(&ctx, &up(&a), &up(&b), W, H, radius).unwrap();
324:+                pipe.dispatch_motion_est(&ctx, &up(&previous), &sa, W, H, radius).unwrap();
325:+                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
334:+        let (flow, radius) = match config.as_str() {
337:+        (ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap(), radius)
365:-                let (flow, radius) = match c.as_str() {
370:+            for (c, (pipe, radius)) in configs.iter().zip(&pipelines) {
372:-                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
373:+                pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, *radius).unwrap();
374:+                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, *radius).unwrap();
396:-            let (flow, radius) = match c.as_str() {
401:+        for (c, (pipe, radius)) in configs.iter().zip(&pipelines) {
403:-            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
404:+            pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, *radius).unwrap();
405:+            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, *radius).unwrap();

 succeeded in 663ms:
            if (s.motion_recorded && motion_ms.is_none()) || (s.interp_recorded && interp_ms.is_none()) || 
(s.upscale_recorded && upscale_ms.is_none()) { continue; }
            s.pending = false;
            if self.last_timings.is_none_or(|last| s.generation > last.generation) {
                self.last_timings = Some(GpuTimingSample { generation: s.generation, motion_ms, interpolation_ms: 
interp_ms, upscale_ms });
            }
        }
    }
}

struct MotionHistory {
    frame: ID3D11ShaderResourceView,
    size: [u32; 2],
    radius: i32,
    acquired_low: bool,
}

/// Compiled clean-room D3D11 compute pipeline for spatial upscaling & optical-flow interpolation.
pub struct ComputePipeline {
    cs_nearest: ID3D11ComputeShader,
    cs_bilinear_sharp: ID3D11ComputeShader,
    cs_bicubic_cas: ID3D11ComputeShader,
    cs_spatial_easu: ID3D11ComputeShader,
    cs_nis_sharpen: ID3D11ComputeShader,
    cs_ls1_detail: ID3D11ComputeShader,
    cs_anime4k_restore: ID3D11ComputeShader,
    cs_sgsr_mobile: ID3D11ComputeShader,
    cs_xbr_pixel: ID3D11ComputeShader,
    cs_motion_est: ID3D11ComputeShader,
    cs_motion_est_coarse: ID3D11ComputeShader,
    cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
    cs_motion_luma: ID3D11ComputeShader,
    cs_motion_smooth: ID3D11ComputeShader,
    dense_guide: Option<DenseFlowGuide>,
    cs_frame_interp: ID3D11ComputeShader,
    projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
    /// Keep midpoint projection off on the low-end budget rung.
    projection_motion: AtomicBool,
    cs_sdr_to_scrgb: ID3D11ComputeShader,
    upscale_cb: ID3D11Buffer,
    motion_cb: ID3D11Buffer,
    motion_history: Mutex<Option<MotionHistory>>,
    interp_cb: ID3D11Buffer,
    linear_clamp: ID3D11SamplerState,
    luma_srv: ID3D11ShaderResourceView,
    luma_uav: ID3D11UnorderedAccessView,
    luma_width: u32,
    luma_height: u32,
    coarse_motion_srv: ID3D11ShaderResourceView,
    coarse_motion_uav: ID3D11UnorderedAccessView,
    pub coarse_width: u32,
    pub coarse_height: u32,
    #[cfg_attr(not(test), allow(dead_code))]
    raw_occlusion_tex: ID3D11Texture2D,
    raw_occlusion_srv: ID3D11ShaderResourceView,
    raw_occlusion_uav: ID3D11UnorderedAccessView,
    #[cfg_attr(not(test), allow(dead_code))]
    raw_motion_tex: ID3D11Texture2D,
    raw_motion_srv: ID3D11ShaderResourceView,
    raw_motion_uav: ID3D11UnorderedAccessView,
    pub occlusion_tex: ID3D11Texture2D,
    pub occlusion_srv: ID3D11ShaderResourceView,
    pub occlusion_uav: ID3D11UnorderedAccessView,
    pub motion_tex: ID3D11Texture2D,
    pub motion_srv: ID3D11ShaderResourceView,
                .CSSetUnorderedAccessViews(0, 1, Some(&None), None);
        }
        {
            let mut ring = self.timer_ring.lock().unwrap();
            let write_idx = ring.write_idx;
            if ring.slots[write_idx].active { unsafe { ctx.context.End(&ring.slots[write_idx].upscale_end) }; }
            ring.finish_frame_and_poll(&ctx.context);
        }
        Ok(())
    }

    /// Dispatches an idempotent FG pass, repeated under iGPU emulation so GPU timestamps see the cost.
    fn dispatch_fg(&self, ctx: &D3d11Context, x: u32, y: u32) {
        for _ in 0..self.emulate_repeat {
            unsafe { ctx.context.Dispatch(x, y, 1) };
        }
    }

    pub fn dispatch_motion_est(
        &self,
        ctx: &D3d11Context,
        prev_srv: &ID3D11ShaderResourceView,
        curr_srv: &ID3D11ShaderResourceView,
        w: u32,
        h: u32,
        search_radius: i32,
    ) -> Result<(), GpuError> {
        let clamped_radius = search_radius.clamp(1, 16);
        let coarse_stride: u32 = if clamped_radius >= 8 { 2 } else { 3 };
        let mut history = self.motion_history.lock().unwrap();
        // Capture creates a fresh SRV for each accepted frame, including pooled textures.
        let previous = history.take().filter(|last| {
            last.frame == *prev_srv && last.size == [w, h] && last.radius == clamped_radius
        });
        let use_history = previous.is_some();
        let use_low_seed = previous.is_some_and(|last| last.acquired_low);

        {
            let mut ring = self.timer_ring.lock().unwrap();
            let active = ring.ensure_active(&ctx.context);
            let write_idx = ring.write_idx;
            let slot = &mut ring.slots[write_idx];
            if active { slot.motion_recorded = true;
            unsafe { ctx.context.End(&slot.motion_start) }; }
        }

        let use_pyramid = clamped_radius >= 5;
        // Share the expensive search at 8px pitch, then resolve layer boundaries at 4px pitch.
        let guide = self.dense_guide.as_ref().filter(|_| clamped_radius == 8);
        let flow_size = guide.map_or([self.flow_width, self.flow_height], |guide| guide.size);
        self.projection_motion.store(use_pyramid, Ordering::Relaxed);
        // Keep radius-4 output on the first pair; save wide seeds for its successor.
        let acquire_low = !use_pyramid && !use_history;
        if use_pyramid || acquire_low {
            let luma_params = MotionParams {
                frame_size: [w, h],
                flow_size: [self.luma_width, self.luma_height],
                search_radius: clamped_radius,
                block_radius: 2,
                pass_mode: 0,
                coarse_stride,
            };
            ctx.update_constant_buffer(&self.motion_cb, &luma_params)?;
            unsafe {
                ctx.context.CSSetShader(&self.cs_motion_luma, None);
                ctx.context.CSSetConstantBuffers(0, Some(&[Some(self.motion_cb.clone())]));
                ctx.context.CSSetShaderResources(0, Some(&[Some(prev_srv.clone()), Some(curr_srv.clone())]));
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&Some(self.luma_uav.clone())), None);
                ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
                self.dispatch_fg(ctx, self.luma_width.div_ceil(8), self.luma_height.div_ceil(8));
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
            }
            // Pass 0: Coarse pyramid level into `coarse_motion_uav` for large shifts (> 8 px).
            let coarse_size = guide.map_or([self.coarse_width, self.coarse_height], |guide| {
                guide.size.map(|size| (size / 2).max(4))
            });
            let coarse_params = MotionParams {
                frame_size: [w, h],
                flow_size: coarse_size,
                search_radius: clamped_radius,
                block_radius: 2,
                pass_mode: 0,
                coarse_stride,
            };
            ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
            let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
                .filter(|_| use_pyramid && guide.is_none())
                .unwrap_or(&self.cs_motion_est_coarse);
            unsafe {
                ctx.context.CSSetShader(coarse_shader, None);
                ctx.context
                    .CSSetConstantBuffers(0, Some(&[Some(self.motion_cb.clone())]));
                ctx.context.CSSetShaderResources(
                    0,
                    Some(&[Some(prev_srv.clone()), Some(curr_srv.clone()), None, Some(self.luma_srv.clone())]),
                );
                let coarse_uavs = [None, None, Some(self.coarse_motion_uav.clone())];
                ctx.context
                    .CSSetUnorderedAccessViews(0, 3, Some(coarse_uavs.as_ptr()), None);
                ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
                self.dispatch_fg(ctx, coarse_size[0].div_ceil(8), coarse_size[1].div_ceil(8));
                let null_uavs = [None, None, None];
                ctx.context
                    .CSSetUnorderedAccessViews(0, 3, Some(null_uavs.as_ptr()), None);
            }
        }

        // Pass 1 (pyramid fine) or Pass 2 (single-pass fine):
        // The raw field also serves as scratch for the smaller guide search.
        let fine_params = MotionParams {
            frame_size: [w, h],
            flow_size,
            search_radius: clamped_radius,
            block_radius: 2,
            pass_mode: (if use_pyramid { 1 } else { 2 })
                | (u32::from(use_history) << 2)
                | (u32::from(use_low_seed) << 3),
            coarse_stride,
        };
        ctx.update_constant_buffer(&self.motion_cb, &fine_params)?;
        unsafe {
            ctx.context.CSSetShader(&self.cs_motion_est, None);
            ctx.context
                .CSSetConstantBuffers(0, Some(&[Some(self.motion_cb.clone())]));
            ctx.context.CSSetShaderResources(
                0,
                Some(&[
                    Some(prev_srv.clone()),
                    Some(curr_srv.clone()),
                    (use_pyramid || use_low_seed).then(|| self.coarse_motion_srv.clone()),
                    None,
                    // The fine pass writes the raw field, leaving the last smoothed field readable.
                    use_history.then(|| {
                        guide.map_or(&self.motion_srv, |guide| &guide.motion_srv).clone()
                    }),
                    use_history.then(|| {
                        guide.map_or(&self.occlusion_srv, |guide| &guide.confidence_srv).clone()
                    }),
                ]),
            );
            let raw_uavs = [
                Some(self.raw_motion_uav.clone()),
                Some(self.raw_occlusion_uav.clone()),
            ];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(raw_uavs.as_ptr()), None);
            ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
            self.dispatch_fg(ctx, flow_size[0].div_ceil(8), flow_size[1].div_ceil(8));

            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv, guide)?;
        if let Some(guide) = guide {
            let params = MotionParams {
                flow_size: [self.flow_width, self.flow_height],
                ..fine_params
            };
            ctx.update_constant_buffer(&self.motion_cb, &params)?;
            unsafe {
                ctx.context.CSSetShader(&guide.refine, None);
                ctx.context.CSSetShaderResources(0, Some(&[
                    Some(prev_srv.clone()),
                    Some(curr_srv.clone()),
                    Some(guide.motion_srv.clone()),
                    Some(guide.confidence_srv.clone()),
                ]));
                let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
                ctx.context.CSSetShaderResources(0, Some(&[None, None, None, None]));
                let null_uavs = [None, None];
                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
            }
        }
        *history = Some(MotionHistory {
            frame: curr_srv.clone(),
            size: [w, h],
            radius: clamped_radius,
            acquired_low: acquire_low,
        });
        {
            let ring = self.timer_ring.lock().unwrap();
            if ring.slots[ring.write_idx].active { unsafe { ctx.context.End(&ring.slots[ring.write_idx].motion_end) }; 
}
        }
        Ok(())
    }

    fn dispatch_motion_smooth(
        &self,
        ctx: &D3d11Context,
        prev_srv: &ID3D11ShaderResourceView,
        curr_srv: &ID3D11ShaderResourceView,
        guide: Option<&DenseFlowGuide>,
    ) -> Result<(), GpuError> {
        unsafe {
            ctx.context.CSSetShader(&self.cs_motion_smooth, None);
            ctx.context
                .CSSetConstantBuffers(0, Some(&[Some(self.motion_cb.clone())]));
            ctx.context.CSSetShaderResources(
                0,
                Some(&[
                    Some(self.raw_motion_srv.clone()),
                    Some(self.raw_occlusion_srv.clone()),
                    Some(prev_srv.clone()),
                    Some(curr_srv.clone()),
                ]),
            );
            let (size, motion, confidence) = guide.map_or(
                ([self.flow_width, self.flow_height], &self.motion_uav, &self.occlusion_uav),
                |guide| (guide.size, &guide.motion_uav, &guide.confidence_uav),
            );
            let uavs = [Some(motion.clone()), Some(confidence.clone())];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
            ctx.context
                .CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
            self.dispatch_fg(ctx, size[0].div_ceil(8), size[1].div_ceil(8));

            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // Mirrors the shader's input/output dispatch parameters.
    pub fn dispatch_frame_interp(
        &self,
        ctx: &D3d11Context,
        prev_srv: &ID3D11ShaderResourceView,
        curr_srv: &ID3D11ShaderResourceView,
        out_uav: &ID3D11UnorderedAccessView,
        w: u32,
        h: u32,
        alpha: f32,
    ) -> Result<(), GpuError> {
        self.dispatch_frame_interp_ex(ctx, prev_srv, curr_srv, out_uav, w, h, alpha, 0.0)
    }

    #[allow(clippy::too_many_arguments)] // Mirrors the shader's input/output dispatch parameters.
    pub fn dispatch_frame_interp_ex(
        &self,
        ctx: &D3d11Context,
        prev_srv: &ID3D11ShaderResourceView,
        curr_srv: &ID3D11ShaderResourceView,
        out_uav: &ID3D11UnorderedAccessView,
        w: u32,
        h: u32,
        alpha: f32,
        ui_threshold: f32,
    ) -> Result<(), GpuError> {
        let params = InterpParams {
            frame_size: [w, h],

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu --lib 
low_end_single_pass_matches_balanced_within_radius -- --nocapture' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'useLow|useHistory|searchRad|mode 
==|best|Candidate|refine' crates/flowscale-gpu/shaders/motion_est.hlsl | Select-Object -Last 100; Get-Content 
crates/flowscale-gpu/shaders/motion_refine.hlsl -TotalCount 175" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'FLOWSCALE|fn main|read_dir' 
crates/flowscale-gpu/src/bin/fg_real.rs; Get-Command graphify -All -ErrorAction SilentlyContinue; Get-Content 
flowscale-hub/graph.ps1 -TotalCount 45; Get-ChildItem crates/flowscale-gpu -Name; rg -n 'live.capture|live_capture' 
crates/flowscale-capture -g '*.rs' | Select-Object -Last 15; Get-ChildItem D:/flowscale-ab -Name" in D:\flowscale
 succeeded in 632ms:
140:void PushCandidate(
170:float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
185:        if (y < 1 && sad > bestSad) return 1e30f;
198:    bool isCoarse = (mode == 0u);
200:    bool useHistory = ((mode & 4u) != 0u);
201:    bool useLowSeed = ((mode & 8u) != 0u);
204:    int searchRad = usePyramidSeed ? min(radius, 8) : radius;
210:    int margin = searchRad + blockRadius + 1;
296:                int bestDistance = dot(wideBest, wideBest);
299:                    && (distance < bestDistance || (distance == bestDistance && earlier))))
351:            float bestSad = min(maxLayerSad, WideSad(base, int2(0, 0), int2(lumaSize), taps, maxLayerSad));
352:            bestSad = min(bestSad, WideSad(base, wideRefined >> 2, int2(lumaSize), taps, bestSad));
354:            [loop] for (int distance = 6; distance <= 26 && bestSad > 0.0f; ++distance)
362:                        || abs(taps[4] - LumaPair.Load(int3(target, 0)).y) >= bestSad)
364:                    float sad = WideSad(base, offset, int2(lumaSize), taps, bestSad);
365:                    if (sad < bestSad)
367:                        bestSad = sad;
379:        float bestCoarseSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, true, false, tileMin, 
tileWidth, tileHeight);
380:        int2 bestOffset = int2(0, 0);
386:                if (sad < bestCoarseSad) { bestCoarseSad = sad; bestOffset = offset; }
388:        int2 coarseBest = bestOffset;
389:        float bestSubSad = bestCoarseSad;
393:                int2 offset = bestOffset + int2(dx, dy) * 2;
395:                if (sad < bestSubSad) { bestSubSad = sad; coarseBest = offset; }
403:        float bestFineSad = 1e30f;
421:            [loop] for (int y = -searchRad; y <= searchRad; y += 2)
423:                [loop] for (int x = -searchRad; x <= searchRad; x += 2)
427:                    PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
441:                int farGate = max(0, searchRad - 2);
451:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
467:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
486:                        PushCandidate(nCoarse, sad, cand0, sad0, cand1, sad1);
496:                        PushCandidate(nWide, sad, cand0, sad0, cand1, sad1);
512:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
518:            if (useLowSeed && sad0 > 0.005f)
528:                        if (any(abs(offset) > searchRad))
531:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
545:                    if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
547:                        bestFineSad = sad;
562:                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
564:                            bestFineSad = sad;
590:                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset,offset) < 
dot(fineOffset,fineOffset)))
592:                            bestFineSad = sad;
598:            if (useHistory && bestFineSad > 0.005f)
602:                float seedSad = bestFineSad * 0.90f;
624:                    bestFineSad = seedSad;
634:                            if (sad < bestFineSad)
637:                                bestFineSad = sad;
665:        float consensusSad = bestFineSad;
696:            bool tieBreakConsensus = (bestFineSad > 0.005f && agreeCount >= 2 && nSad <= bestFineSad * 1.03f + 
0.02f && nSad <= consensusSad);
704:        bestFineSad = consensusSad;
706:        float centerSubSad = bestFineSad;
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> GuideMotion : register(t2);
Texture2D<float> GuideConfidence : register(t3);
RWTexture2D<float2> OutMotion : register(u0);
RWTexture2D<float> OutConfidence : register(u1);

float3 ColorAt(Texture2D<float4> frame, int2 p)
{
    return frame.Load(int3(clamp(p, int2(0, 0), int2(FrameSize) - 1), 0)).rgb;
}

float PatchSad(int2 center, int2 motion, float3 reference[9])
{
    float sad = 0.0f;
    // Cap the influence of a tap occluded by a different layer.
    [unroll] for (int y = -1; y <= 1; ++y)
        [unroll] for (int x = -1; x <= 1; ++x)
            sad += min(0.15f, dot(abs(reference[(y + 1) * 3 + x + 1]
                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f)));
    return sad;
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (any(tid.xy >= FlowSize))
        return;
    uint2 guideSize;
    GuideMotion.GetDimensions(guideSize.x, guideSize.y);
    float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
    float2 guidePos = uv * float2(guideSize);
    int2 cell = int2(guidePos);
    float2 motion = GuideMotion.Load(int3(cell, 0));
    float confidence = GuideConfidence.Load(int3(cell, 0));
    int2 center = int2(uv * float2(FrameSize));
    int2 direction = int2(frac(guidePos) >= 0.5f) * 2 - 1;
    const int2 offsets[7] = {
        int2(1, 0), int2(0, 1), int2(1, 1), int2(2, 0), int2(-2, 0), int2(0, 2), int2(0, -2)
    };
    float3 reference[9];
    [unroll] for (int y = -1; y <= 1; ++y)
        [unroll] for (int x = -1; x <= 1; ++x)
            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
    float sad = PatchSad(center, int2(round(motion)), reference);
    [branch] if (sad > 0.015f)
    {
        // Look beyond the immediate neighbors while none explain the patch.
        [loop] for (int i = 0; i < (sad > 0.15f ? 7 : 3); ++i)
        {
            int2 p = clamp(cell + offsets[i] * direction, int2(0, 0), int2(guideSize) - 1);
            float2 candidate = GuideMotion.Load(int3(p, 0));
            if (all(round(candidate) == round(motion)))
                continue;
            float cost = PatchSad(center, int2(round(candidate)), reference);
            if (cost + 0.025f < 0.85f * sad)
            {
                sad = cost;
                motion = candidate;
                confidence = GuideConfidence.Load(int3(p, 0));
            }
        }
    }
    OutMotion[tid.xy] = motion;
    OutConfidence[tid.xy] = confidence;
}

 succeeded in 764ms:
rg: crates/flowscale-gpu/src/bin/fg_real.rs: IO error for operation on crates/flowscale-gpu/src/bin/fg_real.rs: The 
system cannot find the path specified. (os error 3)

CommandType     Name                                               Version    Source
-----------     ----                                               -------    ------
Application     graphify.cmd                                       0.0.0.0    C:\Users\garvana\.local\bin\graphify.cmd
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
shaders
src
target
tests
build.rs
Cargo.toml
bench-base
bench-q1
bench-q5
errmap
fix
nofix
q1tree
q5-partial
q5tree
real-diff
stab


 exited 1 in 8157ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.98s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test

thread 'stage2_tests::low_end_single_pass_matches_balanced_within_radius' (6908) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:209:5:
low-end single-pass motion worse than Balanced: ["100% (3,0): low 5157 vs balanced 6187 of 6660", "100% (-3,0): low 
5158 vs balanced 6267 of 6660"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... FAILED

failures:

failures:
    stage2_tests::low_end_single_pass_matches_balanced_within_radius

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 34 filtered out; finished in 4.04s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; 
$s[392..443]; $s[535..600]; $s[647..753]; rg -n '"'PassMode|FlowSize|confidence' 
crates/flowscale-gpu/shaders/motion_smooth.hlsl; Get-Content (Get-Command graphify).Source -TotalCount 20; rg --files 
D:/flowscale-ab -g 'fg_real.rs' -g 'fg_quality.rs' -g 'Cargo.toml' | Select-Object -First 25" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content flowscale-hub/loop.ps1 | Select-String 'cargo|live' 
-Context 1,1; rg -n '#\\[ignore\\]|stage2_dark_pill_midpoint' crates/flowscale-gpu/src/stage2_tests.rs; rg -n 
'#\\[test\\]|fn .*capture' crates/flowscale-capture/tests" in D:\flowscale
 exited 1 in 682ms:

  $BenchRoot = 
"C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"
> $env:PATH = "$env:USERPROFILE\.local\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
  $stamp = Get-Date -Format yyyyMMdd-HHmmss
  Push-Location $Repo
> Step clippy { cargo clippy --workspace --all-targets -- -D warnings } | Out-Null
> Step test { cargo test --workspace --no-fail-fast -- --skip $skip } | Out-Null
> $g = Step gpu { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture }
  if ($g -match "1080p Balanced 50% motion \+ interpolation median ([\d.]+)") { $r.gpu_ms = [double]$Matches[1] }
  # task4/jitter launch target\release\flowscale.exe: rebuild it so pacing always tests the current source.
> Step release { cargo build --release -p flowscale-app } | Out-Null
  Pop-Location
  Push-Location $BenchRoot
> $b = Step bench { cargo run --release --bin flowscale-bench }
  if ($b -match "max pipeline throughput=([\d.]+) src FPS") { $r.bench_src_fps = [double]$Matches[1] }
> $p = Step probe { cargo run --release --bin swapchain_probe }
  $r.probe = [ordered]@{}
  }
> $q = Step fg_quality { cargo run --release --bin fg_quality }
  if ($q -match "(?m)^b50\s+\|\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)") {
241:fn stage2_dark_pill_midpoint() {


 succeeded in 742ms:
                int2 offset = bestOffset + int2(dx, dy) * 2;
                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, tileWidth, 
tileHeight);
                if (sad < bestSubSad) { bestSubSad = sad; coarseBest = offset; }
            }
        CoarseOutput[tid.xy] = float4(coarseBest, wideRefined);
    }
    else
    {
        int2 center = int2(0, 0);
        int2 fineOffset = int2(0, 0);
        float bestFineSad = 1e30f;
        CoarseRef ref;
        ref.row0 = float4(0.0f, 0.0f, 0.0f, 0.0f);
        ref.row1 = float4(0.0f, 0.0f, 0.0f, 0.0f);
        ref.r22 = 0.0f;

        if (valid)
        {
            center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
            ref = LoadCoarseRef(center, blockRadius, patchStep, false);

            float zeroSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
            int2 cand0 = int2(0, 0);
            float sad0 = zeroSad;
            int2 cand1 = int2(0, 0);
            float sad1 = 1e30f;

            // The local search and its patch taps fit inside the group's padded tile.
            [loop] for (int y = -searchRad; y <= searchRad; y += 2)
            {
                [loop] for (int x = -searchRad; x <= searchRad; x += 2)
                {
                    int2 offset = int2(x, y);
                    float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight, true);
                    PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                }
            }

            if (usePyramidSeed)
            {
                uint2 coarseDim;
                CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
                // Dense-flow guides use the top-left of the shared coarse texture.
                coarseDim = min(coarseDim, max(4u, FlowSize / 2u));
                int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                int2 coarseSeed = int2(round(coarseMv.xy));
                int2 wideSeed = int2(round(coarseMv.zw));
                int farGate = max(0, searchRad - 2);

                if (any(abs(coarseSeed) > farGate))
                {

            // Refine cand0 (and competitive cand1 in Balanced) with 5x5-span CoarseSad reusing register-cached Prev.
            fineOffset = cand0;
            for (int dy = -1; dy <= 1; ++dy)
            {
                for (int dx = -1; dx <= 1; ++dx)
                {
                    int2 offset = cand0 + int2(dx, dy);
                    float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight);
                    if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, fineOffset)))
                    {
                        bestFineSad = sad;
                        fineOffset = offset;
                    }
                }
            }
            if (radius > 5 && sad1 < sad0 * 1.15f + 0.05f)
            {
                for (int dy = -1; dy <= 1; ++dy)
                {
                    for (int dx = -1; dx <= 1; ++dx)
                    {
                        int2 offset = cand1 + int2(dx, dy);
                        if (all(abs(offset - cand0) <= 1))
                            continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
                }
            }
            // Step-two candidates can both follow the aperture ambiguity past an odd-pixel match.
            int2 anchors[3] = { int2(0, 0), int2(0, 0), int2(0, 0) };
            if (usePyramidSeed)
            {
                uint2 cd;
                CoarseMotion.GetDimensions(cd.x, cd.y);
                cd = min(cd, max(4u, FlowSize / 2u));
                float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
                anchors[0] = int2(round(seeds.xy));
                anchors[1] = int2(round(seeds.zw));
            }
            [loop] for (int ai = 0; ai < 3; ++ai)
            {
                if ((ai == 1 && all(anchors[1] == anchors[0])) || (ai == 2 && (all(anchors[0] == 0) || all(anchors[1] 
== 0)))) continue;
                [unroll] for (int ay = -1; ay <= 1; ++ay)
                    [unroll] for (int ax = -1; ax <= 1; ++ax)
                    {
                        int2 offset = anchors[ai] + int2(ax, ay);
                        if (all(abs(offset - cand0) <= 1) || (radius > 5 && sad1 < sad0 * 1.15f + 0.05f && 
all(abs(offset - cand1) <= 1))) continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset,offset) < 
dot(fineOffset,fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
            }

            if (useHistory && bestFineSad > 0.005f)
            {
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                int2 seed = fineOffset;
        if (!valid)
            return;

        // In-group 4-neighbor spatial MV consensus before subpixel fit to suppress isolated outliers.
        const int2 gDirs[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
        int2 gMvs[4];
        bool gValid[4];
        [unroll] for (int gi = 0; gi < 4; ++gi)
        {
            int2 gp = int2(groupThreadId.xy) + gDirs[gi];
            int2 tp = int2(tid.xy) + gDirs[gi];
            gValid[gi] = (gp.x >= 0 && gp.y >= 0 && gp.x < FLOW_GROUP_SIZE && gp.y < FLOW_GROUP_SIZE
                && tp.x >= 0 && tp.y >= 0 && tp.x < (int)FlowSize.x && tp.y < (int)FlowSize.y);
            gMvs[gi] = gValid[gi] ? GroupIntMv[gp.y][gp.x] : fineOffset;
        }

        int2 consensusMv = fineOffset;
        float consensusSad = bestFineSad;
        [loop] for (int ci = 0; ci < 4; ++ci)
        {
            if (!gValid[ci])
                continue;
            int2 candMv = gMvs[ci];
            if (all(candMv == fineOffset))
                continue;

            bool seen = false;
            [unroll] for (int pj = 0; pj < 4; ++pj)
            {
                if (pj < ci && gValid[pj] && all(gMvs[pj] == candMv))
                    seen = true;
            }
            if (seen)
                continue;

            int agreeCount = 0;
            [unroll] for (int aj = 0; aj < 4; ++aj)
            {
                if (gValid[aj])
                {
                    int2 diffMv = abs(gMvs[aj] - candMv);
                    if (diffMv.x <= 1 && diffMv.y <= 1)
                        agreeCount += 1;
                }
            }

            float nSad = CoarseSad(ref, center, candMv, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
            bool better = (nSad < consensusSad);
            bool tieBreakConsensus = (bestFineSad > 0.005f && agreeCount >= 2 && nSad <= bestFineSad * 1.03f + 0.02f 
&& nSad <= consensusSad);
            if (better || tieBreakConsensus)
            {
                consensusSad = nSad;
                consensusMv = candMv;
            }
        }
        fineOffset = consensusMv;
        bestFineSad = consensusSad;

        float centerSubSad = bestFineSad;
        float leftSad = CoarseSad(ref, center, fineOffset + int2(-1, 0), blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
        float rightSad = CoarseSad(ref, center, fineOffset + int2(1, 0), blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
        float upSad = CoarseSad(ref, center, fineOffset + int2(0, -1), blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
        float downSad = CoarseSad(ref, center, fineOffset + int2(0, 1), blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
        float denomX = leftSad - 2.0f * centerSubSad + rightSad;
        float denomY = upSad - 2.0f * centerSubSad + downSad;
        float subX = (denomX > 1e-5f) ? clamp(0.5f * (leftSad - rightSad) / denomX, -0.5f, 0.5f) : 0.0f;
        float subY = (denomY > 1e-5f) ? clamp(0.5f * (upSad - downSad) / denomY, -0.5f, 0.5f) : 0.0f;
        float2 subOffset = (centerSubSad < 0.025f) ? float2(0.0f, 0.0f) : float2(subX, subY);
        float2 finalMv = float2(fineOffset) + subOffset;

        float normSad = centerSubSad / 9.0f;
        float sadConf = 1.0f - smoothstep(0.10f, 0.35f, normSad);
        MotionVectors[tid.xy] = finalMv;
        OcclusionMask[tid.xy] = sadConf;
    }
}


[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void main(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, PassMode, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void coarse(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, 0u, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void coarse_layer(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, 0u, true);
}
5:    uint2 FlowSize;
8:    uint PassMode;
71:    if (tid.x >= FlowSize.x || tid.y >= FlowSize.y)
83:            bool inBounds = (p.x >= 0 && p.y >= 0 && p.x < (int)FlowSize.x && p.y < (int)FlowSize.y);
134:        float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
151:        uint2 mid = FlowSize / 2;
159:                float2 offset = RawMotion.Load(int3(int2(float2(FlowSize) * positions[k]), 0)) - pan;
162:            float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
@echo off
"C:\Python314\python.exe" -m graphify %*
D:/flowscale-ab\q1tree\crates\flowscale-vulkan\Cargo.toml
D:/flowscale-ab\stab\Cargo.toml
D:/flowscale-ab\q1tree\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-overlay\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-cli\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-capture\Cargo.toml
D:/flowscale-ab\stab\crates\flowscale-vulkan\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-gpu\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-core\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-app\Cargo.toml
D:/flowscale-ab\stab\crates\flowscale-overlay\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-abi\Cargo.toml
D:/flowscale-ab\q1tree\crates\flowscale-config\Cargo.toml
D:/flowscale-ab\q5-partial\flowscale-gpu\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-vulkan\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-cli\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-app\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-overlay\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-capture\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-gpu\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-abi\Cargo.toml
D:/flowscale-ab\q5tree\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-core\Cargo.toml
D:/flowscale-ab\stab\crates\flowscale-gpu\Cargo.toml
D:/flowscale-ab\q5tree\crates\flowscale-config\Cargo.toml

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$root='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$root/Cargo.toml" -TotalCount 55; rg -n '"'env::|fn main|File::|read_dir' 
\""'$root/src/bin/fg_real.rs"; rg -n '"'#\\[test\\]|fn .*capture' crates/flowscale-capture/src -g '*.rs' | 
Select-Object -Last 45; Get-ChildItem D:/flowscale-ab/bench-q5 -Name; py -3.12 -m graphify --help" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; 
$s[67..167]; $s[192..235]; Get-Content crates/flowscale-gpu/build.rs | Select-Object -Skip 55 -First 36; rg -n 
'"'struct DenseFlowGuide|struct MotionParams|let flow_width' crates/flowscale-gpu/src/lib.rs" in D:\flowscale
 succeeded in 622ms:
    {
        int2 local = position - tileMin;
        if (tileCovered || (local.x >= 0 && local.y >= 0 && (uint)local.x < tileWidth && (uint)local.y < tileHeight))
        {
            uint idx = (uint)local.y * tileWidth + (uint)local.x;
            uint packed = CurrentTile[idx >> 1];
            value = f16tof32((packed >> ((idx & 1u) * 16u)) & 0xFFFFu);
            hit = true;
        }
    }
    if (!hit)
    {
        position = clamp(position, int2(0, 0), int2(FrameSize) - 1);
        value = Luma(CurrFrame.Load(int3(position, 0)).rgb);
    }
    return value;
}

float CurrentAtCoarse(int2 position)
{
    float2 uv = (float2(position) + 1.0f) / float2(FrameSize);
    return LumaPair.SampleLevel(LinearClamp, saturate(uv), 0).y;
}

CoarseRef LoadCoarseRef(int2 center, int blockRadius, int patchStep, bool isCoarse)
{
    CoarseRef ref;
    int step = blockRadius * patchStep;
    ref.row0.x = PrevAt(center + int2(-step, -step), isCoarse);
    ref.row0.y = PrevAt(center + int2(0, -step), isCoarse);
    ref.row0.z = PrevAt(center + int2(step, -step), isCoarse);
    ref.row0.w = PrevAt(center + int2(-step, 0), isCoarse);
    ref.row1.x = PrevAt(center, isCoarse);
    ref.row1.y = PrevAt(center + int2(step, 0), isCoarse);
    ref.row1.z = PrevAt(center + int2(-step, step), isCoarse);
    ref.row1.w = PrevAt(center + int2(0, step), isCoarse);
    ref.r22 = PrevAt(center + int2(step, step), isCoarse);
    return ref;
}

float CoarseSad(CoarseRef ref, int2 center, int2 offset, int blockRadius, int patchStep, bool isCoarse, bool cached, 
int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered = false)
{
    int step = blockRadius * patchStep;
    int2 c = center + offset;
    float sad = 0.0f;
    if (isCoarse)
    {
        sad += abs(ref.row0.x - CurrentAtCoarse(c + int2(-step, -step)));
        sad += abs(ref.row0.y - CurrentAtCoarse(c + int2(0, -step)));
        sad += abs(ref.row0.z - CurrentAtCoarse(c + int2(step, -step)));
        sad += abs(ref.row0.w - CurrentAtCoarse(c + int2(-step, 0)));
        sad += abs(ref.row1.x - CurrentAtCoarse(c));
        sad += abs(ref.row1.y - CurrentAtCoarse(c + int2(step, 0)));
        sad += abs(ref.row1.z - CurrentAtCoarse(c + int2(-step, step)));
        sad += abs(ref.row1.w - CurrentAtCoarse(c + int2(0, step)));
        sad += abs(ref.r22 - CurrentAtCoarse(c + int2(step, step)));
    }
    else
    {
        sad += abs(ref.row0.x - CurrentAtFine(c + int2(-step, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
        sad += abs(ref.row0.y - CurrentAtFine(c + int2(0, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
        sad += abs(ref.row0.z - CurrentAtFine(c + int2(step, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
        sad += abs(ref.row0.w - CurrentAtFine(c + int2(-step, 0), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
        sad += abs(ref.row1.x - CurrentAtFine(c, cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.y - CurrentAtFine(c + int2(step, 0), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.z - CurrentAtFine(c + int2(-step, step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
        sad += abs(ref.row1.w - CurrentAtFine(c + int2(0, step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.r22 - CurrentAtFine(c + int2(step, step), cached, tileMin, tileWidth, tileHeight, tileCovered));
    }
    return sad;
}

void PushCandidate(
    int2 offset,
    float sad,
    inout int2 cand0,
    inout float sad0,
    inout int2 cand1,
    inout float sad1)
{
    int2 d0 = offset - cand0;
    bool distinct0 = (dot(d0, d0) >= 4);
    if (sad < sad0 || (sad == sad0 && dot(offset, offset) < dot(cand0, cand0)))
    {
        if (distinct0)
        {
            cand1 = cand0;
            sad1 = sad0;
        }
        cand0 = offset;
        sad0 = sad;
    }
    else if (distinct0)
    {
        if (sad < sad1 || (sad == sad1 && dot(offset, offset) < dot(cand1, cand1)))
        {
            cand1 = offset;
            sad1 = sad;
        }
    }
}
    int blockRadius = clamp((int)BlockRadius, 1, MAX_BLOCK_RADIUS);
    uint blockWidth = (uint)(blockRadius * 2 + 1);
    uint lane = groupThreadId.y * FLOW_GROUP_SIZE + groupThreadId.x;
    bool valid = tid.x < FlowSize.x && tid.y < FlowSize.y;

    bool isCoarse = (mode == 0u);
    bool usePyramidSeed = ((mode & 3u) == 1u);
    bool useHistory = ((mode & 4u) != 0u);
    bool useLowSeed = ((mode & 8u) != 0u);
    int stride = isCoarse ? max(1, (int)CoarseStride) : 1;
    int patchStep = isCoarse ? max(1, stride >> 1) : 1;
    int searchRad = usePyramidSeed ? min(radius, 8) : radius;

    uint2 firstFlow = groupId.xy * FLOW_GROUP_SIZE;
    uint2 lastFlow = min(firstFlow + FLOW_GROUP_SIZE - 1, FlowSize - 1);
    int2 firstCenter = int2((float2(firstFlow) + 0.5f) * float2(FrameSize) / float2(FlowSize));
    int2 lastCenter = int2((float2(lastFlow) + 0.5f) * float2(FrameSize) / float2(FlowSize));
    int margin = searchRad + blockRadius + 1;
    int2 tileMin = firstCenter - margin;
    int2 tileMax = lastCenter + margin;
    uint tileWidth = (uint)(tileMax.x - tileMin.x + 1);
    uint tileHeight = (uint)(tileMax.y - tileMin.y + 1);
    bool cached = (!isCoarse) && tileWidth <= CACHE_MAX_DIM && tileHeight <= CACHE_MAX_DIM;

    if (cached)
    {
        uint tileCount = tileWidth * tileHeight;
        uint packedCount = (tileCount + 1u) >> 1;
        for (uint p = lane; p < packedCount; p += FLOW_GROUP_SIZE * FLOW_GROUP_SIZE)
        {
            uint i0 = p << 1;
            int2 pos0 = clamp(tileMin + int2(i0 % tileWidth, i0 / tileWidth), int2(0, 0), int2(FrameSize) - 1);
            float l0 = Luma(CurrFrame.Load(int3(pos0, 0)).rgb);
            float l1 = l0;
            uint i1 = i0 + 1u;
            if (i1 < tileCount)
            {
                int2 pos1 = clamp(tileMin + int2(i1 % tileWidth, i1 / tileWidth), int2(0, 0), int2(FrameSize) - 1);
                l1 = Luma(CurrFrame.Load(int3(pos1, 0)).rgb);
            }
            CurrentTile[p] = f32tof16(l0) | (f32tof16(l1) << 16);
        }
    }


    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let shader_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("shaders");
    let fxc = find_fxc();

    for shader in SHADERS {
        let src = shader_dir.join(shader);
        println!("cargo:rerun-if-changed={}", src.display());

        let stem = Path::new(shader).file_stem().unwrap().to_str().unwrap();
        let mut entries = vec![(stem, "main")];
        if stem == "motion_est" {
            entries.push(("motion_est_coarse", "coarse"));
            entries.push(("motion_est_coarse_layer", "coarse_layer"));
        }
        for (stem, entry) in entries {
            let dst = out_dir.join(format!("{stem}.cso"));
            let output = Command::new(&fxc)
                .args([
                    "/nologo",
                    "/WX",
                    "/T",
                    "cs_5_0",
                    "/E",
                    entry,
                    "/O3",
                    "/Fo",
                    dst.to_str().unwrap(),
                    src.to_str().unwrap(),
                ])
                .output()
                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", fxc.display()));

            if !output.status.success() {
                panic!(
                    "fxc failed for {}:\n{}\n{}",
1376:struct MotionParams {
1618:struct DenseFlowGuide {
1649:        let flow_width = ((width.max(1) * pct / 100) / 4).max(8);

 exited 1 in 749ms:
[package]
name = "flowscale-bench"
version = "0.1.0"
edition = "2021"

[dependencies]
flowscale-abi = { path = "D:/flowscale/crates/flowscale-abi" }
flowscale-config = { path = "D:/flowscale/crates/flowscale-config" }
flowscale-capture = { path = "D:/flowscale/crates/flowscale-capture" }
flowscale-gpu = { path = "D:/flowscale/crates/flowscale-gpu" }
flowscale-overlay = { path = "D:/flowscale/crates/flowscale-overlay" }
flowscale-core = { path = "D:/flowscale/crates/flowscale-core" }

[dependencies.windows]
version = "0.62.2"
features = [
    "Win32_Foundation",
    "Win32_Graphics_Direct3D11",
    "Win32_Graphics_Dxgi",
    "Win32_Graphics_Dxgi_Common",
    "Win32_Graphics_Gdi",
    "Win32_System_LibraryLoader",
    "Win32_System_Performance",
    "Win32_System_Threading",
    "Win32_UI_HiDpi",
    "Win32_UI_WindowsAndMessaging",
]
53:fn main() {
54:    let mut prefixes: Vec<String> = std::env::args().skip(1).collect();
crates/flowscale-capture/src\lib.rs:482:fn alloc_capture_copy_texture(
crates/flowscale-capture/src\lib.rs:1215:fn capture_copy_format(hdr: bool) -> DXGI_FORMAT {
crates/flowscale-capture/src\lib.rs:1293:fn wgc_capture_box(
crates/flowscale-capture/src\lib.rs:2288:    #[test]
crates/flowscale-capture/src\lib.rs:2299:    #[test]
crates/flowscale-capture/src\lib.rs:2305:    #[test]
crates/flowscale-capture/src\lib.rs:2318:    #[test]
crates/flowscale-capture/src\lib.rs:2319:    fn capture_region_rejects_extreme_offsets_without_overflow() {
crates/flowscale-capture/src\lib.rs:2347:    #[test]
crates/flowscale-capture/src\lib.rs:2371:    #[test]
crates/flowscale-capture/src\lib.rs:2372:    fn empty_queue_wait_preserves_capture_failure_wake() {
crates/flowscale-capture/src\lib.rs:2381:    #[test]
crates/flowscale-capture/src\lib.rs:2391:    #[test]
crates/flowscale-capture/src\lib.rs:2403:    #[test]
crates/flowscale-capture/src\lib.rs:2404:    fn capture_region_validates_offsets() {
crates/flowscale-capture/src\lib.rs:2422:    #[test]
crates/flowscale-capture/src\lib.rs:2447:    #[test]
crates/flowscale-capture/src\lib.rs:2455:    #[test]
crates/flowscale-capture/src\lib.rs:2524:    #[test]
crates/flowscale-capture/src\lib.rs:2541:    #[test]
crates/flowscale-capture/src\lib.rs:2556:    #[test]
crates/flowscale-capture/src\lib.rs:2572:    #[test]
crates/flowscale-capture/src\lib.rs:2581:    #[test]
crates/flowscale-capture/src\lib.rs:2611:    #[test]
crates/flowscale-capture/src\lib.rs:2618:    #[test]
crates/flowscale-capture/src\lib.rs:2628:    #[test]
crates/flowscale-capture/src\lib.rs:2664:    #[test]
crates/flowscale-capture/src\lib.rs:2743:    #[test]
crates/flowscale-capture/src\lib.rs:2744:    fn gdi_capture_and_wgc_resize_close_smoke() {
crates/flowscale-capture/src\lib.rs:2975:    #[test]
crates/flowscale-capture/src\lib.rs:3047:    #[test]
crates/flowscale-capture/src\lib.rs:3075:    #[test]
crates/flowscale-capture/src\lib.rs:3101:    #[test]
crates/flowscale-capture/src\lib.rs:3113:    #[test]
crates/flowscale-capture/src\lib.rs:3114:    fn capture_backend_non_blocking_peek_and_readiness_defaults() {
crates/flowscale-capture/src\lib.rs:3175:    #[test]
crates/flowscale-capture/src\lib.rs:3351:    #[test]
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
--help': Access is denied.



hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu'; git diff --no-index --stat -- "'$b 
crates/flowscale-gpu '"':"'!target'"'; Get-ChildItem 'D:/flowscale-ab/bench-q5/src/bin' -Name; Get-Content 
D:/flowscale-ab/bench-q5/Cargo.toml -TotalCount 18; Get-ChildItem C:/Users/garvana/.codex/memories/rollout_summaries 
-Name | Select-String 'flow' | Select-Object -First 5" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/shaders/motion_smooth.hlsl | 
Select-Object -Skip 92 -First 90; rg -n 'pub fn create|fn new_with_flow_scale' crates/flowscale-gpu/src/lib.rs" in 
D:\flowscale
 succeeded in 625ms:
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/Cargo.toml', LF will be 
replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/Cargo.toml', LF will be replaced by CRLF the next time Git 
touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/build.rs', LF will be 
replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/build.rs', LF will be replaced by CRLF the next time Git touches 
it
warning: in the working copy of 
'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/anime4k_restore.hlsl', LF will be replaced by CRLF 
the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/anime4k_restore.hlsl', LF will be replaced by CRLF the 
next time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/bicubic_cas.hlsl', 
LF will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/bicubic_cas.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 
'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/bilinear_sharp.hlsl', LF will be replaced by CRLF 
the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/bilinear_sharp.hlsl', LF will be replaced by CRLF the 
next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/frame_interp.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/ls1_detail.hlsl', 
LF will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/ls1_detail.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/nearest.hlsl', LF 
will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/nearest.hlsl', LF will be replaced by CRLF the next time 
Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/nis_sharpen.hlsl', 
LF will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/nis_sharpen.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/sgsr_mobile.hlsl', 
LF will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/sgsr_mobile.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/spatial_easu.hlsl', 
LF will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/spatial_easu.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/xbr_pixel.hlsl', LF 
will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/xbr_pixel.hlsl', LF will be replaced by CRLF the next 
time Git touches it
warning: in the working copy of 'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/src/stage2_tests.rs', LF 
will be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-gpu/src/stage2_tests.rs', LF will be replaced by CRLF the next time 
Git touches it
warning: in the working copy of 'crates/flowscale-gpu/shaders/motion_refine.hlsl', LF will be replaced by CRLF the 
next time Git touches it
 .../crates => crates}/flowscale-gpu/build.rs       |  1 +
 .../flowscale-gpu/shaders/frame_interp.hlsl        |  7 ++
 .../flowscale-gpu/shaders/motion_est.hlsl          |  3 +
 .../flowscale-gpu/shaders/motion_refine.hlsl       | 72 +++++++++++++++++
 .../crates => crates}/flowscale-gpu/src/lib.rs     | 92 +++++++++++++++++++---
 .../flowscale-gpu/src/stage2_tests.rs              | 34 ++++++++
 6 files changed, 196 insertions(+), 13 deletions(-)
eval_pair.rs
fg_breakdown.rs
fg_errmap.rs
fg_quality.rs
fg_real.rs
fg_session_sim.rs
swapchain_probe.rs
[package]
name = "flowscale-bench"
version = "0.1.0"
edition = "2021"

[dependencies]
flowscale-abi = { path = "D:/flowscale-ab/q5tree/crates/flowscale-abi" }
flowscale-config = { path = "D:/flowscale-ab/q5tree/crates/flowscale-config" }
flowscale-capture = { path = "D:/flowscale-ab/q5tree/crates/flowscale-capture" }
flowscale-gpu = { path = "D:/flowscale-ab/q5tree/crates/flowscale-gpu" }
flowscale-overlay = { path = "D:/flowscale-ab/q5tree/crates/flowscale-overlay" }
flowscale-core = { path = "D:/flowscale-ab/q5tree/crates/flowscale-core" }

[dependencies.windows]
version = "0.62.2"
features = [
    "Win32_Foundation",
    "Win32_Graphics_Direct3D11",

2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md
2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md


 succeeded in 603ms:
    {
        if (valid[j])
        {
            float2 diff = mvs[j] - centerMv;
            if (dot(diff, diff) <= 4.0f)
                centerSupport += 1;
        }
    }

    float2 candMv = centerMv;
    int candSupport = centerSupport;
    [unroll] for (int i = 0; i < 9; ++i)
    {
        if (i == 4 || !valid[i])
            continue;
        float2 candidate = mvs[i];
        int sup = 0;
        [unroll] for (int k = 0; k < 9; ++k)
        {
            if (valid[k])
            {
                float2 diff = mvs[k] - candidate;
                if (dot(diff, diff) <= 4.0f)
                    sup += 1;
            }
        }
        if (sup > candSupport)
        {
            candSupport = sup;
            candMv = candidate;
        }
    }

    float2 chosenMv = centerMv;
    int chosenSupport = centerSupport;
    float2 delta = centerMv - candMv;
    bool isOutlier = (centerSupport < candSupport)
        && (candSupport * 9 >= 5 * validCount)
        && (dot(delta, delta) > 6.25f);
    if (isOutlier)
    {
        float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
        float2 invFrame = 1.0f / float2(FrameSize);
        float centerSad = ForwardSad5(uv, centerMv, invFrame);
        float candSad = ForwardSad5(uv, candMv, invFrame);
        if (candSad < centerSad * 0.85f + 0.002f)
        {
            chosenMv = candMv;
            chosenSupport = candSupport;
        }
    }

    float scaledSupport = (validCount > 0) ? (float(chosenSupport) * 9.0f / float(validCount)) : float(chosenSupport);
    float coherence = saturate((scaledSupport - 2.0f) / 5.0f);
    // A strong camera translation can rescue isolated vectors on translucent
    // regions, where contrast changes but the background texture still aligns.
    if (scaledSupport < 6.0f)
    {
        uint2 mid = FlowSize / 2;
        float2 pan = RawMotion.Load(int3(mid, 0));
        if (dot(pan, pan) >= 400.0f && length(pan - chosenMv) > 2.0f)
        {
            const float2 positions[4] = { float2(0.25f,0.5f), float2(0.75f,0.5f), float2(0.5f,0.25f), 
float2(0.5f,0.75f) };
            bool agrees = true;
            [unroll] for (int k = 0; k < 4; ++k)
            {
                float2 offset = RawMotion.Load(int3(int2(float2(FlowSize) * positions[k]), 0)) - pan;
                agrees = agrees && dot(offset, offset) <= 1.0f;
            }
            float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
            if (agrees && PatchAgrees(uv, pan, 1.0f / float2(FrameSize)))
            {
                chosenMv = pan;
                coherence = 1.0f;
            }
        }
    }
    OutMotion[tid.xy] = chosenMv;
    OutOcclusion[tid.xy] = saturate(RawOcclusion.Load(int3(tid.xy, 0))) * lerp(0.88f, 1.0f, coherence);
}
255:    pub fn create_compute_shader(&self, dxbc: &[u8]) -> Result<ID3D11ComputeShader, GpuError> {
266:    pub fn create_rw_texture(
300:    pub fn create_srv(
308:    pub fn create_uav(
317:    pub fn create_constant_buffer<T>(&self) -> Result<ID3D11Buffer, GpuError> {
331:    pub fn create_linear_clamp_sampler(&self) -> Result<ID3D11SamplerState, GpuError> {
1642:    pub fn new_with_flow_scale(

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p = Path(\"crates/flowscale-gpu/src/stage2_tests.rs\")
s = p.read_bytes()
key = b\"                    let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);\"
assert s.count(key) == 1
eol = b\"\\r\\n\" if b\"\\r\\n\" in s else b\"\\n\"
lines = [
b\"                    if pct == 100 && dx.abs() == 3 && radius == LOW_END_SEARCH_RADIUS {\",
b\"                        let standalone = ComputePipeline::new_with_flow_scale(&ctx, w, h, pct).unwrap();\",
b\"                        standalone.dispatch_motion_est(&ctx, &prev, &curr, w, h, radius).unwrap();\",
b\"                        let isolated: Vec<[f32; 2]> = read(&ctx, &standalone.motion_tex);\",
b'                        assert_eq"'!(vectors == isolated, true, "full field differed from standalone radius 4");'"',
b\"                    }\",
]
p.write_bytes(s.replace(key, key + eol + eol.join(lines)))
'@ | python -
"'$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --lib low_end_single_pass_matches_balanced_within_radius -- --nocapture' in D:\flowscale
 exited 1 in 9163ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.80s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test

thread 'stage2_tests::low_end_single_pass_matches_balanced_within_radius' (35856) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:215:5:
low-end single-pass motion worse than Balanced: ["100% (3,0): low 5157 vs balanced 6187 of 6660", "100% (-3,0): low 
5158 vs balanced 6267 of 6660"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... FAILED

failures:

failures:
    stage2_tests::low_end_single_pass_matches_balanced_within_radius

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 34 filtered out; finished in 6.14s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

codex
I reproduced the failure and compared the radius-4 output with a fresh pipeline. The motion fields matched exactly, so 
the prior Balanced dispatch didnΓÇÖt contaminate low-end history. IΓÇÖll address the odd-pixel matches the low-end 
search misses at full flow.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'MOTION_EST.*DXBC|cs_motion_est:|let cs_motion_est|fn 
Estimate' crates/flowscale-gpu/src/lib.rs crates/flowscale-gpu/shaders/motion_est.hlsl; rg -n 'test result|dark_pill' 
flowscale-hub/bench/raw-20261122-051051/test.log | Select-Object -Last 20; Get-Content crates/flowscale-gpu/Cargo.toml 
-TotalCount 26" in D:\flowscale
 succeeded in 675ms:
crates/flowscale-gpu/src/lib.rs:76:const MOTION_EST_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est_coarse.cso"));
crates/flowscale-gpu/src/lib.rs:78:const MOTION_EST_COARSE_LAYER_DXBC: &[u8] =
crates/flowscale-gpu/src/lib.rs:80:pub const MOTION_EST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est.cso"));
crates/flowscale-gpu/src/lib.rs:1573:    cs_motion_est: ID3D11ComputeShader,
crates/flowscale-gpu/src/lib.rs:1725:            cs_motion_est: ctx.create_compute_shader(MOTION_EST_DXBC)?,
crates/flowscale-gpu/src/lib.rs:1726:            cs_motion_est_coarse: 
ctx.create_compute_shader(MOTION_EST_COARSE_DXBC)?,
crates/flowscale-gpu/src/lib.rs:1728:                .then(|| ctx.create_compute_shader(MOTION_EST_COARSE_LAYER_DXBC))
crates/flowscale-gpu/src/lib.rs:2309:            ("motion_est", MOTION_EST_DXBC),
19:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
50:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
84:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
95:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
145:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
189:test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
241:test result: FAILED. 31 passed; 1 failed; 2 ignored; 0 measured; 1 filtered out; finished in 18.30s
251:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.60s
274:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
283:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
289:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
295:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
301:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
307:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
313:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
319:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
325:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[package]
name = "flowscale-gpu"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
flowscale-abi.workspace = true
flowscale-config.workspace = true
flowscale-overlay.workspace = true
windows.workspace = true

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
root = Path(\"crates/flowscale-gpu\")
def change(path, pairs):
    p = root / path
    data = p.read_bytes()
    eol = b\"\\r\\n\" if b\"\\r\\n\" in data else b\"\\n\"
    for old, new in pairs:
        old = old.encode().replace(b\"\\n\", eol)
        new = new.encode().replace(b\"\\n\", eol)
        assert data.count(old) == 1, (path, old, data.count(old))
        data = data.replace(old, new)
    p.write_bytes(data)
change(\"src/stage2_tests.rs\", [('''
                    if pct == 100 && dx.abs() == 3 && radius == LOW_END_SEARCH_RADIUS {
                        let standalone = ComputePipeline::new_with_flow_scale(&ctx, w, h, pct).unwrap();
                        standalone.dispatch_motion_est(&ctx, &prev, &curr, w, h, radius).unwrap();
                        let isolated: Vec<[f32; 2]> = read(&ctx, &standalone.motion_tex);
                        assert_eq"'!(vectors == isolated, true, "full field differed from standalone radius 4");
                    }'"''', \"\")])
change(\"build.rs\", [('            entries.push((\"motion_est_coarse\", \"coarse\"));', '            
entries.push((\"motion_est_full_low\", \"full_low\"));\\n            entries.push((\"motion_est_coarse\", 
\"coarse\"));')])
change(\"src/lib.rs\", [
('const MOTION_REFINE_DXBC:', 'const MOTION_EST_FULL_LOW_DXBC: &[u8] =\\n    include_bytes"'!(concat!(env!("OUT_DIR"), 
"/motion_est_full_low.cso"));'"\\nconst MOTION_REFINE_DXBC:'),
('    cs_motion_est: ID3D11ComputeShader,', '    cs_motion_est: ID3D11ComputeShader,\\n    cs_motion_est_full_low: 
Option<ID3D11ComputeShader>,'),
('            cs_motion_est: ctx.create_compute_shader(MOTION_EST_DXBC)?,', '''            cs_motion_est: 
ctx.create_compute_shader(MOTION_EST_DXBC)?,
            cs_motion_est_full_low: (pct == 100)
                .then(|| ctx.create_compute_shader(MOTION_EST_FULL_LOW_DXBC))
                .transpose()?,'''),
('        ctx.update_constant_buffer(&self.motion_cb, &fine_params)?;\\n        unsafe {\\n            
ctx.context.CSSetShader(&self.cs_motion_est, None);',
'''        ctx.update_constant_buffer(&self.motion_cb, &fine_params)?;
        let fine_shader = self.cs_motion_est_full_low.as_ref()
            .filter(|_| "'!use_pyramid)
            .unwrap_or(&self.cs_motion_est);
        unsafe {
            ctx.context.CSSetShader(fine_shader, None);'"'''),
('            (\"motion_est\", MOTION_EST_DXBC),', '            (\"motion_est\", MOTION_EST_DXBC),\\n            
(\"motion_est_full_low\", MOTION_EST_FULL_LOW_DXBC),'),
])
change(\"shaders/motion_est.hlsl\", [
('uint mode, bool verifyLayer)', 'uint mode, bool verifyLayer, bool fullLow)'),
('            if (useHistory && bestFineSad > 0.005f)', '''            // An even-grid candidate can miss an odd-pixel 
translation on ambiguous texture.
            if (fullLow && bestFineSad > 0.005f)
            {
                [loop] for (int y = -searchRad; y <= searchRad && bestFineSad > 0.005f; ++y)
                {
                    [loop] for (int x = -searchRad; x <= searchRad; ++x)
                    {
                        int2 offset = int2(x, y);
                        if (((x + searchRad) | (y + searchRad)) % 2 == 0 || all(abs(offset - cand0) <= 1))
                            continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight, true);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
                }
            }

            if (useHistory && bestFineSad > 0.005f)'''),
('    Estimate(tid, groupId, groupThreadId, PassMode, false);', '''    Estimate(tid, groupId, groupThreadId, PassMode, 
false, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void full_low(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, PassMode, false, true);'''),
('    Estimate(tid, groupId, groupThreadId, 0u, false);', '    Estimate(tid, groupId, groupThreadId, 0u, false, 
false);'),
('    Estimate(tid, groupId, groupThreadId, 0u, true);', '    Estimate(tid, groupId, groupThreadId, 0u, true, 
false);'),
])
'@ | python -
"'$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --lib low_end_single_pass_matches_balanced_within_radius -- --nocapture' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'void Estimate|void main|bestFineSad > 0.005f' 
crates/flowscale-gpu/shaders/motion_est.hlsl; rg -n 'rollout_path|rollout_id' 
C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -First 8" in D:\flowscale
 succeeded in 639ms:
190:void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode, bool allowLayerSeed)
598:            if (useHistory && bestFineSad > 0.005f)
696:            bool tieBreakConsensus = (bestFineSad > 0.005f && agreeCount >= 2 && nSad <= bestFineSad * 1.03f + 
0.02f && nSad <= consensusSad);
727:void main(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
10:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
44:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
54:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
82:- rollout_summaries/2026-11-01T13-42-15-TKEI-deskpet_opencode_agent_downloads_fix_handoff.md (cwd=\\?\D:\Deskpet1, r
ollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\01\rollout-2026-11-01T15-42-15-01a19758-b3f6-7b61-9f92-ab13d50
cc6ec.jsonl, updated_at=2026-11-15T21:40:49+00:00, thread_id=01a19758-b3f6-7b61-9f92-ab13d50cc6ec, product acceptance 
remains open)
92:- rollout_summaries/2026-11-01T13-42-15-TKEI-deskpet_opencode_agent_downloads_fix_handoff.md (cwd=\\?\D:\Deskpet1, r
ollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\01\rollout-2026-11-01T15-42-15-01a19758-b3f6-7b61-9f92-ab13d50
cc6ec.jsonl, updated_at=2026-11-15T21:40:49+00:00, thread_id=01a19758-b3f6-7b61-9f92-ab13d50cc6ec)
102:- rollout_summaries/2026-11-01T13-42-15-TKEI-deskpet_opencode_agent_downloads_fix_handoff.md (cwd=\\?\D:\Deskpet1, 
rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\01\rollout-2026-11-01T15-42-15-01a19758-b3f6-7b61-9f92-ab13d5
0cc6ec.jsonl, updated_at=2026-11-15T21:40:49+00:00, thread_id=01a19758-b3f6-7b61-9f92-ab13d50cc6ec)
112:- rollout_summaries/2026-11-02T20-13-22-c15H-deskpet_composer_controls_and_gg_redesign_audit.md 
(cwd=\\?\D:\Deskpet1, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\02\rollout-2026-11-02T22-13-22-01a19de5
-24d8-7490-9997-6df8f5041565.jsonl, updated_at=2026-11-15T21:40:44+00:00, 
thread_id=01a19de5-24d8-7490-9997-6df8f5041565, offscreen UI checks passed; interactive behavior remains unverified)
122:- rollout_summaries/2026-11-02T20-13-22-c15H-deskpet_composer_controls_and_gg_redesign_audit.md 
(cwd=\\?\D:\Deskpet1, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\02\rollout-2026-11-02T22-13-22-01a19de5
-24d8-7490-9997-6df8f5041565.jsonl, updated_at=2026-11-15T21:40:44+00:00, 
thread_id=01a19de5-24d8-7490-9997-6df8f5041565)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p = Path(\"crates/flowscale-gpu/shaders/motion_est.hlsl\")
s = p.read_bytes()
eol = b\"\\r\\n\" if b\"\\r\\n\" in s else b\"\\n\"
for old, new in [
('uint mode, bool allowLayerSeed)', 'uint mode, bool allowLayerSeed, bool fullLow)'),
('            if (useHistory && bestFineSad > 0.005f)', '''            // The even-grid shortlist can miss odd-pixel 
translations on ambiguous texture.
            if (fullLow && bestFineSad > 0.005f)
            {
                [loop] for (int y = -searchRad; y <= searchRad && bestFineSad > 0.005f; ++y)
                {
                    [loop] for (int x = -searchRad; x <= searchRad; ++x)
                    {
                        int2 offset = int2(x, y);
                        if ((((x + searchRad) | (y + searchRad)) & 1) == 0 || all(abs(offset - cand0) <= 1))
                            continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight, true);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
                }
            }

            if (useHistory && bestFineSad > 0.005f)'''),
('    Estimate(tid, groupId, groupThreadId, PassMode, false);', '''    Estimate(tid, groupId, groupThreadId, PassMode, 
false, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void full_low(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, PassMode, false, true);'''),
('    Estimate(tid, groupId, groupThreadId, 0u, false);', '    Estimate(tid, groupId, groupThreadId, 0u, false, 
false);'),
('    Estimate(tid, groupId, groupThreadId, 0u, true);', '    Estimate(tid, groupId, groupThreadId, 0u, 
true);'.replace('true);', 'true, false);')),
]:
    old, new = (v.encode().replace(b\"\\n\", eol) for v in (old, new))
    assert s.count(old) == 1, old
    s = s.replace(old, new)
p.write_bytes(s)
'@ | python -
if ("'$LASTEXITCODE) { exit $LASTEXITCODE }
$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --lib low_end_single_pass_matches_balanced_within_radius -- --nocapture' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$p/src/bin/fg_real.rs" | Select-Object -Skip 49 -First 38; rg -n '"'args|dump|create_dir' 
\""'$p/src/bin/fg_quality.rs" "$p/src/bin/fg_breakdown.rs"; Get-ChildItem "$p" -Name; Get-ChildItem 
crates/flowscale-gpu/target -Name; Get-ChildItem -Name -Force graphify-out | Select-Object -First 12' in D:\flowscale
 succeeded in 655ms:
    if s == 0.0 { 99.0 } else { 10.0 * (255.0f64 * 255.0 * n / s).log10() }
}

fn main() {
    let mut prefixes: Vec<String> = std::env::args().skip(1).collect();
    if prefixes.is_empty() {
        prefixes.push(r"D:\flowscale-wgc-20261118\dumps\dump3".into());
    }
    let ctx = D3d11Context::new(-1).expect("GPU");
    let up = |px: &[u8]| {
        let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
        srv
    };
    let configs: [(&str, i32, i32); 5] = [("b100", 100, 8), ("b50", 50, 8), ("b25", 25, 8), ("perf25", 25, 5), 
("low25", 25, 4)];
    let mut acc: Vec<(&str, (f64, f64))> = Vec::new();
    let mut add = |name: &'static str, e: (f64, f64)| match acc.iter_mut().find(|(n, _)| *n == name) {
        Some((_, a)) => { a.0 += e.0; a.1 += e.1; }
        None => acc.push((name, e)),
    };
    for prefix in &prefixes {
        let frames: Vec<Vec<u8>> = (0..4)
            .map(|i| std::fs::read(format!("{prefix}_{i}_{W}x{H}.bgra")).expect("read dump frame"))
            .collect();
        for (a, mid, b) in [(0, 1, 2), (1, 2, 3)] {
            let (fa, fm, fb) = (&frames[a], &frames[mid], &frames[b]);
            let blend: Vec<u8> = fa.iter().zip(fb).map(|(p, q)| (u16::from(*p) + u16::from(*q)).div_ceil(2) as 
u8).collect();
            add("repeat", sse(fa, fm));
            add("crossfade", sse(&blend, fm));
            let (sa, sb) = (up(fa), up(fb));
            for (name, flow, radius) in configs {
                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
                let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
                pipe.dispatch_frame_interp_ex(&ctx, &sa, &sb, &out_uav, W, H, 0.5, 0.5).unwrap();
                add(name, sse(&readback(&ctx, &out_tex), fm));
            }
        }
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_qual
ity.rs:41:fn dump_bmp(path: &str, frames: &[&[u32]], r: Rect, pad: u32) {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_qual
ity.rs:115:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_qual
ity.rs:202:                    dump_bmp("dump.bmp", &[&truth, &out, &blend], HUD_PANEL, 40);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_brea
kdown.rs:59:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak
q3
cache
obsidian
.graphify_build_state.json
.graphify_labels.json
.graphify_labels.json.sig
.graphify_labels.pending.json
.graphify_root
GRAPH_REPORT.md
graph.html
graph.json
manifest.json

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Process cargo,fxc,rustc -ErrorAction SilentlyContinue | 
Select-Object Id,ProcessName,CPU; Get-Content crates/flowscale-gpu/src/stage2_tests.rs | Select-Object -Skip 234 
-First 68; Get-ChildItem 'D:/flowscale-wgc-20261118/dumps' -Filter 'dump3*' | Select-Object -First 4 Name; Get-Content 
D:/flowscale-ab/bench-q5/src/bin/fg_real.rs | Select-Object -Skip 52 -First 12; rg -n 'bench-q5|fg_breakdown|1\\.70' 
flowscale-hub -g 'codex*q*.md' -g '*q5*.md' | Select-Object -First 12" in D:\flowscale
 succeeded in 750ms:

   Id ProcessName   CPU
   -- -----------   ---
16028 cargo        0.23
24580 cargo        0.11
 5148 fxc         12.22
    pipeline.dispatch_motion_est(&ctx, &frames[1], &frames[2], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    let (cold, _) = count_correct();
    assert!(warm * 100 >= total * 95 && cold == 0, "40 px pan: {warm}/{total} warm, {cold}/{total} cold");
}

#[test]
fn stage2_dark_pill_midpoint() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w,h) = (512,384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,50).unwrap();
    let (out,_,uav) = ctx.create_rw_texture(w,h,DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let mut failures = Vec::new();
    for opacity in [0.45,0.55,0.70] { for (dx,dy) in [(24,0),(48,0),(0,24),(0,48),(48,48)] {
        let prev = upload(&ctx,w,h,&image(w,h,0.0,0.0,opacity));
        let curr = upload(&ctx,w,h,&image(w,h,dx as f32,dy as f32,opacity));
        let truth = image(w,h,dx as f32*0.5,dy as f32*0.5,opacity);
        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,8).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
        let actual: Vec<u32> = read(&ctx,&out);
        let (mut bad,mut n) = (0,0);
        for y in 24..88 { for x in 24..184 {
            let i = (y*w+x) as usize;
            n += 1;
            bad += usize::from(((actual[i]&255) as i32 - (truth[i]&255) as i32).abs() > 32);
        }}
        eprintln!("pill {opacity} ({dx},{dy}): {:.3}% >32", bad as f32*100.0/n as f32);
        let oracle_mv = vec![[dx as f32,dy as f32]; (pipeline.flow_width*pipeline.flow_height) as usize];
        let oracle_confidence = vec![1.0f32; oracle_mv.len()];
        unsafe {
            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, oracle_mv.as_ptr().cast(), 
pipeline.flow_width * 8, 0);
            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, None, oracle_confidence.as_ptr().cast(), 
pipeline.flow_width * 4, 0);
        }
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
        let oracle: Vec<u32> = read(&ctx,&out);
        let mut oracle_bad = 0;
        for y in 24..88 { for x in 24..184 {
            let i = (y*w+x) as usize;
            oracle_bad += usize::from(((oracle[i]&255) as i32-(truth[i]&255) as i32).abs()>32);
        }}
        eprintln!("pill oracle-flow {opacity} ({dx},{dy}): {:.3}% >32",oracle_bad as f32*100.0/n as f32);
        if bad*100 >= n { failures.push((opacity,dx,dy,bad,n)); }
    }}
    assert!(failures.is_empty(), "dark pill midpoint: {failures:?}");
}

#[test]
fn translating_color_is_not_anchored_to_the_screen() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
    let (width, height) = (192, 96);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx
        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
        .unwrap();
    let frame = |shift: u32| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| match (i % width).saturating_sub(shift) {
                88..=91 => 0xff70_1004u32,
                96..=99 => 0xff30_c030,
                104..=107 => 0xffe0_3020,
                _ => 0xff50_5050,
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0);
    let curr = frame(16);
    let flow = vec![[16.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
    unsafe {
                       
                       
                       
                       
fn main() {
    let mut prefixes: Vec<String> = std::env::args().skip(1).collect();
    if prefixes.is_empty() {
        prefixes.push(r"D:\flowscale-wgc-20261118\dumps\dump3".into());
    }
    let ctx = D3d11Context::new(-1).expect("GPU");
    let up = |px: &[u8]| {
        let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
        srv
    };
    let configs: [(&str, i32, i32); 5] = [("b100", 100, 8), ("b50", 50, 8), ("b25", 25, 8), ("perf25", 25, 5), 
("low25", 25, 4)];
flowscale-hub\agy_run_q5.md:15:  - `gpu_ms`: `1.727` vs `1.702`
flowscale-hub\codex_q5.md:34:vs 1.70 ms at 50%. The GPU work estimate feeds the pacer's ready time, so this cost is ~2 
ms of extra latency per 
flowscale-hub\codex_q5.md:52:5. fg_breakdown b100 worst frame >= 20.72.
flowscale-hub\codex_q5.md:400:fg_breakdown.exe
flowscale-hub\codex_q5.md:1048:"$b/target/release/fg_breakdown.exe" b100 *> "$d/q4-breakdown.log"; & 
"$b/target/release/fg_real.exe" *> 
flowscale-hub\codex_q5.md:1696:D:/flowscale/target --bin fg_quality --bin fg_real --bin fg_errmap --bin fg_breakdown 
*> "$d/build.log"; 
flowscale-hub\codex_q5.md:1703:b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
flowscale-hub\codex_q5.md:1991:b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
flowscale-hub\codex_q5.md:2031:b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
flowscale-hub\codex_q5.md:2067:cargo,rustc,fxc,fg_quality,fg_breakdown -ErrorAction SilentlyContinue | Select-Object 
Name,CPU" in D:\flowscale
flowscale-hub\codex_q5.md:2520:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 
1.704 ms (motion 1.201, 
flowscale-hub\codex_q5.md:2528:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 
1.705 ms (motion 1.202, 


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/lib.rs | Select-Object 
-Skip 3075 -First 65; Get-ChildItem D:/flowscale-ab/bench-q5/target/release -Filter '*.exe' | Select-Object 
-ExpandProperty Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n '25\\.20|24\\.45|37\\.61|1\\.286|1\\.725|1\\.70[0-9] 
ms|20\\.98|fg_breakdown.exe|FLOWSCALE_BENCH_PRESET' flowscale-hub/codex_q5.md | Select-Object -Last 32; rg -n 
'graphify' .agents .codex -g '*.ps1' -g '*.md' | Select-Object -First 12; rg -n 'test result:.*failed' 
flowscale-hub/bench/raw-20261122-051051/test.log | Select-Object -First 10" in D:\flowscale
 succeeded in 643ms:
            let min_good = if (shift_x, shift_y) == (20, 2) { 64 } else { 48 };
            assert!(
                good >= min_good && psnr > 30.0,
                "shift ({shift_x}, {shift_y}): {good}/64 good vectors (expected >= {min_good}), {psnr:.2} dB; bad MVs: 
{bad_mvs:?}"
            );
        }
    }

    #[test]
    #[ignore = "manual 1080p GPU timing"]
    fn balanced_1080p_motion_interp_timing() {
        let ctx = D3d11Context::new(0).expect("D3D11 adapter required");
        let (w, h) = match std::env::var("FLOWSCALE_BENCH_HEIGHT").as_deref() {
            Ok("720") => (1280, 720),
            Ok("1080") | Err(std::env::VarError::NotPresent) => (1920, 1080),
            _ => panic!("benchmark height must be 720 or 1080"),
        };
        let flow_scale = std::env::var("FLOWSCALE_BENCH_FLOW_SCALE")
            .map_or(50, |value| value.parse::<i32>().expect("integer flow scale"));
        assert!((25..=100).contains(&flow_scale));
        let (preset, radius) = match std::env::var("FLOWSCALE_BENCH_PRESET").as_deref() {
            Ok("Performance") => ("Performance", search_radius_for_fg_size(FrameGenerationSize::Performance)),
            Ok("Low") => ("Low", LOW_END_SEARCH_RADIUS),
            Ok("Balanced") | Err(std::env::VarError::NotPresent) => ("Balanced", 
search_radius_for_fg_size(FrameGenerationSize::Balanced)),
            _ => panic!("benchmark preset must be Balanced, Performance or Low"),
        };
        let t = measure_fg_stages(&ctx, w, h, flow_scale, radius, 36).unwrap();
        let median = t.motion_ms + t.interpolation_ms;
        eprintln!(
            "{}: {h}p {preset} {flow_scale}% motion + interpolation median {median:.3} ms (motion {:.3}, interpolation 
{:.3}, upscale {:.3}) ({} samples)",
            ctx.caps.adapter_name, t.motion_ms, t.interpolation_ms, t.upscale_ms, t.samples
        );
        if h == 1080 && flow_scale == 50 && preset == "Balanced" {
            assert!(median <= 1.80, "Balanced 50% motion + interpolation exceeds 1.80 ms budget");
        }
    }

    #[test]
    fn gpu_timestamp_profiler_3_frame_ring_is_non_blocking() {
        let Ok(ctx) = D3d11Context::new(0) else {
            eprintln!("GPU timestamp profiler test requires a D3D11 adapter");
            return;
        };
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, 128, 128, 50).unwrap();
        let (_prev_tex, prev_srv, _) = ctx
            .create_rw_texture(128, 128, DXGI_FORMAT_B8G8R8A8_UNORM)
            .unwrap();
        let (_curr_tex, curr_srv, _) = ctx
            .create_rw_texture(128, 128, DXGI_FORMAT_B8G8R8A8_UNORM)
            .unwrap();
        let (_interp_tex, interp_srv, interp_uav) = ctx
            .create_rw_texture(128, 128, DXGI_FORMAT_B8G8R8A8_UNORM)
            .unwrap();
        let (_out_tex, _, out_uav) = ctx
            .create_rw_texture(256, 256, DXGI_FORMAT_B8G8R8A8_UNORM)
            .unwrap();

        for _ in 0..8 {
            pipeline
                .dispatch_motion_est(&ctx, &prev_srv, &curr_srv, 128, 128, 8)
                .unwrap();
            pipeline
                .dispatch_frame_interp_ex(&ctx, &prev_srv, &curr_srv, &interp_uav, 128, 128, 0.5, 0.15)
                .unwrap();
            pipeline
fg_breakdown.exe
fg_quality.exe
fg_real.exe

 succeeded in 826ms:
104:--nocapture`; selectors include `FLOWSCALE_BENCH_HEIGHT`, `FLOWSCALE_BENCH_FLOW_SCALE`, and 
`FLOWSCALE_BENCH_PRESET`. 
400:fg_breakdown.exe
1048:"$b/target/release/fg_breakdown.exe" b100 *> "$d/q4-breakdown.log"; & "$b/target/release/fg_real.exe" *> 
1954:        let (preset, radius) = match std::env::var("FLOWSCALE_BENCH_PRESET").as_deref() {
2371:"'$env:FLOWSCALE_BENCH_PRESET,$env:FLOWSCALE_BENCH_FLOW_SCALE=$p.Split('"':'); 1..3 | ForEach-Object { & "'$exe 
2520:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.201, 
2528:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.705 ms (motion 1.202, 
2713:target/release/fg_real.exe *> "$d/a-real.log"; target/release/fg_breakdown.exe b100 *> "$d/a-breakdown.log"; 
3096:"'$env:FLOWSCALE_BENCH_PRESET,$env:FLOWSCALE_BENCH_FLOW_SCALE=$p.Split('"':'); 1..3 | ForEach-Object { & 
3196:50% motion + interpolation median 1.703 ms (motion 1.200, interpolation 0.503, upscale 0.042) (28 samples)
3200:50% motion + interpolation median 1.704 ms (motion 1.201, interpolation 0.503, upscale 0.042) (28 samples)
3204:50% motion + interpolation median 1.704 ms (motion 1.202, interpolation 0.502, upscale 0.042) (28 samples)
3330:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.703 ms (motion 1.200, 
3332:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.201, 
3334:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.202, 
3908:target/release/fg_real.exe *> "$d/b-real.log"; target/release/fg_breakdown.exe b100 *> "$d/b-breakdown.log"; 
5369:b100       |   25.20   99.00     22.98     24.45      33.20
5370:b100         37.61
5389:b100       |   25.20   99.00     22.98     24.45      33.20
5390:b100         37.61
5395:The 4-pixel refinement now scores 25.20 dB on the synthetic scene and 37.61 dB on the CS2 replay. IΓÇÖll check 
whether 
5835:b100       |   25.20   99.00     22.98     24.45      33.20
5836:b100         37.61
6232:b100       |   25.20   99.00     22.98     24.45      33.20
6233:b100         37.61
6294:target/release/fg_breakdown.exe b100 *> "$d/h-breakdown.log"
6569:target/release/fg_breakdown.exe b100 *> "$d/final-breakdown.log"
6583:error: failed to remove file `D:/flowscale/target\release\fg_breakdown.exe`
6829:error: failed to remove file `D:/flowscale/target\release\fg_breakdown.exe`
6911:& "$d/final-fg_breakdown.exe" b100 *> "$d/final-breakdown.log"
7014:b100       |   25.20   99.00     22.98     24.45      33.20
19:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
50:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
84:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
95:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
145:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
189:test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
241:test result: FAILED. 31 passed; 1 failed; 2 ignored; 0 measured; 1 filtered out; finished in 18.30s
251:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.60s
274:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
283:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q=Get-Content flowscale-hub/codex_q5.md; $q[24..61]; 
$q[6998..7025]; Get-ChildItem -Name '"'D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu'; Get-ChildItem -Path 
C:/Users/garvana/.local -Filter '*graphify*' -Recurse -ErrorAction SilentlyContinue | Select-Object -First 8 FullName" 
in D:\flowscale
 exited 1 in 797ms:
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench):
| speed px/f | b100 (100%, r8) | b50 (50%, r8) |
| 8  | 28.72 | 30.24 |
| 16 | 27.38 | 28.33 |
| 48 | 21.28 | 21.40 |
| overall | 24.51 | 24.92 |
b100 crosshair 21.48 vs b50 23.59; hud_panel 22.79 vs 22.93; worst frame 20.72 vs 20.80. Real CS2 fg_real b100 37.24 
vs b50 37.13 (b100 slightly better on real content).
GPU (balanced_1080p_motion_interp_timing, FLOWSCALE_BENCH_FLOW_SCALE=100): 3.42-4.03 ms median (motion 3.05-3.59 ms) 
vs 1.70 ms at 50%. The GPU work estimate feeds the pacer's ready time, so this cost is ~2 ms of extra latency per 
generated frame for the user.
So the finer grid is both worse on the synthetic bench and 2x+ the cost. Find out why (e.g. 5x5 SAD blocks at 4 px 
cell spacing are too small/noisy, smoothing/outlier filter tuned for 8 px cells, pyramid/wide stages run at full flow 
resolution unnecessarily) using fg_errmap (`fg_errmap <dir> <speed> b100`), MV_CHECK=1 fg_quality, and per-stage GPU 
timings (measure_fg_stages / timer ring).

TASK: fix the root cause so 100% flow is not worse than 50% anywhere and costs clearly less than today. Do not 
silently map 100% to 50% (the setting must still mean a finer flow field); reusing coarser stages for the 100% field 
is fine if justified by measurement.

ACCEPTANCE (report measured before/after):
1. b100 fg_quality: overall scene >= 24.92 and each speed row >= the b50 row - 0.1; crosshair >= 23.0; 
hud_box/hud_panel/hud_slight not below current b100 - 0.1 (99.00 / 22.79 / 33.13).
2. b100 GPU median (FLOWSCALE_BENCH_FLOW_SCALE=100, run 3 times) <= 2.8 ms.
3. Other configs unchanged within 0.05 dB (b50 24.92, b25 23.93, perf25 23.99, low25 17.09) unless improved; their GPU 
medians within +3%.
4. fg_real (real CS2) not below current: b100 37.24, b50 37.13, b25 36.65, perf25 36.75, low25 35.01.
5. fg_breakdown b100 worst frame >= 20.72.
6. `cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint` (live-capture test separately if it 
stalls) green; clippy -D warnings clean; no weakened/deleted assertions.
If 1 and 2 cannot both be met, prefer quality (1) at cost <= current, and report exact numbers. Never report 
unmeasured numbers.

OUTPUT: unified diff vs accepted-4-q4 to D:\flowscale\flowscale-hub\patches\q5-full-flow.diff (leave applied) and <=15 
lines: root cause with the measurement that proved it, before/after table, gpu, tests.


hook: SessionStart
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
49:running 28 tests
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
83:running 5 tests
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
94:running 44 tests
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
144:running 38 tests
170:test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... FAILED
182:test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   25.20   99.00     22.98     24.45      33.20
b50        |   24.92   99.00     22.93     23.59      32.40
b25        |   23.93   99.00     22.60     21.66      32.11
perf25     |   23.99   99.00     22.59     21.92      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.27s

3906:    fn fixed_2x_hybrid_pacer_steady_output_intervals() {
shaders
src
tests
build.rs
Cargo.toml

FullName
--------
C:\Users\garvana\.local\bin\graphify.cmd


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-CimInstance Win32_Process -Filter \"Name = 'fxc.exe' OR 
Name = 'cargo.exe'\" | Select-Object ProcessId,CommandLine | Format-List; Get-ChildItem target/release -Filter 
'fg_*.exe' | Select-Object -ExpandProperty Name; rg -n '"'^(pub )?fn |cfg'"\\(' crates/flowscale-gpu/build.rs | 
Select-Object -First 15" in D:\flowscale
 succeeded in 875ms:
Get-CimInstance: 
Line |
   2 |  Get-CimInstance Win32_Process -Filter "Name = 'fxc.exe' OR Name = 'ca ΓÇª
     |  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 
fg_breakdown.exe
fg_errmap.exe
fg_quality.exe
fg_real.exe
24:fn find_fxc() -> PathBuf {
53:fn main() {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "git -c core.autocrlf=false diff --no-index --stat -- 
D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders crates/flowscale-gpu/shaders; git -c 
core.autocrlf=false diff --no-index --ignore-space-at-eol -- 
D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/frame_interp.hlsl 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -First 95; rg -n 'coarse_motion|Confidence|guide' 
crates/flowscale-gpu/src/stage2_tests.rs | Select-Object -Last 15" in D:\flowscale
 succeeded in 679ms:
 .../flowscale-gpu/shaders/frame_interp.hlsl        |  9 ++-
 .../flowscale-gpu/shaders/motion_est.hlsl          | 37 +++++++++--
 .../flowscale-gpu/shaders/motion_refine.hlsl       | 72 ++++++++++++++++++++++
 3 files changed, 113 insertions(+), 5 deletions(-)
diff --git a/D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/frame_interp.hlsl 
b/crates/flowscale-gpu/shaders/frame_interp.hlsl
index ca3c475..cd86015 100644
--- a/D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -565,5 +565,12 @@ void main(uint3 tid : SV_DispatchThreadID)
     // Nearly identical direct samples are better evidence than an unreliable warp.
     if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
         staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.05f, staticDiff));
+    // A brief loss of dense-flow support should not pull a screen-fixed overlay to an endpoint.
+    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))
+    {
+        float stable = 1.0f - smoothstep(0.16f, 0.50f, staticDiff);
+        float unreliable = max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff);
+        staticMask = max(staticMask, 0.75f * stable * unreliable);
+    }
     OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
 }
54:fn full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell() {
76:    // Both rows sample the same 8px guide cell, but see different layers.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Process cargo,fxc,flowscale_gpu,pwsh -ErrorAction 
SilentlyContinue | Select-Object Id,Name,CPU,StartTime; Get-ChildItem 
target/debug/build/flowscale-gpu-*/out/motion_est*.cso | Sort-Object LastWriteTime -Descending | Select-Object -First 
8 Name,Length,LastWriteTime; Get-ChildItem target/release -Filter 'fg_*.exe' | Select-Object Name,LastWriteTime" in 
D:\flowscale
 succeeded in 636ms:

   Id Name                          CPU StartTime
   -- ----                          --- ---------
16028 cargo                        0.23 11/22/2026 5:41:26 AM
24580 cargo                        0.11 11/22/2026 5:42:06 AM
 5264 fxc                          0.70 11/22/2026 5:43:52 AM
13320 pwsh                         0.64 11/22/2026 5:43:52 AM
20940 pwsh                         0.69 11/22/2026 5:42:05 AM
22936 pwsh                         0.72 11/22/2026 5:41:25 AM
28936 pwsh                        12.66 11/21/2026 8:02:48 PM
      motion_est_coarse_layer.cso       
      motion_est_coarse.cso             
      motion_est_full_low.cso           
      motion_est.cso                    
      motion_est_coarse_layer.cso       
      motion_est_coarse.cso             
      motion_est.cso                    
      fg_breakdown.exe                  
      fg_errmap.exe                     
      fg_quality.exe                    
      fg_real.exe                       


 succeeded in 155539ms:
Traceback (most recent call last):
  File "<stdin>", line 37, in <module>
  File "<stdin>", line 10, in change
AssertionError: ('shaders/motion_est.hlsl', b'uint mode, bool verifyLayer)', 0)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2m 29s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 4.94s


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q=Get-Content flowscale-hub/codex_q5.md; $q[6882..6916]; 
Get-ChildItem D:/flowscale-ab/bench-q5/src -Name; Get-ChildItem target/release/deps -Filter '"'flowscale_gpu-*.exe' | 
Select-Object -Last 4 Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'python -m graphify update .' in 
D:\flowscale\crates\flowscale-gpu
 exited 1 in 418ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 722ms:
diff --git a/crates/flowscale-gpu/build.rs b/crates/flowscale-gpu/build.rs
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
diff --git a/crates/flowscale-gpu/shaders/motion_refine.hlsl b/crates/flowscale-gpu/shaders/motion_refine.hlsl
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real --bin fg_breakdown --bin fg_errmap *> "$d/final-bench-build.log"
if ($LASTEXITCODE) { Get-Content "$d/final-bench-build.log" -Tail 25; exit 1 }
foreach ($bin in '"'fg_quality','fg_real','fg_breakdown','fg_errmap') { Copy-Item \"target/release/"'$bin.exe" 
"$d/final-$bin.exe" -Force }
& "$d/final-fg_quality.exe" *> "$d/final-quality.log"
$env:MV_CHECK='"'1'
& \""'$d/final-fg_quality.exe" *> "$d/final-mv.log"
Remove-Item Env:MV_CHECK
& "$d/final-fg_errmap.exe" "$d/final-map100" 16 b100
& "$d/final-fg_errmap.exe" "$d/final-map48" 48 b100
& "$d/final-fg_real.exe" *> "$d/final-real.log"
& "$d/final-fg_breakdown.exe" b100 *> "$d/final-breakdown.log"
Select-String -Path "$d/final-quality.log","$d/final-real.log","$d/final-breakdown.log" -Pattern '"'"'^b100'"' | 
ForEach-Object Line" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git apply --stat flowscale-hub/patches/q5-full-flow.diff
$d="$env:TEMP/flowscale-q5"
Get-Content "$d/workspace.log","$d/h-breakdown.log" -Tail 20 -ErrorAction SilentlyContinue
bin
main.rs
scene.rs

Name
----
flowscale_gpu-11e95defa930f5fe.exe
flowscale_gpu-d1d70165b1fb898c.exe
flowscale_gpu-f29630d37f47147b.exe


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$logs = "D:/flowscale/crates/flowscale-gpu/target/q5-verify"
New-Item -ItemType Directory -Path $logs -Force | Out-Null
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit *> "$logs/workspace.log"
$test = $LASTEXITCODE
Select-String "$logs/workspace.log" -Pattern '"'"'^test result:'"', '"'^error:'"', 'FAILED'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-core live_session_activate_toggle_and_uninit -- --nocapture *> \""'$logs/live.log"
$live = $LASTEXITCODE
Get-Content "$logs/live.log" -Tail 12
cargo clippy --workspace --all-targets -- -D warnings *> "$logs/clippy.log"
$clippy = $LASTEXITCODE
Get-Content "$logs/clippy.log" -Tail 10
"WORKSPACE=$test LIVE=$live CLIPPY=$clippy"
if ($test -or $live -or $clippy) { exit 1 }' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$bench = "$env:TEMP/flowscale-q5/bench"; Test-Path 
"$bench/Cargo.toml"; if (Test-Path "$bench/Cargo.toml") { Get-Content "$bench/Cargo.toml" -TotalCount 15; 
Get-ChildItem "$env:TEMP/flowscale-q5" -Filter '"'*.log' | Where-Object Name -Match 'final|timing' | Select-Object 
-First 18 Name }; Get-ChildItem target/debug/build/flowscale-gpu-*/out/motion_est_full_low.cso | Format-Table 
Length,LastWriteTime" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'fn live_session_activate_toggle_and_uninit|fn 
fixed_2x_hybrid_pacer_steady_output_intervals' crates/flowscale-core; Get-Content 
crates/flowscale-gpu/target/q5-verify/workspace.log -Tail 14 -ErrorAction SilentlyContinue; (Get-FileHash 
crates/flowscale-gpu/src/stage2_tests.rs).Hash -eq (Get-FileHash 
D:/flowscale-ab/q5-partial/flowscale-gpu/src/stage2_tests.rs).Hash" in D:\flowscale
 succeeded in 645ms:
True
[package]
name = "flowscale-bench"
version = "0.1.0"
edition = "2021"

[dependencies]
flowscale-abi = { path = "D:/flowscale/crates/flowscale-abi" }
flowscale-config = { path = "D:/flowscale/crates/flowscale-config" }
flowscale-capture = { path = "D:/flowscale/crates/flowscale-capture" }
flowscale-gpu = { path = "D:/flowscale/crates/flowscale-gpu" }
flowscale-overlay = { path = "D:/flowscale/crates/flowscale-overlay" }
flowscale-core = { path = "D:/flowscale/crates/flowscale-core" }

[dependencies.windows]
version = "0.62.2"

Name
----
a-timing.log
final-bench-build.log
final-clippy.log
final-mv.log
final-quality.log
final-real.log
final-test-build.log
q4-timing.log


Length LastWriteTime
------ -------------
285644 11/22/2026 5:43:38 AM


 succeeded in 830ms:
crates/flowscale-core\src\lib.rs:3609:    fn live_session_activate_toggle_and_uninit() {
crates/flowscale-core\src\lib.rs:3906:    fn fixed_2x_hybrid_pacer_steady_output_intervals() {
    Blocking waiting for file lock on build directory
True

codex
The unchanged regression test passes with the full-flow low-end search fix. IΓÇÖll now run the workspace checks and 
remeasure the four GPU presets and image-quality scores.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$logs = "D:/flowscale/crates/flowscale-gpu/target/q5-verify"
$bench = "$env:TEMP/flowscale-q5/bench/Cargo.toml"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --locked --manifest-path "$bench" --target-dir D:/flowscale/target --bin fg_quality 
--bin fg_real --bin fg_breakdown *> "$logs/bench-build.log"
$benchStatus = $LASTEXITCODE
Get-Content "$logs/bench-build.log" -Tail 12
if ($benchStatus) { exit $benchStatus }
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --release --lib --no-run --message-format=json > "$logs/release-test-build.json" 2> 
"$logs/release-test-build.log"
$testBuildStatus = $LASTEXITCODE
Get-Content "$logs/release-test-build.log" -Tail 8
exit $testBuildStatus' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import shutil
import subprocess
import tempfile

base = Path(\"D:/flowscale-snapshots/accepted-4-q4\")
workspace = Path.cwd()
scope = Path(\"crates/flowscale-gpu\")
patch = workspace / \"flowscale-hub/patches/q5-full-flow.diff\"

def source_paths(root):
    crate = root / scope
    return {
        p.relative_to(root)
        for p in crate.iterdir()
        if p.is_file()
    } | {
        p.relative_to(root)
        for directory in (\"shaders\", \"src\", \"tests\")
        for p in (crate / directory).rglob(\"*\")
        if p.is_file()
    }

paths = sorted(source_paths(base) | source_paths(workspace))
parts = []
for path in paths:
    old = base / path
    new = workspace / path
    if old.is_file() and new.is_file() and old.read_bytes() == new.read_bytes():
        continue
    diff = subprocess.run(
        [\"git\", \"-c\", \"core.autocrlf=false\", \"diff\", \"--no-index\", \"--binary\", \"--\",
         old.as_posix() if old.is_file() else \"/dev/null\",
         new.as_posix() if new.is_file() else \"/dev/null\"],
        capture_output=True, check=False,
    )
    if diff.returncode "'!= 1:
        raise RuntimeError((path, diff.stderr))
    name = path.as_posix().encode()
    for line in diff.stdout.splitlines(keepends=True):
        if line.startswith(b"diff --git "):
            line = b"diff --git a/" + name + b" b/" + name + b"'"\\n\"
        elif line.startswith(b\"--- a/\"):
            line = b\"--- a/\" + name + b\"\\n\"
        elif line.startswith(b\"+++ b/\"):
            line = b\"+++ b/\" + name + b\"\\n\"
        parts.append(line)
    print(path.as_posix())

with tempfile.TemporaryDirectory(dir=workspace / scope / \"target\") as directory:
    staging = Path(directory)
    shutil.copytree(base / scope, staging / scope)
    content = b\"\".join(parts)
    subprocess.run([\"git\", \"apply\", \"--check\", \"-\"], cwd=staging, input=content, check=True)
    subprocess.run([\"git\", \"apply\", \"-\"], cwd=staging, input=content, check=True)
    for path in paths:
        expected = workspace / path
        actual = staging / path
        assert expected.is_file() == actual.is_file(), path
        if expected.is_file():
            assert expected.read_bytes() == actual.read_bytes(), path
    patch.write_bytes(content)
print(f\"Verified git apply and exact file bytes ({len(content)} bytes).\")
'@ | python -" in D:\flowscale
 exited 1 in 1251ms:
crates/flowscale-gpu/build.rs
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/shaders/motion_est.hlsl
crates/flowscale-gpu/shaders/motion_refine.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
Traceback (most recent call last):
  File "<stdin>", line 61, in <module>
AssertionError: crates\flowscale-gpu\build.rs

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git config --get core.autocrlf; Get-Content 
crates/flowscale-gpu/target/q5-verify/workspace.log -Tail 13; Get-Content 
crates/flowscale-gpu/target/q5-verify/bench-build.log -Tail 10; Get-Process cargo,fxc,flowscale_core -ErrorAction 
SilentlyContinue | Select-Object Id,Name,CPU' in D:\flowscale
 exited 1 in 712ms:
true
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

   Id Name    CPU
   -- ----    ---
 4200 cargo  0.12
20076 cargo  0.22
24580 cargo  0.19
18620 fxc   49.22
26404 fxc   41.05


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import shutil
import subprocess
import tempfile

scope = Path(\"crates/flowscale-gpu\")
base = Path(\"D:/flowscale-snapshots/accepted-4-q4\") / scope
workspace = Path.cwd()
active = workspace / scope
git = [\"git\", \"-c\", \"core.autocrlf=false\"]
def files(root):
    return {p.relative_to(root) for p in root.iterdir() if p.is_file()} | {
        p.relative_to(root)
        for folder in (\"src\", \"shaders\", \"tests\")
        for p in (root / folder).rglob(\"*\")
        if p.is_file()
    }
parts = []
paths = sorted(files(base) | files(active))
for path in paths:
    old, new = base / path, active / path
    if old.is_file() and new.is_file() and old.read_bytes() == new.read_bytes():
        continue
    diff = subprocess.run(
        git + [\"diff\", \"--no-index\", \"--binary\", \"--\",
               old.as_posix() if old.is_file() else \"/dev/null\",
               new.as_posix() if new.is_file() else \"/dev/null\"],
        capture_output=True, check=False,
    )
    assert diff.returncode == 1, diff.stderr
    name = (scope / path).as_posix().encode()
    replacements = {
        b\"diff --git \": b\"diff --git a/\" + name + b\" b/\" + name + b\"\\n\",
        b\"--- a/\": b\"--- a/\" + name + b\"\\n\",
        b\"+++ b/\": b\"+++ b/\" + name + b\"\\n\",
    }
    for line in diff.stdout.splitlines(keepends=True):
        parts.append(next((header for prefix, header in replacements.items() if line.startswith(prefix)), line))
    print((scope / path).as_posix())
patch = b\"\".join(parts)
with tempfile.TemporaryDirectory(dir=active / \"target\") as directory:
    staging = Path(directory)
    shutil.copytree(base, staging / scope)
    subprocess.run(git + [\"apply\", \"--check\", \"-\"], cwd=staging, input=patch, check=True)
    subprocess.run(git + [\"apply\", \"-\"], cwd=staging, input=patch, check=True)
    for path in paths:
        expected = active / path
        actual = staging / scope / path
        assert expected.is_file() == actual.is_file(), path
        if expected.is_file():
            assert expected.read_bytes() == actual.read_bytes(), path
    (workspace / \"flowscale-hub/patches/q5-full-flow.diff\").write_bytes(patch)
print(f\"Verified patch applies to accepted-4-q4 and recreates all source files ({len(patch)} bytes).\")
'@ | python -" in D:\flowscale
 succeeded in 1342ms:
crates/flowscale-gpu/build.rs
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/shaders/motion_est.hlsl
crates/flowscale-gpu/shaders/motion_refine.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
Verified patch applies to accepted-4-q4 and recreates all source files (25040 bytes).

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$log='"'crates/flowscale-gpu/target/q5-verify'; Get-ChildItem 
"'$log | Select-Object Name,Length; Get-Content "$log/workspace.log","$log/bench-build.log" -Tail 10; Get-Process 
cargo,fxc -ErrorAction SilentlyContinue | Select-Object Id,Name,CPU; Get-Content crates/flowscale-core/src/lib.rs | 
Select-Object -Skip 3600 -First 55' in D:\flowscale
 succeeded in 674ms:

Name            Length
----            ------
bench-build.log    148
workspace.log       55
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
cargo                1
cargo                1
cargo                1
fxc                  1
fxc                  1
        let rt = EngineRuntime::new();
        if let Ok((name, elapsed)) = rt.run_gpu_benchmark(3) {
            assert!(!name.is_empty());
            assert!(elapsed > 0.0);
        }
    }

    #[test]
    fn live_session_activate_toggle_and_uninit() {
        if D3d11Context::new(0).is_err() {
            return;
        }

        unsafe extern "system" fn wndproc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        let cls = w!("FlowScaleCoreLiveTest");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            lpszClassName: cls,
            ..Default::default()
        };
        unsafe {
            RegisterClassExW(&wc);
        }
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                cls,
                w!("CoreTest"),
                WS_POPUP,
                0,
                0,
                320,
                240,
                None,
                None,
                None,
                None,
            )
        }
        .expect("CreateWindowExW failed");

        let mut rt = EngineRuntime::new();
        assert!(rt.init(Some(test_cb)));

        let profile = ScalingProfile {
            scaling_type: flowscale_abi::ScalingType::Fsr,


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$log='"'crates/flowscale-gpu/target/q5-verify'; Get-Content 
\""'$log/workspace.log","$log/bench-build.log","$log/release-test-build.log" -Tail 9 -ErrorAction SilentlyContinue; 
$p="$env:TEMP/flowscale-q5"; Get-ChildItem $p -Filter '"'*timing*' | Select-Object -ExpandProperty Name; rg -n 'Low 
25% motion|Balanced 100% motion|Performance 25% motion' \""'$p" -g '"'*timing*' | Select-Object -Last 12; git apply 
--stat flowscale-hub/patches/q5-full-flow.diff" in D:\flowscale
 succeeded in 781ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
a-timing.log
q4-timing.log
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\a-timing.log:3:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 4.027 ms (motion 3.591, interpolation 0.436, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:3:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 4.015 ms (motion 3.579, interpolation 0.436, upscale 0.043) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:10:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 4.022 ms (motion 3.586, interpolation 0.436, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:17:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 3.506 ms (motion 3.127, interpolation 0.379, upscale 0.038) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:66:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.261 ms (motion 0.779, interpolation 0.482, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:73:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.258 ms (motion 0.781, interpolation 0.477, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:80:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.256 ms (motion 0.775, interpolation 0.481, upscale 0.043) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:87:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.675 ms (motion 0.363, interpolation 0.311, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:94:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.673 ms (motion 0.362, interpolation 0.311, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp/flowscale-q5\q4-timing.log:101:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.673 ms (motion 0.362, interpolation 0.311, upscale 0.042) (28 samples)
 crates/flowscale-gpu/build.rs                   |    2 
 crates/flowscale-gpu/shaders/frame_interp.hlsl  |    9 ++
 crates/flowscale-gpu/shaders/motion_est.hlsl    |   37 +++++++-
 crates/flowscale-gpu/shaders/motion_refine.hlsl |   72 ++++++++++++++++
 crates/flowscale-gpu/src/lib.rs                 |  104 ++++++++++++++++++++---
 crates/flowscale-gpu/src/stage2_tests.rs        |   34 ++++++++
 6 files changed, 239 insertions(+), 19 deletions(-)

 succeeded in 287764ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4m 39s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 7.08s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5/bench/src/bin"; rg -n '"'fn 
main|std::env|worst' \""'$d/fg_breakdown.rs" "$d/fg_quality.rs"; rg -n 
'"'live_session_activate_toggle_and_uninit|dark_pill' \""'$env:TEMP/flowscale-q5/workspace.log" -m 5; Get-ChildItem 
crates/flowscale-gpu/target/q5-verify | Select-Object Name,Length' in D:\flowscale
 succeeded in 2370ms:
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_quality.rs:114:fn main() {
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_quality.rs:115:    let mut configs: Vec<String> = 
std::env::args().skip(1).collect();
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_quality.rs:126:    if 
std::env::var_os("MV_CHECK").is_some() {
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_quality.rs:201:                if s == 0 && 
std::env::var("DUMP").ok().as_deref() == Some(&format!("{c}:{speed}")) {
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_breakdown.rs:2://! speeds 8/16/48 px/f x 8 frames + 
extra frames), worst frame, p10, and breakdowns = generated frames
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_breakdown.rs:58:fn main() {
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_breakdown.rs:59:    let mut configs: Vec<String> = 
std::env::args().skip(1).collect();
C:\Users\garvana\AppData\Local\Temp/flowscale-q5/bench/src/bin/fg_breakdown.rs:102:    println!("{:<8} {:>6} {:>7} 
{:>7} {:>11}   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)", "config", "worst", "p10", "median", 
"breakdowns");
182:test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

Name            Length
----            ------
bench-build.log    148
workspace.log      203


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d='"'crates/flowscale-gpu/target/q5-verify'; Get-Content 
\""'$d/workspace.log" | Select-Object -Skip 254 -First 31; Get-Content 
"$d/bench-build.log","$d/release-test-build.log","$d/clippy.log" -Tail 6 -ErrorAction SilentlyContinue; Get-Process 
fxc,cargo -ErrorAction SilentlyContinue | Format-Table Id,ProcessName,CPU' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'fn (spawn_failure_cleans_up_registry_and_callback|hotkey_
vk_mapping_and_hook_lifecycle|delayed_hotkey_startup_returns_within_timeout_and_cleans_registry)' 
crates/flowscale-overlay/src; Get-ChildItem target/debug/deps -Filter 'flowscale_overlay-*.exe' | Sort-Object 
LastWriteTime -Descending | Select-Object -First 3 Name" in D:\flowscale
 succeeded in 644ms:

failures:

---- hotkey::tests::spawn_failure_cleans_up_registry_and_callback stdout ----

thread 'hotkey::tests::spawn_failure_cleans_up_registry_and_callback' (29816) panicked at 
crates\flowscale-overlay\src\hotkey.rs:580:9:
assertion `left == right` failed
  left: 1
 right: 0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tests::hotkey_vk_mapping_and_hook_lifecycle stdout ----

thread 'tests::hotkey_vk_mapping_and_hook_lifecycle' (21136) panicked at crates\flowscale-overlay\src\hotkey.rs:446:35:
called `Result::unwrap()` on an `Err` value: PoisonError { .. }

---- hotkey::tests::delayed_hotkey_startup_returns_within_timeout_and_cleans_registry stdout ----

thread 'hotkey::tests::delayed_hotkey_startup_returns_within_timeout_and_cleans_registry' (33840) panicked at 
crates\flowscale-overlay\src\hotkey.rs:404:35:
called `Result::unwrap()` on an `Err` value: PoisonError { .. }


failures:
    hotkey::tests::delayed_hotkey_startup_returns_within_timeout_and_cleans_registry
    hotkey::tests::spawn_failure_cleans_up_registry_and_callback
    tests::hotkey_vk_mapping_and_hook_lifecycle

test result: FAILED. 14 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

error: test failed, to rerun pass `-p flowscale-overlay --lib`
     Running unittests src\lib.rs (target\debug\deps\flowscale_vulkan-65ff903cd9a66512.exe)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

   Id ProcessName   CPU
   -- -----------   ---
20076 cargo        0.23
22904 cargo        0.64
34960 cargo        0.08
13792 fxc          6.72
33920 fxc         26.25


 succeeded in 828ms:
crates/flowscale-overlay/src\hotkey.rs:567:    fn spawn_failure_cleans_up_registry_and_callback() {
crates/flowscale-overlay/src\hotkey.rs:596:    fn delayed_hotkey_startup_returns_within_timeout_and_cleans_registry() {
crates/flowscale-overlay/src\lib.rs:122:    fn hotkey_vk_mapping_and_hook_lifecycle() {

Name
----
flowscale_overlay-d9bbc749929088aa.exe
flowscale_overlay-62fce0fa535a06f9.exe
flowscale_overlay-5ec0e2537c3f4fa9.exe


codex
The GPU tests and the separate live-capture test passed. Three overlay hotkey tests failed in the parallel workspace 
run after a shared registry assertion. IΓÇÖll rerun the workspace serially to check for interference between tests.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$logs = "D:/flowscale/crates/flowscale-gpu/target/q5-verify"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit --test-threads=1 *> "$logs/workspace-serial.log"
$workspace = $LASTEXITCODE
rg '"'test result:|FAILED|"'^error:'"' \""'$logs/workspace-serial.log"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --lib stage2_dark_pill_midpoint -- --nocapture *> "$logs/dark-pill.log"
$dark = $LASTEXITCODE
rg '"'dark pill|panicked|test result:' \""'$logs/dark-pill.log"
"WORKSPACE=$workspace DARK_PILL=$dark"
exit $workspace' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$log='"'crates/flowscale-gpu/target/q5-verify'; Get-ChildItem 
"'$log | Select-Object Name,Length; Get-Content 
"$log/bench-build.log","$log/release-test-build.log","$log/clippy.log","$log/workspace-serial.log" -Tail 5 
-ErrorAction SilentlyContinue; Get-ChildItem target/release/build/flowscale-gpu-*/out/motion_est.cso,D:/flowscale-ab/q5
tree/target/release/build/flowscale-gpu-*/out/motion_est.cso -ErrorAction SilentlyContinue | ForEach-Object { '"'{0} 
{1} {2}' -f "'$_.LastWriteTime.ToString('"'HH:mm:ss'),(Get-FileHash 
"'$_).Hash.Substring(0,12),$_.Directory.Parent.Name }' in D:\flowscale
 succeeded in 680ms:

Name                    Length
----                    ------
bench-build.log            379
clippy.log                 148
live.log                   803
release-test-build.json      0
release-test-build.log       0
workspace-serial.log         0
workspace.log            20068
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 3m 32s
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Blocking waiting for file lock on build directory
05:15:05 81E1E2CD0174 flowscale-gpu-143f73625ffbb7d5
05:46:33 81E1E2CD0174 flowscale-gpu-b60bcd542fbef017
05:09:45 81E1E2CD0174 flowscale-gpu-143f73625ffbb7d5


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$logs = "D:/flowscale/crates/flowscale-gpu/target/q5-verify"
$bin = "D:/flowscale/target/release"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
Push-Location $logs
try {
    & "$bin/fg_quality.exe" b100 b50 perf25 low25 *> "$logs/fg-quality.log"
    if ($LASTEXITCODE) { Get-Content "$logs/fg-quality.log" -Tail 16; exit 1 }
    & "$bin/fg_real.exe" *> "$logs/fg-real.log"
    if ($LASTEXITCODE) { Get-Content "$logs/fg-real.log" -Tail 16; exit 1 }
    & "$bin/fg_breakdown.exe" b100 *> "$logs/fg-breakdown.log"
    if ($LASTEXITCODE) { Get-Content "$logs/fg-breakdown.log" -Tail 16; exit 1 }
    Get-Content "$logs/fg-quality.log" -Tail 8
    Get-Content "$logs/fg-real.log","$logs/fg-breakdown.log" -Tail 9
} finally { Pop-Location }' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d='"'crates/flowscale-gpu/target/q5-verify'; Get-ChildItem 
"'$d | Select-Object Name,Length; Get-Content "$d/fg-quality.log","$d/fg-real.log","$d/fg-breakdown.log","$d/workspace-
serial.log","$d/release-test-build.log","$d/clippy.log" -Tail 4 -ErrorAction SilentlyContinue; Get-Process 
fxc,fg_quality,fg_real,fg_breakdown,cargo -ErrorAction SilentlyContinue | Format-Table Id,ProcessName,CPU' in 
D:\flowscale
 exited 1 in 726ms:

Name                    Length
----                    ------
bench-build.log            379
clippy.log                 148
fg-breakdown.log             0
fg-quality.log            1935
fg-real.log                192
live.log                   803
release-test-build.json      0
release-test-build.log       0
workspace-serial.log        55
workspace.log            20068
b100       |   25.20   99.00     22.98     24.45      33.20
b50        |   24.92   99.00     22.93     23.59      32.40
perf25     |   23.99   99.00     22.59     21.92      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)


   Id ProcessName     CPU
   -- -----------     ---
22904 cargo          0.64
29516 cargo          0.20
34960 cargo          0.12
35064 cargo          0.23
30560 fg_breakdown 100.28
 5040 fxc           85.36
 6968 fxc           50.03


codex
The synthetic and CS2 replay scores match the earlier q5 measurements. The patch also applies cleanly to a copy of 
accepted-4-q4 and recreates the working source byte for byte.
 succeeded in 118186ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   25.20   99.00     22.98     24.45      33.20
b50        |   24.92   99.00     22.93     23.59      32.40
perf25     |   23.99   99.00     22.59     21.92      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.61
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.98   21.12   26.61        0/48

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d='"'crates/flowscale-gpu/target/q5-verify'; Get-Content 
\""'$d/fg-real.log","$d/fg-breakdown.log","$d/workspace-serial.log","$d/clippy.log","$d/release-test-build.log" -Tail 
6 -ErrorAction SilentlyContinue; Get-Process fxc,fg_breakdown,cargo,rustc -ErrorAction SilentlyContinue | Format-Table 
Id,Name,CPU; Get-Content "$env:TEMP/flowscale-q5/bench/src/bin/fg_breakdown.rs" | Select-Object -Skip 56 -First 45' in 
D:\flowscale
 succeeded in 646ms:
crossfade    33.63
b100         37.61
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.98   21.12   26.61        0/48
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

   Id Name    CPU
   -- ----    ---
22904 cargo  0.64
29516 cargo  0.20
34960 cargo  0.12
35064 cargo  0.23
12276 fxc   55.52
13704 fxc    3.69


fn main() {
    let mut configs: Vec<String> = std::env::args().skip(1).collect();
    if configs.is_empty() {
        configs = ["b100", "b50", "perf25", "low25"].map(String::from).to_vec();
    }
    let ctx = D3d11Context::new(-1).expect("GPU");
    let scene = Scene::new();
    let up = |px: &[u32]| {
        let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
        srv
    };
    // per config: list of (fg psnr, crossfade psnr)
    let mut res: Vec<Vec<(f64, f64)>> = vec![Vec::new(); configs.len()];
    for speed in [8.0, 16.0, 32.0, 48.0] {
        for s in 0..12 {
            let f = 10.0 + s as f64 * 5.0;
            let mut a = vec![0u32; (W * H) as usize];
            let (mut b, mut truth) = (a.clone(), a.clone());
            scene.render(f, speed, &mut a);
            scene.render(f + 1.0, speed, &mut b);
            scene.render(f + 0.5, speed, &mut truth);
            let blend: Vec<u32> = a.iter().zip(&b).map(|(p, q)| {
                let m = |sh: u32| (((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2) << sh;
                0xff00_0000 | m(0) | m(8) | m(16)
            }).collect();
            let cf = scene_psnr(&blend, &truth);
            // Live sessions always have the previous pair's motion (temporal predictors).
            let mut previous = a.clone();
            scene.render(f - 1.0, speed, &mut previous);
            let (sp, sa, sb) = (up(&previous), up(&a), up(&b));
            for (ci, c) in configs.iter().enumerate() {
                let (flow, radius) = match c.as_str() {
                    "b50" => (50, 8), "b25" => (25, 8), "perf25" => (25, 5), "low25" => (25, 4), _ => (100, 8),
                };
                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
                let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
                pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, radius).unwrap();
                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
                pipe.dispatch_frame_interp_ex(&ctx, &sa, &sb, &out_uav, W, H, 0.5, 0.5).unwrap();
                res[ci].push((scene_psnr(&readback(&ctx, &out_tex), &truth), cf));
            }
        }
    }

 exited 1 in 433790ms:

crates\flowscale-gpu\target\q5-verify\workspace.log:15:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:46:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.03s
crates\flowscale-gpu\target\q5-verify\workspace.log:80:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.51s
crates\flowscale-gpu\target\q5-verify\workspace.log:91:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:141:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.02s
crates\flowscale-gpu\target\q5-verify\workspace.log:154:test tests::failed_render_session_publishes_error_and_finishes 
... ok
crates\flowscale-gpu\target\q5-verify\workspace.log:184:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 
filtered out; finished in 2.53s
crates\flowscale-gpu\target\q5-verify\workspace.log:224:test result: ok. 32 passed; 0 failed; 2 ignored; 0 measured; 1 
filtered out; finished in 36.12s
crates\flowscale-gpu\target\q5-verify\workspace.log:233:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 2.52s
crates\flowscale-gpu\target\q5-verify\workspace.log:242:test 
hotkey::tests::spawn_failure_cleans_up_registry_and_callback ... FAILED
crates\flowscale-gpu\target\q5-verify\workspace.log:243:test tests::hotkey_vk_mapping_and_hook_lifecycle ... FAILED
crates\flowscale-gpu\target\q5-verify\workspace.log:254:test 
hotkey::tests::delayed_hotkey_startup_returns_within_timeout_and_cleans_registry ... FAILED
crates\flowscale-gpu\target\q5-verify\workspace.log:261:assertion `left == right` failed
crates\flowscale-gpu\target\q5-verify\workspace.log:282:test result: FAILED. 14 passed; 3 failed; 0 ignored; 0 
measured; 0 filtered out; finished in 0.05s
crates\flowscale-gpu\target\q5-verify\workspace.log:284:error: test failed, to rerun pass `-p flowscale-overlay --lib`
crates\flowscale-gpu\target\q5-verify\workspace.log:292:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:298:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:304:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:310:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:316:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:322:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:328:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:334:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q5-verify\workspace.log:336:error: 1 target failed:
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.37s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.85s

   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3m 49s
WORKSPACE=101 LIVE=0 CLIPPY=0

 succeeded in 434275ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 3m 32s
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 3m 40s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d='"'crates/flowscale-gpu/target/q5-verify'; Get-Content 
\""'$d/workspace-serial.log","$d/release-test-build.log","$d/dark-pill.log" -Tail 8 -ErrorAction SilentlyContinue; 
Get-Process fxc,cargo,rustc -ErrorAction SilentlyContinue | Format-Table Id,Name,CPU' in D:\flowscale
 exited 1 in 642ms:
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok
test stage2_tests::stage2_all_group_phases_have_no_coherent_motion_bands ... ok
test stage2_tests::stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16 ... ok
test stage2_tests::stage2_hud_text_slight_motion ... ok
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 3m 40s

   Id Name   CPU
   -- ----   ---
29516 cargo 0.44


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$logs = "D:/flowscale/crates/flowscale-gpu/target/q5-verify"
$limit = (Get-Date).AddSeconds(60)
do {
    $darkDone = Select-String -Quiet -Pattern '"'"'^test result:'"' \""'$logs/dark-pill.log" -ErrorAction 
SilentlyContinue
    if ($darkDone) { break }
    Start-Sleep -Seconds 3
} while ((Get-Date) -lt $limit)
if (!$darkDone) { throw "GPU workspace tests are still running" }
$artifacts = Get-Content "$logs/release-test-build.json" | ForEach-Object { ConvertFrom-Json -InputObject $_ }
$exe = ($artifacts | Where-Object { $_.reason -eq "compiler-artifact" -and $_.target.name -eq '"'flowscale_gpu' -and 
"'$_.profile.test }).executable
if (!$exe -or !(Test-Path $exe)) { throw "Release GPU test executable is missing" }
$env:FLOWSCALE_BENCH_HEIGHT = '"'1080'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
foreach ("'$config in '"'Balanced:100','Balanced:50','Performance:25','Low:25') {
    "'$env:FLOWSCALE_BENCH_PRESET,$env:FLOWSCALE_BENCH_FLOW_SCALE = $config.Split('"':')
    "'$name = $config.Replace('"':','-')
    "'$values = foreach ($trial in 1..3) {
        $log = "$logs/gpu-$name-$trial.log"
        & $exe balanced_1080p_motion_interp_timing --ignored --nocapture *> $log
        if ($LASTEXITCODE) { Get-Content $log -Tail 14; throw "GPU benchmark failed" }
        $line = (Select-String -Pattern '"'motion \\+ interpolation median ([\\d.]+) ms' -Path "'$log)[0]
        $line.Line | Write-Host
        [double]$line.Matches[0].Groups[1].Value
    }
    $median = @($values | Sort-Object)[1]
    "$config median across 3 runs = $median ms"
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d='"'crates/flowscale-gpu/target/q5-verify'; Get-Content 
\""'$d/workspace-serial.log" -Tail 15; if (Test-Path "$d/dark-pill.log") {Get-Content "$d/dark-pill.log" -Tail 8}; rg 
-n '"'FAILED|failed, to rerun|test result: FAILED' \""'$d/workspace-serial.log"; Get-Process cargo,fxc -ErrorAction 
SilentlyContinue | Format-Table Id,Name,CPU' in D:\flowscale
 exited 1 in 710ms:
test tests::balanced_1080p_motion_interp_timing ... ignored, manual 1080p GPU timing
test tests::compiled_dxbc_shaders_have_valid_header ... ok
test tests::compute_dst_rect_handles_auto_and_custom_modes ... ok
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::emulate_igpu_env_parsing ... ok
test tests::fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly ... ok
test tests::gpu_timestamp_profiler_3_frame_ring_is_non_blocking ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test tests::low_end_motion_search_skips_midpoint_projection ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok

   Id Name   CPU
   -- ----   ---
29516 cargo 0.44


 succeeded in 289761ms:
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.47s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 5.69s
test result: ok. 32 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 87.50s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.65s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
thread 'stage2_tests::stage2_dark_pill_midpoint' (36516) panicked at crates\flowscale-gpu\src\stage2_tests.rs:277:5:
dark pill midpoint: [(0.45, 24, 0, 178, 10240), (0.45, 48, 0, 1107, 10240), (0.45, 0, 48, 1158, 10240), (0.45, 48, 48, 
3094, 10240), (0.55, 24, 0, 163, 10240), (0.55, 48, 0, 791, 10240), (0.55, 0, 48, 1031, 10240), (0.55, 48, 48, 2690, 
10240), (0.7, 24, 0, 139, 10240), (0.7, 48, 0, 285, 10240), (0.7, 0, 48, 299, 10240), (0.7, 48, 48, 1984, 10240)]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 34 filtered out; finished in 2.42s
WORKSPACE=0 DARK_PILL=101

 succeeded in 55211ms:
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
Select-String: 
Line |
   5 |  ΓÇª $darkDone = Select-String -Quiet -Pattern '^test result:' "$logs/dark ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\crates\flowscale-gpu\target\q5-verify\dark-pill.log' because it does not exist.
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 1.698 ms (motion 1.285, 
interpolation 0.413, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 1.701 ms (motion 1.290, 
interpolation 0.411, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 1.700 ms (motion 1.288, 
interpolation 0.412, upscale 0.042) (28 samples)
Balanced:100 median across 3 runs = 1.7 ms
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.728 ms (motion 1.203, 
interpolation 0.525, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.725 ms (motion 1.196, 
interpolation 0.529, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.729 ms (motion 1.202, 
interpolation 0.526, upscale 0.043) (28 samples)
Balanced:50 median across 3 runs = 1.728 ms
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.285 ms (motion 0.778, 
interpolation 0.507, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.289 ms (motion 0.782, 
interpolation 0.507, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.282 ms (motion 0.774, 
interpolation 0.508, upscale 0.043) (28 samples)
Performance:25 median across 3 runs = 1.285 ms
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.695 ms (motion 0.371, interpolation 
0.325, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.696 ms (motion 0.366, interpolation 
0.330, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.696 ms (motion 0.365, interpolation 
0.331, upscale 0.042) (28 samples)
Low:25 median across 3 runs = 0.696 ms

codex
Q5 is applied. The [unified diff](D:/flowscale/flowscale-hub/patches/q5-full-flow.diff) was verified against 
`accepted-4-q4`.  
A fresh pipeline produced the same radiusΓÇæ4 field. Q5ΓÇÖs improved Balanced result exposed missed odd-pixel matches 
in the low-end search. Full-flow low-end now checks skipped integer offsets when its initial match is weak.  
**PSNR (dB)** ΓÇö Synthetic scene b100/b50/perf25/low25: 25.20/24.92/23.99/17.09. B100 crosshair: 24.45. CS2 
b100/b50/b25/perf25/low25: 37.61/37.13/36.65/36.75/35.01. B100 worst frame: 20.98.  
**1080p GPU medians (ms)** ΓÇö Balanced 100% 1.700, Balanced 50% 1.728, Performance 25% 1.285, Low 25% 0.696. All four 
met the timing tolerance.  
The unchanged regression test, serial workspace suite with the existing dark-pill exclusion, separate live capture, 
Clippy `-D warnings`, and `fxc /WX` passed. `stage2_dark_pill_midpoint` still fails separately. Graphify was 
unavailable.

tokens used
129,745
Q5 is applied. The [unified diff](D:/flowscale/flowscale-hub/patches/q5-full-flow.diff) was verified against `accepted-4-q4`.  
A fresh pipeline produced the same radiusΓÇæ4 field. Q5ΓÇÖs improved Balanced result exposed missed odd-pixel matches in the low-end search. Full-flow low-end now checks skipped integer offsets when its initial match is weak.  
**PSNR (dB)** ΓÇö Synthetic scene b100/b50/perf25/low25: 25.20/24.92/23.99/17.09. B100 crosshair: 24.45. CS2 b100/b50/b25/perf25/low25: 37.61/37.13/36.65/36.75/35.01. B100 worst frame: 20.98.  
**1080p GPU medians (ms)** ΓÇö Balanced 100% 1.700, Balanced 50% 1.728, Performance 25% 1.285, Low 25% 0.696. All four met the timing tolerance.  
The unchanged regression test, serial workspace suite with the existing dark-pill exclusion, separate live capture, Clippy `-D warnings`, and `fxc /WX` passed. `stage2_dark_pill_midpoint` still fails separately. Graphify was unavailable.


