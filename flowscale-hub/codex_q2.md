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
session id: 01a200a2-deba-7013-89ae-9388eb580cf7
--------
user
Add temporal motion predictors to FlowScale motion estimation. Follow D:\flowscale\AGENTS.md (ponytail: root-cause, 
smallest complete diff, zero clippy warnings, fxc /WX clean, focused test). Work only in 
D:\flowscale\crates\flowscale-gpu (src + shaders) and the bench crate below. Stop flowscale.exe before cargo 
test/build (Stop-Process -Name flowscale -ErrorAction SilentlyContinue). Cargo: %USERPROFILE%\.cargo\bin.

WHY (measured by Claude):
- Real game motion is temporally coherent, but FlowScale estimates each frame pair from scratch. The low-end rung 
(radius 4, single pass, `LOW_END_SEARCH_RADIUS`) finds 0% correct vectors even at 8 px/frame (fg_quality MV_CHECK=1: 
low25 mean (-3.05,-1.14) for expected (-8,-2)), so its interpolation is barely better than a crossfade (scene 17.7 vs 
crossfade 17.1 dB at 8 px/f). iGPU users on the budget ladder get this path.
- Fast foreground objects (fg_quality pillars move 2*speed = 96 px/f at speed 48) exceed the +-68 px wide pyramid 
search.
- The previous pair's motion field is the cheapest strong candidate: one SAD evaluation per cell at the previous 
vector (plus its 4-neighbour cells' vectors), works at any speed and any radius.

STEP 0 (measurement realism, do first): fg_quality (bench crate 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench, 
src/bin/fg_quality.rs) creates a fresh ComputePipeline per sample, so history never exists. Change it so each sample 
first runs dispatch_motion_est on the previous pair (f-1, f) with the same pipeline, then measures (f, f+1) - exactly 
what happens in a live session. Same for the hud_slight loop and MV_CHECK mode. Record the full fg_quality table and 
MV_CHECK output with this change BEFORE touching shaders (this is the new baseline; it must equal the old numbers 
since no history is used yet - verify).

TASK: keep the previous motion field (the pipeline already owns motion_tex; keep a second texture or ping-pong, 
prev-grid anchored) and evaluate temporal candidates in the fine pass (and in the single-pass radius<5 path): the 
cell's previous vector and its neighbours' previous vectors, refined by the existing local search around the best 
candidate. Invalidate history when it cannot apply: flow-size change / pipeline rebuild, scene cut (existing 
occlusion/scene-cut logic), budget-level radius change. Expose nothing new in the public API unless needed by core; if 
core must reset history (e.g. on capture discontinuity / `timeline.reset()` paths in 
crates/flowscale-core/src/lib.rs), add the smallest hook and call it there.

ACCEPTANCE (report measured before/after):
1. fg_quality with history (step 0): overall scene improves for b50, b100, perf25 AND low25 improves by >= 2 dB 
overall scene; MV_CHECK low25 within-0.5px at speed 8/16 >= 80%.
2. No region regresses > 0.1 dB overall for any config (hud_box, hud_panel, crosshair, hud_slight).
3. `cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint` green from D:\flowscale; do not 
weaken/delete assertions.
4. `cargo clippy --workspace --all-targets -- -D warnings` clean; bench crate `cargo clippy --release --bins -- -D 
warnings` clean.
5. GPU: `cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture` median 
within +5% of the value measured at the start of your run (run twice). Low preset timing (FLOWSCALE_BENCH_PRESET=Low 
FLOWSCALE_BENCH_FLOW_SCALE=25) within +0.1 ms.
6. Add a focused test: two consecutive pairs of a pan larger than the search window (e.g. 40 px/f with radius 4): with 
history the second pair's vectors are correct.

If a criterion cannot be met, stop at the best version meeting 2-5 and report the exact numbers. Never report numbers 
you did not measure.

OUTPUT: unified diff of all changes to D:\flowscale\flowscale-hub\patches\q2-temporal.diff (leave applied) and <=15 
lines: approach, before/after table, tests/clippy, risks.


hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
I’ll use Graphify and Ponytail to trace the motion-estimation path, then establish the warmed benchmark baseline 
before changing shaders.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 100; Get-Content C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md 
-TotalCount 120' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'stage2_dark_pill|motion_est|fg_quality|flowscale' 
C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content AGENTS.md,RTK.md; git status --short' in 
D:\flowscale
 succeeded in 401ms:
1:# Task Group: D:\flowscale / frame generation audit, HUD and GPU timing
4:applies_to: cwd=D:\flowscale; reuse_rule=checkout, test state and RTX 4060 Laptop GPU measurements are historical; 
inspect current code and rerun before claiming current results.
10:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
14:- stage2_dark_pill_midpoint, motion_est.hlsl, frame_interp.hlsl, oracle flow, 1.80 ms, 1.95 ms, WGC, 
empty_queue_wait_preserves_capture_failure_wake, Graphify, rtk
19:- The user required `.\flowscale-hub\decide.ps1` consultation before non-trivial algorithm, timing and sync 
choices, with measured numbers, CUDA disabled and no secret output; do not modify 
`%LOCALAPPDATA%\FlowScale\settings.json` when continuing this work. [Task 1]
23:- `D:\unlossless scale` is a junction to `D:\flowscale`. Graphify does not index HLSL: inspect 
`crates/flowscale-gpu/shaders/*.hlsl` directly; query/update with `.\flowscale-hub\graph.ps1 query "..."` and 
`.\flowscale-hub\graph.ps1 update . --force`. Add `%USERPROFILE%\.local\bin` and `%USERPROFILE%\.cargo\bin` to PATH 
for rtk/Cargo; PowerShell requires explicit paths instead of Bash brace expansion. [Task 1]
24:- Retained `motion_est.hlsl` local search reuses group-shared tile bounds. In 576 GPU comparisons vectors and 
confidence matched the preserved shader within comparison tolerances. Matched RTX 4060 Laptop GPU motion+interpolation 
medians improved 1.162→1.114 ms at 1080p Performance/25%, 1.603→1.544 ms Balanced/50%, and 4.211→4.026 ms 
Balanced/100%. Wide-search and candidate-pruning variants were rejected. [Task 1]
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
35:# Task Group: D:\flowscale / backend progress graph and custom fixture
38:applies_to: cwd=D:\flowscale; reuse_rule=historical reports and available metrics are checkout-specific; verify 
comparable data before graphing.
40:## Task 1: Make a FlowScale progress graph comparing legacy capture paths, unresolved
44:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
54:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e51
1-fea5-7460-b2b0-401496e33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, 
thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)
66:- `flowscale-hub/fg-task4-benchmark.md` contains DXGI/WGC PresentMon displayed FPS and interval stability; 
`flowscale-hub/AUDIT_LOG.md` GDI results are capture/submission/GPU measurements, not proven displayed cadence. 
`flowscale-hub/wgc-fg-2026-11-18.md` GPU generation ms is motion+interpolation, not backend-specific end-to-end 
latency. Label scopes and leave unavailable comparable values missing. [Task 1]
67:- The checked-in benchmark is a custom deterministic D3D11 moving-scene/HUD/crosshair fixture, 
`flowscale-hub/task4-benchmark/fixture.cpp` and `run.py`, measured with PresentMon ETW; searches found no UFO in it. 
Restrict searches to `flowscale-hub` and `crates`, excluding `node_modules`. [Task 2]
209:# Task Group: D:\flowscale / capture, pacing and Lossless Scaling parity
212:applies_to: cwd=D:\flowscale; reuse_rule=checkout and hardware-specific; inspect current implementation and 
revalidate before relying on historical results.
218:- rollout_summaries/2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\14\rollout-2026-11-14T15-18-38-01a1da3
5-c218-7ef1-b1ba-bc34bc4b6389.jsonl, updated_at=2026-11-15T10:05:18+00:00, 
thread_id=01a1da35-c218-7ef1-b1ba-bc34bc4b6389)
222:- FlowScale, DXGI AccessLost, WGC crop, QPC, FrametimeTracker, PMv2, DXCap, SwitchDesktop, shader, cursor
228:- rollout_summaries/2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\14\rollout-2026-11-14T15-18-38-01a1da3
5-c218-7ef1-b1ba-bc34bc4b6389.jsonl, updated_at=2026-11-15T10:05:18+00:00, 
thread_id=01a1da35-c218-7ef1-b1ba-bc34bc4b6389)
241:- `crates/flowscale-core/src/lib.rs`, capture `src/lib.rs`, config `src/pacer.rs`, GPU shaders and overlay window 
contain the changes. Capture QPC timestamps drive cadence; ignore timeout/duplicate frames for history and reset phase 
after discontinuity. WGC crops client area to a dedicated texture and recreates its pool on size changes; 
cursor-embedded metadata prevents a duplicate software cursor. Release backbuffer references before `ResizeBuffers`. 
[Task 1]

 succeeded in 519ms:
---
name: graphify
description: "Use for any question about a codebase, its architecture, file relationships, or project content — 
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
/graphify <path> --directed                            # build directed graph (preserves edge direction: source→target)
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

**Fast path — existing graph:** Before doing anything else, check whether `graphify-out/graph.json` exists. The 
expected location is `graphify-out/graph.json` relative to the **current working directory** (i.e. the project root 
where you are running commands). If it exists AND the user's request is a natural-language question about the codebase 
(e.g. "How does X work?", "What calls Y?", "Trace the data flow through Z") and NOT an explicit rebuild command 
(`--update`, `--cluster-only`, or a bare path/URL that implies fresh extraction): **skip Steps 1–5 entirely and jump 
straight to `## For /graphify query`.** Run `graphify query "<question>"` immediately. Do not run detect. Do not check 
corpus size. Do not ask the user to narrow. The graph is already built — use it.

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
# 1. uv tool installs — most reliable on modern Mac/Linux
if [ -z "$PYTHON" ] && command -v uv >/dev/null 2>&1; then
    _UV_PY=$(uv tool run --from graphifyy python -c "import sys; print(sys.executable)" 2>/dev/null)
    if [ -n "$_UV_PY" ]; then PYTHON="$_UV_PY"; fi
fi
# 2. Read shebang from graphify binary (pipx and direct pip installs)
if [ -z "$PYTHON" ] && [ -n "$GRAPHIFY_BIN" ]; then
    _SHEBANG=$(head -1 "$GRAPHIFY_BIN" | tr -d '#!')
    case "$_SHEBANG" in
        *[!a-zA-Z0-9/_.@-]*) ;;
        *) "$_SHEBANG" -c "import graphify" 2>/dev/null && PYTHON="$_SHEBANG" ;;
    esac
fi
# 3. Fall back to python3
if [ -z "$PYTHON" ]; then PYTHON="python3"; fi
if ! "$PYTHON" -c "import graphify" 2>/dev/null; then
    if command -v uv >/dev/null 2>&1; then
        uv tool install --upgrade graphifyy -q 2>&1 | tail -3
        _UV_PY=$(uv tool run --from graphifyy python -c "import sys; print(sys.executable)" 2>/dev/null)
        if [ -n "$_UV_PY" ]; then PYTHON="$_UV_PY"; fi
    else
        "$PYTHON" -m pip install graphifyy -q 2>/dev/null \
          || "$PYTHON" -m pip install graphifyy -q --break-system-packages 2>&1 | tail -3
    fi
fi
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

 exited 1 in 603ms:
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
- `.\flowscale-hub\INDEX.md` — full crate, shader, UI, and config map.
- `.\flowscale-hub\AUDIT_LOG.md` — shared deep-audit findings and fix log.
- `.\flowscale-hub\graph.ps1` — Graphify CLI wrapper.
- `.\flowscale-hub\decide.ps1` — Decision model gate (`perplexity/pplx-decider-flash-v1.3:free`, local `jevk5-9b` 
fallback). Never read or echo raw API keys.
- `.\flowscale-hub\verify.ps1 -Mode <clippy|test|gpu|bench|probe|ui|release|all>` — sets Cargo/RTK paths and stops any 
running `flowscale.exe` before tests/release builds.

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
fatal: not a git repository (or any of the parent directories): .git

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query \"ComputePipeline 
dispatch_motion_est timeline reset\"" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Location; Get-Item -Force .git; Get-ChildItem -Name; 
Get-ChildItem 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench' -Name; rg -n 
'dispatch_motion_est|MV_CHECK|hud_slight|ComputePipeline|fn main' 'C:/Users/garvana/.gemini/antigravity/brain/43b60308-
de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_quality.rs'; Get-Content 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/Cargo.toml'" 
in D:\flowscale
 exited 1 in 580ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 784ms:

9:use flowscale_gpu::{ComputePipeline, D3d11Context};
114:fn main() {
126:    if std::env::var_os("MV_CHECK").is_some() {
134:                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
135:                pipe.dispatch_motion_est(&ctx, &up(&a), &up(&b), W, H, radius).unwrap();
186:                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
188:                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
202:    // `hud_slight`: static thin anti-aliased HUD text + 1px dark shadow over 3 px/frame horizontal shift.
215:        scene.render_hud_slight(f, 3.0, &mut a);
216:        scene.render_hud_slight(f + 1.0, 3.0, &mut b);
217:        scene.render_hud_slight(f + 0.5, 3.0, &mut truth);
229:            let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
231:            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
241:    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");
Path
----
D:\flowscale
Get-Item: 
Line |
   2 |  Get-Location; Get-Item -Force .git; Get-ChildItem -Name; Get-ChildIte …
     |                ~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\.git' because it does not exist.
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
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak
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


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'dispatch_motion_est|timeline\\.reset|LOW_END_SEARCH_RADIUS|scene_cut' crates/flowscale-{gpu,core}/src" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4
932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_quality.rs'; Get-Content "'$p | Select-Object -Skip 107; 
Get-ChildItem '"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-benc
h/target/release' -Filter fg_quality*; Get-ChildItem C:/Users/garvana/.local/bin -Filter '*graph*'; Get-ChildItem 
-Name graphify-out" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; foreach ($preset in @('"'Balanced','Low')) { if ("'$preset 
-eq '"'Low') { "'$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25' }; foreach ("'$run in 
1..2) { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
"target/q2-before-$preset-$run.log"; Get-Content "target/q2-before-$preset-$run.log" -Tail 12; if ($LASTEXITCODE -ne 
0) { exit $LASTEXITCODE } } }' in D:\flowscale
 exited 1 in 451ms:
ParserError: 
Line |
   2 |  . reset|LOW_END_SEARCH_RADIUS|scene_cut' crates/flowscale-{gpu,core}/sr .
     |                                                                ~
     | Missing argument in parameter list.

 succeeded in 667ms:
}

fn psnr((s, n): (f64, f64)) -> f64 {
    if s == 0.0 { 99.0 } else { 10.0 * (255.0f64 * 255.0 * n / s).log10() }
}

fn main() {
    let mut configs: Vec<String> = std::env::args().skip(1).collect();
    if configs.is_empty() {
        configs = ["b100", "b50", "b25", "perf25", "low25"].map(String::from).to_vec();
    }
    let ctx = D3d11Context::new(-1).expect("GPU");
    let scene = Scene::new();
    let up = |px: &[u32]| {
        let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
        srv
    };
    if std::env::var_os("MV_CHECK").is_some() {
        // Background-only pan: expected vector (-speed, -speed/4) per frame on interior cells.
        for (c, flow, radius) in [("b100", 100, 8), ("b25", 25, 8), ("low25", 25, 4)] {
            for speed in [8.0f32, -8.0, 16.0, -16.0, 48.0] {
                let mut a = vec![0u32; (W * H) as usize];
                let mut b = a.clone();
                scene.render(10.0, f64::from(speed), &mut a);
                scene.render(11.0, f64::from(speed), &mut b);
                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
                pipe.dispatch_motion_est(&ctx, &up(&a), &up(&b), W, H, radius).unwrap();
                let (fw, fh) = (pipe.flow_width, pipe.flow_height);
                let mv = readback_f2(&ctx, &pipe.motion_tex, fw, fh);
                let (ex, ey) = (-speed, -speed / 4.0);
                let (mut good, mut n, mut sx, mut sy) = (0, 0, 0.0f32, 0.0f32);
                // With layers on, only cells strictly inside the translucent HUD panel.
                let in_panel = |x: u32, y: u32| {
                    let (px, py) = ((x as f32 + 0.5) * W as f32 / fw as f32, (y as f32 + 0.5) * H as f32 / fh as f32);
                    px > (HUD_PANEL.x + 8) as f32 && px < (HUD_PANEL.x + HUD_PANEL.w - 8) as f32 && py > (HUD_PANEL.y 
+ 8) as f32 && py < (HUD_PANEL.y + HUD_PANEL.h - 8) as f32
                };
                for y in 2..fh - 2 { for x in 2..fw - 2 {
                    if scene.layers && !in_panel(x, y) { continue; }
                    let v = mv[(y * fw + x) as usize];
                    n += 1; sx += v[0]; sy += v[1];
                    good += usize::from((v[0] - ex).hypot(v[1] - ey) <= 0.5);
                }}
                println!("{c:<6} speed {speed:>4}: expect ({ex},{ey}) mean ({:.2},{:.2}) within 0.5px {:.1}%", sx / n 
as f32, sy / n as f32, 100.0 * good as f32 / n as f32);
            }
        }
        return;
    }
    let regions: [(&str, Option<Rect>); 4] = [("scene", None), ("hud_box", Some(HUD_OPAQUE)), ("hud_panel", 
Some(HUD_PANEL)), ("crosshair", Some(CROSSHAIR))];
    println!("{:<10} {:>5} | {:>7} {:>7} {:>9} {:>9}   (PSNR dB vs true midpoint; 8 samples)", "config", "px/f", 
"scene", "hud_box", "hud_panel", "crosshair");
    let mut rows: Vec<(String, f64, [(f64, f64); 4])> = Vec::new();
    for speed in [8.0, 16.0, 48.0] {
        let mut acc: Vec<(String, [(f64, f64); 4])> = Vec::new();
        let mut add = |name: &str, out: &[u32], truth: &[u32]| {
            let e: [(f64, f64); 4] = regions.map(|(_, r)| sse(out, truth, r));
            match acc.iter_mut().find(|(n, _)| n == name) {
                Some((_, a)) => for i in 0..4 { a[i].0 += e[i].0; a[i].1 += e[i].1; },
                None => acc.push((name.to_string(), e)),
            }
        };
        for s in 0..8 {
            let f = 10.0 + s as f64 * 7.0;
            let mut a = vec![0u32; (W * H) as usize];
            let (mut b, mut truth) = (a.clone(), a.clone());
            scene.render(f, speed, &mut a);
            scene.render(f + 1.0, speed, &mut b);
            scene.render(f + 0.5, speed, &mut truth);
            let blend: Vec<u32> = a.iter().zip(&b).map(|(p, q)| {
                let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
                0xff00_0000 | m(0) | m(8) | m(16)
            }).collect();
            add("repeat", &a, &truth);
            add("crossfade", &blend, &truth);
            let (sa, sb) = (up(&a), up(&b));
            for c in &configs {
                let (flow, radius) = match c.as_str() {
                    "b50" => (50, 8), "b25" => (25, 8), "perf25" => (25, 5), "low25" => (25, 4), _ => (100, 8),
                };
                let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
                let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
                pipe.dispatch_frame_interp_ex(&ctx, &sa, &sb, &out_uav, W, H, 0.5, 0.5).unwrap();
                let out = readback(&ctx, &out_tex);
                if s == 0 && std::env::var("DUMP").ok().as_deref() == Some(&format!("{c}:{speed}")) {
                    dump_bmp("dump.bmp", &[&truth, &out, &blend], HUD_PANEL, 40);
                }
                add(c, &out, &truth);
            }
        }
        for (name, e) in acc {
            println!("{name:<10} {speed:>5} | {:>7.2} {:>7.2} {:>9.2} {:>9.2}", psnr(e[0]), psnr(e[1]), psnr(e[2]), 
psnr(e[3]));
            rows.push((name, speed, e));
        }
    }
    // `hud_slight`: static thin anti-aliased HUD text + 1px dark shadow over 3 px/frame horizontal shift.
    let mut slight_acc: Vec<(String, (f64, f64))> = Vec::new();
    let mut add_slight = |name: &str, out: &[u32], truth: &[u32]| {
        let e = sse(out, truth, Some(HUD_SLIGHT));
        match slight_acc.iter_mut().find(|(n, _)| n == name) {
            Some((_, a)) => { a.0 += e.0; a.1 += e.1; }
            None => slight_acc.push((name.to_string(), e)),
        }
    };
    for s in 0..8 {
        let f = 10.0 + s as f64 * 7.0;
        let mut a = vec![0u32; (W * H) as usize];
        let (mut b, mut truth) = (a.clone(), a.clone());
        scene.render_hud_slight(f, 3.0, &mut a);
        scene.render_hud_slight(f + 1.0, 3.0, &mut b);
        scene.render_hud_slight(f + 0.5, 3.0, &mut truth);
        let blend: Vec<u32> = a.iter().zip(&b).map(|(p, q)| {
            let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
            0xff00_0000 | m(0) | m(8) | m(16)
        }).collect();
        add_slight("repeat", &a, &truth);
        add_slight("crossfade", &blend, &truth);
        let (sa, sb) = (up(&a), up(&b));
        for c in &configs {
            let (flow, radius) = match c.as_str() {
                "b50" => (50, 8), "b25" => (25, 8), "perf25" => (25, 5), "low25" => (25, 4), _ => (100, 8),
            };
            let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
            let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
            pipe.dispatch_frame_interp_ex(&ctx, &sa, &sb, &out_uav, W, H, 0.5, 0.5).unwrap();
            let out = readback(&ctx, &out_tex);
            add_slight(c, &out, &truth);
        }
    }
    for (name, e) in &slight_acc {
        println!("{name:<10} {:>5} | {:>7} {:>7} {:>9} {:>9} {:>10.2}", 3, "-", "-", "-", "-", psnr(*e));
    }
    // Overall per config (all speeds pooled).
    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");
    let mut names: Vec<&String> = rows.iter().map(|r| &r.0).collect();
    names.dedup();
    let mut seen = Vec::new();
    for n in names {
        if seen.contains(&n) { continue; }
        seen.push(n);
        let mut t = [(0.0, 0.0); 4];
        for (_, _, e) in rows.iter().filter(|r| &r.0 == n) { for i in 0..4 { t[i].0 += e[i].0; t[i].1 += e[i].1; } }
        let sl = slight_acc.iter().find(|(sn, _)| sn == n).map_or((0.0, 1.0), |(_, e)| *e);
        println!("{n:<10} | {:>7.2} {:>7.2} {:>9.2} {:>9.2} {:>10.2}", psnr(t[0]), psnr(t[1]), psnr(t[2]), psnr(t[3]), 
psnr(sl));
    }
}

    Directory: 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\target\release

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/22/2026  1:50 AM           6182 fg_quality.d
-a---          11/22/2026  1:50 AM         776192 fg_quality.exe
-a---          11/22/2026  1:50 AM        1519616 fg_quality.pdb

    Directory: C:\Users\garvana\.local\bin

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/15/2026 11:06 PM             53 graphify.cmd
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


 succeeded in 8599ms:
running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.674 ms (motion 1.201, 
interpolation 0.473, upscale 0.041) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 1.47s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.672 ms (motion 1.199, 
interpolation 0.473, upscale 0.043) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 1.47s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.610 ms (motion 0.306, interpolation 
0.304, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 1.42s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.607 ms (motion 0.304, interpolation 
0.303, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 1.38s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Stop-Process -Name flowscale -ErrorAction SilentlyContinue; & 'C
:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/f
g_quality.exe' > target/q2-cold-quality.log; if ("'$LASTEXITCODE) { exit $LASTEXITCODE }; $env:MV_CHECK='"'1'; & 'C:/Us
ers/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/fg_qu
ality.exe' > target/q2-cold-mv.log; exit "'$LASTEXITCODE' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content C:/Users/garvana/.local/bin/graphify.cmd; rg -n 
'dispatch_motion_est|timeline\\.reset|LOW_END_SEARCH_RADIUS|scene_cut' crates/flowscale-gpu/src 
crates/flowscale-core/src" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg --files 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src'; 
Get-Item D:/flowscale | Format-List LinkType,Target; git --version" in D:\flowscale
 succeeded in 567ms:
@echo off
"C:\Python314\python.exe" -m graphify %*
crates/flowscale-core/src\lib.rs:27:    compute_dst_rect, search_radius_for_fg_size, LOW_END_SEARCH_RADIUS, 
ComputePipeline, D3d11Context, FpsOverlay,
crates/flowscale-core/src\lib.rs:1289:        user_radius.min(LOW_END_SEARCH_RADIUS)
crates/flowscale-core/src\lib.rs:2291:                    tracker.break_capture_sequence(); sched.reset_phase(); 
timeline.reset();
crates/flowscale-core/src\lib.rs:2362:                timeline.reset();
crates/flowscale-core/src\lib.rs:2410:                timeline.reset();
crates/flowscale-core/src\lib.rs:2440:                timeline.reset();
crates/flowscale-core/src\lib.rs:2556:                    timeline.reset();
crates/flowscale-core/src\lib.rs:2589:                timeline.reset();
crates/flowscale-core/src\lib.rs:2645:                    timeline.reset();
crates/flowscale-core/src\lib.rs:2659:            timeline.reset();
crates/flowscale-core/src\lib.rs:2682:            timeline.reset();
crates/flowscale-core/src\lib.rs:2717:                timeline.reset();
crates/flowscale-core/src\lib.rs:2899:                    pipeline.dispatch_motion_est(&ctx,prev,src,in_w,in_h,budget_s
earch_radius(search_radius,budget.level())).map_err(|e|e.to_string())?;
crates/flowscale-gpu/src\stage2_tests.rs:70:                    
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:103:        for d in 0..=LOW_END_SEARCH_RADIUS {
crates/flowscale-gpu/src\stage2_tests.rs:109:                    pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, 
h, radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:122:                let (low, count) = good_for(LOW_END_SEARCH_RADIUS);
crates/flowscale-gpu/src\stage2_tests.rs:142:        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:218:        
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:256:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,64,64,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:286:fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
crates/flowscale-gpu/src\stage2_tests.rs:300:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:320:    
pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:473:    pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:515:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:584:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:1301:/// Low-end search radius: below 5 `dispatch_motion_est` skips the luma + coarse 
pyramid passes,
crates/flowscale-gpu/src\lib.rs:1303:pub const LOW_END_SEARCH_RADIUS: i32 = 4;
crates/flowscale-gpu/src\lib.rs:1338:        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
crates/flowscale-gpu/src\lib.rs:1864:    pub fn dispatch_motion_est(
crates/flowscale-gpu/src\lib.rs:2290:            .dispatch_motion_est(&ctx, &in_srv, &in_srv, 64, 64, 8)
crates/flowscale-gpu/src\lib.rs:2349:            pipeline.dispatch_motion_est(&ctx, &prev, curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:2751:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, 
LOW_END_SEARCH_RADIUS).unwrap();
crates/flowscale-gpu/src\lib.rs:2753:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, 8).unwrap();
crates/flowscale-gpu/src\lib.rs:2826:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
search_radius_for_fg_size(FrameGenerationSize::Balanced))
crates/flowscale-gpu/src\lib.rs:2827:            .expect("dispatch_motion_est failed");
crates/flowscale-gpu/src\lib.rs:2932:            pipeline.dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:2987:            Ok("Low") => ("Low", LOW_END_SEARCH_RADIUS),
crates/flowscale-gpu/src\lib.rs:3024:                .dispatch_motion_est(&ctx, &prev_srv, &curr_srv, 128, 128, 8)
crates/flowscale-gpu/src\lib.rs:3411:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 8)
crates/flowscale-gpu/src\lib.rs:3521:            .dispatch_motion_est(

 succeeded in 748ms:
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\scene.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\main.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\swapcha
in_probe.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\fg_brea
kdown.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\fg_sess
ion_sim.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\fg_real
.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\fg_qual
ity.rs
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src\bin\eval_pa
ir.rs

LinkType : 
Target   : 

git version 2.54.0.windows.1

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$bench='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Copy-Item \""'$bench/src/bin/fg_quality.rs" target/q2-orig-fg_quality.rs; @'"'
from pathlib import Path
import sys
p=Path(sys.argv[1])
s=p.read_bytes()
nl=b'\\r\\n' if b'\\r\\n' in s else b'\\n'
def before(old,extra):
 global s
 line=next(l for l in s.splitlines() if l.strip()==old)
 indent=line[:len(line)-len(line.lstrip())]
 s=s.replace(line, indent+extra+nl+line)
before(b'scene.render(10.0, f64::from(speed), &mut a);', b'let mut previous = a.clone();'+nl+b'                
scene.render(9.0, f64::from(speed), &mut previous);')
s=s.replace(b'pipe.dispatch_motion_est(&ctx, &up(&a), &up(&b), W, H, radius).unwrap();', b'let (sa, sb) = (up(&a), 
up(&b));'+nl+b'                pipe.dispatch_motion_est(&ctx, &up(&previous), &sa, W, H, radius).unwrap();'+nl+b'      
          pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();',1)
for line, render in [(b'scene.render(f, speed, &mut a);', b'scene.render(f - 1.0, speed, &mut previous);'), 
(b'scene.render_hud_slight(f, 3.0, &mut a);', b'scene.render_hud_slight(f - 1.0, 3.0, &mut previous);')]:
 before(line,b'let mut previous = a.clone();')
 before(line,render)
for indent in (b'            ', b'        '):
 old=nl+indent+b'let (sa, sb) = (up(&a), up(&b));'
 s=s.replace(old,nl+indent+b'let (sp, sa, sb) = (up(&previous), up(&a), up(&b));')
 indent+=b'    '
 old=nl+indent+b'pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();'
 # The MV case has its own preceding warmup.
 s=s.replace(nl+indent+b'let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, 
DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();'+old,nl+indent+b'let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, 
DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();'+nl+indent+b'pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, 
radius).unwrap();'+old)
p.write_bytes(s)
'@ | Set-Content target/q2-warm-bench.py; python target/q2-warm-bench.py \""'$bench/src/bin/fg_quality.rs"' in 
D:\flowscale
 exited 1 in 697ms:
Traceback (most recent call last):
  File "D:\flowscale\target\q2-warm-bench.py", line 23, in <module>
    p.write_bytes(s)
    ~~~~~~~~~~~~~^^^
  File "C:\Python314\Lib\pathlib\__init__.py", line 796, in write_bytes
    with self.open(mode='wb') as f:
         ~~~~~~~~~^^^^^^^^^^^
  File "C:\Python314\Lib\pathlib\__init__.py", line 771, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
PermissionError: [Errno 13] Permission denied: 'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877
d-d00c49b52dd0\\scratch\\flowscale-bench\\src\\bin\\fg_quality.rs'

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'motion_tex|motion_srv|motion_uav|occlusion|luma_history|RefCell|Cell<' crates/flowscale-gpu/src/lib.rs; rg -n 
'dispatch_motion_est|ComputePipeline' graphify-out/GRAPH_REPORT.md | Select-Object -First 12; rg -n 
'Texture|cbuffer|sad|best|Scene|main\\(' crates/flowscale-gpu/shaders/motion_est.hlsl" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$bench='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$stage='"'target/q2-bench'; New-Item -ItemType Directory -Force "'$stage | Out-Null; Copy-Item "$bench/src" $stage 
-Recurse; Copy-Item "$bench/Cargo.toml","$bench/Cargo.lock" $stage; python target/q2-warm-bench.py 
"$stage/src/bin/fg_quality.rs"; rg -n '"'previous|dispatch_motion_est' \""'$stage/src/bin/fg_quality.rs"; 
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; $env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process 
-Name flowscale -ErrorAction SilentlyContinue; cargo build --manifest-path \""'$stage/Cargo.toml" --release --bin 
fg_quality --offline *> target/q2-bench-build.log; $result=$LASTEXITCODE; Get-Content target/q2-bench-build.log -Tail 
20; exit $result' in D:\flowscale
 succeeded in 706ms:
1582:    coarse_motion_srv: ID3D11ShaderResourceView,
1583:    coarse_motion_uav: ID3D11UnorderedAccessView,
1587:    raw_occlusion_tex: ID3D11Texture2D,
1588:    raw_occlusion_srv: ID3D11ShaderResourceView,
1589:    raw_occlusion_uav: ID3D11UnorderedAccessView,
1591:    raw_motion_tex: ID3D11Texture2D,
1592:    raw_motion_srv: ID3D11ShaderResourceView,
1593:    raw_motion_uav: ID3D11UnorderedAccessView,
1594:    pub occlusion_tex: ID3D11Texture2D,
1595:    pub occlusion_srv: ID3D11ShaderResourceView,
1596:    pub occlusion_uav: ID3D11UnorderedAccessView,
1597:    pub motion_tex: ID3D11Texture2D,
1598:    pub motion_srv: ID3D11ShaderResourceView,
1599:    pub motion_uav: ID3D11UnorderedAccessView,
1633:        let (_coarse_motion_tex, coarse_motion_srv, coarse_motion_uav) =
1639:        let (raw_motion_tex, raw_motion_srv, raw_motion_uav) =
1641:        let (raw_occlusion_tex, raw_occlusion_srv, raw_occlusion_uav) =
1643:        let (motion_tex, motion_srv, motion_uav) =
1645:        let (occlusion_tex, occlusion_srv, occlusion_uav) =
1653:        // Default occlusion confidence to 1.0 so callers/tests populating `motion_tex` directly still 
interpolate cleanly.
1657:                &occlusion_tex,
1665:                &raw_occlusion_tex,
1702:            coarse_motion_srv,
1703:            coarse_motion_uav,
1706:            raw_occlusion_tex,
1707:            raw_occlusion_srv,
1708:            raw_occlusion_uav,
1709:            raw_motion_tex,
1710:            raw_motion_srv,
1711:            raw_motion_uav,
1712:            occlusion_tex,
1713:            occlusion_srv,
1714:            occlusion_uav,
1715:            motion_tex,
1716:            motion_srv,
1717:            motion_uav,
1906:            // Pass 0: Coarse pyramid level into `coarse_motion_uav` for large shifts (> 8 px).
1924:                let coarse_uavs = [None, None, Some(self.coarse_motion_uav.clone())];
1936:        // outputs `raw_motion_uav` + `raw_occlusion_uav`, then `cs_motion_smooth`
1937:        // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
1957:                        Some(self.coarse_motion_srv.clone())
1964:                Some(self.raw_motion_uav.clone()),
1965:                Some(self.raw_occlusion_uav.clone()),
1999:                    Some(self.raw_motion_srv.clone()),
2000:                    Some(self.raw_occlusion_srv.clone()),
2005:            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
2076:                    Some(self.motion_srv.clone()),
2077:                    Some(self.occlusion_srv.clone()),
2338:        unsafe { pipeline.motion_tex.GetDesc(&mut desc) };
2352:                ctx.context.CopyResource(&staging, &pipeline.motion_tex);
2405:                &pipeline.motion_tex, 0, None, motion.as_ptr().cast(), pipeline.flow_width * 8, 0,
2412:            let (hud_pixel, occlusion_pixel) = unsafe {
2421:            assert!((occlusion_pixel as i32 - 191).abs() <= 1, "continuous occlusion fallback at threshold 
{threshold}: {occlusion_pixel}");
2438:            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, zero_motion.as_ptr().cast(), 
pipeline.flow_width * 8, 0);
2439:            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, None, zero_conf.as_ptr().cast(), 
pipeline.flow_width * 4, 0);
2462:            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, split_motion.as_ptr().cast(), 
pipeline.flow_width * 8, 0);
2830:        unsafe { pipeline.motion_tex.GetDesc(&mut mv_desc) };
2839:            ctx.context.CopyResource(&mv_staging, &pipeline.motion_tex);
2909:                ctx.context.CopyResource(&mv_staging, &pipeline.motion_tex);
2937:                ctx.context.CopyResource(&mv_staging, &pipeline.motion_tex);
3185:    fn motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion() {
3243:                &pipeline.raw_motion_tex,
3251:                &pipeline.raw_occlusion_tex,
3262:        unsafe { pipeline.motion_tex.GetDesc(&mut mv_desc) };
3271:            ctx.context.CopyResource(&mv_staging, &pipeline.motion_tex);
3283:        // Now force a broken MV + low occlusion over the disoccluded white box (80..96) and verify
3295:                &pipeline.motion_tex,
3303:                &pipeline.occlusion_tex,
3335:            "expected broken-MV disocclusion at alpha=0.75 to recover nearestReal (curr=255), got {center_75}"
231:Nodes (15): balanced_1080p_motion_interp_timing(), ComputePipeline, d3d11_context_and_compute_pipeline_smoke(), 
D3d11Capabilities, D3d11Context, gpu_timestamp_profiler_3_frame_ring_is_non_blocking(), GpuTimerRing, GpuTimingSample 
(+7 more)
2:cbuffer MotionParams : register(b0)
12:Texture2D<float4> PrevFrame : register(t0);
13:Texture2D<float4> CurrFrame : register(t1);
14:Texture2D<float4> CoarseMotion : register(t2);
15:Texture2D<float2> LumaPair : register(t3);
17:RWTexture2D<float2> MotionVectors : register(u0);
18:RWTexture2D<float> OcclusionMask : register(u1);
19:RWTexture2D<float4> CoarseOutput : register(u2);
110:    float sad = 0.0f;
113:        sad += abs(ref.row0.x - CurrentAtCoarse(c + int2(-step, -step)));
114:        sad += abs(ref.row0.y - CurrentAtCoarse(c + int2(0, -step)));
115:        sad += abs(ref.row0.z - CurrentAtCoarse(c + int2(step, -step)));
116:        sad += abs(ref.row0.w - CurrentAtCoarse(c + int2(-step, 0)));
117:        sad += abs(ref.row1.x - CurrentAtCoarse(c));
118:        sad += abs(ref.row1.y - CurrentAtCoarse(c + int2(step, 0)));
119:        sad += abs(ref.row1.z - CurrentAtCoarse(c + int2(-step, step)));
120:        sad += abs(ref.row1.w - CurrentAtCoarse(c + int2(0, step)));
121:        sad += abs(ref.r22 - CurrentAtCoarse(c + int2(step, step)));
125:        sad += abs(ref.row0.x - CurrentAtFine(c + int2(-step, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
126:        sad += abs(ref.row0.y - CurrentAtFine(c + int2(0, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
127:        sad += abs(ref.row0.z - CurrentAtFine(c + int2(step, -step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
128:        sad += abs(ref.row0.w - CurrentAtFine(c + int2(-step, 0), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
129:        sad += abs(ref.row1.x - CurrentAtFine(c, cached, tileMin, tileWidth, tileHeight, tileCovered));
130:        sad += abs(ref.row1.y - CurrentAtFine(c + int2(step, 0), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
131:        sad += abs(ref.row1.z - CurrentAtFine(c + int2(-step, step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
132:        sad += abs(ref.row1.w - CurrentAtFine(c + int2(0, step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
133:        sad += abs(ref.r22 - CurrentAtFine(c + int2(step, step), cached, tileMin, tileWidth, tileHeight, 
tileCovered));
135:    return sad;
140:    float sad,
142:    inout float sad0,
144:    inout float sad1)
148:    if (sad < sad0 || (sad == sad0 && dot(offset, offset) < dot(cand0, cand0)))
153:            sad1 = sad0;
156:        sad0 = sad;
160:        if (sad < sad1 || (sad == sad1 && dot(offset, offset) < dot(cand1, cand1)))
163:            sad1 = sad;
168:float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
170:    float sad = 0.0f;
179:            sad += abs(prevTaps[(y + 1) * 3 + x + 1] - LumaPair.Load(int3(q, 0)).y);
183:        if (y < 1 && sad > bestSad) return 1e30f;
185:    return validTaps >= 4 ? sad * (9.0f / float(validTaps)) : 1e30f;
272:                float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
273:                if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideBest, wideBest)))
275:                    wideBestSad = sad;
290:                float sad = WideCosts[other];
292:                int bestDistance = dot(wideBest, wideBest);
294:                if (sad < wideBestSad || (sad == wideBestSad
295:                    && (distance < bestDistance || (distance == bestDistance && earlier))))
297:                    wideBestSad = sad;
310:                        float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
311:                        if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideRefined, 
wideRefined)))
313:                            wideBestSad = sad;
330:        float bestCoarseSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, true, false, tileMin, 
tileWidth, tileHeight);
331:        int2 bestOffset = int2(0, 0);
336:                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, 
tileWidth, tileHeight);
337:                if (sad < bestCoarseSad) { bestCoarseSad = sad; bestOffset = offset; }
339:        int2 coarseBest = bestOffset;
340:        float bestSubSad = bestCoarseSad;
344:                int2 offset = bestOffset + int2(dx, dy) * 2;
345:                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, 
tileWidth, tileHeight);
346:                if (sad < bestSubSad) { bestSubSad = sad; coarseBest = offset; }
355:        float bestFineSad = 1e30f;
368:            float sad0 = zeroSad;
370:            float sad1 = 1e30f;
378:                    float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight, true);
379:                    PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
400:                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, 
tileMin, tileWidth, tileHeight);
401:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
416:                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, 
tileMin, tileWidth, tileHeight);
417:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
425:                float sadBeforeNeighbor = sad0;
435:                        float sad = CoarseSad(ref, center, nCoarse, blockRadius, patchStep, false, cached, 
tileMin, tileWidth, tileHeight);
436:                        PushCandidate(nCoarse, sad, cand0, sad0, cand1, sad1);
437:                        if (sad < nBestSad)
439:                            nBestSad = sad;
445:                        float sad = CoarseSad(ref, center, nWide, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
446:                        PushCandidate(nWide, sad, cand0, sad0, cand1, sad1);
447:                        if (sad < nBestSad)
449:                            nBestSad = sad;
454:                if (nBestSad < sadBeforeNeighbor)
461:                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, 
tileMin, tileWidth, tileHeight);
462:                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
475:                    float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight);
476:                    if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
478:                        bestFineSad = sad;
483:            if (radius > 5 && sad1 < sad0 * 1.15f + 0.05f)
492:                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
493:                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, 
fineOffset)))
495:                            bestFineSad = sad;
518:                        if (all(abs(offset - cand0) <= 1) || (radius > 5 && sad1 < sad0 * 1.15f + 0.05f && 
all(abs(offset - cand1) <= 1))) continue;
519:                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
520:                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset,offset) < 
dot(fineOffset,fineOffset)))
522:                            bestFineSad = sad;
549:        float consensusSad = bestFineSad;
580:            bool tieBreakConsensus = (bestFineSad > 0.005f && agreeCount >= 2 && nSad <= bestFineSad * 1.03f + 
0.02f && nSad <= consensusSad);
588:        bestFineSad = consensusSad;
590:        float centerSubSad = bestFineSad;
603:        float sadConf = 1.0f - smoothstep(0.10f, 0.35f, normSad);
605:        OcclusionMask[tid.xy] = sadConf;
611:void main(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)

 exited 101 in 1231ms:
132:                let mut previous = a.clone();
133:                scene.render(9.0, f64::from(speed), &mut previous);
138:                pipe.dispatch_motion_est(&ctx, &up(&previous), &sa, W, H, radius).unwrap();
139:                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
176:            let mut previous = a.clone();
177:            scene.render(f - 1.0, speed, &mut previous);
187:            let (sp, sa, sb) = (up(&previous), up(&a), up(&b));
194:                pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, radius).unwrap();
195:                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
222:        let mut previous = a.clone();
223:        scene.render_hud_slight(f - 1.0, 3.0, &mut previous);
233:        let (sp, sa, sb) = (up(&previous), up(&a), up(&b));
240:            pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, radius).unwrap();
241:            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
error: current package believes it's in a workspace when it's not:
current:   D:\flowscale\target\q2-bench\Cargo.toml
workspace: D:\flowscale\Cargo.toml

this may be fixable by adding `target\q2-bench` to the `workspace.members` array of the manifest located at: 
D:\flowscale\Cargo.toml
Alternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty 
`[workspace]` table to the package's manifest.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Add-Content target/q2-bench/Cargo.toml "`n[workspace]"; 
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; $env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process 
-Name flowscale -ErrorAction SilentlyContinue; cargo build --manifest-path target/q2-bench/Cargo.toml --release --bin 
fg_quality --offline *> target/q2-bench-build.log; if ("'$LASTEXITCODE) { Get-Content target/q2-bench-build.log -Tail 
35; exit $LASTEXITCODE }; & target/release/fg_quality.exe > target/q2-warm-quality.log; if ($LASTEXITCODE) { exit 
$LASTEXITCODE }; $env:MV_CHECK='"'1'; & target/release/fg_quality.exe > target/q2-warm-mv.log; exit "'$LASTEXITCODE' 
in D:\flowscale
codex
The opening GPU medians were 1.674/1.672 ms for Balanced and 0.610/0.607 ms for Low. The sandbox blocked edits to the 
external bench, so I’m running its staged copy against the live GPU crate and will include the bench edit in the diff.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$h=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; 
$h[0..23]; $h[47..108]; $h[349..426]; $h[464..614]; Get-Content crates/flowscale-gpu/shaders/motion_smooth.hlsl' in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content target/q2-bench-build.log -Tail 15; Get-ChildItem 
target/q2-*-quality.log,target/q2-*-mv.log | Select Name,Length; rg -n 'scene|Scene|cut' 
crates/flowscale-gpu/shaders/frame_interp.hlsl; where.exe fxc; Get-ChildItem 'C:/Program Files (x86)/Windows 
Kits/10/bin' -Recurse -Filter fxc.exe | Select -First 3 -Expand FullName" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p=Get-Content crates/flowscale-gpu/src/lib.rs; $p[1540..1608]; 
$p[1858..2020]; $p[1310..1356]; $p[2960..3006]' in D:\flowscale
 succeeded in 626ms:
// Clean-room multi-scale coarse-to-fine optical flow with occlusion confidence (cs_5_0).
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;     // 0 = coarse pyramid pass, 1 = fine refinement + occlusion
    uint CoarseStride; // pixel stride for coarse pass
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float4> CoarseMotion : register(t2);
Texture2D<float2> LumaPair : register(t3);
SamplerState LinearClamp : register(s0);
RWTexture2D<float2> MotionVectors : register(u0);
RWTexture2D<float> OcclusionMask : register(u1);
RWTexture2D<float4> CoarseOutput : register(u2);

#define MAX_SEARCH_RADIUS 16
#define MAX_BLOCK_RADIUS 2
#define CACHE_MAX_DIM 96
#define FLOW_GROUP_SIZE 8
    if (isCoarse)
    {
        float2 uv = (float2(position) + 1.0f) / float2(FrameSize);
        value = LumaPair.SampleLevel(LinearClamp, saturate(uv), 0).x; // precomputed 1/4-res luma
    }
    else
    {
        position = clamp(position, int2(0, 0), int2(FrameSize) - 1);
        value = Luma(PrevFrame.Load(int3(position, 0)).rgb);
    }
    return value;
}

float CurrentAtFine(int2 position, bool cached, int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered)
{
    float value = 0.0f;
    bool hit = false;
    if (cached)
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
                int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                int2 coarseSeed = int2(round(coarseMv.xy));
                int2 wideSeed = int2(round(coarseMv.zw));
                int farGate = max(0, searchRad - 2);

                if (any(abs(coarseSeed) > farGate))
                {
                    for (int sy = -1; sy <= 1; ++sy)
                    {
                        for (int sx = -1; sx <= 1; ++sx)
                        {
                            int2 offset = coarseSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }

                if (any(abs(wideSeed) > farGate))
                {
                    bool sameAsCoarse = all(wideSeed == coarseSeed) && any(abs(coarseSeed) > farGate);
                    for (int sy = -2; sy <= 2; ++sy)
                    {
                        for (int sx = -2; sx <= 2; ++sx)
                        {
                            if (sameAsCoarse && abs(sx) <= 1 && abs(sy) <= 1)
                                continue;
                            int2 offset = wideSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }

                // Probe 4 cardinal neighbor CoarseMotion cells to recover from isolated superblock outliers.
                int2 nBestSeed = int2(0, 0);
                float nBestSad = 1e30f;
                float sadBeforeNeighbor = sad0;
                const int2 nDirs[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                [unroll] for (int ni = 0; ni < 4; ++ni)
                }
            }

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
        }

        GroupIntMv[groupThreadId.y][groupThreadId.x] = fineOffset;
        GroupMemoryBarrierWithGroupSync();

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
    Estimate(tid, groupId, groupThreadId, PassMode);
}

// Spatial 3x3 outlier suppression & coherence filtering for optical flow (cs_5_0).
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;
    uint CoarseStride;
};

Texture2D<float2> RawMotion : register(t0);
Texture2D<float> RawOcclusion : register(t1);
Texture2D<float4> PrevFrame : register(t2);
Texture2D<float4> CurrFrame : register(t3);
RWTexture2D<float2> OutMotion : register(u0);
RWTexture2D<float> OutOcclusion : register(u1);
SamplerState LinearClamp : register(s0);

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

float ForwardSad5(float2 uv, float2 mvPx, float2 invFrame)
{
    float2 uvCurr = uv + mvPx * invFrame;
    const float2 taps[5] = {
        float2(0.0f, 0.0f),
        float2(-2.0f, 0.0f),
        float2(2.0f, 0.0f),
        float2(0.0f, -2.0f),
        float2(0.0f, 2.0f)
    };
    float sad = 0.0f;
    [unroll] for (int i = 0; i < 5; ++i)
    {
        float2 d = taps[i] * invFrame;
        float lp = Luma(PrevFrame.SampleLevel(LinearClamp, saturate(uv + d), 0).rgb);
        float lc = Luma(CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + d), 0).rgb);
        sad += abs(lp - lc);
    }
    return sad;
}

bool PatchAgrees(float2 uv, float2 motion, float2 texel)
{
    float2 q = uv + motion * texel;
    if (any(q < 2.5f * texel) || any(q > 1.0f - 2.5f * texel))
        return false;
    const float2 taps[4] = { float2(-2,0), float2(2,0), float2(0,-2), float2(0,2) };
    float p0 = Luma(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb);
    float q0 = Luma(CurrFrame.SampleLevel(LinearClamp, q, 0).rgb);
    float dotPQ = 0.0f, dotPP = 0.0f, dotQQ = 0.0f;
    [unroll] for (int i = 0; i < 4; ++i)
    {
        float p = Luma(PrevFrame.SampleLevel(LinearClamp, uv + taps[i] * texel, 0).rgb) - p0;
        float c = Luma(CurrFrame.SampleLevel(LinearClamp, q + taps[i] * texel, 0).rgb) - q0;
        dotPQ += p * c;
        dotPP += p * p;
        dotQQ += c * c;
    }
    return dotPP > 0.00005f && dotQQ > 0.00005f && dotPQ > 0.0f
        && dotPQ * dotPQ > 0.90f * dotPP * dotQQ
        && max(dotPP, dotQQ) <= 9.0f * min(dotPP, dotQQ);
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (tid.x >= FlowSize.x || tid.y >= FlowSize.y)
        return;

    float2 mvs[9];
    bool valid[9];
    int validCount = 0;
    [unroll] for (int dy = -1; dy <= 1; ++dy)
    {
        [unroll] for (int dx = -1; dx <= 1; ++dx)
        {
            int idx = (dy + 1) * 3 + (dx + 1);
            int2 p = int2(tid.xy) + int2(dx, dy);
            bool inBounds = (p.x >= 0 && p.y >= 0 && p.x < (int)FlowSize.x && p.y < (int)FlowSize.y);
            valid[idx] = inBounds;
            mvs[idx] = inBounds ? RawMotion.Load(int3(p, 0)) : float2(0.0f, 0.0f);
            validCount += inBounds ? 1 : 0;
        }
    }

    float2 centerMv = mvs[4];
    int centerSupport = 0;
    [unroll] for (int j = 0; j < 9; ++j)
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

 succeeded in 598ms:
            let motion_ms = read_pair(&s.motion_start, &s.motion_end, s.motion_recorded);
            let interp_ms = read_pair(&s.interp_start, &s.interp_end, s.interp_recorded);
            let upscale_ms = read_pair(&s.upscale_start, &s.upscale_end, s.upscale_recorded);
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
    cs_motion_luma: ID3D11ComputeShader,
    cs_motion_smooth: ID3D11ComputeShader,
    cs_frame_interp: ID3D11ComputeShader,
    projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
    /// False after a radius<5 (low-end, no pyramid) motion search: its vectors are too short for
    /// midpoint projection to pay for its cost on the budget rung.
    projection_motion: AtomicBool,
    cs_sdr_to_scrgb: ID3D11ComputeShader,
    upscale_cb: ID3D11Buffer,
    motion_cb: ID3D11Buffer,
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
    pub motion_uav: ID3D11UnorderedAccessView,
    pub flow_width: u32,
    pub flow_height: u32,
    timer_ring: Mutex<GpuTimerRing>,
    /// `FLOWSCALE_EMULATE_IGPU`: repeat factor for motion/interpolation dispatches (1 = off).
    emulate_repeat: u32,
}

/// Parses `FLOWSCALE_EMULATE_IGPU`: unset = 1 (off), a factor >= 2 is used as-is, any other
/// set value means 10x (Iris Xe vs RTX 4060 is ~1/9 compute, ~1/4 bandwidth).
fn emulate_igpu_repeat(value: Option<&str>) -> u32 {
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

        {
            let mut ring = self.timer_ring.lock().unwrap();
            let active = ring.ensure_active(&ctx.context);
            let write_idx = ring.write_idx;
            let slot = &mut ring.slots[write_idx];
            if active { slot.motion_recorded = true;
            unsafe { ctx.context.End(&slot.motion_start) }; }
        }

        let use_pyramid = clamped_radius >= 5;
        self.projection_motion.store(use_pyramid, Ordering::Relaxed);
        if use_pyramid {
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
            let coarse_params = MotionParams {
                frame_size: [w, h],
                flow_size: [self.coarse_width, self.coarse_height],
                search_radius: clamped_radius,
                block_radius: 2,
                pass_mode: 0,
                coarse_stride,
            };
            ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
            unsafe {
                ctx.context.CSSetShader(&self.cs_motion_est_coarse, None);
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
                self.dispatch_fg(ctx, self.coarse_width.div_ceil(8), self.coarse_height.div_ceil(8));
                let null_uavs = [None, None, None];
                ctx.context
                    .CSSetUnorderedAccessViews(0, 3, Some(null_uavs.as_ptr()), None);
            }
        }

        // Pass 1 (pyramid fine) or Pass 2 (single-pass fine):
        // outputs `raw_motion_uav` + `raw_occlusion_uav`, then `cs_motion_smooth`
        // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
        let fine_params = MotionParams {
            frame_size: [w, h],
            flow_size: [self.flow_width, self.flow_height],
            search_radius: clamped_radius,
            block_radius: 2,
            pass_mode: if use_pyramid { 1 } else { 2 },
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
                    if use_pyramid {
                        Some(self.coarse_motion_srv.clone())
                    } else {
                        None
                    },
                ]),
            );
            let raw_uavs = [
                Some(self.raw_motion_uav.clone()),
                Some(self.raw_occlusion_uav.clone()),
            ];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(raw_uavs.as_ptr()), None);
            ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));

            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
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
            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
            ctx.context
                .CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));

            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // Mirrors the shader's input/output dispatch parameters.
    pub samples: usize,
}

/// Times motion + interpolation + upscale copy at `w`x`h` on a synthetic 48x4 px pan, `frames`
/// times (the first 8 warm up). Waits ~2 frames of measured work between submits so the
/// non-blocking timestamp ring completes even on slow iGPUs, but never idles long enough for
/// the GPU to drop clocks (a game keeps it busy; idle gaps inflate the timings).
pub fn measure_fg_stages(ctx: &D3d11Context, w: u32, h: u32, flow_scale_pct: i32, search_radius: i32, frames: usize)
    -> Result<FgStageTiming, GpuError> {
    let pipeline = ComputePipeline::new_with_flow_scale(ctx, w, h, flow_scale_pct)?;
    let (prev_tex, prev, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
    let (curr_tex, curr, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
    let (_, interp, interp_uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
    let (_, _, out) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
    let pattern = |x: u32, y: u32| {
        let n = (x / 12).wrapping_mul(2654435761) ^ (y / 12).wrapping_mul(2246822519);
        0xff00_0000 | (n & 0x00ff_ffff)
    };
    let pixels: Vec<u32> = (0..w * h).map(|i| pattern(i % w, i / w)).collect();
    let shifted: Vec<u32> = (0..w * h).map(|i| pattern((i % w).wrapping_sub(48), (i / w).wrapping_sub(4))).collect();
    unsafe {
        ctx.context.UpdateSubresource(&prev_tex, 0, None, pixels.as_ptr().cast(), w * 4, 0);
        ctx.context.UpdateSubresource(&curr_tex, 0, None, shifted.as_ptr().cast(), w * 4, 0);
    }
    let mut timings: Vec<FgStageTiming> = Vec::new();
    let (mut last_generation, mut wait_ms) = (0, 4.0f32);
    for frame in 0..frames {
        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
        pipeline.dispatch_frame_interp_ex(ctx, &prev, &curr, &interp_uav, w, h, 0.5, 0.2)?;
        pipeline.dispatch_upscale(ctx, ScalingType::Nearest, &interp, &out, w, h, w, h, 0)?;
        unsafe { ctx.context.Flush() };
        std::thread::sleep(std::time::Duration::from_secs_f32(wait_ms / 1000.0));
        if let Some(GpuTimingSample { generation, motion_ms: Some(m), interpolation_ms: Some(i), upscale_ms, .. }) =
            pipeline.last_gpu_timing_sample().filter(|s| s.generation > last_generation)
        {
            last_generation = generation;
            wait_ms = (2.0 * (m + i + upscale_ms.unwrap_or(0.0))).clamp(4.0, 500.0);
            if frame >= 8 {
                timings.push(FgStageTiming { motion_ms: m, interpolation_ms: i, upscale_ms: upscale_ms.unwrap_or(0.0), 
samples: 0 });
            }
        }
    }
    if timings.len() < frames.saturating_sub(8) / 2 {
        return Err(GpuError::D3d11(format!("only {} GPU timestamp samples completed", timings.len())));
    }
    timings.sort_by(|a, b| (a.motion_ms + a.interpolation_ms).total_cmp(&(b.motion_ms + b.interpolation_ms)));
    Ok(FgStageTiming { samples: timings.len(), ..timings[timings.len() / 2] })
                ctx.context.Unmap(&img_staging, 0);
            }
            let psnr = 10.0 * (255.0f64.powi(2) / (se / 4096.0).max(1e-6)).log10();
            eprintln!("shift ({shift_x}, {shift_y}): {good}/64 good vectors, {psnr:.2} dB");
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

 succeeded in 913ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

339:    // moving scenery. Pin a pixel when its 3x3 neighbourhood holds stationary high-contrast
380:    // Translucent HUD pixels show moving scenery through the overlay: the crossfade keeps it on the
INFO: Could not find files for the given pattern(s).
Name                Length
----                ------
q2-cold-quality.log      0
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\arm64\fxc.exe
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x86\fxc.exe


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content C:/Users/garvana/.codex/memories/rollout_summaries/2
026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md | Select-String 
'stage2_dark_pill|IGPU|motion_est' | Select -First 5" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-bench-build.log -Tail 15; Get-ChildItem 
target/q2-*-quality.log,target/q2-*-mv.log | Select Name,Length; Get-Content target/q2-cold-quality.log -Tail 10; 
Get-Content target/q2-cold-mv.log -Tail 5' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'scene.?cut|cut.?scene|global.?cut' 
crates/flowscale-gpu crates/flowscale-core/src/lib.rs; rg -n 'struct MotionParams|AtomicBool|fn push|struct 
FrameTimeline|prev_frame|prev_srv' crates/flowscale-gpu/src/lib.rs crates/flowscale-core/src/lib.rs | Select -Last 35; 
"'$h=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; $h[186..239]; $h[613..($h.Length-1)]; $r=Get-Content 
crates/flowscale-core/src/lib.rs; $r[2870..2913]' in D:\flowscale
 succeeded in 638ms:

- Started `cargo check --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`; the streamed command 
did not expose their individual final status, but later strict workspace Clippy passed. Workspace tests were run later 
and had one failure: `stage2_dark_pill_midpoint`.
- Made a focused `motion_est.hlsl` optimization: cache the full SAD tile row and skip redundant in-bounds checks for 
local candidate taps covered by the group tile. Verified exact motion vectors and confidence outputs against the 
preserved shader in **576 GPU comparisons** spanning odd/even sizes, flow scales, search radii, textured and 
translucent fixtures, shifts and edge tiles.
- Strict Clippy passed, the workspace release build passed, Graphify refreshed, and the packaged executable/runtime 
hashes matched the manifest. The workspace test suite did **not** pass: one failure in `stage2_dark_pill_midpoint`. 
Software Vulkan endpoint/translation/cut regression passed (CPU midpoint MAE 0.000 vs simple-blend MAE 54.901).
- Relevant persistent regressions are 
`crates/flowscale-gpu/src/stage2_tests.rs::stage2_translation_range_and_grid_phases`, `stage2_dark_pill_midpoint`, 
`stage2_all_group_phases_have_no_coherent_motion_bands`, `stage2_replay_recorded_pans`, and 
`crates/flowscale-capture/src/lib.rs::empty_queue_wait_preserves_capture_failure_wake`.
- Latest inherited translation result: `flowscale-hub/.stage2_gpu_release.log`; passed 1008 translation cases, but its 
suite had a failing `stage2_dark_pill_midpoint`.


 exited 1 in 775ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name                Length
----                ------
q2-cold-quality.log      0
Get-Content: 
Line |
   2 |  … -cold-quality.log -Tail 10; Get-Content target/q2-cold-mv.log -Tail 5
     |                                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\target\q2-cold-mv.log' because it does not exist.


 succeeded in 972ms:
crates/flowscale-gpu\src\stage2_tests.rs:286:fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
crates/flowscale-gpu\src\stage2_tests.rs:331:    assert!(samples[3]-samples[1]<=8,"scene-cut fallback jumps at alpha 
0.5: {samples:?}");
crates/flowscale-gpu/src/lib.rs:1922:                    Some(&[Some(prev_srv.clone()), Some(curr_srv.clone()), None, 
Some(self.luma_srv.clone())]),
crates/flowscale-gpu/src/lib.rs:1954:                    Some(prev_srv.clone()),
crates/flowscale-gpu/src/lib.rs:1978:        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
crates/flowscale-gpu/src/lib.rs:1989:        prev_srv: &ID3D11ShaderResourceView,
crates/flowscale-gpu/src/lib.rs:2001:                    Some(prev_srv.clone()),
crates/flowscale-gpu/src/lib.rs:2025:        prev_srv: &ID3D11ShaderResourceView,
crates/flowscale-gpu/src/lib.rs:2032:        self.dispatch_frame_interp_ex(ctx, prev_srv, curr_srv, out_uav, w, h, 
alpha, 0.0)
crates/flowscale-gpu/src/lib.rs:2039:        prev_srv: &ID3D11ShaderResourceView,
crates/flowscale-gpu/src/lib.rs:2074:                    Some(prev_srv.clone()),
crates/flowscale-gpu/src/lib.rs:3009:        let (_prev_tex, prev_srv, _) = ctx
crates/flowscale-gpu/src/lib.rs:3024:                .dispatch_motion_est(&ctx, &prev_srv, &curr_srv, 128, 128, 8)
crates/flowscale-gpu/src/lib.rs:3027:                .dispatch_frame_interp_ex(&ctx, &prev_srv, &curr_srv, 
&interp_uav, 128, 128, 0.5, 0.15)
crates/flowscale-core/src/lib.rs:6:use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
crates/flowscale-core/src/lib.rs:319:    stop_flag: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:320:    finished: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:594:        let stop_flag = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:596:        let finished = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:1077:    finished: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:1496:    stop_flag: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:1497:    finished: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:1611:    has_latest: AtomicBool,
crates/flowscale-core/src/lib.rs:1629:            has_latest: AtomicBool::new(false),
crates/flowscale-core/src/lib.rs:1654:    stop: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:1655:    paused: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:1667:        let stop = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:1668:        let paused = Arc::new(AtomicBool::new(true));
crates/flowscale-core/src/lib.rs:2100:    stop_flag: &AtomicBool,
crates/flowscale-core/src/lib.rs:3311:        let finished = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:3342:        let finished = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:3360:            Arc::new(AtomicBool::new(false)),
crates/flowscale-core/src/lib.rs:3966:            stopped: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:4016:        let stopped = Arc::new(AtomicBool::new(false));
crates/flowscale-core/src/lib.rs:4224:        use std::sync::atomic::{AtomicBool, AtomicU32};
crates/flowscale-core/src/lib.rs:4230:            unavailable: Arc<AtomicBool>,
crates/flowscale-core/src/lib.rs:4270:        let unavailable = Arc::new(AtomicBool::new(true));

void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode)
{
    int radius = clamp(SearchRadius, 1, MAX_SEARCH_RADIUS);
    int blockRadius = clamp((int)BlockRadius, 1, MAX_BLOCK_RADIUS);
    uint blockWidth = (uint)(blockRadius * 2 + 1);
    uint lane = groupThreadId.y * FLOW_GROUP_SIZE + groupThreadId.x;
    bool valid = tid.x < FlowSize.x && tid.y < FlowSize.y;

    bool isCoarse = (mode == 0u);
    bool usePyramidSeed = (mode == 1u);
    int stride = isCoarse ? max(1, (int)CoarseStride) : 1;
    int patchStep = isCoarse ? max(1, stride >> 1) : 1;
    int searchRad = (mode == 1u) ? min(radius, 8) : radius;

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

    if (isCoarse)
    {
        // A four-by-four lane tile searches one wide seed. Split the exhaustive grid
        // across its lanes and preserve row-major ties when reducing their winners.
        uint2 local = groupThreadId.xy & 3u;
        uint2 seedThread = groupThreadId.xy - local;
        uint2 seedCell = firstFlow + seedThread;
        uint seedLane = seedThread.y * FLOW_GROUP_SIZE + seedThread.x;
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void coarse(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, 0u);
}
                };
            for step in &steps {
                if stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                pump_window_messages();
                let mid_state = watcher.snapshot();
                if mid_state.destroyed || !mid_state.focused || mid_state.minimized {
                    break;
                }
                let source_time = tracker.last_timestamp_sec().unwrap_or(0.0);
                if producer.has_fresh_frame() && pacer.now_sec()-source_time > dt*1.5 {
                    if let Some(trace) = output_trace.as_mut() {
                        trace.event("drop", pacer.now_sec(), format_args!(
                            "source={source_id} alpha={:.6} reason=SupersededExpiredSource", step.alpha,
                        ));
                    }
                    let mut t=reporter.telemetry.lock().unwrap(); t.dropped_outputs+=1; 
t.last_output_drop_reason="SupersededExpiredSource".into();
                    continue;
                }
                if let Some(sample) = pipeline.last_gpu_timing_sample() {
                    fg_work.observe(sample);
                }
                let needs_motion = step.is_interpolated && !motion_ready;
                let hint = fg_work.seconds_for(step.is_interpolated, needs_motion);
                let Some(ticket) = prepare_output(&sc,&pacer,&mut timeline,reporter,source_id,source_time,step.alpha,st
ep.output_dt_sec,hint,output_trace.as_mut()).map_err(|e|e.to_string())? else { continue; };
                let fg_start = output_trace.as_ref().map(|_| pacer.now_sec());
                if needs_motion {
                    pipeline.dispatch_motion_est(&ctx,prev,src,in_w,in_h,budget_search_radius(search_radius,budget.leve
l())).map_err(|e|e.to_string())?;
                    motion_ready=true;
                }
                let interp_start = output_trace.as_ref().map(|_| pacer.now_sec());
                let srv = if step.is_interpolated {
                    pipeline
                        .dispatch_frame_interp_ex(
                            &ctx,
                            prev,
                            src,
                            interp_uav,
                            in_w,
                            in_h,
                            step.alpha,
                            ui_threshold,
                        )

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'previous|prev_src|previous_src|prev_input|source_srvs|last_src|capture_discontinu' crates/flowscale-core/src/lib.rs | 
Select-Object -Last 55; rg -n 'struct MotionParams|CSSetShaderResources|compile.*shader' 
crates/flowscale-gpu/src/lib.rs | Select-Object -First 25; rg -n 'cut|occlusion|Occ' 
crates/flowscale-gpu/shaders/frame_interp.hlsl; Get-Content target/q2-bench/src/scene.rs -TotalCount 135" in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-bench-build.log -Tail 20; Get-ChildItem 
target/q2-*-quality.log,target/q2-*-mv.log | Select Name,Length; Get-Process fg_quality,cargo,rustc -ErrorAction 
SilentlyContinue | Select Name,CPU' in D:\flowscale
 exited 1 in 645ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name                Length
----                ------
q2-cold-quality.log      0
cargo                    1
fg_quality               1


 succeeded in 896ms:
1331:    let previous_expired = timeline.expired_slots;
1343:        if timeline.expired_slots > previous_expired { t.last_output_drop_reason = "ExpiredDeadline".into(); }
1353:            timeline.expired_slots - previous_expired,
2019:/// `previous`, so a few slots rotate instead of allocating a new RGBA16F texture per capture.
2234:    let mut previous: Option<(ID3D11ShaderResourceView, ID3D11Texture2D, bool)> = None;
2249:    let mut previous_source_id = 0i64;
2290:                    if let Some(tex) = invalidate_render_resources(&mut resources, &mut previous).and_then(|(_, 
tex, _)| scrgb_pool.reclaim(tex)) { producer.recycle_texture(tex); }
2407:                previous = None;
2437:                previous = None;
2553:                    previous = None;
2586:                previous = None;
2642:                    previous = None;
2656:            previous = None;
2663:            previous.as_ref().map(|(_, _, embedded)| *embedded),
2679:            previous = None;
2711:                if let Some(old_tex) = previous.take().and_then(|(_, tex, _)| scrgb_pool.reclaim(tex)) {
2745:                && previous
2750:                    "source={source_id} captured={captured_at:.9} previous={} superseded={superseded_count} 
depth={queue_depth} discontinuity={disc} gap={multi_frame_gap} eligible={generate}",
2751:                    if previous.is_some() { previous_source_id } else { 0 },
2770:            .or_else(|| previous.as_ref().map(|(srv, _, _)| srv))
2839:            let (prev, _, _) = previous.as_ref().unwrap();
2997:        if back_buffer_needs_frame || previous.is_none() {
3002:            previous_source_id = source_id;
3004:                previous.replace((srv, tex, cursor_embedded)).and_then(|(_, tex, _)| scrgb_pool.reclaim(tex))
3044:    if let Some(old_tex) = previous.take().and_then(|(_, tex, _)| scrgb_pool.reclaim(tex)) {
3527:        let previous = Some(srv);
3533:            assert_eq!(current.as_ref().or(previous.as_ref()), previous.as_ref());
3894:        let mut previous = None;
3898:                if let Some(last) = previous { assert!(ticket.deadline - last >= 1.0/144.0 - 1e-9); }
3900:                previous = Some(ticket.deadline);
779:            .CSSetShaderResources(0, Some(&[Some(overlay_srv.clone())]));
786:        gpu.context.CSSetShaderResources(0, Some(&[None]));
1374:struct MotionParams {
1731:            ctx.context.CSSetShaderResources(0, Some(&[Some(input.clone())]));
1734:            ctx.context.CSSetShaderResources(0, Some(&[None]));
1836:                .CSSetShaderResources(0, Some(&[Some(input_srv.clone())]));
1844:            ctx.context.CSSetShaderResources(0, Some(&[None]));
1900:                ctx.context.CSSetShaderResources(0, Some(&[Some(prev_srv.clone()), Some(curr_srv.clone())]));
1920:                ctx.context.CSSetShaderResources(
1951:            ctx.context.CSSetShaderResources(
1973:                .CSSetShaderResources(0, Some(&[None, None, None, None]));
1996:            ctx.context.CSSetShaderResources(
2013:                .CSSetShaderResources(0, Some(&[None, None, None, None]));
2071:            ctx.context.CSSetShaderResources(
2087:                ctx.context.CSSetShaderResources(4, Some(&[Some(srv.clone())]));
2095:                .CSSetShaderResources(0, Some(&[None, None, None, None, None]));
2197:    fn compiled_dxbc_shaders_have_valid_header() {
1:// Clean-room bidirectional motion-compensated frame interpolation with occlusion & static-UI protection (cs_5_0).
12:Texture2D<float> OcclusionMask : register(t3);
37:    float confidence = saturate(OcclusionMask.SampleLevel(LinearClamp, uv, 0));
107:    float residual = length(p - q) + 0.10f * (1.0f - OcclusionMask.Load(int3(cell, 0)));
140:    // Edge-preserving 4-tap bilateral MV + occlusion upsampling removes 8x8 block stepping without blurring 
motion edges.
153:    float occNearest = saturate(OcclusionMask.Load(int3(nearestFlow, 0)));
160:    float occ00 = saturate(OcclusionMask.Load(int3(p00, 0)));
161:    float occ10 = saturate(OcclusionMask.Load(int3(p10, 0)));
162:    float occ01 = saturate(OcclusionMask.Load(int3(p01, 0)));
163:    float occ11 = saturate(OcclusionMask.Load(int3(p11, 0)));
213:            occConf = max(occConf, saturate(OcclusionMask.Load(int3(advFlow, 0))));
238:                occConf = saturate(OcclusionMask.Load(int3(nc,0)));
286:                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
412:        // Do not advect a stationary colored feature through a disocclusion.
483:            // An agreeing warp or resolved disocclusion needs a persistent color boundary as corroboration.
//! Deterministic benchmark scene (BGRA u32): panning textured background, parallax foreground
//! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
//! text, crosshair. `render(f, speed)` at frame `f` (60 Hz units) with background `speed` px/frame;
//! integer motion at half frames when `speed` is even, so `render(f + 0.5)` is exact ground truth.

pub const W: u32 = 1920;
pub const H: u32 = 1080;
const TW: usize = 4096;
const TH: usize = 2048;

#[derive(Clone, Copy)]
pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }
pub const HUD_OPAQUE: Rect = Rect { x: 40, y: H - 130, w: 360, h: 90 };
pub const HUD_PANEL: Rect = Rect { x: W - 460, y: 40, w: 420, h: 160 };
pub const CROSSHAIR: Rect = Rect { x: W / 2 - 16, y: H / 2 - 16, w: 32, h: 32 };
pub const HUD_SLIGHT: Rect = Rect { x: 40, y: 40, w: 136, h: 38 };

fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

pub struct Scene { tex: Vec<u32>, pub layers: bool }

impl Scene {
    pub fn new() -> Self {
        let mut tex = vec![0u32; TW * TH];
        for y in 0..TH {
            for x in 0..TW {
                let c = hash(x as u32 / 24, y as u32 / 24);
                // Smooth value noise (bilinear over a 7 px lattice): game-like detail, no flat cells.
                let (gx, gy) = (x as u32 / 7, y as u32 / 7);
                let (fx, fy) = ((x % 7) as f32 / 7.0, (y % 7) as f32 / 7.0);
                let n = |a: u32, b: u32| (hash(a + 9999, b) & 0x3f) as f32;
                let top = n(gx, gy) * (1.0 - fx) + n(gx + 1, gy) * fx;
                let bot = n(gx, gy + 1) * (1.0 - fx) + n(gx + 1, gy + 1) * fx;
                let fine = (top * (1.0 - fy) + bot * fy) as u32;
                let grad = ((x as f32 * 0.003).sin() * 40.0 + 60.0) as u32;
                let line = if x % 96 < 2 || y % 72 < 2 { 90 } else { 0 };
                let ch = |s: u32| (((c >> s) & 0x7f) + grad / 2 + fine + line).min(255);
                tex[y * TW + x] = 0xff00_0000 | (ch(0) << 16) | (ch(8) << 8) | ch(16);
            }
        }
        Self { tex, layers: std::env::var_os("SCENE_PLAIN").is_none() }
    }

    /// Renders frame `f` with background pan `speed` px/frame (diagonal 4:1).
    pub fn render(&self, f: f64, speed: f64, out: &mut [u32]) {
        let bx = (speed * f).round() as i64;
        let by = (speed * f * 0.25).round() as i64;
        for y in 0..H as i64 {
            let ty = (y + by).rem_euclid(TH as i64) as usize;
            let row = &self.tex[ty * TW..ty * TW + TW];
            let orow = &mut out[y as usize * W as usize..(y as usize + 1) * W as usize];
            let start = bx.rem_euclid(TW as i64) as usize;
            let first = (TW - start).min(W as usize);
            orow[..first].copy_from_slice(&row[start..start + first]);
            if first < W as usize {
                orow[first..].copy_from_slice(&row[..W as usize - first]);
            }
        }
        if !self.layers {
            return;
        }
        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) warm-tinted texture with dark
        // edges; moving over the background they cover/uncover it (occlusion + disocclusion).
        let fx = (2.0 * speed * f).round() as i64;
        let period = 360i64;
        for y in 0..H as usize {
            for x in 0..W as usize {
                let wx = x as i64 + fx;
                let px = wx.rem_euclid(period);
                if px < 72 {
                    let t = self.tex[(y + 700) % TH * TW + (wx.rem_euclid(TW as i64) as usize + 1500) % TW];
                    let edge = px < 3 || px > 68;
                    out[y * W as usize + x] = if edge { 0xff10_1010 } else { 0xff00_0000 | (t & 0x00ff_ffff) | 
0x0060_0000 };
                }
            }
        }
        // HUD: opaque box with text bars.
        let text = |x: u32, y: u32| (x / 6 + (y / 10) * 7) % 5 != 0 && (x / 6) % 7 != 6 && (y % 20) < 12;
        fill(out, HUD_OPAQUE, |x, y, _| if text(x - HUD_OPAQUE.x, y - HUD_OPAQUE.y) && y > HUD_OPAQUE.y + 10 && y < 
HUD_OPAQUE.y + 80 && x > HUD_OPAQUE.x + 10 { 0xffe8_e8e8 } else { 0xff20_2028 });
        // Translucent panel: 50% navy over the moving scene, white text on top.
        fill(out, HUD_PANEL, |x, y, under| {
            if text(x - HUD_PANEL.x, y - HUD_PANEL.y) && y > HUD_PANEL.y + 14 && y < HUD_PANEL.y + 146 && x > 
HUD_PANEL.x + 14 && x < HUD_PANEL.x + HUD_PANEL.w - 14 {
                0xffff_ffff
            } else {
                let mix = |s: u32, n: u32| (((under >> s) & 0xff) + n) / 2;
                0xff00_0000 | (mix(16, 0x10) << 16) | (mix(8, 0x20) << 8) | mix(0, 0x50)
            }
        });
        // Crosshair.
        fill(out, CROSSHAIR, |x, y, under| {
            let (cx, cy) = (W / 2, H / 2);
            if (x.abs_diff(cx) < 2 && y.abs_diff(cy) > 4) || (y.abs_diff(cy) < 2 && x.abs_diff(cx) > 4) { 0xff40_ff40 
} else { under }
        });
    }

    /// Renders horizontal background pan (`speed` px/frame, subpixel-sampled for exact midpoint
    /// truth) with static thin anti-aliased white HUD text + 1px dark drop shadow (`HUD_SLIGHT`).
    pub fn render_hud_slight(&self, f: f64, speed: f64, out: &mut [u32]) {
        let bx = speed * f;
        let bx0 = bx.floor() as i64;
        let frac = (bx - bx0 as f64) as f32;
        for y in 0..H as usize {
            let row = &self.tex[(y % TH) * TW..(y % TH + 1) * TW];
            let orow = &mut out[y * W as usize..(y + 1) * W as usize];
            for x in 0..W as usize {
                let x0 = (x as i64 + bx0).rem_euclid(TW as i64) as usize;
                let p0 = row[x0];
                orow[x] = if frac == 0.0 {
                    p0
                } else {
                    let p1 = row[(x0 + 1) % TW];
                    let mix = |sh: u32| -> u32 {
                        let c0 = ((p0 >> sh) & 0xff) as f32;
                        let c1 = ((p1 >> sh) & 0xff) as f32;
                        ((c0 + (c1 - c0) * frac).round() as u32).min(255) << sh
                    };
                    0xff00_0000 | mix(0) | mix(8) | mix(16)
                };
            }
        }
        fill(out, HUD_SLIGHT, |x, y, under| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let fg = hud_slight_cov(px, py);
            let sh = hud_slight_cov(px - 1.0, py - 1.0);
            if fg <= 0.0 && sh <= 0.0 {
                return under;
            }
            let comp = |s: u32| -> u32 {
                let bg = ((under >> s) & 0xff) as f32 * (1.0 - 0.85 * sh);
                let c = bg * (1.0 - fg) + 255.0 * fg;

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$r=Get-Content crates/flowscale-core/src/lib.rs; 
$r[2650..2750]; $r[2988..3012]; $g=Get-Content crates/flowscale-gpu/src/lib.rs; $g[1365..1392]; $g[1620..1653]; rg -n 
'"'occlu|cut' crates/flowscale-gpu/src/stage2_tests.rs | Select-Object -First 15" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-bench-build.log -Tail 15; Get-ChildItem 
target/q2-*-quality.log,target/q2-*-mv.log | Select Name,Length; Get-Process fg_quality,cargo,rustc,fxc -ErrorAction 
SilentlyContinue | Format-Table Name,Id,CPU' in D:\flowscale
 exited 1 in 683ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name                Length
----                ------
q2-cold-quality.log      0


Name          Id    CPU
----          --    ---
cargo      23436   0.30
fg_quality 27928 317.81
fxc         8152  69.73


 succeeded in 946ms:
        if frame.is_none() {
            unsafe { ctx.device.GetDeviceRemovedReason() }
                .map_err(|error| GpuError::DeviceLost(error.to_string()).to_string())?;
        }
        if disc {
            previous = None;
            tracker.break_capture_sequence();
            profiler.break_sequence();
            timeline.reset();
        }
        let source_embedded = source_has_embedded_cursor(
            fresh_capture(frame.as_ref()).map(|_| cursor_embedded),
            previous.as_ref().map(|(_, _, embedded)| *embedded),
        );
        if producer.api() == CaptureApi::Dxgi && native_pointer_may_duplicate(source_embedded) {
            if let Some(tex) = frame.and_then(|f| f.texture) {
                producer.recycle_texture(tex);
            }
            dxgi_pointer_paused = true;
            dxgi_retry_at = Some(Instant::now() + DXGI_RETRY_DELAY);
            producer.stop();
            let next_cap =
                create_capture_backend(&ctx, hwnd, client, region, &profile, &config, false)
                    .ok_or(
                    "DXGI may embed the visible pointer and cursor-free capture could not start",
                )?;
            producer = CaptureProducer::spawn(next_cap);

            previous = None;
            tracker.break_capture_sequence();
            profiler.break_sequence();
            timeline.reset();
            continue;
        }
        let fg_requested = profile.frame_generation_type != FrameGenerationType::Off;
        let mut generate = false;
        let mut current: Option<(ID3D11ShaderResourceView, ID3D11Texture2D)> = None;
        if let Some(mut captured_frame) = frame.filter(|f| !f.is_duplicate && f.texture.is_some()) {
            let captured_at = pacer.qpc_seconds(captured_frame.timestamp_qpc);
            if !capture_is_current(captured_at, resume_at)
                || !tracker.is_new_capture_timestamp(captured_at)
            {
                if let Some(tex) = captured_frame.texture.take() {
                    producer.recycle_texture(tex);
                }
                continue;
            }
            resume_at = None;
            source_id = captured_frame.timestamp_qpc;
            let source_format = captured_frame.format().unwrap_or(DXGI_FORMAT_B8G8R8A8_UNORM);
            let mut tex = captured_frame.texture.take().unwrap();
            let internal_format = if profile.hdr_support { DXGI_FORMAT_R16G16B16A16_FLOAT } else { source_format };
            let size = (captured_frame.width, captured_frame.height);
            if size != input_size || resources.is_none() {
                let interpolation = fg_requested
                    .then(|| ctx.create_rw_texture(size.0, size.1, internal_format))
                    .transpose()
                    .map_err(|e| e.to_string())?;
                resources = Some((Vec::new(), interpolation));
                input_size = size;
                if let Some(old_tex) = previous.take().and_then(|(_, tex, _)| scrgb_pool.reclaim(tex)) {
                    producer.recycle_texture(old_tex);
                }
                speed_guard = None;
                tracker.break_capture_sequence();
                profiler.break_sequence();
                timeline.reset();
            }
            // Slot zero is active, including on held-frame redraws. Motion is rebuilt per frame pair.
            let (pipelines, _) = resources.as_mut().unwrap();
            let pct = budget_flow_pct(flow_scale_pct, budget.level());
            match pipelines.iter().position(|(cached_pct, _)| *cached_pct == pct) {
                Some(0) => {}
                Some(index) => pipelines.swap(0, index),
                None => {
                    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, size.0, size.1, pct)
                        .map_err(|e| e.to_string())?;
                    let index = pipelines.len();
                    pipelines.push((pct, pipeline));
                    pipelines.swap(0, index);
                }
            }
            let prev_captured_at = tracker.last_timestamp_sec();
            let tracked_dt = tracker.average_frametime_sec();
            let cadence_ok = tracker.record_superseded_timestamp(captured_at, superseded_count);
            let multi_frame_gap = should_skip_fg_for_gap(
                superseded_count,
                prev_captured_at,
                captured_at,
                tracked_dt,
            );
            generate = cadence_ok
                && !multi_frame_gap
                && fg_requested
                && previous
                    .as_ref()
                    .is_some_and(|(_, _, embedded)| *embedded == cursor_embedded);
            if let Some(trace) = output_trace.as_mut() {
                trace.event("capture", pacer.now_sec(), format_args!(
                    "source={source_id} captured={captured_at:.9} previous={} superseded={superseded_count} 
depth={queue_depth} discontinuity={disc} gap={multi_frame_gap} eligible={generate}",
                    if previous.is_some() { previous_source_id } else { 0 },
                    false,
                    1.0,
                    presented_fps,
                    profiler.one_percent_low_fps(),
                );
            }
            }
        }
        if back_buffer_needs_frame || previous.is_none() {
            overlay.set_visible(true);
        }
        back_buffer_needs_frame = false;
        if let Some((srv, tex)) = current {
            previous_source_id = source_id;
            if let Some(old_tex) =
                previous.replace((srv, tex, cursor_embedded)).and_then(|(_, tex, _)| scrgb_pool.reclaim(tex))
            {
                producer.recycle_texture(old_tex);
            }
        }
        if state.foreground_hwnd != last_fg_hwnd {
            last_fg_hwnd = state.foreground_hwnd;
            let (fg_title, _) =
                get_window_title_and_exe(HWND(state.foreground_hwnd as *mut std::ffi::c_void));
            reporter.telemetry.lock().unwrap().foreground_title = fg_title;
    sharpness: f32,
    mode_flags: u32,
    subtype: u32,
    vrs_flag: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MotionParams {
    frame_size: [u32; 2],
    flow_size: [u32; 2],
    search_radius: i32,
    block_radius: u32,
    pass_mode: u32,
    coarse_stride: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InterpParams {
    frame_size: [u32; 2],
    alpha: f32,
    ui_threshold: f32,
}

const GPU_TIMER_RING_LEN: usize = 3;

struct GpuTimerSlot {
    /// Creates the compute pipeline with optical-flow grid scaled by `flow_scale_pct` (`25..=100`).
    pub fn new_with_flow_scale(
        ctx: &D3d11Context,
        width: u32,
        height: u32,
        flow_scale_pct: i32,
    ) -> Result<Self, GpuError> {
        let pct = flow_scale_pct.clamp(25, 100) as u32;
        let flow_width = ((width.max(1) * pct / 100) / 4).max(8);
        let flow_height = ((height.max(1) * pct / 100) / 4).max(8);
        let coarse_width = (flow_width / 2).max(4);
        let coarse_height = (flow_height / 2).max(4);
        let (_coarse_motion_tex, coarse_motion_srv, coarse_motion_uav) =
            ctx.create_rw_texture(coarse_width, coarse_height, DXGI_FORMAT_R32G32B32A32_FLOAT)?;
        let luma_width = width.max(1).div_ceil(4);
        let luma_height = height.max(1).div_ceil(4);
        let (_, luma_srv, luma_uav) =
            ctx.create_rw_texture(luma_width, luma_height, DXGI_FORMAT_R32G32_FLOAT)?;
        let (raw_motion_tex, raw_motion_srv, raw_motion_uav) =
            ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32G32_FLOAT)?;
        let (raw_occlusion_tex, raw_occlusion_srv, raw_occlusion_uav) =
            ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
        let (motion_tex, motion_srv, motion_uav) =
            ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32G32_FLOAT)?;
        let (occlusion_tex, occlusion_srv, occlusion_uav) =
            ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
        let projected_flow = if pct >= 25 {
            let (_, srv, uav) = ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_UINT)?;
            Some((srv, uav, ctx.create_constant_buffer::<InterpParams>()?))
        } else {
            None
        };
        // Default occlusion confidence to 1.0 so callers/tests populating `motion_tex` directly still interpolate 
cleanly.
        let init_occ = vec![1.0f32; (flow_width * flow_height) as usize];
156:            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, None, oracle_confidence.as_ptr().cast(), 
pipeline.flow_width * 4, 0);
187:            &pipeline.occlusion_tex, 0, None, confidence.as_ptr().cast(), pipeline.flow_width * 4, 0,
286:fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
318:    let cut_prev=upload(&ctx,side,side,&vec![0xff20_2020;(side*side) as usize]);
319:    let cut_curr=upload(&ctx,side,side,&vec![0xffe0_e0e0;(side*side) as usize]);
320:    pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
322:        pipeline.dispatch_frame_interp_ex(&ctx, &cut_prev, &cut_curr, &uav, side, side, alpha, 0.5).unwrap();
327:        pipeline.dispatch_frame_interp_ex(&ctx,&cut_prev,&cut_curr,&uav,side,side,alpha,0.5).unwrap();
331:    assert!(samples[3]-samples[1]<=8,"scene-cut fallback jumps at alpha 0.5: {samples:?}");

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$r=Get-Content crates/flowscale-gpu/src/lib.rs; $r[1668..1725]; 
Get-Content crates/flowscale-gpu/build.rs -TotalCount 140; Get-Content target/q2-bench-build.log -Tail 12; Get-Item 
target/release/fg_quality.exe -ErrorAction SilentlyContinue | Select Length,LastWriteTime; rg -n 
'"'CS_MOTION|PRECOMPILED|D3DCompile' crates/flowscale-gpu/src/lib.rs" in D:\flowscale
 exited 1 in 746ms:
                flow_width * 4,
                0,
            );
        }
        let timer_ring = Mutex::new(GpuTimerRing::new(&ctx.device)?);

        Ok(Self {
            cs_nearest: ctx.create_compute_shader(NEAREST_DXBC)?,
            cs_bilinear_sharp: ctx.create_compute_shader(BILINEAR_SHARP_DXBC)?,
            cs_bicubic_cas: ctx.create_compute_shader(BICUBIC_CAS_DXBC)?,
            cs_spatial_easu: ctx.create_compute_shader(SPATIAL_EASU_DXBC)?,
            cs_nis_sharpen: ctx.create_compute_shader(NIS_SHARPEN_DXBC)?,
            cs_ls1_detail: ctx.create_compute_shader(LS1_DETAIL_DXBC)?,
            cs_anime4k_restore: ctx.create_compute_shader(ANIME4K_RESTORE_DXBC)?,
            cs_sgsr_mobile: ctx.create_compute_shader(SGSR_MOBILE_DXBC)?,
            cs_xbr_pixel: ctx.create_compute_shader(XBR_PIXEL_DXBC)?,
            cs_motion_est: ctx.create_compute_shader(MOTION_EST_DXBC)?,
            cs_motion_est_coarse: ctx.create_compute_shader(MOTION_EST_COARSE_DXBC)?,
            cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
            cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
            projected_flow,
            projection_motion: AtomicBool::new(true),
            cs_sdr_to_scrgb: ctx.create_compute_shader(SDR_TO_SCRGB_DXBC)?,
            upscale_cb: ctx.create_constant_buffer::<UpscaleParams>()?,
            motion_cb: ctx.create_constant_buffer::<MotionParams>()?,
            interp_cb: ctx.create_constant_buffer::<InterpParams>()?,
            linear_clamp: ctx.create_linear_clamp_sampler()?,
            emulate_repeat: emulate_igpu_repeat(std::env::var("FLOWSCALE_EMULATE_IGPU").ok().as_deref()),
            luma_srv,
            luma_uav,
            luma_width,
            luma_height,
            coarse_motion_srv,
            coarse_motion_uav,
            coarse_width,
            coarse_height,
            raw_occlusion_tex,
            raw_occlusion_srv,
            raw_occlusion_uav,
            raw_motion_tex,
            raw_motion_srv,
            raw_motion_uav,
            occlusion_tex,
            occlusion_srv,
            occlusion_uav,
            motion_tex,
            motion_srv,
            motion_uav,
            flow_width,
            flow_height,
            timer_ring,
        })
    }

    /// Decodes only encoded SDR captures; genuine FP16 WGC surfaces bypass this dispatch.
    pub fn dispatch_sdr_to_scrgb(&self, ctx: &D3d11Context, input: &ID3D11ShaderResourceView, output: 
&ID3D11UnorderedAccessView, w: u32, h: u32, white_scale: f32) -> Result<(), GpuError> {
        let params = InterpParams { frame_size: [w,h], alpha: white_scale, ui_threshold: 0.0 };
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHADERS: &[&str] = &[
    "nearest.hlsl",
    "bilinear_sharp.hlsl",
    "bicubic_cas.hlsl",
    "spatial_easu.hlsl",
    "nis_sharpen.hlsl",
    "ls1_detail.hlsl",
    "anime4k_restore.hlsl",
    "sgsr_mobile.hlsl",
    "xbr_pixel.hlsl",
    "motion_est.hlsl",
    "motion_luma.hlsl",
    "motion_smooth.hlsl",
    "frame_interp.hlsl",
    "overlay_blend.hlsl",
    "sdr_to_scrgb.hlsl",
];

fn find_fxc() -> PathBuf {
    if let Ok(p) = env::var("FXC_PATH") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return path;
        }
    }

    let preferred = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe");
    if preferred.is_file() {
        return preferred.to_path_buf();
    }

    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits_bin) {
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("fxc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(latest) = candidates.pop() {
            return latest;
        }
    }

    PathBuf::from("fxc.exe")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=FXC_PATH");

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
                    src.display(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Length LastWriteTime
------ -------------
760832 11/21/2026 9:02:42 PM


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'create.*srv|create_shader_resource' 
crates/flowscale-core/src/lib.rs | Select-Object -Last 20; rg -n -i 'graphify' .agents flowscale-hub/graph.ps1 | 
Select -First 10; Get-ChildItem 'C:/Users/garvana/AppData/Local/Programs/Python' -ErrorAction SilentlyContinue | 
Select Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem target/q2-*-quality.log,target/q2-*-mv.log | 
Select Name,Length; Get-Content target/q2-bench-build.log -Tail 10; Get-Process fg_quality,cargo,fxc -ErrorAction 
SilentlyContinue | Select Name,CPU,StartTime; Get-Date' in D:\flowscale
 exited 1 in 780ms:
2755:                let input = ctx.create_srv(&tex, source_format).map_err(|e| e.to_string())?;
2762:                .create_srv(&tex, internal_format)
3531:                .map(|(_, texture)| ctx.create_srv(texture, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap());
flowscale-hub/graph.ps1:5:    & "C:\Python314\python.exe" -m graphify @args

 succeeded in 1009ms:

Name                Length
----                ------
q2-cold-quality.log      0
q2-warm-quality.log      0
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 29s
fg_quality               1
fg_quality               1
                         1


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Date -Format o; Get-Process fg_quality -ErrorAction 
SilentlyContinue | Format-List Id,CPU,StartTime,Path; Get-Item target/q2-cold-quality.log,target/q2-warm-quality.log | 
Format-List Length,LastWriteTime; Get-ChildItem target/release/build -Directory -Filter 'flowscale-gpu-*' | Select 
Name" in D:\flowscale
 succeeded in 658ms:
2026-11-22T02:27:20.9018778+02:00

Id        : 17232
CPU       : 49.8125
StartTime : 11/22/2026 2:26:59 AM
Path      : D:\flowscale\target\release\fg_quality.exe

Id        : 27928
CPU       : 413.640625
StartTime : 11/22/2026 2:24:32 AM
Path      : C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\tar
            get\release\fg_quality.exe


Length        : 0
LastWriteTime : 11/22/2026 2:24:32 AM

Length        : 0
LastWriteTime : 11/22/2026 2:26:59 AM


Name
----
flowscale-gpu-143f73625ffbb7d5
flowscale-gpu-52898b635e90ddc3
flowscale-gpu-6135228bf0e2e0e6
flowscale-gpu-b60bcd542fbef017


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'pub fn new\\(|adapter_index|D3D_DRIVER_TYPE_WARP' 
crates/flowscale-gpu/src/lib.rs | Select -First 35; Get-Content target/q2-bench/src/bin/fg_quality.rs -TotalCount 80; 
Get-Content flowscale-hub/graph.ps1" in D:\flowscale
 succeeded in 700ms:
164:    pub fn new(gpu_id: i32) -> Result<Self, GpuError> {
467:    pub fn new(
805:    pub fn new(font_size: f32) -> Result<Self, GpuError> {
1617:    pub fn new(ctx: &D3d11Context, width: u32, height: u32) -> Result<Self, GpuError> {
//! Frame-generation quality bench with exact ground truth: renders scene frames A=f, B=f+1 and the
//! true midpoint f+0.5, runs FlowScale motion + interpolation (alpha 0.5, UI threshold 0.5), and
//! reports PSNR (dB, higher = better) per region. `crossfade`/`repeat` rows are reference baselines.
//! Run: `cargo run --release --bin fg_quality [configs...]` (b100 b50 b25 perf25 low25).

#[path = "../scene.rs"]
mod scene;

use flowscale_gpu::{ComputePipeline, D3d11Context};
use scene::{Rect, Scene, CROSSHAIR, H, HUD_OPAQUE, HUD_PANEL, HUD_SLIGHT, W};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> Vec<u32> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: W, Height: H, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default()
    };
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut out = vec![0u32; (W * H) as usize];
    unsafe {
        ctx.context.CopyResource(&staging, tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        for y in 0..H as usize {
            let src = std::slice::from_raw_parts((m.pData as *const u32).byte_add(y * m.RowPitch as usize), W as 
usize);
            out[y * W as usize..(y + 1) * W as usize].copy_from_slice(src);
        }
        ctx.context.Unmap(&staging, 0);
    }
    out
}

/// Writes `frames` cropped to `r` (+`pad` px) stacked vertically as a 24-bit BMP.
fn dump_bmp(path: &str, frames: &[&[u32]], r: Rect, pad: u32) {
    let (x0, y0) = (r.x.saturating_sub(pad), r.y.saturating_sub(pad));
    let (cw, ch) = ((r.w + 2 * pad).min(W - x0), (r.h + 2 * pad).min(H - y0));
    let (bw, bh) = (cw, ch * frames.len() as u32);
    let stride = (bw * 3).div_ceil(4) * 4;
    let mut px = vec![0u8; (stride * bh) as usize];
    for (i, f) in frames.iter().enumerate() {
        for y in 0..ch { for x in 0..cw {
            let v = f[((y0 + y) * W + x0 + x) as usize];
            let row = bh - 1 - (i as u32 * ch + y);
            let o = (row * stride + x * 3) as usize;
            px[o..o + 3].copy_from_slice(&[v as u8, (v >> 8) as u8, (v >> 16) as u8]);
        }}
    }
    let mut b = Vec::new();
    let size = 54 + px.len() as u32;
    b.extend_from_slice(b"BM"); b.extend_from_slice(&size.to_le_bytes()); b.extend_from_slice(&[0; 4]); 
b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes()); b.extend_from_slice(&(bw as i32).to_le_bytes()); 
b.extend_from_slice(&(bh as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); b.extend_from_slice(&24u16.to_le_bytes()); b.extend_from_slice(&[0; 24]);
    b.extend_from_slice(&px);
    std::fs::write(path, b).unwrap();
}

fn readback_f2(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: u32, h: u32) -> Vec<[f32; 2]> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w, Height: h, MipLevels: 1, ArraySize: 1,
        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32G32_FLOAT,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default()
    };
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut out = vec![[0.0f32; 2]; (w * h) as usize];
    unsafe {
        ctx.context.CopyResource(&staging, tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        for y in 0..h as usize {
            let src = std::slice::from_raw_parts((m.pData as *const [f32; 2]).byte_add(y * m.RowPitch as usize), w as 
usize);
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$r=Get-Content crates/flowscale-gpu/src/lib.rs; $r[155..224]; 
Get-ChildItem target/q2-*-quality.log,target/q2-*-mv.log | Select Name,Length; rg -n -i '"'clippy' target/q2-bench/src 
-g '*.rs'" in D:\flowscale
 exited 1 in 752ms:
    pub adapter: IDXGIAdapter1,
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    pub caps: D3d11Capabilities,
}

impl D3d11Context {
    /// Creates a D3D11 compute/render device on adapter `gpu_id` (falling back to 0 if needed).
    pub fn new(gpu_id: i32) -> Result<Self, GpuError> {
        let factory1: IDXGIFactory1 =
            unsafe { CreateDXGIFactory1().map_err(|e| GpuError::Dxgi(e.to_string()))? };
        let factory: IDXGIFactory2 = factory1
            .cast()
            .map_err(|e| GpuError::Dxgi(e.to_string()))?;

        let adapter = pick_hardware_adapter(&factory1, gpu_id)?;

        let desc = unsafe {
            adapter
                .GetDesc1()
                .map_err(|e| GpuError::Dxgi(e.to_string()))?
        };
        let end = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        let adapter_name = String::from_utf16_lossy(&desc.Description[..end]);

        let levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0];
        let mut feature_level = D3D_FEATURE_LEVEL::default();
        let mut device = None;
        let mut context = None;

        unsafe {
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            )
            .map_err(|e| GpuError::D3d11(e.to_string()))?;
        }

        let device = device.ok_or_else(|| GpuError::D3d11("device is None".into()))?;
        let context = context.ok_or_else(|| GpuError::D3d11("context is None".into()))?;

        // Capture and rendering submit to this immediate context from separate threads.
        let mt: ID3D11Multithread = context
            .cast()
            .map_err(|e| GpuError::D3d11(e.to_string()))?;
        unsafe {
            let _ = mt.SetMultithreadProtected(true);
        }
        if let Ok(dxgi3) = device.cast::<IDXGIDevice3>() {
            unsafe {
                let _ = dxgi3.SetGPUThreadPriority(7);
            }
        }
        if let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() {
            let reserve = (desc.DedicatedVideoMemory as u64).min(256 * 1024 * 1024);
            unsafe {
                let _ = adapter3.SetVideoMemoryReservation(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, reserve);
            }
        }

Name                Length
----                ------
q2-cold-quality.log   2193
q2-warm-quality.log      0
q2-cold-mv.log           0


 succeeded in 196526ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-cold-quality.log -Tail 11; Get-Content 
target/q2-cold-mv.log; $env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; cargo clippy --manifest-path target/q2-bench/Cargo.toml --release 
--bins --offline -- -D warnings *> target/q2-bench-clippy-before.log; "'$result=$LASTEXITCODE; Get-Content 
target/q2-bench-clippy-before.log -Tail 65; exit $result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$h=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; 
$h[239..349]; Get-Item target/q2-warm-quality.log,target/q2-warm-mv.log -ErrorAction SilentlyContinue | Format-Table 
Name,Length; Get-Content target/q2-bench-clippy-before.log -Tail 45' in D:\flowscale
 succeeded in 664ms:
        uint seedLane = seedThread.y * FLOW_GROUP_SIZE + seedThread.x;
        uint laneInSeed = local.y * 4u + local.x;
        int2 wideBase = int2(min(float2(seedCell) + 2.0f, float2(FlowSize) - 0.5f)
            * float2(FrameSize) / float2(FlowSize)) >> 2;
        uint2 lumaSize;
        LumaPair.GetDimensions(lumaSize.x, lumaSize.y);
        float prevTaps[9];
        [unroll] for (int y = -1; y <= 1; ++y)
            [unroll] for (int x = -1; x <= 1; ++x)
            {
                int2 tap = clamp(wideBase + int2(x, y) * 2, int2(0, 0), int2(lumaSize) - 1);
                prevTaps[(y + 1) * 3 + x + 1] = LumaPair.Load(int3(tap, 0)).x;
            }
        int2 wideBest = int2(0, 0);
        float wideBestSad = 1e30f;
        if (all(seedCell < FlowSize))
        {
            const uint squareCount = 35u * 35u;
            // Sparse axial extensions reach fast layers without growing the dense search.
            uint candidateCount = squareCount + (radius >= 8 && FrameSize.x <= 18u * FlowSize.x ? 144u : 0u);
            [loop] for (uint candidate = laneInSeed; candidate < candidateCount; candidate += 16u)
            {
                int2 offset;
                if (candidate < squareCount)
                    offset = int2(candidate % 35u, candidate / 35u) - 17;
                else
                {
                    uint extra = candidate - squareCount;
                    int2 axial = int2(18 + int(extra % 9u), int((extra / 9u) % 4u) - 1);
                    axial.x *= extra < 72u ? -1 : 1;
                    offset = (extra / 36u) % 2u == 0u ? axial : axial.yx;
                }
                float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
                if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideBest, wideBest)))
                {
                    wideBestSad = sad;
                    wideBest = offset;
                }
            }
        }
        WideOffsets[lane] = wideBest;
        WideCosts[lane] = wideBestSad;
        GroupMemoryBarrierWithGroupSync();

        if (laneInSeed == 0 && valid)
        {
            [loop] for (uint i = 1; i < 16; ++i)
            {
                uint other = seedLane + (i / 4u) * FLOW_GROUP_SIZE + (i % 4u);
                int2 offset = WideOffsets[other];
                float sad = WideCosts[other];
                int distance = dot(offset, offset);
                int bestDistance = dot(wideBest, wideBest);
                bool earlier = offset.y < wideBest.y || (offset.y == wideBest.y && offset.x < wideBest.x);
                if (sad < wideBestSad || (sad == wideBestSad
                    && (distance < bestDistance || (distance == bestDistance && earlier))))
                {
                    wideBestSad = sad;
                    wideBest = offset;
                }
            }
            int2 wideRefined = wideBest;
            if (any(abs(wideBest) == 17))
            {
                for (int ry = -1; ry <= 1; ++ry)
                    for (int rx = -1; rx <= 1; ++rx)
                    {
                        int2 offset = wideBest + int2(rx, ry);
                        if (all(abs(offset) <= 17))
                            continue;
                        float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
                        if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideRefined, 
wideRefined)))
                        {
                            wideBestSad = sad;
                            wideRefined = offset;
                        }
                    }
            }
            WideSeeds[(seedThread.y >> 2) * 2 + (seedThread.x >> 2)] = wideRefined * 4;
        }
    }
    GroupMemoryBarrierWithGroupSync();

    if (isCoarse)
    {
        if (!valid)
            return;

        int2 center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
        CoarseRef ref = LoadCoarseRef(center, blockRadius, patchStep, true);
        float bestCoarseSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, true, false, tileMin, 
tileWidth, tileHeight);
        int2 bestOffset = int2(0, 0);
        for (int cy = -3; cy <= 3; ++cy)
            for (int cx = -3; cx <= 3; ++cx)
            {
                int2 offset = int2(cx, cy) * 7;
                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, tileWidth, 
tileHeight);
                if (sad < bestCoarseSad) { bestCoarseSad = sad; bestOffset = offset; }
            }
        int2 coarseBest = bestOffset;
        float bestSubSad = bestCoarseSad;
        for (int dy = -1; dy <= 1; ++dy)
            for (int dx = -1; dx <= 1; ++dx)
            {
                int2 offset = bestOffset + int2(dx, dy) * 2;
                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, tileWidth, 
tileHeight);
                if (sad < bestSubSad) { bestSubSad = sad; coarseBest = offset; }
            }
        int2 wideRefined = WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
        CoarseOutput[tid.xy] = float4(coarseBest, wideRefined);
    }

Name                Length
----                ------
q2-warm-quality.log      0

    Checking windows-link v0.2.1
    Checking memchr v2.8.3
    Checking itoa v1.0.19
    Checking serde_core v1.0.229
    Checking zmij v1.0.23
    Checking windows-result v0.4.1
    Checking windows-strings v0.5.1
    Checking windows-threading v0.2.1
    Checking libloading v0.8.9
    Checking ash v0.38.0+1.3.281
    Checking windows-core v0.62.2
    Checking roxmltree v0.21.2
    Checking windows-numerics v0.3.1
    Checking windows-collections v0.3.2
    Checking windows-future v0.3.2
    Checking windows v0.62.2
    Checking serde v1.0.229
    Checking serde_json v1.0.154
    Checking flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)

 exited 101 in 40911ms:
perf25         3 |       -       -         -         -      32.31
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.79     20.96      33.06
b50        |   22.77   99.00     22.94     23.01      32.40
b25        |   18.98   99.00     22.46     19.18      32.10
perf25     |   19.01   99.00     22.47     19.34      32.31
low25      |   14.76   70.85     22.33     15.24      32.02
b100   speed    8: expect (-8,-2) mean (-2.12,1.42) within 0.5px 12.6%
b100   speed   -8: expect (8,2) mean (3.85,1.87) within 0.5px 20.8%
b100   speed   16: expect (-16,-4) mean (-3.52,1.11) within 0.5px 3.7%
b100   speed  -16: expect (16,4) mean (3.82,1.78) within 0.5px 4.4%
b100   speed   48: expect (-48,-12) mean (-4.76,1.07) within 0.5px 0.0%
b25    speed    8: expect (-8,-2) mean (-1.50,-0.54) within 0.5px 19.1%
b25    speed   -8: expect (8,2) mean (4.72,0.75) within 0.5px 6.2%
b25    speed   16: expect (-16,-4) mean (-6.33,1.85) within 0.5px 6.2%
b25    speed  -16: expect (16,4) mean (-1.10,2.72) within 0.5px 4.9%
b25    speed   48: expect (-48,-12) mean (1.17,0.91) within 0.5px 0.0%
low25  speed    8: expect (-8,-2) mean (-1.06,-0.48) within 0.5px 0.0%
low25  speed   -8: expect (8,2) mean (0.82,-0.23) within 0.5px 0.0%
low25  speed   16: expect (-16,-4) mean (0.09,-0.28) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.40,-0.22) within 0.5px 0.0%
low25  speed   48: expect (-48,-12) mean (0.44,-0.41) within 0.5px 0.0%
    |
160 |     if oy < -2.0 || oy > 21.0 || ox < -2.0 || ox > 96.0 {
    |        ^^^^^^^^^^^^^^^^^^^^^^ help: use: `!(-2.0..=21.0).contains(&oy)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains

error: manual `!RangeInclusive::contains` implementation
   --> src\bin\..\scene.rs:166:12
    |
166 |         if gx < -2.5 || gx > 12.5 {
    |            ^^^^^^^^^^^^^^^^^^^^^^ help: use: `!(-2.5..=12.5).contains(&gx)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains

error: manually reimplementing `div_ceil`
  --> src\bin\fg_breakdown.rs:81:35
   |
81 |                 let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil
   = note: `-D clippy::manual-div-ceil` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::manual_div_ceil)]`

error: could not compile `flowscale-bench` (bin "fg_breakdown") due to 7 previous errors
error: very complex type used. Consider factoring parts into `type` definitions
   --> src\bin\fg_quality.rs:162:19
    |
162 |     let mut rows: Vec<(String, f64, [(f64, f64); 4])> = Vec::new();
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#type_complexity
    = note: `-D clippy::type-complexity` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::type_complexity)]`

error: manually reimplementing `div_ceil`
   --> src\bin\fg_quality.rs:182:35
    |
182 |                 let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil
    = note: `-D clippy::manual-div-ceil` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_div_ceil)]`

error: manually reimplementing `div_ceil`
   --> src\bin\fg_quality.rs:228:31
    |
228 |             let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil

error: could not compile `flowscale-bench` (bin "fg_quality") due to 9 previous errors
error: manual `RangeInclusive::contains` implementation
   --> src\main.rs:192:42
    |
192 |                 let bar = (x % 8 < 3) && (y >= 36 && y <= 58);
    |                                          ^^^^^^^^^^^^^^^^^^^^ help: use: `(36..=58).contains(&y)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains
    = note: `-D clippy::manual-range-contains` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_range_contains)]`

error: could not compile `flowscale-bench` (bin "flowscale-bench") due to 1 previous error

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem target/q2-*-quality.log,target/q2-*-mv.log | 
Select Name,Length; Get-Content target/q2-bench-clippy-before.log -Tail 70; Get-Process fg_quality,cargo -ErrorAction 
SilentlyContinue | Format-List Id,CPU,Path' in D:\flowscale
 exited 1 in 657ms:

Name                Length
----                ------
q2-cold-quality.log   2193
q2-warm-quality.log      0
q2-cold-mv.log        1051
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains

error: manual `!RangeInclusive::contains` implementation
   --> src\bin\..\scene.rs:160:8
    |
160 |     if oy < -2.0 || oy > 21.0 || ox < -2.0 || ox > 96.0 {
    |        ^^^^^^^^^^^^^^^^^^^^^^ help: use: `!(-2.0..=21.0).contains(&oy)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains

error: manual `!RangeInclusive::contains` implementation
   --> src\bin\..\scene.rs:166:12
    |
166 |         if gx < -2.5 || gx > 12.5 {
    |            ^^^^^^^^^^^^^^^^^^^^^^ help: use: `!(-2.5..=12.5).contains(&gx)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains

error: manually reimplementing `div_ceil`
  --> src\bin\fg_breakdown.rs:81:35
   |
81 |                 let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil
   = note: `-D clippy::manual-div-ceil` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::manual_div_ceil)]`

error: could not compile `flowscale-bench` (bin "fg_breakdown") due to 7 previous errors
error: very complex type used. Consider factoring parts into `type` definitions
   --> src\bin\fg_quality.rs:162:19
    |
162 |     let mut rows: Vec<(String, f64, [(f64, f64); 4])> = Vec::new();
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#type_complexity
    = note: `-D clippy::type-complexity` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::type_complexity)]`

error: manually reimplementing `div_ceil`
   --> src\bin\fg_quality.rs:182:35
    |
182 |                 let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil
    = note: `-D clippy::manual-div-ceil` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_div_ceil)]`

error: manually reimplementing `div_ceil`
   --> src\bin\fg_quality.rs:228:31
    |
228 |             let m = |sh: u32| ((((p >> sh) & 0xff) + ((q >> sh) & 0xff) + 1) / 2) << sh;
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: consider using 
`.div_ceil()`: `(((p >> sh) & 0xff) + ((q >> sh) & 0xff)).div_ceil(2)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_div_ceil

error: could not compile `flowscale-bench` (bin "fg_quality") due to 9 previous errors
error: manual `RangeInclusive::contains` implementation
   --> src\main.rs:192:42
    |
192 |                 let bar = (x % 8 < 3) && (y >= 36 && y <= 58);
    |                                          ^^^^^^^^^^^^^^^^^^^^ help: use: `(36..=58).contains(&y)`
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#manual_range_contains
    = note: `-D clippy::manual-range-contains` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::manual_range_contains)]`

error: could not compile `flowscale-bench` (bin "flowscale-bench") due to 1 previous error


Id   : 17232
CPU  : 259.734375
Path : D:\flowscale\target\release\fg_quality.exe


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:MV_CHECK='"'1'; "'$env:SCENE_PLAIN='"'1'; & 'C:/Users/garva
na/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/fg_quality.exe
' > target/q2-cold-mv-plain.log; if ("'$LASTEXITCODE) { exit $LASTEXITCODE }; & target/release/fg_quality.exe > 
target/q2-warm-mv-plain.log; exit $LASTEXITCODE' in D:\flowscale
 succeeded in 35884ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
root = Path(\"crates/flowscale-gpu\")
r = root / \"src/lib.rs\"
h = root / \"shaders/motion_est.hlsl\"

def edit(path, changes):
    before = path.read_bytes()
    backup = Path(\"target\") / (\"q2-orig-\" + path.name)
    if not backup.exists():
        backup.write_bytes(before)
    newline = b\"\\r\\n\" if b\"\\r\\n\" in before else b\"\\n\"
    text = before.decode().replace(\"\\r\\n\", \"\\n\")
    for old, new in changes:
        assert text.count(old) == 1, (path, old, text.count(old))
        text = text.replace(old, new)
    path.write_bytes(text.encode().replace(b\"\\n\", newline))

edit(r, [
(\"/// Compiled clean-room D3D11 compute pipeline\", \"\"\"struct MotionHistory {
    frame: ID3D11ShaderResourceView,
    size: [u32; 2],
    radius: i32,
}

/// Compiled clean-room D3D11 compute pipeline\"\"\"),
(\"    motion_cb: ID3D11Buffer,\", \"    motion_cb: ID3D11Buffer,\\n    motion_history: 
Mutex<Option<MotionHistory>>,\"),
(\"            motion_cb: ctx.create_constant_buffer::<MotionParams>()?,\", \"            motion_cb: 
ctx.create_constant_buffer::<MotionParams>()?,\\n            motion_history: Mutex::new(None),\"),
(\"        let coarse_stride: u32 = if clamped_radius >= 8 { 2 } else { 3 };\", \"\"\"        let coarse_stride: u32 = 
if clamped_radius >= 8 { 2 } else { 3 };
        let mut history = self.motion_history.lock().unwrap();
        let use_history = history.take().is_some_and(|last| {
            last.frame == *prev_srv && last.size == [w, h] && last.radius == clamped_radius
        });\"\"\"),
(\"\"\"        self.projection_motion.store(use_pyramid, Ordering::Relaxed);
        if use_pyramid {\"\"\", \"\"\"        self.projection_motion.store(use_pyramid, Ordering::Relaxed);
        let acquire_low = "'!use_pyramid && !use_history;
        if use_pyramid || acquire_low {"""),
("            pass_mode: if use_pyramid { 1 } else { 2 },", """            pass_mode: (if use_pyramid { 1 } else { 2 })
                | (u32::from(use_history) << 2)
                | (u32::from(acquire_low) << 3),"""),
("""                    if use_pyramid {
                        Some(self.coarse_motion_srv.clone())
                    } else {
                        None
                    },""", """                    (use_pyramid || acquire_low).then(|| self.coarse_motion_srv.clone()),
                    None,
                    // The fine pass writes the raw field, leaving the last smoothed field readable.
                    use_history.then(|| self.motion_srv.clone()),
                    use_history.then(|| self.occlusion_srv.clone()),"""),
("""            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;""", """            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
        *history = Some(MotionHistory { frame: curr_srv.clone(), size: [w, h], radius: clamped_radius });"""),
])
edit(h, [
("    uint PassMode;     // 0 = coarse pyramid pass, 1 = fine refinement + occlusion", "    uint PassMode;     // Low 
two bits: coarse, pyramid fine, or low fine. Bits 2/3: history/acquire."),
("Texture2D<float2> LumaPair : register(t3);", """Texture2D<float2> LumaPair : register(t3);
Texture2D<float2> PreviousMotion : register(t4);
Texture2D<float> PreviousOcclusion : register(t5);"""),
("    bool isCoarse = (mode == 0u);'"\\n    bool usePyramidSeed = (mode == 1u);\", \"\"\"    bool isCoarse = (mode == 
0u);
    bool usePyramidSeed = ((mode & 3u) == 1u);
    bool useHistory = ((mode & 4u) "'!= 0u);
    bool acquireLow = ((mode & 8u) != 0u);"""),
("    int searchRad = (mode == 1u) ? min(radius, 8) : radius;", "    int searchRad = usePyramidSeed ? min(radius, 8) : 
radius;"),
("""        int2 center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
        CoarseRef ref = LoadCoarseRef(center, blockRadius, patchStep, true);""", """        int2 wideRefined = 
WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
        if (radius < 5)
        {
            CoarseOutput[tid.xy] = float4(wideRefined, wideRefined);
            return;
        }
        int2 center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
        CoarseRef ref = LoadCoarseRef(center, blockRadius, patchStep, true);"""),
("""        int2 wideRefined = WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
        CoarseOutput[tid.xy] = float4(coarseBest, wideRefined);""", """        CoarseOutput[tid.xy] = 
float4(coarseBest, wideRefined);"""),
("            // Refine cand0 (and competitive cand1 in Balanced)", """            if (acquireLow && sad0 > 0.005f)
            {
                uint2 coarseDim;
                CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
                int2 seed = int2(CoarseMotion.Load(int3(min(tid.xy >> 1, coarseDim - 1u), 0)).zw);
                [loop] for (int y = -2; y <= 2; y += 2)
                {
                    [loop] for (int x = -2; x <= 2; x += 2)
                    {
                        int2 offset = seed + int2(x, y);
                        if (any(abs(offset) > searchRad))
                        {
                            float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }
            }

            // Refine cand0 (and competitive cand1 in Balanced)"""),
("""        }

        GroupIntMv[groupThreadId.y][groupThreadId.x] = fineOffset;""", """
            if (useHistory && bestFineSad > 0.005f)
            {
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                int2 seed = fineOffset;
                float seedSad = bestFineSad * 0.90f;
                [loop] for (int i = 0; i < 5; ++i)
                {
                    int2 p = int2(tid.xy) + offsets[i];
                    // Previous-pair occlusion rejects unreliable vectors, including across cuts.
                    if (any(p < 0) || any(p >= int2(FlowSize)) || PreviousOcclusion.Load(int3(p, 0)) < 0.5f)
                        continue;
                    int2 candidate = int2(round(PreviousMotion.Load(int3(p, 0))));
                    if (all(candidate == fineOffset) || all(candidate == seed))
                        continue;
                    float sad = CoarseSad(ref, center, candidate, blockRadius, 1, false, cached, tileMin, tileWidth, 
tileHeight);
                    if (sad < seedSad)
                    {
                        seed = candidate;
                        seedSad = sad;
                    }
                }
                if (any(seed != fineOffset))
                {
                    fineOffset = seed;
                    bestFineSad = seedSad;
                    [loop] for (int y = -1; y <= 1; ++y)
                    {
                        [loop] for (int x = -1; x <= 1; ++x)
                        {
                            int2 candidate = seed + int2(x, y);
                            if (x == 0 && y == 0)
                                continue;
                            float sad = CoarseSad(ref, center, candidate, blockRadius, 1, false, cached, tileMin, 
tileWidth, tileHeight);
                            if (sad < bestFineSad)
                            {
                                fineOffset = candidate;
                                bestFineSad = sad;
                            }
                        }
                    }
                }
            }
        }

        GroupIntMv[groupThreadId.y][groupThreadId.x] = fineOffset;"""),
])
'"'@ | Set-Content target/q2-v1.py; Get-ChildItem target/q2-*-quality.log,target/q2-*-mv*.log | Select Name,Length" in 
D:\flowscale
 succeeded in 597ms:

Name                 Length
----                 ------
q2-cold-quality.log    2193
q2-warm-quality.log    2193
q2-cold-mv-plain.log   1071
q2-cold-mv.log         1051
q2-warm-mv-plain.log   1071
q2-warm-mv.log            0


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n '"'^error:'"' target/q2-bench-clippy-before.log | 
Sort-Object -Unique; Get-ChildItem flowscale-hub/patches -ErrorAction SilentlyContinue | Select -First 5 Name; 
Get-Process fg_quality -ErrorAction SilentlyContinue | Select Id,CPU" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'foreach ($kind in @('"'quality','mv','mv-plain')) { 
"'$cold=Get-Content "target/q2-cold-$kind.log" -Raw; $warm=Get-Content "target/q2-warm-$kind.log" -Raw; "$kind exact 
match: $($cold -ceq $warm)"; if ($cold -cne $warm) { Compare-Object ($cold -split "`n") ($warm -split "`n") | Select 
-First 6 } }; Get-Content target/q2-warm-mv-plain.log -Tail 5' in D:\flowscale
 succeeded in 631ms:
quality exact match: True
mv exact match: False

InputObject                                                             SideIndicator
-----------                                                             -------------
b100   speed    8: expect (-8,-2) mean (-2.12,1.42) within 0.5px 12.6%  <=
b100   speed   -8: expect (8,2) mean (3.85,1.87) within 0.5px 20.8%     <=
b100   speed   16: expect (-16,-4) mean (-3.52,1.11) within 0.5px 3.7%  <=
b100   speed  -16: expect (16,4) mean (3.82,1.78) within 0.5px 4.4%     <=
b100   speed   48: expect (-48,-12) mean (-4.76,1.07) within 0.5px 0.0% <=
b25    speed    8: expect (-8,-2) mean (-1.50,-0.54) within 0.5px 19.1% <=
mv-plain exact match: True
low25  speed    8: expect (-8,-2) mean (-3.05,-1.14) within 0.5px 0.0%
low25  speed   -8: expect (8,2) mean (2.58,0.97) within 0.5px 0.0%
low25  speed   16: expect (-16,-4) mean (-0.67,-0.83) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.65,0.72) within 0.5px 0.0%
low25  speed   48: expect (-48,-12) mean (-0.11,-0.05) within 0.5px 0.0%


 succeeded in 876ms:
106:error: manual `!RangeInclusive::contains` implementation
114:error: manually reimplementing `div_ceil`
124:error: could not compile `flowscale-bench` (bin "fg_breakdown") due to 7 previous errors
125:error: very complex type used. Consider factoring parts into `type` definitions
135:error: manually reimplementing `div_ceil`
145:error: manually reimplementing `div_ceil`
153:error: could not compile `flowscale-bench` (bin "fg_quality") due to 9 previous errors
154:error: manual `RangeInclusive::contains` implementation
164:error: could not compile `flowscale-bench` (bin "flowscale-bench") due to 1 previous error
27:error: literal with an empty format string
42:error: manually reimplementing `div_ceil`
52:error: could not compile `flowscale-bench` (bin "swapchain_probe") due to 1 previous error
54:error: could not compile `flowscale-bench` (bin "fg_real") due to 1 previous error
55:error: manual `!RangeInclusive::contains` implementation
65:error: manual implementation of `.is_multiple_of()`
75:error: the loop variable `x` is used to index `orow`
90:error: manual `!RangeInclusive::contains` implementation
98:error: manual `!RangeInclusive::contains` implementation

Name
----
iter1-mmcss.diff
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter4-budget-swap.diff
iter5-hud.diff



 succeeded in 287313ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$cold=Get-FileHash target/q2-cold-mv.log; $warm=Get-FileHash 
target/q2-warm-mv.log; if ($cold.Hash -ne $warm.Hash) { Get-Item target/q2-warm-mv.log | Select Length; exit 1 }; 
'"'Quality and both MV_CHECK baselines match byte for byte.'; python target/q2-v1.py; if ("'$LASTEXITCODE) { exit 
$LASTEXITCODE }; $env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture 
*> target/q2-v1-Balanced-1.log; $result=$LASTEXITCODE; Get-Content target/q2-v1-Balanced-1.log -Tail 24; exit $result' 
in D:\flowscale
codex
The full PSNR table and both vector dumps match the cold runs byte for byte. I’ll test temporal reuse with a 
cold-start seed for Low, since radius 4 alone can’t produce the long vector the second pair needs.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; "'$p='"'target/q2-bench/src/bin/fg_quality.rs'; 
"'$s=[IO.File]::ReadAllText((Resolve-Path $p)); $s=$s.Replace('"'let mut rows: Vec<(String, f64, [(f64, f64); 4])> = 
Vec::new();','type RegionErrors = [(f64, f64); 4];' + \""'`n" + '"'    let mut rows: Vec<(String, f64, RegionErrors)> 
= Vec::new();'); [IO.File]::WriteAllText((Resolve-Path "'$p),$s); cargo clippy --manifest-path 
target/q2-bench/Cargo.toml --release --bins --offline --fix --allow-no-vcs -- -D warnings *> 
target/q2-bench-clippy-fix.log; $result=$LASTEXITCODE; Get-Content target/q2-bench-clippy-fix.log -Tail 65; exit 
$result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/stage2_tests.rs 
-TotalCount 138; Get-Content target/q2-v1-Balanced-1.log -Tail 18; Get-Content target/q2-bench-clippy-fix.log -Tail 
20; rg -n 'fn pick_hardware_adapter' crates/flowscale-gpu/src/lib.rs" in D:\flowscale
 succeeded in 608ms:
use super::*;
use flowscale_abi::FrameGenerationSize;
use windows::Win32::Graphics::Direct3D11::{D3D11_USAGE_STAGING,D3D11_CPU_ACCESS_READ,D3D11_MAP_READ};

fn upload(ctx: &D3d11Context, w: u32, h: u32, pixels: &[u32]) -> ID3D11ShaderResourceView {
    let (tex, srv, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), w * 4, 0) };
    srv
}

pub(super) fn read<T: Copy>(ctx: &D3d11Context, texture: &ID3D11Texture2D) -> Vec<T> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    let mut result = Vec::new();
    unsafe {
        ctx.context.CopyResource(&staging, texture);
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
        for y in 0..desc.Height as usize {
            let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize).cast::<T>();
            for x in 0..desc.Width as usize { result.push(row.add(x).read_unaligned()); }
        }
        ctx.context.Unmap(&staging, 0);
    }
    result
}

fn scene(x: f32, y: f32) -> f32 {
    (0.45 + 0.18 * (x * 0.089 + y * 0.023).sin()
        + 0.13 * (y * 0.097 - x * 0.031).cos()
        + 0.09 * (x * 0.33 + y * 0.17).sin()).clamp(0.0, 1.0)
}

fn image(w: u32, h: u32, dx: f32, dy: f32, opacity: f32) -> Vec<u32> {
    (0..w*h).map(|i| {
        let (x, y) = (i % w, i / w);
        let mut v = scene(x as f32 - dx, y as f32 - dy);
        if (24..184).contains(&x) && (24..88).contains(&y) {
            v = opacity * 0.06 + (1.0 - opacity) * v;
            if (40..80).contains(&x) && ((40..43).contains(&y) || (52..55).contains(&y) || (64..67).contains(&y)) { v 
= if opacity > 0.0 { 0.97 } else { v }; }
        }
        let b = (v * 255.0).round() as u32;
        0xff00_0000 | (b * 0x0001_0101)
    }).collect()
}

#[test]
fn stage2_translation_range_and_grid_phases() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for Stage2 quality gate");
    let mut failures = Vec::new();
    let mut cases = 0;
    for (w,h) in [(384,320), (389,323)] {
        for pct in [25,50,75,100] {
            let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
            for radius in [search_radius_for_fg_size(FrameGenerationSize::Balanced),search_radius_for_fg_size(FrameGene
rationSize::Performance),6] {
                let prev = upload(&ctx,w,h,&image(w,h,0.0,0.0,0.0));
                let mut shifts = Vec::new();
                for d in [0,1,7,8,15,24,32,48,64] {
                    shifts.extend([(d,0),(-d,0),(0,d),(0,-d)]);
                }
                shifts.extend([(48,48),(-48,-48),(64,64),(-64,-64),(68,0),(-68,0)]);
                for (dx,dy) in shifts {
                    let curr = upload(&ctx,w,h,&image(w,h,dx as f32,dy as f32,0.0));
                    pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
                    let vectors: Vec<[f32;2]> = read(&ctx,&pipeline.motion_tex);
                    let (mut good,mut count) = (0,0);
                    let mut bad_vectors = Vec::new();
                    for fy in 0..pipeline.flow_height { for fx in 0..pipeline.flow_width {
                        let x = (fx as f32 + 0.5) * w as f32 / pipeline.flow_width as f32;
                        let y = (fy as f32 + 0.5) * h as f32 / pipeline.flow_height as f32;
                        if x<12.0 || y<12.0 || x>=w as f32-12.0 || y>=h as f32-12.0
                            || x+(dx as f32)<12.0 || y+(dy as f32)<12.0 || x+(dx as f32)>=w as f32-12.0 || y+(dy as 
f32)>=h as f32-12.0 { continue; }
                        let mv = vectors[(fy*pipeline.flow_width+fx) as usize];
                        count += 1;
                        good += usize::from((mv[0]-dx as f32).hypot(mv[1]-dy as f32) <= 1.0);
                        if (mv[0]-dx as f32).hypot(mv[1]-dy as f32) > 1.0 && bad_vectors.len() < 4 { 
bad_vectors.push((fx,fy,mv)); }
                    }}
                    cases += 1;
                    if good * 100 < count * 95 { failures.push(format!("{w}x{h} {pct}% r{radius} ({dx},{dy}): 
{good}/{count} {bad_vectors:?}")); }
                }
            }
        }
    }
    eprintln!("Stage2 translations: {cases} cases, {} failures; first {:?}", failures.len(), 
&failures[..failures.len().min(20)]);
    assert!(failures.is_empty(), "translation quality below 95%: {} failures", failures.len());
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
fn stage2_dark_pill_midpoint() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w,h) = (512,384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,50).unwrap();
    let (out,_,uav) = ctx.create_rw_texture(w,h,DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let mut failures = Vec::new();
    for opacity in [0.45,0.55,0.70] { for (dx,dy) in [(24,0),(48,0),(0,24),(0,48),(48,48)] {
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory
2123:fn pick_hardware_adapter(factory: &IDXGIFactory1, gpu_id: i32) -> Result<IDXGIAdapter1, GpuError> {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"crates/flowscale-gpu/src/stage2_tests.rs\")
old=p.read_bytes()
Path(\"target/q2-orig-stage2_tests.rs\").write_bytes(old)
nl=b\"\\r\\n\" if b\"\\r\\n\" in old else b\"\\n\"
marker=b\"#[test]\"+nl+b\"fn stage2_dark_pill_midpoint()\"
test=\"\"\"#[test]
fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
    let ctx = D3d11Context::new(0).expect(\"hardware GPU required\");
    let (w, h) = (384, 320);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 25).unwrap();
    let frames = [0.0, 40.0, 80.0].map(|dx| upload(&ctx, w, h, &image(w, h, dx, 0.0, 0.0)));
    for pair in frames.windows(2) {
        pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    }
    let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
    let mut correct = 0;
    let mut total = 0;
    for y in 1..pipeline.flow_height - 1 {
        for x in 1..pipeline.flow_width - 4 {
            let [dx, dy] = vectors[(y * pipeline.flow_width + x) as usize];
            correct += usize::from((dx - 40.0).hypot(dy) <= 0.5);
            total += 1;
        }
    }
    assert"'!(correct * 100 >= total * 95, "40 px pan with history: {correct}/{total} correct");
}

"""
assert old.count(marker)==1
p.write_bytes(old.replace(marker,test.encode().replace(b"'"\\n\",nl)+marker))
'@ | Set-Content target/q2-test.py; python target/q2-test.py; Get-Content target/q2-v1-Balanced-1.log -Tail 12; 
Get-Content target/q2-bench-clippy-fix.log -Tail 10" in D:\flowscale
 succeeded in 643ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory

 succeeded in 83745ms:
Quality and both MV_CHECK baselines match byte for byte.
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 20s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.675 ms (motion 1.202, 
interpolation 0.473, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.95s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "py -0p; Get-ChildItem 'C:/Users/garvana/AppData/Local/uv/cache' 
-Name -ErrorAction SilentlyContinue | Select -First 8; Get-ChildItem 'C:/Users/garvana/.local/share/uv/tools' -Name 
-ErrorAction SilentlyContinue; rg -n 'graphify' flowscale-hub/INDEX.md | Select -First 4" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v1-Balanced-1.log -Tail 25; Get-Content 
target/q2-bench-clippy-fix.log -Tail 30; Get-Process fxc,cargo,fg_quality -ErrorAction SilentlyContinue | Format-Table 
Name,CPU,Id' in D:\flowscale
 exited 1 in 610ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 20s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.675 ms (motion 1.202, 
interpolation 0.473, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.95s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name   CPU    Id
----   ---    --
cargo 0.69  2408
cargo 0.08 28280
fxc   9.52 30448


 succeeded in 888ms:
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe
29:- **Knowledge Graph (Graphify 0.9.111):** `graphify-out/{graph.json,graph.html,GRAPH_REPORT.md}`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu --release 
low_end_temporal_history_tracks_pan_beyond_local_radius -- --nocapture *> target/q2-v1-focused.log; Get-Content 
target/q2-v1-focused.log -Tail 25; foreach ($preset in @('"'Balanced','Low')) { if ("'$preset -eq '"'Low') { 
"'$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25' }; "'$runs=if ($preset -eq '"'Low') 
{1..2} else {2}; foreach ("'$run in $runs) { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing 
-- --ignored --nocapture *> "target/q2-v1-$preset-$run.log"; Get-Content "target/q2-v1-$preset-$run.log" | 
Select-String '"'median|error:|panicked' } }" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem target/q2-v1-*.log,target/q2-bench-clippy-fix.log 
| Select Name,Length; Get-Content target/q2-bench-clippy-fix.log -Tail 35; Get-Content target/q2-v1-focused.log -Tail 
20; $r=Get-Content crates/flowscale-gpu/src/lib.rs; $r[2122..2156]' in D:\flowscale
 succeeded in 630ms:

Name                    Length
----                    ------
q2-v1-Balanced-1.log       770
q2-v1-focused.log           55
q2-bench-clippy-fix.log    203
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory
fn pick_hardware_adapter(factory: &IDXGIFactory1, gpu_id: i32) -> Result<IDXGIAdapter1, GpuError> {
    if gpu_id < 0 {
        if let Ok(factory6) = factory.cast::<IDXGIFactory6>() {
            let mut idx = 0u32;
            while let Ok(adapter) = unsafe {
                factory6.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                    idx,
                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                )
            } {
                if let Ok(desc) = unsafe { adapter.GetDesc1() } {
                    if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) == 0 {
                        return Ok(adapter);
                    }
                }
                idx += 1;
            }
        }
    }
    let mut first_hw: Option<IDXGIAdapter1> = None;
    let mut hw_idx = 0i32;
    for raw_idx in 0..32 {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(raw_idx) }) else {
            break;
        };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
            continue;
        }
        if gpu_id < 0 {
            return Ok(adapter);
        }
        if hw_idx == gpu_id {


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$exe='"'target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; & "'$exe low_end_temporal_history_tracks_pan_beyond_local_radius --nocapture; 
$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25'; & "'$exe 
balanced_1080p_motion_interp_timing --ignored --nocapture' in D:\flowscale
 succeeded in 4129ms:

running 1 test
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.74s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.834 ms (motion 0.453, interpolation 
0.381, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.76s


hook: PreToolUse
 succeeded in 134208ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
       Fixed src\bin\fg_breakdown.rs (1 fix)
       Fixed src\bin\..\scene.rs (5 fixes)
warning: the loop variable `x` is used to index `orow`
   --> src\bin\..\scene.rs:110:22
    |
110 |             for x in 0..W as usize {
    |                      ^^^^^^^^^^^^^
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#needless_range_loop
    = note: `-D clippy::needless-range-loop` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::needless_range_loop)]`
help: consider using an iterator and enumerate()
    |
110 -             for x in 0..W as usize {
110 +             for (x, <item>) in orow.iter_mut().enumerate().take(W as usize) {
    |

warning: `flowscale-bench` (bin "fg_breakdown") generated 1 warning
       Fixed src\bin\fg_quality.rs (2 fixes)
warning: `flowscale-bench` (bin "fg_quality") generated 1 warning (1 duplicate)
       Fixed src\main.rs (1 fix)
       Fixed src\bin\fg_real.rs (1 fix)
       Fixed src\bin\swapchain_probe.rs (1 fix)
    Finished `release` profile [optimized] target(s) in 2m 13s

hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content target/q2-bench-clippy-fix.log -Tail 40; 
Get-Content target/q2-v1-Low-1.log -ErrorAction SilentlyContinue | Select-String 'median|error'; Get-ChildItem 
target/q2-bench/src -Recurse -Filter *.rs | Sort-Object LastWriteTime | Select -Last 8 Name,LastWriteTime; Get-Process 
fxc,cargo -ErrorAction SilentlyContinue | Format-Table Id,Name,CPU" in D:\flowscale
 exited 1 in 653ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
       Fixed src\bin\fg_breakdown.rs (1 fix)
       Fixed src\bin\..\scene.rs (5 fixes)
warning: the loop variable `x` is used to index `orow`
   --> src\bin\..\scene.rs:110:22
    |
110 |             for x in 0..W as usize {
    |                      ^^^^^^^^^^^^^
    |
    = help: for further information visit 
https://rust-lang.github.io/rust-clippy/rust-1.96.0/index.html#needless_range_loop
    = note: `-D clippy::needless-range-loop` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::needless_range_loop)]`
help: consider using an iterator and enumerate()
    |
110 -             for x in 0..W as usize {
110 +             for (x, <item>) in orow.iter_mut().enumerate().take(W as usize) {
    |

warning: `flowscale-bench` (bin "fg_breakdown") generated 1 warning
       Fixed src\bin\fg_quality.rs (2 fixes)
warning: `flowscale-bench` (bin "fg_quality") generated 1 warning (1 duplicate)
       Fixed src\main.rs (1 fix)
       Fixed src\bin\fg_real.rs (1 fix)
       Fixed src\bin\swapchain_probe.rs (1 fix)
    Finished `release` profile [optimized] target(s) in 2m 13s

Name               LastWriteTime
----               -------------
eval_pair.rs       11/15/2026 7:59:14 PM
fg_session_sim.rs  11/20/2026 9:14:22 PM
scene.rs           11/22/2026 2:33:07 AM
fg_breakdown.rs    11/22/2026 2:33:07 AM
fg_quality.rs      11/22/2026 2:33:08 AM
main.rs            11/22/2026 2:33:09 AM
fg_real.rs         11/22/2026 2:33:09 AM
swapchain_probe.rs 11/22/2026 2:33:10 AM


   Id Name   CPU
   -- ----   ---
21980 cargo 0.17


 succeeded in 67820ms:
    Blocking waiting for file lock on build directory
    Finished `release` profile [optimized] target(s) in 58.54s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.57s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.672 ms (motion 1.200, 
interpolation 0.472, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.834 ms (motion 0.453, interpolation 
0.381, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.833 ms (motion 0.457, interpolation 
0.376, upscale 0.042) (28 samples)


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"crates/flowscale-gpu/src/lib.rs\")
before=p.read_bytes()
Path(\"target/q2-v1-lib.rs\").write_bytes(before)
nl=b\"\\r\\n\" if b\"\\r\\n\" in before else b\"\\n\"
s=before.decode().replace(\"\\r\\n\",\"\\n\")
s=s.replace(\"    radius: i32,\\n}\\n\\n/// Compiled\", \"    radius: i32,\\n    acquired_low: bool,\\n}\\n\\n/// 
Compiled\")
s=s.replace(\"\"\"        let use_history = history.take().is_some_and(|last| {
            last.frame == *prev_srv && last.size == [w, h] && last.radius == clamped_radius
        });\"\"\", \"\"\"        // Capture creates a fresh SRV for each accepted frame, including pooled textures.
        let previous = history.take().filter(|last| {
            last.frame == *prev_srv && last.size == [w, h] && last.radius == clamped_radius
        });
        let use_history = previous.is_some();
        let use_low_seed = previous.is_some_and(|last| last.acquired_low);\"\"\")
s=s.replace(\"        let acquire_low = "'!use_pyramid && !use_history;", """        // Keep radius-4 output on the 
first pair; save wide seeds for its successor.
        let acquire_low = !use_pyramid && !use_history;""")
s=s.replace("u32::from(acquire_low) << 3","u32::from(use_low_seed) << 3")
s=s.replace("(use_pyramid || acquire_low).then(|| self.coarse_motion_srv.clone())","(use_pyramid || 
use_low_seed).then(|| self.coarse_motion_srv.clone())")
s=s.replace("*history = Some(MotionHistory { frame: curr_srv.clone(), size: [w, h], radius: clamped_radius 
});","""*history = Some(MotionHistory {
            frame: curr_srv.clone(),
            size: [w, h],
            radius: clamped_radius,
            acquired_low: acquire_low,
        });""")
assert s.count("use_low_seed")==3
p.write_bytes(s.encode().replace(b"'"\\n\",nl))

p=Path(\"crates/flowscale-gpu/shaders/motion_est.hlsl\")
before=p.read_bytes()
Path(\"target/q2-v1-motion_est.hlsl\").write_bytes(before)
p.write_bytes(before.replace(b\"acquireLow\",b\"useLowSeed\").replace(b\"history/acquire\",b\"history/low seed\"))

p=Path(\"target/q2-bench/src/scene.rs\")
s=p.read_text()
s=s.replace(\"for x in 0..W as usize {\\n                let x0\", \"for (x, pixel) in orow.iter_mut().enumerate() 
{\\n                let x0\")
s=s.replace(\"orow[x] = if frac\", \"*pixel = if frac\")
p.write_text(s)
'@ | Set-Content target/q2-v2.py; python target/q2-v2.py; "'$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu --release 
low_end_temporal_history_tracks_pan_beyond_local_radius -- --nocapture *> target/q2-v2-focused.log; Get-Content 
target/q2-v2-focused.log -Tail 24' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build 
--manifest-path target/q2-bench/Cargo.toml --release --bin fg_quality --offline *> target/q2-v2-bench-build.log; if 
("'$LASTEXITCODE) { Get-Content target/q2-v2-bench-build.log -Tail 40; exit $LASTEXITCODE }; $env:MV_CHECK='"'1'; 
"'$env:SCENE_PLAIN='"'1'; & target/release/fg_quality.exe > target/q2-v2-mv-plain.log; Remove-Item Env:SCENE_PLAIN; & 
target/release/fg_quality.exe > target/q2-v2-mv.log; Remove-Item Env:MV_CHECK; & target/release/fg_quality.exe > 
target/q2-v2-quality.log; exit "'$LASTEXITCODE' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "py -3.12 -m graphify --version; python -m pip cache list 
graphify; Get-Content target/q2-warm-quality.log -Tail 9; rg -n 'contains\\(|div_ceil\\(' target/q2-bench/src/scene.rs 
| Select -Last 8" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem target/q2-v2-*.log | Select Name,Length; 
Get-Content target/q2-v2-focused.log -Tail 22; Get-Content target/q2-v1-Low-1.log -ErrorAction SilentlyContinue | 
Select-String 'median'; Get-Process cargo,fxc,fg_quality -ErrorAction SilentlyContinue | Format-Table Id,Name,CPU" in 
D:\flowscale
 exited 1 in 713ms:

Name                  Length
----                  ------
q2-v2-bench-build.log     55
q2-v2-focused.log         71
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
                           1


   Id Name    CPU
   -- ----    ---
 5264 cargo  0.12
26836 cargo  0.17
29508 fxc   54.27


 succeeded in 1428ms:
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
--version': Access is denied.


No locally built wheels cached.

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.79     20.96      33.06
b50        |   22.77   99.00     22.94     23.01      32.40
b25        |   18.98   99.00     22.46     19.18      32.10
perf25     |   19.01   99.00     22.47     19.34      32.31
low25      |   14.76   70.85     22.33     15.24      32.02
77:                    let edge = !(3..=68).contains(&px);
160:    if !(-2.0..=21.0).contains(&oy) || !(-2.0..=96.0).contains(&ox) {
166:        if !(-2.5..=12.5).contains(&gx) {

codex
The first candidate passed the 40 px pan test, but Low rose to 0.834 ms on the repeated-pair timing fixture. I’ve 
moved seed consumption to the successor pair so the first pair keeps its radius-4 output, and I’m measuring that 
version.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; cargo clippy --manifest-path target/q2-bench/Cargo.toml --release 
--bins --offline -- -D warnings *> target/q2-v2-bench-clippy.log; "'$benchResult=$LASTEXITCODE; Get-Content 
target/q2-v2-bench-clippy.log -Tail 30; cargo clippy --workspace --all-targets -- -D warnings *> 
target/q2-v2-workspace-clippy.log; $workspaceResult=$LASTEXITCODE; Get-Content target/q2-v2-workspace-clippy.log -Tail 
35; if ($benchResult) { exit $benchResult }; exit $workspaceResult' in D:\flowscale
 succeeded in 84604ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 21s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.69s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem target/q2-v2-*.log | Select Name,Length; 
Get-Content target/q2-v2-focused.log -Tail 22; Get-Content target/q2-v2-bench-build.log -Tail 12; Get-Process 
cargo,fxc,fg_quality -ErrorAction SilentlyContinue | Format-Table Name,CPU,Id' in D:\flowscale
 exited 1 in 668ms:

Name                   Length
----                   ------
q2-v2-bench-build.log     203
q2-v2-bench-clippy.log     55
q2-v2-focused.log         638
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 21s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.69s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)


Name    CPU    Id
----    ---    --
cargo  0.17  5264
cargo  0.33 24284
cargo  0.06 24540
fxc   14.78 11372


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$exe='"'target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; foreach ("'$preset in @('"'Balanced','Low')) { if ("'$preset -eq '"'Low') { 
"'$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25' }; foreach ("'$run in 1..2) { & $exe 
balanced_1080p_motion_interp_timing --ignored --nocapture *> "target/q2-v2-direct-$preset-$run.log"; Get-Content 
"target/q2-v2-direct-$preset-$run.log" | Select-String '"'median|panicked' } }" in D:\flowscale
 succeeded in 8343ms:

NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.674 ms (motion 1.202, 
interpolation 0.472, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.201, 
interpolation 0.472, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.667 ms (motion 0.362, interpolation 
0.304, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.670 ms (motion 0.366, interpolation 
0.304, upscale 0.042) (28 samples)


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"crates/flowscale-gpu/src/stage2_tests.rs\")
before=p.read_bytes()
nl=b\"\\r\\n\" if b\"\\r\\n\" in before else b\"\\n\"
s=before.decode().replace(\"\\r\\n\",\"\\n\")
a=s.index(\"    let vectors:\", s.index(\"fn low_end_temporal_history_tracks_pan_beyond_local_radius\"))
b=s.index(\"\\n}\",a)
s=s[:a]+\"\"\"    let count_correct = || {
        let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
        let mut correct = 0;
        let mut total = 0;
        for y in 1..pipeline.flow_height - 1 {
            for x in 1..pipeline.flow_width - 4 {
                let [dx, dy] = vectors[(y * pipeline.flow_width + x) as usize];
                correct += usize::from((dx - 40.0).hypot(dy) <= 0.5);
                total += 1;
            }
        }
        (correct, total)
    };
    let (warm, total) = count_correct();
    pipeline.dispatch_motion_est(&ctx, &frames[1], &frames[2], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    let (cold, _) = count_correct();
    assert"'!(warm * 100 >= total * 95 && cold == 0, "40 px pan: {warm}/{total} warm, {cold}/{total} cold");"""+s[b:]
p.write_bytes(s.encode().replace(b"'"\\n\",nl))
'@ | Set-Content target/q2-test-control.py; python target/q2-test-control.py; Get-ChildItem target/q2-v2-*.log | 
Select Name,Length; Get-Content target/q2-v2-bench-build.log -Tail 8" in D:\flowscale
 succeeded in 768ms:

Name                        Length
----                        ------
q2-v2-bench-build.log          203
q2-v2-bench-clippy.log          55
q2-v2-direct-Balanced-1.log    333
q2-v2-direct-Balanced-2.log    333
q2-v2-direct-Low-1.log         328
q2-v2-direct-Low-2.log         328
q2-v2-focused.log              638
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v2-bench-build.log -Tail 12; Get-Content 
target/q2-v2-bench-clippy.log -Tail 10; Get-Process fxc,cargo,fg_quality -ErrorAction SilentlyContinue | Format-Table 
Name,Id,CPU; Get-Date -Format o' in D:\flowscale
 succeeded in 595ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Blocking waiting for file lock on build directory

Name     Id  CPU
----     --  ---
cargo  5264 0.17
cargo 24284 0.33
cargo 24540 0.06

2026-11-22T02:36:21.6360730+02:00

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace --no-fail-fast -- --skip 
stage2_dark_pill_midpoint *> target/q2-v2-workspace-test.log; $result=$LASTEXITCODE; Select-String -Path 
target/q2-v2-workspace-test.log -Pattern '"'FAILED|"'^error:|''^warning:'"'; Get-Content 
target/q2-v2-workspace-test.log -Tail 12; exit "'$result' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m graphify update .; Get-ChildItem target/q2-v2-*.log | 
Select Name,Length; python -c \"from pathlib import Path; import sys; a=Path(sys.argv[1]); 
b=Path('target/q2-bench/src'); print(*[p.relative_to(b).as_posix() for p in b.rglob('*.rs') if p.read_bytes() "'!= 
(a/p.relative_to(b)).read_bytes()],sep=chr(10))" 
'"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src'" in 
D:\flowscale
 succeeded in 850ms:
C:\Python314\python.exe: No module named graphify

main.rs
scene.rs
bin/fg_breakdown.rs
bin/fg_quality.rs
bin/fg_real.rs
bin/swapchain_probe.rs
Name                        Length
----                        ------
q2-v2-bench-build.log          408
q2-v2-bench-clippy.log         408
q2-v2-direct-Balanced-1.log    333
q2-v2-direct-Balanced-2.log    333
q2-v2-direct-Low-1.log         328
q2-v2-direct-Low-2.log         328
q2-v2-focused.log              638
q2-v2-mv-plain.log               0
q2-v2-workspace-clippy.log     148
q2-v2-workspace-test.log         0


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v2-mv-plain.log -Tail 6; Get-Content 
target/q2-v2-mv.log -Tail 6 -ErrorAction SilentlyContinue; Get-Content target/q2-v2-workspace-clippy.log -Tail 12; 
Get-Content target/q2-v2-bench-clippy.log -Tail 5; Get-Content crates/flowscale-gpu/src/lib.rs | Select-Object -Skip 
1296 -First 12' in D:\flowscale
 succeeded in 607ms:
b25    speed   48: expect (-48,-12) mean (-47.63,-11.89) within 0.5px 98.9%
low25  speed    8: expect (-8,-2) mean (-7.73,-1.85) within 0.5px 90.7%
low25  speed   -8: expect (8,2) mean (7.67,2.00) within 0.5px 81.1%
low25  speed   16: expect (-16,-4) mean (-16.00,-4.00) within 0.5px 99.8%
low25  speed  -16: expect (16,4) mean (16.00,4.00) within 0.5px 99.9%
low25  speed   48: expect (-48,-12) mean (-47.71,-11.93) within 0.5px 98.9%
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 31s
        FrameGenerationSize::Performance => 5,
    }
}

/// Low-end search radius: below 5 `dispatch_motion_est` skips the luma + coarse pyramid passes,
/// running 2 dispatches (fine + smooth) instead of 4. Loses large-shift (> radius) recovery.
pub const LOW_END_SEARCH_RADIUS: i32 = 4;

/// Median GPU ms per generated frame for one FG configuration.
#[derive(Debug, Clone, Copy)]
pub struct FgStageTiming {
    pub motion_ms: f32,

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
src=Path(\"crates/flowscale-gpu/src/lib.rs\").read_text()
s=src[src.index(\"pub fn measure_fg_stages(\"):src.index(\"\\n#[repr(C)]\",src.index(\"pub fn measure_fg_stages(\"))]
start=s.index(\"    let (prev_tex\")
end=s.index(\"    let (_, interp\",start)
s=s[:start]+s[end:]
start=s.index(\"    let pixels:\")
end=s.index(\"    let mut timings\",start)
s=s[:start]+\"\"\"    let srvs = (0..3u32).map(|frame| {
        let (tex, srv, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        let pixels: Vec<u32> = (0..w * h)
            .map(|i| pattern((i % w).wrapping_sub(48 * frame), (i / w).wrapping_sub(4 * frame)))
            .collect();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), w * 4, 0); }
        srv
    }).collect::<Vec<_>>();
\"\"\"+s[end:]
s=s.replace(\"    for frame in 0..frames {\", \"\"\"    for frame in 0..frames {
        let (prev, curr) = (&srvs[frame % 2], &srvs[frame % 2 + 1]);\"\"\").replace(\"&prev, &curr\",\"prev, 
curr\").replace(\"if frame >= 8 {\",\"if frame >= 8 && generation % 2 == 0 {\").replace(\"frames.saturating_sub(8) / 
2\",\"frames.saturating_sub(8) / 4\")
p=Path(\"target/q2-bench/examples/q2_warm_timing.rs\")
p.parent.mkdir(exist_ok=True)
p.write_text(\"\"\"use flowscale_gpu::{ComputePipeline, D3d11Context, FgStageTiming, GpuError, GpuTimingSample};
use flowscale_abi::ScalingType;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

fn main() {
    let ctx = D3d11Context::new(0).unwrap();
    for (name, pct, radius) in [(\"Balanced\", 50, 8), (\"Low\", 25, 4)] {
        for _ in 0..2 {
            let t = measure_fg_stages(&ctx, 1920, 1080, pct, radius, 56).unwrap();
            println"'!("{name} consecutive pair: {:.3} ms (motion {:.3}, interpolation {:.3}, {} samples)",
                t.motion_ms + t.interpolation_ms, t.motion_ms, t.interpolation_ms, t.samples);
        }
    }
}
"""+s)
'"'@ | Set-Content target/q2-diagnostic.py; python target/q2-diagnostic.py; Get-Content target/q2-v2-mv.log -Tail 5 
-ErrorAction SilentlyContinue; Get-Content target/q2-v2-quality.log -Tail 10 -ErrorAction SilentlyContinue; 
Get-Content target/q2-v2-workspace-clippy.log -Tail 18" in D:\flowscale
 succeeded in 690ms:
low25  speed    8: expect (-8,-2) mean (-2.46,-0.49) within 0.5px 5.8%
low25  speed   -8: expect (8,2) mean (5.23,1.46) within 0.5px 1.8%
low25  speed   16: expect (-16,-4) mean (-3.29,0.74) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.45,5.75) within 0.5px 0.4%
low25  speed   48: expect (-48,-12) mean (-2.20,-0.45) within 0.5px 0.0%
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"crates/flowscale-gpu/src/lib.rs\")
b=p.read_bytes()
n=b\"\\r\\n\" if b\"\\r\\n\" in b else b\"\\n\"
old=n.join([b\"/// Low-end search radius: below 5 "'`dispatch_motion_est` skips the luma + coarse pyramid passes,", 
b"/// running 2 dispatches (fine + smooth) instead of 4. Loses large-shift (> radius) recovery."])
new=n.join([b"/// Low-end radius: use fine + smooth in steady state, with a wide seed pass on the first pair."])
b=b.replace(old,new)
old=n.join([b"    /// False after a radius<5 (low-end, no pyramid) motion search: its vectors are too short for", b"   
 /// midpoint projection to pay for its cost on the budget rung."])
new=b"    /// Keep midpoint projection off on the low-end budget rung."
b=b.replace(old,new)
p.write_bytes(b)
'"'@ | Set-Content target/q2-comments.py; python target/q2-comments.py; Get-Item target/q2-v2-quality.log | Select 
Length; Get-Content target/q2-v2-workspace-clippy.log -Tail 15; Get-Content target/q2-v2-workspace-test.log -Tail 12" 
in D:\flowscale
 succeeded in 768ms:

Length
------
     0
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem target/q2-v2-*.log | Select Name,Length; 
Get-Content target/q2-v2-quality.log -Tail 9 -ErrorAction SilentlyContinue; Get-Content 
target/q2-v2-workspace-clippy.log -Tail 14; Get-Content target/q2-v2-workspace-test.log -Tail 10; Get-Process 
fg_quality,cargo,fxc -ErrorAction SilentlyContinue | Format-Table Name,Id,CPU' in D:\flowscale
 succeeded in 694ms:

Name                        Length
----                        ------
q2-v2-bench-build.log          408
q2-v2-bench-clippy.log         408
q2-v2-direct-Balanced-1.log    333
q2-v2-direct-Balanced-2.log    333
q2-v2-direct-Low-1.log         328
q2-v2-direct-Low-2.log         328
q2-v2-focused.log              638
q2-v2-mv-plain.log            1080
q2-v2-mv.log                  1049
q2-v2-quality.log                0
q2-v2-workspace-clippy.log     148
q2-v2-workspace-test.log        55
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory


Name          Id    CPU
----          --    ---
cargo       8676   0.12
cargo      19520   0.36
cargo      30936   0.17
fg_quality 14944 135.52
fxc        30636   6.98


 succeeded in 196856ms:
    Blocking waiting for file lock on build directory
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 31s
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 43s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from difflib import unified_diff
from pathlib import Path
import sys

bench = Path(sys.argv[1])
stage = Path(\"target/q2-bench\")
pairs = [(Path(\"target\") / (\"q2-orig-\" + p.name), p, p.as_posix()) for p in
         map(Path, [\"crates/flowscale-gpu/src/lib.rs\", \"crates/flowscale-gpu/src/stage2_tests.rs\",
                    \"crates/flowscale-gpu/shaders/motion_est.hlsl\"])]
pairs.extend((bench / rel, p, f\"flowscale-bench/{rel.as_posix()}\")
             for p in sorted((stage / \"src\").rglob(\"*.rs\")) if (rel := p.relative_to(stage)))
with Path(\"flowscale-hub/patches/q2-temporal.diff\").open(\"w\", encoding=\"utf-8\", newline=\"\") as patch:
    for old, new, label in pairs:
        a, b = old.read_text(encoding=\"utf-8\"), new.read_text(encoding=\"utf-8\")
        if a == b:
            continue
        patch.write(f\"diff --git a/{label} b/{label}\\n\")
        patch.writelines(unified_diff(a.splitlines(keepends=True), b.splitlines(keepends=True),
                                     \"a/\" + label, \"b/\" + label))
'@ | Set-Content target/q2-make-patch.py; python target/q2-make-patch.py 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; git apply 
--stat flowscale-hub/patches/q2-temporal.diff; git apply --check --reverse '--include=crates/**' 
flowscale-hub/patches/q2-temporal.diff" in D:\flowscale
 succeeded in 1035ms:
 crates/flowscale-gpu/src/lib.rs              |   48 ++++++++++++----
 crates/flowscale-gpu/src/stage2_tests.rs     |   28 +++++++++
 crates/flowscale-gpu/shaders/motion_est.hlsl |   79 +++++++++++++++++++++++++-
 flowscale-bench/src/bin/fg_breakdown.rs      |    2 -
 flowscale-bench/src/bin/fg_quality.rs        |   23 ++++++--
 flowscale-bench/src/bin/fg_real.rs           |    2 -
 flowscale-bench/src/bin/swapchain_probe.rs   |    2 -
 flowscale-bench/src/main.rs                  |    2 -
 flowscale-bench/src/scene.rs                 |   12 ++--
 9 files changed, 166 insertions(+), 32 deletions(-)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Item target/q2-v2-quality.log | Select Length; Get-Content 
target/q2-v2-quality.log -Tail 9; Get-Content target/q2-v2-workspace-clippy.log -Tail 14; Get-Content 
target/q2-v2-workspace-test.log -Tail 15; Get-Process fg_quality,cargo,fxc -ErrorAction SilentlyContinue | 
Format-Table Name,Id,CPU' in D:\flowscale
 succeeded in 660ms:

Length
------
     0
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 43s
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)


Name          Id    CPU
----          --    ---
cargo      30936   0.25
fg_quality 14944 218.91
fxc        31116  29.05


codex
Low now gets 90.7% and 99.8% of vectors within half a pixel at +8 and +16 px/frame on the plain pan. The repeat-pair 
timing is also within budget. The full region-quality run and workspace tests are still running.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build 
--manifest-path target/q2-bench/Cargo.toml --release --example q2_warm_timing --offline *> 
target/q2-warm-timing-build.log; "'$result=$LASTEXITCODE; Get-Content target/q2-warm-timing-build.log -Tail 20; exit 
$result' in D:\flowscale
 succeeded in 8731ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 8.02s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem 'C:/Users/garvana/.gemini/antigravity/brain/43b603
08-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/deps' -Filter 'libflowscale_gpu*.rlib' | Select 
Name,Length,LastWriteTime; Get-ChildItem 'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52d
d0/scratch/flowscale-bench/target/release/deps' -Filter 'libflowscale_abi*.rlib' | Select Name,Length,LastWriteTime; 
Get-ChildItem 'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/
target/release/deps' -Filter 'libwindows-*.rlib' | Select Name,Length,LastWriteTime; Get-Content 
target/q2-v2-quality.log -Tail 10; Get-Content target/q2-v2-workspace-test.log -Tail 12" in D:\flowscale
 succeeded in 641ms:

Name                                      Length LastWriteTime
----                                      ------ -------------
libflowscale_gpu-44deb3006636bd3d.rlib   2203178 11/16/2026 12:08:45 AM
libflowscale_gpu-910bd22ef8f1d601.rlib   3061054 11/22/2026 1:50:21 AM
libflowscale_gpu-a860c3001f204262.rlib   2949366 11/21/2026 11:50:16 AM
libflowscale_gpu-e8978b1497b8a7f0.rlib   2895158 11/19/2026 10:15:14 PM
libflowscale_gpu-f6c100f19a94b095.rlib   1071452 11/15/2026 2:29:38 PM
libflowscale_abi-359360b5b204c3e2.rlib    667208 11/15/2026 2:11:36 PM
libflowscale_abi-9cb91be0cc4a2965.rlib    667208 11/20/2026 7:42:33 PM
libflowscale_abi-d92fbc144df37efe.rlib    667228 11/15/2026 2:30:13 PM
libwindows-116229cbb9e7c336.rlib        99925380 11/16/2026 6:47:34 PM
libwindows-727244e4fc5ad993.rlib        93589602 11/14/2026 6:40:25 PM
libwindows-c39a0211606aa068.rlib       102003554 11/21/2026 11:50:20 AM
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $dep='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308
-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/deps'; rustc --edition=2021 -C opt-level=3 -L 
\"dependency="'$dep" --extern "flowscale_gpu=$dep/libflowscale_gpu-910bd22ef8f1d601.rlib" --extern 
"flowscale_abi=$dep/libflowscale_abi-9cb91be0cc4a2965.rlib" --extern "windows=$dep/libwindows-c39a0211606aa068.rlib" 
target/q2-bench/examples/q2_warm_timing.rs -o target/q2-warm-timing-baseline.exe' in D:\flowscale
 exited 1 in 1266ms:
error[E0308]: mismatched types
  --> target/q2-bench/examples/q2_warm_timing.rs:18:63
   |
18 |     let (_, interp, interp_uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
   |                                       -----------------       ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `DXGI_FORMAT`, 
found a different `DXGI_FORMAT`
   |                                       |
   |                                       arguments to this method are incorrect
   |
note: there are multiple different versions of crate `windows` in the dependency graph
  --> C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ---------------------- this is the found type
   |
  ::: C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ^^^^^^^^^^^^^^^^^^^^^^ this is the expected type
   = help: you can use `cargo tree` to explore your dependency tree
note: method defined here
  --> D:\flowscale\crates\flowscale-gpu\src\lib.rs:263:11

error[E0308]: mismatched types
  --> target/q2-bench/examples/q2_warm_timing.rs:19:51
   |
19 |     let (_, _, out) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM)?;
   |                           -----------------       ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `DXGI_FORMAT`, found a 
different `DXGI_FORMAT`
   |                           |
   |                           arguments to this method are incorrect
   |
note: there are multiple different versions of crate `windows` in the dependency graph
  --> C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ---------------------- this is the found type
   |
  ::: C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ^^^^^^^^^^^^^^^^^^^^^^ this is the expected type
   = help: you can use `cargo tree` to explore your dependency tree
note: method defined here
  --> D:\flowscale\crates\flowscale-gpu\src\lib.rs:263:11

error[E0308]: mismatched types
  --> target/q2-bench/examples/q2_warm_timing.rs:25:57
   |
25 |         let (tex, srv, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
   |                                 -----------------       ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `DXGI_FORMAT`, found 
a different `DXGI_FORMAT`
   |                                 |
   |                                 arguments to this method are incorrect
   |
note: there are multiple different versions of crate `windows` in the dependency graph
  --> C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ---------------------- this is the found type
   |
  ::: C:\Users\garvana\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\Windows\Win32\Graphics\D
xgi\Common\mod.rs:45:1
   |
45 | pub struct DXGI_FORMAT(pub i32);
   | ^^^^^^^^^^^^^^^^^^^^^^ this is the expected type
   = help: you can use `cargo tree` to explore your dependency tree
note: method defined here
  --> D:\flowscale\crates\flowscale-gpu\src\lib.rs:263:11

error: aborting due to 3 previous errors

For more information about this error, try `rustc --explain E0308`.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $dep='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308
-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/deps'; foreach ("'$win in 
@('"'116229cbb9e7c336','727244e4fc5ad993')) { rustc --edition=2021 -C opt-level=3 -L \"dependency="'$dep" --extern 
"flowscale_gpu=$dep/libflowscale_gpu-910bd22ef8f1d601.rlib" --extern 
"flowscale_abi=$dep/libflowscale_abi-9cb91be0cc4a2965.rlib" --extern "windows=$dep/libwindows-$win.rlib" 
target/q2-bench/examples/q2_warm_timing.rs -o target/q2-warm-timing-baseline.exe 2> 
"target/q2-warm-timing-baseline-link-$win.log"; if ($LASTEXITCODE -eq 0) { "Linked with windows $win"; break }; 
Get-Content "target/q2-warm-timing-baseline-link-$win.log" -TotalCount 8 }; rg -n '"'next_generation|generation:' 
crates/flowscale-gpu/src/lib.rs | Select -First 12; Get-Content target/q2-v2-quality.log -Tail 12" in D:\flowscale
 succeeded in 1945ms:
Linked with windows 116229cbb9e7c336
1402:    generation: u64,
1433:            generation: 0,
1443:    pub generation: u64,
1453:    generation: u64,
1466:            generation: 0,
1546:                self.last_timings = Some(GpuTimingSample { generation: s.generation, motion_ms, interpolation_ms: 
interp_ms, upscale_ms });

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v2-quality.log -Tail 10; Get-Content 
target/q2-v2-workspace-test.log -Tail 18; $r=Get-Content crates/flowscale-gpu/src/lib.rs; $r[1470..1494]; Get-Process 
fg_quality,cargo,fxc -ErrorAction SilentlyContinue | Format-Table Name,Id,CPU' in D:\flowscale
 exited 1 in 722ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
        if self.slots[self.write_idx].active { return true; }
        let Some(idx) = (0..GPU_TIMER_RING_LEN).map(|offset| (self.write_idx+offset)%GPU_TIMER_RING_LEN).find(|idx| 
!self.slots[*idx].pending) else { return false; };
        self.write_idx = idx;
        self.generation += 1;
        let slot = &mut self.slots[idx];
        slot.motion_recorded = false; slot.interp_recorded = false; slot.upscale_recorded = false;
        slot.active = true; slot.generation = self.generation;
        unsafe { context.Begin(&slot.disjoint); }
        true
    }

    fn finish_frame_and_poll(&mut self, context: &ID3D11DeviceContext) {
        let slot = &mut self.slots[self.write_idx];
        if slot.active {
            unsafe {
                context.End(&slot.disjoint);
            }
            slot.active = false;
            slot.pending = true;
            self.write_idx = (self.write_idx + 1) % GPU_TIMER_RING_LEN;
        }

        // Poll oldest-to-newest pending slots non-blockingly with DONOTFLUSH.
        for offset in 0..GPU_TIMER_RING_LEN {
            let idx = (self.write_idx + offset) % GPU_TIMER_RING_LEN;

Name          Id    CPU
----          --    ---
cargo      30936   0.28
fg_quality 14944 403.03


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import sys
def table(p):
    data=Path(p).read_text().split(\"\\noverall    |\")[1].strip().splitlines()
    return {line.split(\"|\")[0].strip(): list(map(float,line.split(\"|\")[1].split())) for line in data[1:]}
a,b=map(table,sys.argv[1:])
for name, new in b.items():
    old=a[name]
    print(f\"{name:<10} \" + \"  \".join(f\"{x:.2f}->{y:.2f} ({y-x:+.2f})\" for x,y in zip(old,new)))
'@ | Set-Content target/q2-compare.py; if ((Get-Item target/q2-v2-quality.log).Length) { python target/q2-compare.py 
target/q2-warm-quality.log target/q2-v2-quality.log }; Get-Content target/q2-v2-workspace-test.log -Tail 20; rg -n 
'Retained|translation|Stage2' C:/Users/garvana/.codex/memories/rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_fra
me_generation_audit_and_benchmark.md | Select -First 4" in D:\flowscale
 succeeded in 670ms:
test tests::stage2_worker_unwind_publishes_failure_and_finishes ... ok
test tests::step_scheduling_never_drops_real_frame_and_skips_fg_on_multi_frame_gap ... ok
test tests::thread_priority_guard_constructs_and_drops ... ok
test tests::telemetry_json_roundtrip_and_game_profile_application ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::pmv2_scope_restores_a_dpi_unaware_host_thread ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::multi_display_clamping_and_enumeration_helpers ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
23:- Reviewed existing `.stage2_*.log` evidence. It showed a 2.449 ms initial timing failure, an intermediate 2.107 ms 
timing, failed foreground/disocclusion and scene-cut experiments, and an earlier translation test with 30 failures out 
of 672. The current inherited translation test passed 1008 cases. The current timing test checks a **1.95 ms** 
ceiling, not the requested approximately **1.80 ms** target.
35:- Strict Clippy passed, the workspace release build passed, Graphify refreshed, and the packaged executable/runtime 
hashes matched the manifest. The workspace test suite did **not** pass: one failure in `stage2_dark_pill_midpoint`. 
Software Vulkan endpoint/translation/cut regression passed (CPU midpoint MAE 0.000 vs simple-blend MAE 54.901).
39:- Do not equate increased interpolation smoothness, recovered translation, or a successful HUD tint proxy with 
eliminating HUD tearing. The dark translucent-pill test remains dramatically beyond its threshold and the CS2 moving 
silhouette still breaks up. Continue debugging the interaction between interpolation/HUD structural detection and 
flow; retain estimated-flow and oracle-flow measurements plus thin-icon and moving-world controls.
48:- Relevant persistent regressions are 
`crates/flowscale-gpu/src/stage2_tests.rs::stage2_translation_range_and_grid_phases`, `stage2_dark_pill_midpoint`, 
`stage2_all_group_phases_have_no_coherent_motion_bands`, `stage2_replay_recorded_pans`, and 
`crates/flowscale-capture/src/lib.rs::empty_queue_wait_preserves_capture_failure_wake`.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Date -Format o; Get-Item target/q2-v2-quality.log | 
Format-List Length,LastWriteTime; if ((Get-Item target/q2-v2-quality.log).Length) { python target/q2-compare.py 
target/q2-warm-quality.log target/q2-v2-quality.log }; Select-String -Path target/q2-v2-workspace-test.log -Pattern 
'FAILED|"'^warning:|test result:'"' | Select-Object -Last 10; Get-Process fg_quality,flowscale_gpu*,cargo -ErrorAction 
SilentlyContinue | Select Name,CPU" in D:\flowscale
 succeeded in 647ms:
2026-11-22T02:40:46.6084403+02:00

Length        : 0
LastWriteTime : 11/22/2026 2:37:11 AM


target\q2-v2-workspace-test.log:15:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target\q2-v2-workspace-test.log:46:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.04s
target\q2-v2-workspace-test.log:80:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.56s
target\q2-v2-workspace-test.log:91:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target\q2-v2-workspace-test.log:141:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.03s
target\q2-v2-workspace-test.log:155:test tests::failed_render_session_publishes_error_and_finishes ... ok

Name : cargo
CPU  : 0.453125


Name : fg_quality
CPU  : 504.90625



 succeeded in 404602ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
stage = Path(\"target/q2-bench\")
s = (stage / \"src/bin/fg_quality.rs\").read_text()
s = s.replace('../scene.rs','../src/scene.rs')
i=s.index(\"    let regions:\")
s=s[:i]+\"\"\"    let pipes: Vec<_> = configs.iter().map(|c| {
        let (flow, radius) = match c.as_str() {
            \"b50\" => (50, 8), \"b25\" => (25, 8), \"perf25\" => (25, 5), \"low25\" => (25, 4), _ => (100, 8),
        };
        (ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap(), radius)
    }).collect();
\"\"\"+s[i:]
import re
s,n=re.subn(r'for c in &configs \\{\\n +let \\(flow, radius\\) = match c.as_str\\(\\) \\{\\n["'^'"\\n]+\\n +\\};\\n 
+let pipe = ComputePipeline::new_with_flow_scale\\(&ctx, W, H, flow\\).unwrap\\(\\);',r'for (c, (pipe, &radius)) in 
configs.iter().zip(pipes.iter().map(|(p, r)| (p, r))) {',s)
assert n==2,n
(stage / \"examples/q2_fast_quality.rs\").write_text(s)
'@ | Set-Content target/q2-fast-quality.py; python target/q2-fast-quality.py; 
"'$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; $env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process 
-Name flowscale -ErrorAction SilentlyContinue; cargo build --manifest-path target/q2-bench/Cargo.toml --release 
--example q2_fast_quality --offline *> target/q2-fast-quality-build.log; if ("'$LASTEXITCODE) { Get-Content 
target/q2-fast-quality-build.log -Tail 30; exit $LASTEXITCODE }; & target/release/examples/q2_fast_quality.exe > 
target/q2-v2-fast-quality.log; if ($LASTEXITCODE) { exit $LASTEXITCODE }; python target/q2-compare.py 
target/q2-warm-quality.log target/q2-v2-fast-quality.log' in D:\flowscale
 succeeded in 9997ms:
repeat     13.05->13.05 (+0.00)  99.00->99.00 (+0.00)  20.81->20.81 (+0.00)  13.47->13.47 (+0.00)  23.53->23.53 (+0.00)
crossfade  14.62->14.62 (+0.00)  99.00->99.00 (+0.00)  22.33->22.33 (+0.00)  15.16->15.16 (+0.00)  26.75->26.75 (+0.00)
b100       22.58->22.60 (+0.02)  99.00->99.00 (+0.00)  22.79->22.85 (+0.06)  20.96->21.12 (+0.16)  33.06->33.13 (+0.07)
b50        22.77->22.83 (+0.06)  99.00->99.00 (+0.00)  22.94->22.98 (+0.04)  23.01->23.03 (+0.02)  32.40->32.40 (+0.00)
b25        18.98->19.30 (+0.32)  99.00->99.00 (+0.00)  22.46->22.49 (+0.03)  19.18->19.17 (-0.01)  32.10->32.10 (+0.00)
perf25     19.01->19.33 (+0.32)  99.00->99.00 (+0.00)  22.47->22.51 (+0.04)  19.34->19.34 (+0.00)  32.31->32.32 (+0.01)
low25      14.76->17.01 (+2.25)  70.85->71.47 (+0.62)  22.33->22.26 (-0.07)  15.24->16.47 (+1.23)  32.02->32.02 (+0.00)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Item target/q2-v2-quality.log | Select Length; if 
((Get-Item target/q2-v2-quality.log).Length) { python target/q2-compare.py target/q2-warm-quality.log 
target/q2-v2-quality.log; Get-FileHash target/q2-v2-quality.log,target/q2-v2-fast-quality.log | Select Hash }; 
Select-String -Path target/q2-v2-workspace-test.log -Pattern 'FAILED|"'^warning:|''^error:|low_end_temporal|test 
result:'"' | Select-Object -Last 18; Get-Process fg_quality,flowscale_gpu*,cargo -ErrorAction SilentlyContinue | 
Select Name,CPU" in D:\flowscale
 exited 1 in 731ms:

repeat     13.05->13.05 (+0.00)  99.00->99.00 (+0.00)  20.81->20.81 (+0.00)  13.47->13.47 (+0.00)  23.53->23.53 (+0.00)
crossfade  14.62->14.62 (+0.00)  99.00->99.00 (+0.00)  22.33->22.33 (+0.00)  15.16->15.16 (+0.00)  26.75->26.75 (+0.00)
b100       22.58->22.60 (+0.02)  99.00->99.00 (+0.00)  22.79->22.85 (+0.06)  20.96->21.12 (+0.16)  33.06->33.13 (+0.07)
b50        22.77->22.83 (+0.06)  99.00->99.00 (+0.00)  22.94->22.98 (+0.04)  23.01->23.03 (+0.02)  32.40->32.40 (+0.00)
b25        18.98->19.30 (+0.32)  99.00->99.00 (+0.00)  22.46->22.49 (+0.03)  19.18->19.17 (-0.01)  32.10->32.10 (+0.00)
perf25     19.01->19.33 (+0.32)  99.00->99.00 (+0.00)  22.47->22.51 (+0.04)  19.34->19.34 (+0.00)  32.31->32.32 (+0.01)
low25      14.76->17.01 (+2.25)  70.85->71.47 (+0.62)  22.33->22.26 (-0.07)  15.24->16.47 (+1.23)  32.02->32.02 (+0.00)
Length
------
  2193
     1
     1
     1
     1
     1
     1
     1
     1
     1


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; foreach ($preset in @('"'Balanced','Low')) { if ("'$preset 
-eq '"'Low') { "'$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25' }; foreach ("'$run in 
1..2) { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
"target/q2-after-$preset-$run.log"; $result=$LASTEXITCODE; Get-Content "target/q2-after-$preset-$run.log" | 
Select-String '"'median|error:|panicked'; if ("'$result) { exit $result } } }; & target/q2-warm-timing-baseline.exe > 
target/q2-consecutive-before.log; if ($LASTEXITCODE) { exit $LASTEXITCODE }; & 
target/release/examples/q2_warm_timing.exe > target/q2-consecutive-after.log; $result=$LASTEXITCODE; Get-Content 
target/q2-consecutive-before.log,target/q2-consecutive-after.log; exit $result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'FAILED|"'^error:|''^warning:|low_end_temporal|test 
result:'"' target/q2-v2-workspace-test.log | Select-Object -Last 35; Get-Content target/q2-v2-workspace-test.log -Tail 
18; Get-FileHash target/q2-v2-quality.log,target/q2-v2-fast-quality.log | Format-Table Hash,Path -AutoSize" in 
D:\flowscale
 succeeded in 664ms:
15:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
46:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
80:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s
91:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
141:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test tests::telemetry_json_roundtrip_and_game_profile_application ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::pmv2_scope_restores_a_dpi_unaware_host_thread ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::multi_display_clamping_and_enumeration_helpers ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

Hash                                                             Path
----                                                             ----
ADAF5E7A625247E82F9B072203BE6CD74FC291FB210DAC726E333F94693FED49 D:\flowscale\target\q2-v2-quality.log
ADAF5E7A625247E82F9B072203BE6CD74FC291FB210DAC726E333F94693FED49 D:\flowscale\target\q2-v2-fast-quality.log


 succeeded in 23878ms:

NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.672 ms (motion 1.200, 
interpolation 0.472, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.201, 
interpolation 0.472, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.669 ms (motion 0.364, interpolation 
0.305, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.669 ms (motion 0.365, interpolation 
0.304, upscale 0.042) (28 samples)
Balanced consecutive pair: 1.699 ms (motion 1.224, interpolation 0.475, 24 samples)
Balanced consecutive pair: 2.801 ms (motion 2.010, interpolation 0.791, 24 samples)
Low consecutive pair: 0.845 ms (motion 0.421, interpolation 0.424, 24 samples)
Low consecutive pair: 2.274 ms (motion 1.055, interpolation 1.220, 24 samples)
Balanced consecutive pair: 1.686 ms (motion 1.211, interpolation 0.475, 24 samples)
Balanced consecutive pair: 3.089 ms (motion 2.223, interpolation 0.866, 24 samples)
Low consecutive pair: 1.273 ms (motion 0.662, interpolation 0.611, 24 samples)
Low consecutive pair: 2.825 ms (motion 1.349, interpolation 1.477, 24 samples)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Process | Where-Object { $_.ProcessName -match 
'"'cargo|flowscale' } | Format-Table Name,Id,CPU; rg -n 'fn live_session_activate_toggle_and_uninit' 
crates/flowscale-core/src/lib.rs" in D:\flowscale
 succeeded in 696ms:

Name                               Id  CPU
----                               --  ---
cargo                           30936 0.45
flowscale_core-f4b33c9c54742505 10480     
flowscale_core-f4b33c9c54742505 32932 4.25

3609:    fn live_session_activate_toggle_and_uninit() {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$r=Get-Content crates/flowscale-core/src/lib.rs; 
$r[3574..3668]; Get-CimInstance Win32_Process | Where-Object { $_.Name -match '"'flowscale_core|cargo.exe' } | Select 
ProcessId,ParentProcessId,CommandLine | Format-List; Get-Date -Format o" in D:\flowscale
 succeeded in 801ms:
            assert!((24.0..=1000.0).contains(&hz));

            let adapters = GetAdapterNames();
            assert!(!adapters.is_null());
            SysFreeString(&BSTR::from_raw(adapters));

            let displays = GetDisplayNames();
            assert!(!displays.is_null());
            SysFreeString(&BSTR::from_raw(displays));

            assert_eq!(SetDriverSettings(), 1);
            UnInit();
        }
    }

    #[test]
    fn present_deadline_absorbs_jitter_without_catching_up_after_a_stall() {
        let interval = 1.0 / 60.0;
        let first = present_deadline(None, 1.0, interval);
        let second = present_deadline(Some(first), 1.0 + interval + 0.002, interval);
        assert!((second - first - 2.0*interval).abs() < 1e-9);
        assert!(present_deadline(Some(second), 1.5, interval) >= 1.5);
    }

    #[test]
    fn runtime_gpu_benchmark_runs() {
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
            frame_generation_type: FrameGenerationType::Lsfg2,
            capture_api: CaptureApi::Wgc,
            ..Default::default()
        };
        rt.apply_settings(profile);

        assert!(rt.activate(hwnd.0 as isize));
        assert!(rt.is_active());
        assert_eq!(
            LAST_STATUS.load(Ordering::SeqCst),
            StatusCode::Active as i32
        );

        thread::sleep(Duration::from_millis(80));
Get-CimInstance: 
Line |
   2 |  … ore/src/lib.rs; $r[3574..3668]; Get-CimInstance Win32_Process | Where …
     |                                    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 
2026-11-22T02:42:33.3387240+02:00

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Process cargo,flowscale_core* -ErrorAction SilentlyContinue 
| Format-List Id,Name,StartTime,Path; $r=Get-Content crates/flowscale-core/src/lib.rs; $r[3665..3698]; rg -n '"'fn 
test_cb|fn runtime_global|LAST_STATUS' crates/flowscale-core/src/lib.rs | Select -First 12" in D:\flowscale
 succeeded in 690ms:

Id        : 30936
Name      : cargo
StartTime : 11/22/2026 2:36:38 AM
Path      : C:\Users\garvana\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe

Id        : 10480
Name      : flowscale_core-f4b33c9c54742505
StartTime : 
Path      : 

Id        : 32932
Name      : flowscale_core-f4b33c9c54742505
StartTime : 11/22/2026 2:40:10 AM
Path      : D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe

            StatusCode::Active as i32
        );

        thread::sleep(Duration::from_millis(80));

        // Second Activate toggles OFF cleanly.
        assert!(!rt.activate(hwnd.0 as isize));
        assert!(!rt.is_active());
        assert_eq!(
            LAST_STATUS.load(Ordering::SeqCst),
            StatusCode::Disabled as i32
        );

        rt.uninit();
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn telemetry_json_roundtrip_and_game_profile_application() {
        let mut rt = EngineRuntime::new();
        let initial = rt.telemetry();
        assert_eq!(initial.status, StatusCode::Disabled as i32);
        assert_eq!(initial.active_profile_id, "default");

        let gp = GameProfile {
            id: "elden-ring".to_owned(),
            scaling_type: flowscale_abi::ScalingType::Ls1,
            ls1_sharpness: 3,
            scale_factor: 1.5,
            windowed_mode: true,
            ..Default::default()
        };
3275:    static LAST_STATUS: AtomicI32 = AtomicI32::new(-1);
3321:    unsafe extern "C" fn test_cb(
3332:        LAST_STATUS.store(status, Ordering::SeqCst);
3665:            LAST_STATUS.load(Ordering::SeqCst),
3675:            LAST_STATUS.load(Ordering::SeqCst),

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Id 30936,32932 -ErrorAction SilentlyContinue; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; & target/q2-warm-timing-baseline.exe > 
target/q2-consecutive-isolated-before.log; if ($LASTEXITCODE) { exit $LASTEXITCODE }; & 
target/release/examples/q2_warm_timing.exe > target/q2-consecutive-isolated-after.log; $result=$LASTEXITCODE; 
Get-Content target/q2-consecutive-isolated-before.log,target/q2-consecutive-isolated-after.log; exit $result' in 
D:\flowscale
 exited -1 in 383221ms:

target\q2-v2-workspace-test.log:15:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target\q2-v2-workspace-test.log:46:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.04s
target\q2-v2-workspace-test.log:80:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.56s
target\q2-v2-workspace-test.log:91:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target\q2-v2-workspace-test.log:141:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.03s
target\q2-v2-workspace-test.log:155:test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

 succeeded in 11526ms:
Balanced consecutive pair: 1.672 ms (motion 1.199, interpolation 0.473, 24 samples)
Balanced consecutive pair: 1.678 ms (motion 1.206, interpolation 0.472, 24 samples)
Low consecutive pair: 1.074 ms (motion 0.535, interpolation 0.540, 24 samples)
Low consecutive pair: 1.617 ms (motion 0.782, interpolation 0.835, 24 samples)
Balanced consecutive pair: 1.742 ms (motion 1.262, interpolation 0.479, 24 samples)
Balanced consecutive pair: 1.834 ms (motion 1.199, interpolation 0.635, 24 samples)
Low consecutive pair: 0.940 ms (motion 0.483, interpolation 0.457, 24 samples)
Low consecutive pair: 2.527 ms (motion 1.222, interpolation 1.306, 24 samples)

codex
Low gained 2.25 dB overall, and the largest HUD-region drop was 0.07 dB. The workspace suite stalled in a core 
live-window test. I’ll retry it serially to check whether the hang is tied to test concurrency.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:RUST_TEST_THREADS='"'1'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace 
--no-fail-fast -- --skip stage2_dark_pill_midpoint *> target/q2-workspace-serial.log; "'$result=$LASTEXITCODE; rg -n 
'"'FAILED|"'^error:|''^warning:|low_end_temporal|test result:'"' target/q2-workspace-serial.log | Select -Last 20; 
exit "'$result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"target/q2-bench/examples/q2_warm_timing.rs\")
s=p.read_text()
i=s.index(\"    for (name, pct, radius)\")
j=s.index(\"\\n}\\npub fn\",i)
s=s[:i]+\"\"\"    let low = std::env::var_os(\"Q2_LOW_TIMING\").is_some();
    let (name, pct, radius) = if low { (\"Low\", 25, 4) } else { (\"Balanced\", 50, 8) };
    let t = measure_fg_stages(&ctx, 1920, 1080, pct, radius, 72).unwrap();
    println"'!("{name} steady pair: {:.3} ms (motion {:.3}, interpolation {:.3}, {} samples)",
        t.motion_ms + t.interpolation_ms, t.motion_ms, t.interpolation_ms, t.samples);"""+s[j:]
s=s.replace("0..3u32","0..4u32").replace("frame % 2", "frame % 3").replace("generation % 2 == 0","generation % 3 == 0")
p.write_text(s)
'"'@ | Set-Content target/q2-diagnostic2.py; python target/q2-diagnostic2.py; 
"'$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; $env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process 
-Name flowscale -ErrorAction SilentlyContinue; "'$dep='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-
877d-d00c49b52dd0/scratch/flowscale-bench/target/release/deps'; rustc --edition=2021 -C opt-level=3 -L 
\"dependency="'$dep" --extern "flowscale_gpu=$dep/libflowscale_gpu-910bd22ef8f1d601.rlib" --extern 
"flowscale_abi=$dep/libflowscale_abi-9cb91be0cc4a2965.rlib" --extern "windows=$dep/libwindows-116229cbb9e7c336.rlib" 
target/q2-bench/examples/q2_warm_timing.rs -o target/q2-steady-timing-baseline.exe; if ($LASTEXITCODE) { exit 
$LASTEXITCODE }; cargo build --manifest-path target/q2-bench/Cargo.toml --release --example q2_warm_timing --offline 
*> target/q2-steady-timing-build.log; $result=$LASTEXITCODE; Get-Content target/q2-steady-timing-build.log -Tail 18; 
exit $result' in D:\flowscale
 succeeded in 2396ms:
   Compiling flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 0.87s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content target/q2-workspace-serial.log -Tail 23; 
Get-Process cargo,flowscale_core* -ErrorAction SilentlyContinue | Format-List Id,Name,StartTime,CPU; rg -n 
'scene.?cut|cut.*fallback' crates/flowscale-gpu/shaders -i" in D:\flowscale
 exited 1 in 652ms:

test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)

running 38 tests
test tests::budget_interval_ignores_burst_shrunk_pacing ... ok
test tests::budget_ladder_only_ever_lowers_user_cost ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::committed_output_pacing_is_monotonic_across_late_step0_readiness ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::cursor_fallback_uses_the_frame_being_presented ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok

Id        : 33632
Name      : cargo
StartTime : 11/22/2026 2:43:43 AM
CPU       : 0.3125

Id        : 8092
Name      : flowscale_core-f4b33c9c54742505
StartTime : 
CPU       : 

Id        : 21448
Name      : flowscale_core-f4b33c9c54742505
StartTime : 11/22/2026 2:43:45 AM
CPU       : 2.296875


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build --workspace --release *> 
target/q2-workspace-release.log; $result=$LASTEXITCODE; Get-Content target/q2-workspace-release.log -Tail 22; exit 
$result' in D:\flowscale
hook: PreToolUse
 succeeded in 21847ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 21.07s

hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Date -Format o; Get-Content target/q2-workspace-serial.log 
-Tail 8; Get-Content target/q2-workspace-release.log -Tail 12; Get-Process cargo,flowscale_core* -ErrorAction 
SilentlyContinue | Format-Table Name,Id,CPU' in D:\flowscale
 succeeded in 589ms:
2026-11-22T02:45:10.8937341+02:00
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 21.07s

Name                               Id  CPU
----                               --  ---
cargo                           33632 0.31
flowscale_core-f4b33c9c54742505  8092     
flowscale_core-f4b33c9c54742505 21448 2.30


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Id 33632,21448 -ErrorAction SilentlyContinue; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $q2Before='"'target/q2-steady-timing-baseline.exe'; 
"'$q2After='"'target/release/examples/q2_warm_timing.exe'; foreach ("'$preset in @('"'Balanced','Low')) { if 
("'$preset -eq '"'Low') { "'$env:Q2_LOW_TIMING='"'1' }; foreach ("'$run in 1..2) { & $q2Before > 
"target/q2-steady-before-$preset-$run.log"; if ($LASTEXITCODE) { exit $LASTEXITCODE }; & $q2After > 
"target/q2-steady-after-$preset-$run.log"; if ($LASTEXITCODE) { exit $LASTEXITCODE }; Get-Content 
"target/q2-steady-before-$preset-$run.log","target/q2-steady-after-$preset-$run.log" } }' in D:\flowscale
 exited -1 in 101186ms:
9:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
40:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
74:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.43s
85:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
135:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

 succeeded in 14679ms:
Balanced steady pair: 1.676 ms (motion 1.203, interpolation 0.473, 21 samples)
Balanced steady pair: 1.681 ms (motion 1.208, interpolation 0.473, 21 samples)
Balanced steady pair: 1.674 ms (motion 1.196, interpolation 0.478, 21 samples)
Balanced steady pair: 1.681 ms (motion 1.207, interpolation 0.474, 21 samples)
Low steady pair: 0.610 ms (motion 0.309, interpolation 0.301, 21 samples)
Low steady pair: 0.756 ms (motion 0.390, interpolation 0.366, 21 samples)
Low steady pair: 0.608 ms (motion 0.307, interpolation 0.301, 21 samples)
Low steady pair: 0.753 ms (motion 0.393, interpolation 0.360, 21 samples)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p=Path(\"crates/flowscale-gpu/shaders/motion_est.hlsl\")
b=p.read_bytes()
Path(\"target/q2-v2-motion_est.hlsl\").write_bytes(b)
nl=b\"\\r\\n\" if b\"\\r\\n\" in b else b\"\\n\"
s=b.decode().replace(\"\\r\\n\",\"\\n\")
old=\"\"\"                        seed = candidate;
                        seedSad = sad;
                    }
                }
                if (any(seed "'!= fineOffset))"""
new="""                        seed = candidate;
                        seedSad = sad;
                        if (seedSad <= 0.005f)
                            break;
                    }
                }
                if (any(seed != fineOffset))"""
assert s.count(old)==1
s=s.replace(old,new)
old="""                    [loop] for (int y = -1; y <= 1; ++y)
                    {
                        [loop] for (int x = -1; x <= 1; ++x)"""
new="""                    // Near-exact history already has an integer match.
                    [loop] for (int y = -1; y <= 1 && seedSad > 0.005f; ++y)
                    {
                        [loop] for (int x = -1; x <= 1; ++x)"""
assert s.count(old)==1
s=s.replace(old,new)
p.write_bytes(s.encode().replace(b"'"\\n\",nl))
'@ | Set-Content target/q2-v3.py; python target/q2-v3.py; "'$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build 
--manifest-path target/q2-bench/Cargo.toml --release --bin fg_quality --example q2_fast_quality --example 
q2_warm_timing --offline *> target/q2-v3-bench-build.log; "'$result=$LASTEXITCODE; Get-Content 
target/q2-v3-bench-build.log -Tail 24; exit $result' in D:\flowscale
codex
The steady-pair probe showed Low at 0.753–0.756 ms versus 0.608–0.610 ms before. I’m testing an early exit for 
near-exact history matches to reduce that cost. The serial workspace retry stalled at the same live-window test, so 
I’ll run the rest of the suite separately.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:RUST_TEST_THREADS='"'1'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace 
--no-fail-fast -- --skip stage2_dark_pill_midpoint --skip live_session_activate_toggle_and_uninit *> 
target/q2-v3-workspace-remainder.log; "'$result=$LASTEXITCODE; rg -n 
'"'FAILED|"'^error:|''^warning:|low_end_temporal|test result:'"' target/q2-v3-workspace-remainder.log | Select -Last 
24; exit "'$result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import re
p=Path(\"target/q2-bench/src/bin/fg_quality.rs\")
data=p.read_bytes()
nl=b\"\\r\\n\" if b\"\\r\\n\" in data else b\"\\n\"
s=data.decode().replace(\"\\r\\n\",\"\\n\")
i=s.index(\"    let regions:\")
s=s[:i]+\"\"\"    let pipelines: Vec<_> = configs.iter().map(|config| {
        let (flow, radius) = match config.as_str() {
            \"b50\" => (50, 8), \"b25\" => (25, 8), \"perf25\" => (25, 5), \"low25\" => (25, 4), _ => (100, 8),
        };
        (ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap(), radius)
    }).collect();
\"\"\"+s[i:]
s,n=re.subn(r'for c in &configs \\{\\n +let \\(flow, radius\\) = match c.as_str\\(\\) \\{\\n["'^'"\\n]+\\n +\\};\\n 
+let pipe = ComputePipeline::new_with_flow_scale\\(&ctx, W, H, flow\\).unwrap\\(\\);',r'for (c, (pipe, radius)) in 
configs.iter().zip(&pipelines) {',s)
assert n==2,n
s=re.sub(r'pipe.dispatch_motion_est\\(&ctx, &(sp|sa), &(sa|sb), W, H, radius\\)',lambda m: 
m[0][:-7]+\"*radius)\",s,i*0) if False else s
m=s.index(\"    let pipelines:\")
s=s[:m]+s[m:].replace(\"W, H, radius).unwrap()\", \"W, H, *radius).unwrap()\")
p.write_bytes(s.encode().replace(b\"\\n\",nl))
'@ | Set-Content target/q2-reuse-bench.py; python target/q2-reuse-bench.py; rg -n 'pipelines|dispatch_motion_est' 
target/q2-bench/src/bin/fg_quality.rs; Get-Content target/q2-v3-bench-build.log -Tail 8" in D:\flowscale
 succeeded in 724ms:
138:                pipe.dispatch_motion_est(&ctx, &up(&previous), &sa, W, H, radius).unwrap();
139:                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
160:    let pipelines: Vec<_> = configs.iter().map(|config| {
195:            for (c, (pipe, radius)) in configs.iter().zip(&pipelines) {
197:                pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, *radius).unwrap();
198:                pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, *radius).unwrap();
237:        for (c, (pipe, radius)) in configs.iter().zip(&pipelines) {
239:            pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, *radius).unwrap();
240:            pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, *radius).unwrap();
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $dep='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308
-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/target/release/deps'; rustc --edition=2021 -C opt-level=3 -L 
\"dependency="'$dep" --extern "flowscale_gpu=$dep/libflowscale_gpu-910bd22ef8f1d601.rlib" --extern 
"windows=$dep/libwindows-116229cbb9e7c336.rlib" target/q2-bench/src/bin/fg_quality.rs -o target/q2-final-baseline.exe; 
if ($LASTEXITCODE) { exit $LASTEXITCODE }; & target/q2-final-baseline.exe > target/q2-final-before-quality.log; if 
($LASTEXITCODE) { exit $LASTEXITCODE }; $env:MV_CHECK='"'1'; & target/q2-final-baseline.exe > 
target/q2-final-before-mv.log; "'$env:SCENE_PLAIN='"'1'; & target/q2-final-baseline.exe > 
target/q2-final-before-mv-plain.log; foreach ("'$kind in @('"'quality','mv','mv-plain')) { "'$initial=(Get-FileHash 
"target/q2-warm-$kind.log").Hash; $final=(Get-FileHash "target/q2-final-before-$kind.log").Hash; "Baseline $kind 
equals original warmed output: $($initial -eq $final)"; if ($initial -ne $final) { exit 1 } }' in D:\flowscale
 succeeded in 94104ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 32s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v3-bench-build.log -Tail 16; Get-Content 
target/q2-v3-workspace-remainder.log -Tail 12; Get-Process cargo,fxc,fg_quality -ErrorAction SilentlyContinue | 
Format-Table Id,Name,CPU' in D:\flowscale
 exited 1 in 628ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 32s
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

   Id Name    CPU
   -- ----    ---
36228 cargo  0.27
36004 fxc   80.64


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Name flowscale -ErrorAction SilentlyContinue; & 
target/release/fg_quality.exe > target/q2-v3-quality.log; if ($LASTEXITCODE) { exit $LASTEXITCODE }; python 
target/q2-compare.py target/q2-warm-quality.log target/q2-v3-quality.log; $env:MV_CHECK='"'1'; 
"'$env:SCENE_PLAIN='"'1'; & target/release/fg_quality.exe > target/q2-v3-mv-plain.log; Get-Content 
target/q2-v3-mv-plain.log -Tail 5; Remove-Item Env:SCENE_PLAIN; & target/release/fg_quality.exe > target/q2-v3-mv.log; 
exit "'$LASTEXITCODE' in D:\flowscale
 succeeded in 49541ms:
Baseline quality equals original warmed output: True
Baseline mv equals original warmed output: True
Baseline mv-plain equals original warmed output: True

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v3-workspace-remainder.log -Tail 12; 
Get-Process cargo,fxc,fg_quality,flowscale_gpu*,flowscale_core* -ErrorAction SilentlyContinue | Format-Table 
Name,Id,CPU' in D:\flowscale
 exited 1 in 631ms:
test tests::thread_priority_guard_constructs_and_drops ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok

test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 5.37s

     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-998d10db679b684f.exe)

running 30 tests
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok

Name                              Id   CPU
----                              --   ---
cargo                          36228  0.52
fg_quality                      4008 33.81
flowscale_gpu-998d10db679b684f 20036 15.52


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu --release --no-run *> 
target/q2-v3-release-test-build.log; $result=$LASTEXITCODE; Get-Content target/q2-v3-release-test-build.log -Tail 18; 
if ($result) { exit $result }; cargo build --workspace --release *> target/q2-v3-workspace-release.log; 
$result=$LASTEXITCODE; Get-Content target/q2-v3-workspace-release.log -Tail 18; exit $result' in D:\flowscale
 succeeded in 52678ms:
repeat     13.05->13.05 (+0.00)  99.00->99.00 (+0.00)  20.81->20.81 (+0.00)  13.47->13.47 (+0.00)  23.53->23.53 (+0.00)
crossfade  14.62->14.62 (+0.00)  99.00->99.00 (+0.00)  22.33->22.33 (+0.00)  15.16->15.16 (+0.00)  26.75->26.75 (+0.00)
b100       22.58->22.60 (+0.02)  99.00->99.00 (+0.00)  22.79->22.85 (+0.06)  20.96->21.12 (+0.16)  33.06->33.13 (+0.07)
b50        22.77->22.83 (+0.06)  99.00->99.00 (+0.00)  22.94->22.98 (+0.04)  23.01->23.03 (+0.02)  32.40->32.40 (+0.00)
b25        18.98->19.30 (+0.32)  99.00->99.00 (+0.00)  22.46->22.49 (+0.03)  19.18->19.17 (-0.01)  32.10->32.10 (+0.00)
perf25     19.01->19.33 (+0.32)  99.00->99.00 (+0.00)  22.47->22.51 (+0.04)  19.34->19.34 (+0.00)  32.31->32.32 (+0.01)
low25      14.76->17.01 (+2.25)  70.85->71.47 (+0.62)  22.33->22.26 (-0.07)  15.24->16.47 (+1.23)  32.02->32.02 (+0.00)
low25  speed    8: expect (-8,-2) mean (-7.73,-1.85) within 0.5px 90.7%
low25  speed   -8: expect (8,2) mean (7.67,2.00) within 0.5px 81.1%
low25  speed   16: expect (-16,-4) mean (-16.00,-4.00) within 0.5px 99.8%
low25  speed  -16: expect (16,4) mean (16.00,4.00) within 0.5px 99.9%
low25  speed   48: expect (-48,-12) mean (-47.71,-11.93) within 0.5px 98.9%

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python target/q2-make-patch.py 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; git apply 
--check --reverse '--include=crates/**' flowscale-hub/patches/q2-temporal.diff; git -C 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench' apply 
--check -p2 '--include=src/**' D:/flowscale/flowscale-hub/patches/q2-temporal.diff; git -C target/q2-bench apply 
--check --reverse -p2 '--include=src/**' D:/flowscale/flowscale-hub/patches/q2-temporal.diff; git apply --stat 
flowscale-hub/patches/q2-temporal.diff" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target'; cargo clippy --manifest-path target/q2-bench/Cargo.toml --release 
--bins --offline -- -D warnings *> target/q2-v3-bench-clippy.log; "'$benchResult=$LASTEXITCODE; Get-Content 
target/q2-v3-bench-clippy.log -Tail 15; cargo clippy --workspace --all-targets -- -D warnings *> 
target/q2-v3-workspace-clippy.log; $workspaceResult=$LASTEXITCODE; Get-Content target/q2-v3-workspace-clippy.log -Tail 
20; if ($benchResult) { exit $benchResult }; exit $workspaceResult' in D:\flowscale
 succeeded in 993ms:
 crates/flowscale-gpu/src/lib.rs              |   48 +++++++++++----
 crates/flowscale-gpu/src/stage2_tests.rs     |   28 +++++++++
 crates/flowscale-gpu/shaders/motion_est.hlsl |   82 +++++++++++++++++++++++++-
 flowscale-bench/src/bin/fg_breakdown.rs      |    2 -
 flowscale-bench/src/bin/fg_quality.rs        |   45 +++++++++-----
 flowscale-bench/src/bin/fg_real.rs           |    2 -
 flowscale-bench/src/bin/swapchain_probe.rs   |    2 -
 flowscale-bench/src/main.rs                  |    2 -
 flowscale-bench/src/scene.rs                 |   12 ++--
 9 files changed, 179 insertions(+), 44 deletions(-)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'FAILED|"'^error:|''^warning:|low_end_temporal|test 
result:'"' target/q2-v3-workspace-remainder.log | Select-Object -Last 24; Get-Content target/q2-v3-mv-plain.log -Tail 
5; Get-Content target/q2-v3-mv.log -Tail 5; Get-Process flowscale_gpu*,cargo,fxc -ErrorAction SilentlyContinue | 
Format-Table Name,Id,CPU" in D:\flowscale
 succeeded in 697ms:
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.50s
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
183:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 5.37s
190:test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok
low25  speed    8: expect (-8,-2) mean (-7.73,-1.85) within 0.5px 90.7%
low25  speed   -8: expect (8,2) mean (7.67,2.00) within 0.5px 81.1%
low25  speed   16: expect (-16,-4) mean (-16.00,-4.00) within 0.5px 99.8%
low25  speed  -16: expect (16,4) mean (16.00,4.00) within 0.5px 99.9%
low25  speed   48: expect (-48,-12) mean (-47.71,-11.93) within 0.5px 98.9%
low25  speed    8: expect (-8,-2) mean (-2.46,-0.49) within 0.5px 5.8%
low25  speed   -8: expect (8,2) mean (5.23,1.46) within 0.5px 1.8%
low25  speed   16: expect (-16,-4) mean (-3.29,0.74) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.45,5.75) within 0.5px 0.4%
low25  speed   48: expect (-48,-12) mean (-2.20,-0.45) within 0.5px 0.0%

Name                              Id    CPU
----                              --    ---
cargo                          13700   0.36
cargo                          27600   0.17
cargo                          35020   0.05
cargo                          36228   0.52
flowscale_gpu-998d10db679b684f 20036 130.91
fxc                            25072  50.39


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem target/debug/deps,target/release/deps -Filter 
'flowscale_core-*.exe' | Select Name,DirectoryName,LastWriteTime; rg -n 'temporal_noise|SceneCut|Occlusion' 
crates/flowscale-gpu/src/stage2_tests.rs | Select -First 8; Get-Content target/q2-v3-workspace-remainder.log -Tail 14" 
in D:\flowscale
 succeeded in 734ms:

Name                                DirectoryName                    LastWriteTime
----                                -------------                    -------------
flowscale_core-15f430cebd7adb32.exe D:\flowscale\target\debug\deps   11/17/2026 7:59:40 PM
flowscale_core-19389ff77236b848.exe D:\flowscale\target\debug\deps   11/14/2026 2:16:41 PM
flowscale_core-2ce9a1be91eed8a7.exe D:\flowscale\target\debug\deps   11/17/2026 9:32:18 PM
flowscale_core-4181884878a3cab7.exe D:\flowscale\target\debug\deps   11/16/2026 9:12:12 PM
flowscale_core-420ecce11237140f.exe D:\flowscale\target\debug\deps   11/14/2026 2:00:25 PM
flowscale_core-50690e887a10c4d4.exe D:\flowscale\target\debug\deps   11/22/2026 1:39:23 AM
flowscale_core-58253555a7b866d0.exe D:\flowscale\target\debug\deps   11/21/2026 11:45:27 AM
flowscale_core-73ab18415ec0e752.exe D:\flowscale\target\debug\deps   11/16/2026 7:20:49 AM
flowscale_core-b47da9e853cacb65.exe D:\flowscale\target\debug\deps   11/16/2026 7:31:22 AM
flowscale_core-b81e45f7a0493e29.exe D:\flowscale\target\debug\deps   11/14/2026 12:12:12 PM
flowscale_core-ce3302eb0981bb84.exe D:\flowscale\target\debug\deps   11/16/2026 12:04:21 AM
flowscale_core-f092a4662b772fc1.exe D:\flowscale\target\debug\deps   11/16/2026 7:30:32 AM
flowscale_core-f4b33c9c54742505.exe D:\flowscale\target\debug\deps   11/22/2026 2:48:16 AM
flowscale_core-a937c9991b546759.exe D:\flowscale\target\release\deps 11/16/2026 6:18:44 PM
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok

test result: ok. 28 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 87.01s

     Running tests\shader_audit.rs (target\debug\deps\shader_audit-218ce6a61a0017dc.exe)

running 3 tests


 succeeded in 205747ms:
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.50s
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
183:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 5.37s
190:test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok
219:test result: ok. 28 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 87.01s
228:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.91s
251:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
260:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
266:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
272:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
278:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
284:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
290:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
296:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
302:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$exe=(Resolve-Path 
target/debug/deps/flowscale_core-50690e887a10c4d4.exe).Path; & $exe --list | Select-String 
'"'live_session_activate_toggle_and_uninit'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
"'$p=Start-Process -FilePath $exe -ArgumentList 
'"'tests::live_session_activate_toggle_and_uninit','--exact','--nocapture' -WindowStyle Hidden -PassThru 
-RedirectStandardOutput target/q2-before-live-test.log -RedirectStandardError target/q2-before-live-test-stderr.log; 
if (-not "'$p.WaitForExit(25000)) { "Pre-change live-window test exceeded 25 seconds"; Stop-Process -Id $p.Id 
-ErrorAction SilentlyContinue } else { "Pre-change live-window test exit $($p.ExitCode)" }; Get-Content 
target/q2-before-live-test.log,target/q2-before-live-test-stderr.log -Tail 15' in D:\flowscale
 succeeded in 1712ms:

tests::live_session_activate_toggle_and_uninit: test
Pre-change live-window test exit 0

running 1 test
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.85s

WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$exe=(Resolve-Path 
target/debug/deps/flowscale_core-f4b33c9c54742505.exe).Path; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; $p=Start-Process -FilePath $exe -ArgumentList 
'"'tests::live_session_activate_toggle_and_uninit','--exact','--nocapture' -WindowStyle Hidden -PassThru 
-RedirectStandardOutput target/q2-after-live-test.log -RedirectStandardError target/q2-after-live-test-stderr.log; if 
(-not "'$p.WaitForExit(25000)) { "Current live-window test exceeded 25 seconds"; Stop-Process -Id $p.Id -ErrorAction 
SilentlyContinue; exit 1 } else { "Current live-window test exit $($p.ExitCode)" }; Get-Content 
target/q2-after-live-test.log,target/q2-after-live-test-stderr.log -Tail 15; exit $p.ExitCode' in D:\flowscale
 succeeded in 1659ms:
Current live-window test exit 0

running 1 test
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.95s

WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v3-workspace-remainder.log -Tail 22; 
Get-Content target/q2-v3-release-test-build.log -Tail 10; Get-Content target/q2-v3-workspace-clippy.log -Tail 8 
-ErrorAction SilentlyContinue; Get-Process cargo,fxc,shader_audit*,flowscale_vulkan* -ErrorAction SilentlyContinue | 
Format-Table Name,Id,CPU' in D:\flowscale
 succeeded in 619ms:
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_gpu

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 34s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name     Id   CPU
----     --   ---
cargo  6752  0.33
cargo 31472  0.08
cargo 36356  0.30
fxc   34556 14.02


 succeeded in 120138ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 34s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 24.69s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; foreach ($preset in @('"'Balanced','Low')) { if ("'$preset 
-eq '"'Low') { "'$env:Q2_LOW_TIMING='"'1' }; foreach ("'$run in 1..2) { & target/release/examples/q2_warm_timing.exe > 
"target/q2-v3-steady-$preset-$run.log"; if ($LASTEXITCODE) { exit $LASTEXITCODE }; Get-Content 
"target/q2-v3-steady-$preset-$run.log" } }; cargo test -p flowscale-gpu --release 
low_end_temporal_history_tracks_pan_beyond_local_radius -- --nocapture *> target/q2-v3-focused.log; if ($LASTEXITCODE) 
{ Get-Content target/q2-v3-focused.log -Tail 24; exit $LASTEXITCODE }; foreach ($preset in @('"'Balanced','Low')) { if 
("'$preset -eq '"'Low') { "'$env:FLOWSCALE_BENCH_PRESET='"'Low'; "'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25' }; foreach 
("'$run in 1..2) { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture 
*> "target/q2-v3-timing-$preset-$run.log"; $result=$LASTEXITCODE; Get-Content "target/q2-v3-timing-$preset-$run.log" | 
Select-String '"'median|error:|panicked'; if ("'$result) { exit $result } } }' in D:\flowscale
 succeeded in 20793ms:
Balanced steady pair: 1.678 ms (motion 1.205, interpolation 0.473, 21 samples)
Balanced steady pair: 1.680 ms (motion 1.206, interpolation 0.474, 21 samples)
Low steady pair: 0.689 ms (motion 0.323, interpolation 0.367, 21 samples)
Low steady pair: 0.689 ms (motion 0.324, interpolation 0.366, 21 samples)

NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.671 ms (motion 1.203, 
interpolation 0.468, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.201, 
interpolation 0.472, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.667 ms (motion 0.364, interpolation 
0.303, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.667 ms (motion 0.364, interpolation 
0.303, upscale 0.042) (28 samples)


codex
The early exit brought steady-pair Low timing down to 0.689 ms in both runs, with the same quality scores. The 
live-window test also passed in isolation when launched as a hidden process. I’ll use that launch method to rerun the 
full workspace command with only the requested skip.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-v3-focused.log -Tail 12; Get-ChildItem 
target/q2-v3-timing-*.log -ErrorAction SilentlyContinue | Select Name,Length; Get-Content 
target/q2-v3-workspace-release.log -Tail 15; Get-Content target/q2-v3-bench-clippy.log -Tail 12; Get-Content 
target/q2-v3-workspace-clippy.log -Tail 12 -ErrorAction SilentlyContinue; Get-Process cargo,fxc -ErrorAction 
SilentlyContinue | Format-Table Name,Id,CPU' in D:\flowscale
 succeeded in 667ms:

running 1 test
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.86s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


Name                        Length
----                        ------
q2-v3-timing-Balanced-1.log    698
q2-v3-timing-Balanced-2.log    698
q2-v3-timing-Low-1.log         693
q2-v3-timing-Low-2.log         693
    Blocking waiting for file lock on build directory
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 24.69s
    Blocking waiting for file lock on build directory
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 04s
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)


Name     Id   CPU
----     --   ---
cargo 31472  0.08
cargo 36356  0.31
fxc   34556 64.94


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$env:RUST_TEST_THREADS='"'1'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
"'$q2Args=@('"'test','--workspace','--no-fail-fast','--','--skip','stage2_dark_pill_midpoint'); "'$p=Start-Process 
-FilePath (Get-Command cargo.exe).Source -ArgumentList $q2Args -WorkingDirectory D:/flowscale -WindowStyle Hidden 
-PassThru -RedirectStandardOutput target/q2-workspace-final.log -RedirectStandardError 
target/q2-workspace-final-stderr.log; "Workspace cargo PID $($p.Id)"; $p.WaitForExit(); $result=$p.ExitCode; rg -n 
'"'FAILED|low_end_temporal|live_session_activate|test result:' target/q2-workspace-final.log | Select -First 14; rg -n 
'"'^error:|''^warning:'"' target/q2-workspace-final-stderr.log; exit "'$result' in D:\flowscale
 succeeded in 153920ms:
    Blocking waiting for file lock on build directory
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-bench v0.1.0 (D:\flowscale\target\q2-bench)
    Finished `release` profile [optimized] target(s) in 1m 04s
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 28s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-workspace-final.log -Tail 15; Get-Content 
target/q2-workspace-final-stderr.log -Tail 10; Get-FileHash target/q2-v2-quality.log,target/q2-v3-quality.log | Select 
Hash; py -3.14 -m graphify update .' in D:\flowscale
 exited 1 in 729ms:
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::committed_output_pacing_is_monotonic_across_late_step0_readiness ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::cursor_fallback_uses_the_frame_being_presented ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::live_session_activate_toggle_and_uninit ... 
    Blocking waiting for file lock on build directory
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.37s
     Running unittests src\lib.rs (target\debug\deps\flowscale_abi-13b93a76d751b8f4.exe)
     Running unittests src\main.rs (target\debug\deps\flowscale-1f40e76a3cf382f2.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_capture-df3f39961de1e308.exe)
     Running unittests src\main.rs (target\debug\deps\flowscale_cli-85d3bcd18706613d.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_config-c715f085773cbe4c.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)

C:\Python314\python.exe: No module named graphify
Hash
----
ADAF5E7A625247E82F9B072203BE6CD74FC291FB210DAC726E333F94693FED49
ADAF5E7A625247E82F9B072203BE6CD74FC291FB210DAC726E333F94693FED49


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Process cargo,flowscale_core* -ErrorAction SilentlyContinue 
| Format-List Id,Name,StartTime,Path; Get-Date -Format o; Get-Item target/q2-workspace-final.log | Select 
LastWriteTime,Length' in D:\flowscale
 succeeded in 569ms:

Id        : 30640
Name      : cargo
StartTime : 11/22/2026 2:51:48 AM
Path      : C:\Users\garvana\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe

Id        : 20136
Name      : flowscale_core-f4b33c9c54742505
StartTime : 
Path      : 

Id        : 35200
Name      : flowscale_core-f4b33c9c54742505
StartTime : 11/22/2026 2:51:58 AM
Path      : D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe

2026-11-22T02:52:33.9389365+02:00

LastWriteTime         Length
-------------         ------
11/22/2026 2:52:00 AM   9815


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Id 30640,35200 -ErrorAction SilentlyContinue; 
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; $env:RUST_TEST_THREADS='"'1'; 
"'$env:RUST_TEST_NOCAPTURE='"'1'; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
"'$q2Args=@('"'test','--workspace','--no-fail-fast','--','--skip','stage2_dark_pill_midpoint'); "'$p=Start-Process 
-FilePath (Get-Command cargo.exe).Source -ArgumentList $q2Args -WorkingDirectory D:/flowscale -WindowStyle Hidden 
-PassThru -RedirectStandardOutput target/q2-workspace-nocapture.log -RedirectStandardError 
target/q2-workspace-nocapture-stderr.log; $p.WaitForExit(); $result=$p.ExitCode; rg -n 
'"'FAILED|low_end_temporal|live_session_activate|test result:' target/q2-workspace-nocapture.log | Select -First 16; 
rg -n '"'^error:|''^warning:'"' target/q2-workspace-nocapture-stderr.log; exit "'$result' in D:\flowscale
 exited -1 in 60896ms:
Workspace cargo PID 29268
7:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
37:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
70:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s
80:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
129:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
150:test tests::live_session_activate_toggle_and_uninit ... 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q2-workspace-nocapture.log -Tail 14; 
Get-Content target/q2-workspace-nocapture-stderr.log -Tail 16; Get-Process cargo,flowscale_core* -ErrorAction 
SilentlyContinue | Format-Table Id,Name,CPU' in D:\flowscale
 succeeded in 586ms:
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::committed_output_pacing_is_monotonic_across_late_step0_readiness ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::cursor_fallback_uses_the_frame_being_presented ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::live_session_activate_toggle_and_uninit ... 
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
     Running unittests src\lib.rs (target\debug\deps\flowscale_abi-13b93a76d751b8f4.exe)
     Running unittests src\main.rs (target\debug\deps\flowscale-1f40e76a3cf382f2.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_capture-df3f39961de1e308.exe)
DXGI recovery fixture requires desktop duplication: DXGI duplication init failed: Access is denied. (0x80070005)
WGC offscreen fixture unavailable: WGC unsupported or init failed: The specified service does not exist as an 
installed service. (0x80070424)
     Running unittests src\main.rs (target\debug\deps\flowscale_cli-85d3bcd18706613d.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_config-c715f085773cbe4c.exe)
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)
FlowScale capture backend: Dxgi
FlowScale capture backend: Dxgi
FlowScale capture backend: Wgc
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI profile produced a frame via Gdi
FlowScale session stopped: cannot read target client bounds

   Id Name                             CPU
   -- ----                             ---
29828 cargo                           0.36
32488 flowscale_core-f4b33c9c54742505     
33864 flowscale_core-f4b33c9c54742505 2.30


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Id 29828,33864 -ErrorAction SilentlyContinue; 
$env:RUST_TEST_THREADS='"'1'; "'$env:RUST_TEST_NOCAPTURE='"'1'; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; "'$exe=(Resolve-Path target/debug/deps/flowscale_core-50690e887a10c4d4.exe).Path; $p=Start-Process 
-FilePath $exe -WindowStyle Hidden -PassThru -RedirectStandardOutput target/q2-before-core-suite.log 
-RedirectStandardError target/q2-before-core-suite-stderr.log; if (-not $p.WaitForExit(30000)) { "Pre-change core 
suite exceeded 30 seconds"; Stop-Process -Id $p.Id -ErrorAction SilentlyContinue } else { "Pre-change core suite exit 
$($p.ExitCode)" }; Get-Content target/q2-before-core-suite.log -Tail 12; Get-Content 
target/q2-before-core-suite-stderr.log -Tail 10' in D:\flowscale
 exited -1 in 38089ms:
7:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
37:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
70:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s
80:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
129:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
150:test tests::live_session_activate_toggle_and_uninit ... 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q2Sections=[ordered]@{'"'Warmed baseline 
PSNR'='q2-final-before-quality.log';'Temporal PSNR'='q2-v3-quality.log';'Baseline MV_CHECK with 
SCENE_PLAIN=1'='q2-final-before-mv-plain.log';'Temporal MV_CHECK with SCENE_PLAIN=1'='q2-v3-mv-plain.log';'Baseline 
MV_CHECK on layered HUD panel'='q2-final-before-mv.log';'Temporal MV_CHECK on layered HUD panel'='q2-v3-mv.log'}; 
"'$q2Lines=foreach ($section in $q2Sections.GetEnumerator()) { $section.Key; Get-Content "target/$($section.Value)"; 
'"'' }; "'$q2Lines | Set-Content target/q2-quality-results.txt; rg -n '"'"'^[0-9]+:|test result: FAILED'"' 
target/q2-v3-workspace-remainder.log | Select -Last 8; Get-Content target/q2-before-core-suite.log -Tail 6" in 
D:\flowscale
 succeeded in 641ms:
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::live_session_activate_toggle_and_uninit ... 

 succeeded in 30613ms:
Pre-change core suite exceeded 30 seconds
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::cursor_fallback_uses_the_frame_being_presented ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::live_session_activate_toggle_and_uninit ... 
FlowScale capture backend: Dxgi
FlowScale capture backend: Dxgi
FlowScale capture backend: Wgc
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI profile produced a frame via Gdi
FlowScale session stopped: cannot read target client bounds

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Item 
flowscale-hub/patches/q2-temporal.diff,target/q2-quality-results.txt | Select Name,Length; git apply --check --reverse 
'--include=crates/**' flowscale-hub/patches/q2-temporal.diff; rg -n '"'^error:|''^warning:'"' 
target/q2-v3-workspace-clippy.log target/q2-v3-bench-clippy.log target/q2-v3-workspace-release.log" in D:\flowscale
 exited 1 in 734ms:

Name                   Length
----                   ------
q2-temporal.diff        24640
q2-quality-results.txt   8978


codex
Applied temporal motion predictors in FlowScale and saved the [unified 
diff](D:/flowscale/flowscale-hub/patches/q2-temporal.diff). The fine pass reuses the previous cell and four neighbors, 
rejects low-confidence history, and uses a wide seed to start Low tracking.

| Scene PSNR | b100 | b50 | b25 | perf25 | low25 |
|---|---:|---:|---:|---:|---:|
| Before → after | 22.58 → 22.60 | 22.77 → 22.83 | 18.98 → 19.30 | 19.01 → 19.33 | 14.76 → 17.01 |

Worst HUD change was −0.07 dB. Low25 plain-pan accuracy at +8/+16 px/frame rose from 0%/0% to 90.7%/99.8%. 
Layered-panel accuracy reached 5.8%/0%. [Full PSNR and MV results](D:/flowscale/target/q2-quality-results.txt)  
GPU medians in ms (two runs) — Balanced 1.674/1.672 → 1.671/1.673, Low 0.610/0.607 → 0.667/0.667. Steady-pair Low 
reached 0.689 ms in both runs.  
The 40 px pan test, strict Clippy for both crates, FXC `/WX`, and the release build passed.  
The exact workspace suite stalled at `live_session_activate_toggle_and_uninit` on both the pre-change and patched 
builds. That test passed in isolation, and the remaining suite passed with the requested dark-pill skip.  
The sandbox blocked edits to the external bench, so its verified changes are staged and included in the patch. 
Graphify was unavailable.


tokens used
189,250
Applied temporal motion predictors in FlowScale and saved the [unified diff](D:/flowscale/flowscale-hub/patches/q2-temporal.diff). The fine pass reuses the previous cell and four neighbors, rejects low-confidence history, and uses a wide seed to start Low tracking.

| Scene PSNR | b100 | b50 | b25 | perf25 | low25 |
|---|---:|---:|---:|---:|---:|
| Before → after | 22.58 → 22.60 | 22.77 → 22.83 | 18.98 → 19.30 | 19.01 → 19.33 | 14.76 → 17.01 |

Worst HUD change was −0.07 dB. Low25 plain-pan accuracy at +8/+16 px/frame rose from 0%/0% to 90.7%/99.8%. Layered-panel accuracy reached 5.8%/0%. [Full PSNR and MV results](D:/flowscale/target/q2-quality-results.txt)  
GPU medians in ms (two runs) — Balanced 1.674/1.672 → 1.671/1.673, Low 0.610/0.607 → 0.667/0.667. Steady-pair Low reached 0.689 ms in both runs.  
The 40 px pan test, strict Clippy for both crates, FXC `/WX`, and the release build passed.  
The exact workspace suite stalled at `live_session_activate_toggle_and_uninit` on both the pre-change and patched builds. That test passed in isolation, and the remaining suite passed with the requested dark-pill skip.  
The sandbox blocked edits to the external bench, so its verified changes are staged and included in the patch. Graphify was unavailable.



