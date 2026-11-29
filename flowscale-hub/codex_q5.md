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
session id: 01a20121-1c87-7f02-9e3e-5cdf21f71c14
--------
user
Make FlowScale's 100% flow scale (the user's actual setting: Balanced, lsfg_flow_scale 100, DXGI, x2) at least as good 
as 50% and cheaper. Follow D:\flowscale\AGENTS.md (root cause, smallest complete diff, zero clippy warnings, fxc /WX, 
focused test). Work only in D:\flowscale\crates\flowscale-gpu. Stop flowscale.exe before cargo test/build. Current 
tree = accepted q4 (snapshot D:\flowscale-snapshots\accepted-4-q4).

MEASURED (Claude; fg_quality scene PSNR, pipelines warmed with the previous pair; bench crate 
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
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
I’ll use the Graphify and Ponytail skills to trace Balanced at 100%, then measure candidate fixes against q4 and keep 
source edits inside `flowscale-gpu`.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content AGENTS.md, RTK.md -TotalCount 125' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 90; Get-Content C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md 
-TotalCount 130' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'stage2_dark|motion_est|oracle 
flow|accepted-4|fg_quality|balanced_1080p' C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "git status --short; Get-ChildItem 
'D:/flowscale-snapshots/accepted-4-q4' -Name; Get-ChildItem 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench' -Name" in 
D:\flowscale
 succeeded in 419ms:
14:- stage2_dark_pill_midpoint, motion_est.hlsl, frame_interp.hlsl, oracle flow, 1.80 ms, 1.95 ms, WGC, 
empty_queue_wait_preserves_capture_failure_wake, Graphify, rtk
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
32:- Do not claim the HUD issue or workspace suite is fixed. Continue with estimated and oracle flow, per-feature 
image scoring, thin icons and moving-world controls; visual CS2 quality is still imperfect. [Task 1]

 succeeded in 518ms:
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

 succeeded in 518ms:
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

 succeeded in 650ms:
fatal: not a git repository (or any of the parent directories): .git
crates
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query \"MotionEstimator estimate 
balanced motion grid fine stages measure_fg_stages\" *> \""'$env:TEMP/flowscale-q5-graph.log"; Get-Content 
"$env:TEMP/flowscale-q5-graph.log" -TotalCount 34' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$b/Cargo.toml"; Get-ChildItem "$b/target/release" -Filter '"'fg*.exe' | Select-Object -ExpandProperty 
Name; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; nvidia-smi --query-gpu=name,memory.free 
--format=csv" in D:\flowscale
 succeeded in 632ms:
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
fg_breakdown.exe
fg_errmap.exe
fg_quality.exe
fg_real.exe
fg_session_sim.exe
name, memory.free [MiB]
NVIDIA GeForce RTX 4060 Laptop GPU, 6719 MiB

 succeeded in 857ms:
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'measure_fg_stages|balanced_1080p_motion|flow_scale|motion_est' crates/flowscale-gpu/src -g '*.rs' | Select-Object 
-First 95; Get-ChildItem crates/flowscale-gpu/shaders -Name; Get-ChildItem graphify-out -Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem 
D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu -Recurse -File | ForEach-Object { 
$p=$_.FullName.Replace('"'D:\\flowscale-snapshots\\accepted-4-q4','D:\\flowscale'); if ("'!(Test-Path $p) -or 
(Get-FileHash $p).Hash -ne (Get-FileHash $_.FullName).Hash) {$_.FullName} }; Get-ChildItem -Name 
.cargo,flowscale-hub/patches -ErrorAction SilentlyContinue' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; rg -n 
'args|MV_CHECK|b100|\\.rgba|\\.bmp|read_dir' \""'$b/src/bin/fg_*.rs" --glob '"'*.rs'; Get-ChildItem 
target/release/deps -Filter 'flowscale_gpu*.exe' | Select-Object -ExpandProperty Name; where.exe fxc; py -0p" in 
D:\flowscale
 succeeded in 622ms:
crates/flowscale-gpu/src\stage2_tests.rs:60:            let pipeline = 
ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:70:                    
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:117:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 
25).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:120:                .dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, 
search_radius_for_fg_size(preset))
crates/flowscale-gpu/src\stage2_tests.rs:149:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 
pct).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:156:                    pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, 
h, radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:182:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 
25).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:185:        pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, 
LOW_END_SEARCH_RADIUS).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:201:    pipeline.dispatch_motion_est(&ctx, &frames[1], &frames[2], w, h, 
LOW_END_SEARCH_RADIUS).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:210:    let pipeline = 
ComputePipeline::new_with_flow_scale(&ctx,w,h,50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:217:        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:250:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:286:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 
50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:321:    let pipeline = 
ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:329:        
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:358:    let pipeline = 
ComputePipeline::new_with_flow_scale(&ctx,64,64,50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:367:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,64,64,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:400:    let 
pipeline=ComputePipeline::new_with_flow_scale(&ctx,side,side,50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:411:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:431:    
pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:451:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:512:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:557:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:609:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:629:    pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:652:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, 
height, 50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:671:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:721:    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 
50).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:740:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:76:const MOTION_EST_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est_coarse.cso"));
crates/flowscale-gpu/src\lib.rs:78:    include_bytes!(concat!(env!("OUT_DIR"), "/motion_est_coarse_layer.cso"));
crates/flowscale-gpu/src\lib.rs:79:pub const MOTION_EST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est.cso"));
crates/flowscale-gpu/src\lib.rs:1319:pub fn measure_fg_stages(ctx: &D3d11Context, w: u32, h: u32, flow_scale_pct: i32, 
search_radius: i32, frames: usize)
crates/flowscale-gpu/src\lib.rs:1321:    let pipeline = ComputePipeline::new_with_flow_scale(ctx, w, h, 
flow_scale_pct)?;
crates/flowscale-gpu/src\lib.rs:1339:        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
crates/flowscale-gpu/src\lib.rs:1572:    cs_motion_est: ID3D11ComputeShader,
crates/flowscale-gpu/src\lib.rs:1573:    cs_motion_est_coarse: ID3D11ComputeShader,
crates/flowscale-gpu/src\lib.rs:1574:    cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
crates/flowscale-gpu/src\lib.rs:1627:        Self::new_with_flow_scale(ctx, width, height, 100)
crates/flowscale-gpu/src\lib.rs:1630:    /// Creates the compute pipeline with optical-flow grid scaled by 
`flow_scale_pct` (`25..=100`).
crates/flowscale-gpu/src\lib.rs:1631:    pub fn new_with_flow_scale(
crates/flowscale-gpu/src\lib.rs:1635:        flow_scale_pct: i32,
crates/flowscale-gpu/src\lib.rs:1637:        let pct = flow_scale_pct.clamp(25, 100) as u32;
crates/flowscale-gpu/src\lib.rs:1696:            cs_motion_est: ctx.create_compute_shader(MOTION_EST_DXBC)?,
crates/flowscale-gpu/src\lib.rs:1697:            cs_motion_est_coarse: 
ctx.create_compute_shader(MOTION_EST_COARSE_DXBC)?,
crates/flowscale-gpu/src\lib.rs:1698:            cs_motion_est_coarse_layer: (width > 24 * coarse_width)
crates/flowscale-gpu/src\lib.rs:1879:    pub fn dispatch_motion_est(
crates/flowscale-gpu/src\lib.rs:1940:            let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
crates/flowscale-gpu/src\lib.rs:1942:                .unwrap_or(&self.cs_motion_est_coarse);
crates/flowscale-gpu/src\lib.rs:1977:            ctx.context.CSSetShader(&self.cs_motion_est, None);
crates/flowscale-gpu/src\lib.rs:2243:            ("motion_est", MOTION_EST_DXBC),
crates/flowscale-gpu/src\lib.rs:2280:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, 128, 128, 
50).unwrap();
crates/flowscale-gpu/src\lib.rs:2325:            .dispatch_motion_est(&ctx, &in_srv, &in_srv, 64, 64, 8)
crates/flowscale-gpu/src\lib.rs:2384:            pipeline.dispatch_motion_est(&ctx, &prev, curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:2395:        let low_scale = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 
25).unwrap();
crates/flowscale-gpu/src\lib.rs:2783:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, 128, 128, 
25).unwrap();
crates/flowscale-gpu/src\lib.rs:2786:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, 
LOW_END_SEARCH_RADIUS).unwrap();
crates/flowscale-gpu/src\lib.rs:2788:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, 8).unwrap();
crates/flowscale-gpu/src\lib.rs:2804:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 
50).unwrap();
crates/flowscale-gpu/src\lib.rs:2861:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
search_radius_for_fg_size(FrameGenerationSize::Balanced))
crates/flowscale-gpu/src\lib.rs:2862:            .expect("dispatch_motion_est failed");
crates/flowscale-gpu/src\lib.rs:2967:            pipeline.dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:3010:    fn balanced_1080p_motion_interp_timing() {
crates/flowscale-gpu/src\lib.rs:3017:        let flow_scale = std::env::var("FLOWSCALE_BENCH_FLOW_SCALE")
crates/flowscale-gpu/src\lib.rs:3019:        assert!((25..=100).contains(&flow_scale));
crates/flowscale-gpu/src\lib.rs:3026:        let t = measure_fg_stages(&ctx, w, h, flow_scale, radius, 36).unwrap();
crates/flowscale-gpu/src\lib.rs:3029:            "{}: {h}p {preset} {flow_scale}% motion + interpolation median 
{median:.3} ms (motion {:.3}, interpolation {:.3}, upscale {:.3}) ({} samples)",
crates/flowscale-gpu/src\lib.rs:3032:        if h == 1080 && flow_scale == 50 && preset == "Balanced" {
crates/flowscale-gpu/src\lib.rs:3043:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, 128, 128, 
50).unwrap();
crates/flowscale-gpu/src\lib.rs:3059:                .dispatch_motion_est(&ctx, &prev_srv, &curr_srv, 128, 128, 8)
crates/flowscale-gpu/src\lib.rs:3229:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 
100).unwrap();
crates/flowscale-gpu/src\lib.rs:3384:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 
50).unwrap();
crates/flowscale-gpu/src\lib.rs:3446:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 8)
crates/flowscale-gpu/src\lib.rs:3511:        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 
50).unwrap();
crates/flowscale-gpu/src\lib.rs:3556:            .dispatch_motion_est(
anime4k_restore.hlsl
bicubic_cas.hlsl
bilinear_sharp.hlsl
frame_interp.hlsl
ls1_detail.hlsl
motion_est.hlsl
motion_luma.hlsl
motion_smooth.hlsl
nearest.hlsl
nis_sharpen.hlsl
overlay_blend.hlsl
sdr_to_scrgb.hlsl
sgsr_mobile.hlsl
spatial_easu.hlsl
xbr_pixel.hlsl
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

 exited 1 in 790ms:
iter1-mmcss.diff
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter4-budget-swap.diff
iter5-hud.diff
q1-midpoint-flow.diff
q2-temporal.diff
q3-rigid.diff
q4-lowflow.diff

 succeeded in 983ms:
rg: C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_
*.rs: IO error for operation on C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch
/flowscale-bench/src/bin/fg_*.rs: The filename, directory name, or volume label syntax is incorrect. (os error 123)
flowscale_gpu-11e95defa930f5fe.exe
flowscale_gpu-d1d70165b1fb898c.exe
flowscale_gpu-f29630d37f47147b.exe
INFO: Could not find files for the given pattern(s).
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; rg -n 
'args|MV_CHECK|b100|read_dir' \""'$b/src/bin" -g '"'fg_*.rs'; Get-Content crates/flowscale-gpu/build.rs -TotalCount 
130; rg -n '"'^(void|float|int|uint|'"\\[numthreads|#if|#else|#endif|RWTexture|Texture)' 
crates/flowscale-gpu/shaders/motion_est.hlsl" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$l=Get-Content crates/flowscale-gpu/src/lib.rs; $l[1630..1720]; 
$l[1878..2007]; Get-Content flowscale-hub/graph.ps1 -TotalCount 80; Get-ChildItem -Force .git -ErrorAction 
SilentlyContinue | Select-Object -First 5' in D:\flowscale
 exited 1 in 582ms:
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
            // The two halves hold the midpoint and current-frame projections.
            let (_, srv, uav) =
                ctx.create_rw_texture(flow_width, 2 * flow_height, DXGI_FORMAT_R32_UINT)?;
            Some((srv, uav, ctx.create_constant_buffer::<InterpParams>()?))
        } else {
            None
        };
        // Default occlusion confidence to 1.0 so callers/tests populating `motion_tex` directly still interpolate 
cleanly.
        let init_occ = vec![1.0f32; (flow_width * flow_height) as usize];
        unsafe {
            ctx.context.UpdateSubresource(
                &occlusion_tex,
                0,
                None,
                init_occ.as_ptr().cast(),
                flow_width * 4,
                0,
            );
            ctx.context.UpdateSubresource(
                &raw_occlusion_tex,
                0,
                None,
                init_occ.as_ptr().cast(),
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
            cs_motion_est_coarse_layer: (width > 24 * coarse_width)
                .then(|| ctx.create_compute_shader(MOTION_EST_COARSE_LAYER_DXBC))
                .transpose()?,
            cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
            cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
            projected_flow,
            projection_motion: AtomicBool::new(true),
            cs_sdr_to_scrgb: ctx.create_compute_shader(SDR_TO_SCRGB_DXBC)?,
            upscale_cb: ctx.create_constant_buffer::<UpscaleParams>()?,
            motion_cb: ctx.create_constant_buffer::<MotionParams>()?,
            motion_history: Mutex::new(None),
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
            let coarse_params = MotionParams {
                frame_size: [w, h],
                flow_size: [self.coarse_width, self.coarse_height],
                search_radius: clamped_radius,
                block_radius: 2,
                pass_mode: 0,
                coarse_stride,
            };
            ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
            let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
                .filter(|_| use_pyramid)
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
                    use_history.then(|| self.motion_srv.clone()),
                    use_history.then(|| self.occlusion_srv.clone()),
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
                .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
            let null_uavs = [None, None];
            ctx.context
                .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
        *history = Some(MotionHistory {
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}

 succeeded in 793ms:
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_brea
kdown.rs:59:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_brea
kdown.rs:61:        configs = ["b100", "b50", "perf25", "low25"].map(String::from).to_vec();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_errm
ap.rs:45:    let args: Vec<String> = std::env::args().collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_errm
ap.rs:46:    let dir = std::path::PathBuf::from(&args[1]);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_errm
ap.rs:47:    let speed: f64 = args[2].parse().unwrap();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_errm
ap.rs:48:    let config = args.get(3).map_or("b50", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_errm
ap.rs:49:    let f: f64 = args.get(4).map_or(10.0, |s| s.parse().unwrap());
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:74:        let full_hd = std::env::args().any(|a| a == "1080");
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:460:/// `--attach <title> <b100|b50|b25|perf25|low25> <x2|a144> <secs> <label>`: real-game DXGI run.
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:462:fn run_attach(args: &[String]) -> bool {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:463:    let title = args.first().map_or("heaven", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:464:    let preset = args.get(1).map_or("b100", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:465:    let mode = args.get(2).map_or("x2", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:466:    let secs: f64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(30.0);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:467:    let label = args.get(4).map_or("run", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:549:    if std::env::args().any(|a| a == "--game") {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:552:    let all: Vec<String> = std::env::args().collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:557:    let args: Vec<String> = std::env::args().collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:558:    if let Some(i) = args.iter().position(|a| a == "--lowend") {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:559:        let fps = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(30);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_sess
ion_sim.rs:560:        let preset = args.get(i + 2).map_or("lowend", String::as_str);
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_qual
ity.rs:4://! Run: `cargo run --release --bin fg_quality [configs...]` (b100 b50 b25 perf25 low25).
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_qual
ity.rs:115:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_qual
ity.rs:117:        configs = ["b100", "b50", "b25", "perf25", "low25"].map(String::from).to_vec();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_qual
ity.rs:126:    if std::env::var_os("MV_CHECK").is_some() {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_qual
ity.rs:128:        for (c, flow, radius) in [("b100", 100, 8), ("b25", 25, 8), ("low25", 25, 4)] {
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_real
.rs:54:    let mut prefixes: Vec<String> = std::env::args().skip(1).collect();
C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin\fg_real
.rs:64:    let configs: [(&str, i32, i32); 5] = [("b100", 100, 8), ("b50", 50, 8), ("b25", 25, 8), ("perf25", 25, 5), 
("low25", 25, 4)];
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
                    src.display(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}
12:Texture2D<float4> PrevFrame : register(t0);
13:Texture2D<float4> CurrFrame : register(t1);
14:Texture2D<float4> CoarseMotion : register(t2);
15:Texture2D<float2> LumaPair : register(t3);
16:Texture2D<float2> PreviousMotion : register(t4);
17:Texture2D<float> PreviousOcclusion : register(t5);
19:RWTexture2D<float2> MotionVectors : register(u0);
20:RWTexture2D<float> OcclusionMask : register(u1);
21:RWTexture2D<float4> CoarseOutput : register(u2);
42:float Luma(float3 rgb)
47:float PrevAt(int2 position, bool isCoarse)
63:float CurrentAtFine(int2 position, bool cached, int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered)
86:float CurrentAtCoarse(int2 position)
108:float CoarseSad(CoarseRef ref, int2 center, int2 offset, int blockRadius, int patchStep, bool isCoarse, bool 
cached, int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered = false)
140:void PushCandidate(
170:float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
190:void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode, bool allowLayerSeed)
723:[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
724:void main(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
729:[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
730:void coarse(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
735:[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
736:void coarse_layer(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : 
SV_GroupThreadID)

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'crates/flowscale-gpu/shaders/motion_est.hlsl'; 
"'$l=Get-Content $p; $l[0..40]; $l[189..415]; $l[475..722]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$d="$env:TEMP/flowscale-q5"; New-Item -ItemType Directory -Force $d | Out-Null; $env:MV_CHECK='"'1'; & 
\""'$b/target/release/fg_quality.exe" *> "$d/q4-quality.log"; & "$b/target/release/fg_errmap.exe" "$d/q4-map100" 16 
b100 *> "$d/q4-map100.log"; & "$b/target/release/fg_errmap.exe" "$d/q4-map50" 16 b50 *> "$d/q4-map50.log"; & 
"$b/target/release/fg_breakdown.exe" b100 *> "$d/q4-breakdown.log"; & "$b/target/release/fg_real.exe" *> 
"$d/q4-real.log"; Get-Content "$d/q4-real.log" -Tail 12' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$b/src/bin/fg_real.rs" | Select-Object -Skip 46 -First 38; Get-ChildItem '"'C:/Program Files 
(x86)/Windows Kits/10/bin' -Name; Get-ChildItem \""'$env:USERPROFILE/.cargo/bin" -Filter '"'cargo*' | Select-Object 
-ExpandProperty Name; Get-ChildItem Env:CARGO*; Get-ChildItem . -Name | Select-Object -First 35" in D:\flowscale
 succeeded in 597ms:
// Clean-room multi-scale coarse-to-fine optical flow with occlusion confidence (cs_5_0).
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;     // Low two bits: coarse, pyramid fine, or low fine. Bits 2/3: history/low seed.
    uint CoarseStride; // pixel stride for coarse pass
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float4> CoarseMotion : register(t2);
Texture2D<float2> LumaPair : register(t3);
Texture2D<float2> PreviousMotion : register(t4);
Texture2D<float> PreviousOcclusion : register(t5);
SamplerState LinearClamp : register(s0);
RWTexture2D<float2> MotionVectors : register(u0);
RWTexture2D<float> OcclusionMask : register(u1);
RWTexture2D<float4> CoarseOutput : register(u2);

#define MAX_SEARCH_RADIUS 16
#define MAX_BLOCK_RADIUS 2
#define CACHE_MAX_DIM 96
#define FLOW_GROUP_SIZE 8

// Pack 2x fp16 luma values per uint (~18.4 KB for 96x96) for higher SM occupancy while still caching 50/75/100% flow 
scales.
groupshared uint CurrentTile[(CACHE_MAX_DIM * CACHE_MAX_DIM + 1) / 2];
groupshared int2 WideSeeds[4];
groupshared int2 WideOffsets[FLOW_GROUP_SIZE * FLOW_GROUP_SIZE];
groupshared float WideCosts[FLOW_GROUP_SIZE * FLOW_GROUP_SIZE];
groupshared int2 GroupIntMv[FLOW_GROUP_SIZE][FLOW_GROUP_SIZE];

struct CoarseRef
{
    float4 row0; // r00, r10, r20, r01
    float4 row1; // r11, r21, r02, r12
    float r22;
};

void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode, bool allowLayerSeed)
{
    int radius = clamp(SearchRadius, 1, MAX_SEARCH_RADIUS);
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

    if (isCoarse)
    {
        // A four-by-four lane tile searches one wide seed. Split the exhaustive grid
        // across its lanes and preserve row-major ties when reducing their winners.
        uint2 local = groupThreadId.xy & 3u;
        uint2 seedThread = groupThreadId.xy - local;
        uint2 seedCell = firstFlow + seedThread;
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

        int2 wideRefined = WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
        if (radius < 5)
        {
            CoarseOutput[tid.xy] = float4(wideRefined, wideRefined);
            return;
        }
        int2 center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
        // A shared wide seed spans four coarse cells per axis and can miss a narrow moving layer.
        if (allowLayerSeed)
        {
            uint2 lumaSize;
            LumaPair.GetDimensions(lumaSize.x, lumaSize.y);
            int2 base = center >> 2;
            float taps[9];
            [unroll] for (int y = -1; y <= 1; ++y)
                [unroll] for (int x = -1; x <= 1; ++x)
                    taps[(y + 1) * 3 + x + 1] =
                        LumaPair.Load(int3(clamp(base + int2(x, y) * 2, int2(0, 0), int2(lumaSize) - 1), 0)).x;
            const float maxLayerSad = 0.002f;
            float bestSad = min(maxLayerSad, WideSad(base, int2(0, 0), int2(lumaSize), taps, maxLayerSad));
            bestSad = min(bestSad, WideSad(base, wideRefined >> 2, int2(lumaSize), taps, bestSad));
            int2 layer = int2(0, 0);
            [loop] for (int distance = 6; distance <= 26 && bestSad > 0.0f; ++distance)
            {
                [unroll] for (int axis = 0; axis < 4; ++axis)
                {
                    int2 offset = axis < 2 ? int2(distance, 0) : int2(0, distance);
                    offset *= (axis & 1) == 0 ? 1 : -1;
                    int2 target = base + offset;
                    if (any(target < 0) || any(target >= int2(lumaSize))
                        || abs(taps[4] - LumaPair.Load(int3(target, 0)).y) >= bestSad)
                        continue;
                    float sad = WideSad(base, offset, int2(lumaSize), taps, bestSad);
                    if (sad < bestSad)
                    {
                        bestSad = sad;
                        layer = offset;
                    }
                }
            }
            if (any(layer != 0))
            {
                CoarseOutput[tid.xy] = float4(layer * 4, wideRefined);
                return;
            }
        }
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
                {
                    int2 nCoord = clamp(coarseCoord + nDirs[ni], int2(0, 0), int2(coarseDim) - 1);
                    float4 nMv = CoarseMotion.Load(int3(nCoord, 0));
                    int2 nCoarse = int2(round(nMv.xy));
                    int2 nWide = int2(round(nMv.zw));
                    if (any(nCoarse != coarseSeed) && any(nCoarse != wideSeed) && any(abs(nCoarse) > farGate))
                    {
                        float sad = CoarseSad(ref, center, nCoarse, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
                        PushCandidate(nCoarse, sad, cand0, sad0, cand1, sad1);
                        if (sad < nBestSad)
                        {
                            nBestSad = sad;
                            nBestSeed = nCoarse;
                        }
                    }
                    if (any(nWide != wideSeed) && any(nWide != coarseSeed) && any(nWide != nCoarse) && any(abs(nWide) 
> farGate))
                    {
                        float sad = CoarseSad(ref, center, nWide, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
                        PushCandidate(nWide, sad, cand0, sad0, cand1, sad1);
                        if (sad < nBestSad)
                        {
                            nBestSad = sad;
                            nBestSeed = nWide;
                        }
                    }
                }
                if (nBestSad < sadBeforeNeighbor)
                {
                    for (int sy = -1; sy <= 1; ++sy)
                    {
                        for (int sx = -1; sx <= 1; ++sx)
                        {
                            int2 offset = nBestSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, 
tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }
            }

            if (useLowSeed && sad0 > 0.005f)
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
                        if (seedSad <= 0.005f)
                            break;
                    }
                }
                if (any(seed != fineOffset))
                {
                    fineOffset = seed;
                    bestFineSad = seedSad;
                    // Near-exact history already has an integer match.
                    [loop] for (int y = -1; y <= 1 && seedSad > 0.005f; ++y)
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

 succeeded in 564ms:
}

fn psnr((s, n): (f64, f64)) -> f64 {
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
10.0.14393.0
10.0.15063.0
10.0.16299.0
10.0.17134.0
10.0.26100.0
arm64
chpe
conversion
x64
x86
Microsoft.DriverKit.Telemetry.dll
microsoft.windowskits.feedback.exe
wdksqmapi.dll
cargo-clippy.exe
cargo-fmt.exe
cargo-miri.exe
cargo.exe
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

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content "$d/q4-quality.log" 
-Tail 45; Get-Content "$d/q4-map100.log" -Tail 15; Get-Content "$d/q4-real.log" -Tail 12; Get-Command cargo,graphify 
-ErrorAction SilentlyContinue | Select-Object Source; rg -n '"'tid.xy >> 1|coarseCoord|searchRad' 
crates/flowscale-gpu/shaders/motion_est.hlsl" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; 
$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
New-Item -ItemType Directory -Force \""'$d/bench" | Out-Null; Copy-Item "$b/Cargo.toml","$b/Cargo.lock","$b/src" 
"$d/bench" -Recurse -Force; $env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name flowscale 
-ErrorAction SilentlyContinue; cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir 
D:/flowscale/target --bin fg_quality --bin fg_real --bin fg_errmap --bin fg_breakdown *> "$d/build.log"; 
$code=$LASTEXITCODE; Get-Content "$d/build.log" -Tail 20; exit $code' in D:\flowscale
 succeeded in 2914ms:
b100   speed    8: expect (-8,-2) mean (-2.37,1.26) within 0.5px 12.6%
b100   speed   -8: expect (8,2) mean (4.11,2.08) within 0.5px 20.8%
b100   speed   16: expect (-16,-4) mean (-4.76,1.38) within 0.5px 4.1%
b100   speed  -16: expect (16,4) mean (5.05,1.44) within 0.5px 5.0%
b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
b25    speed    8: expect (-8,-2) mean (-2.32,-0.56) within 0.5px 19.1%
b25    speed   -8: expect (8,2) mean (5.10,0.75) within 0.5px 6.2%
b25    speed   16: expect (-16,-4) mean (-8.37,1.12) within 0.5px 8.4%
b25    speed  -16: expect (16,4) mean (3.47,3.64) within 0.5px 4.9%
b25    speed   48: expect (-48,-12) mean (-3.61,1.40) within 0.5px 0.0%
low25  speed    8: expect (-8,-2) mean (-2.46,-0.49) within 0.5px 5.8%
low25  speed   -8: expect (8,2) mean (5.23,1.46) within 0.5px 1.8%
low25  speed   16: expect (-16,-4) mean (-3.29,0.74) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.45,5.75) within 0.5px 0.4%
low25  speed   48: expect (-48,-12) mean (-2.20,-0.45) within 0.5px 0.0%
Get-Content: 
Line |
   2 |  … 4-map100.log" -Tail 15; Get-Content "$d/q4-real.log" -Tail 12; Get-Co …
     |                            ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-real.log' because it does not exist.

204:    int searchRad = usePyramidSeed ? min(radius, 8) : radius;
210:    int margin = searchRad + blockRadius + 1;
421:            [loop] for (int y = -searchRad; y <= searchRad; y += 2)
423:                [loop] for (int x = -searchRad; x <= searchRad; x += 2)
435:                int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
436:                float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
439:                int farGate = max(0, searchRad - 2);
477:                    int2 nCoord = clamp(coarseCoord + nDirs[ni], int2(0, 0), int2(coarseDim) - 1);
520:                int2 seed = int2(CoarseMotion.Load(int3(min(tid.xy >> 1, coarseDim - 1u), 0)).zw);
526:                        if (any(abs(offset) > searchRad))
574:                float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
Source
------
C:\Users\garvana\.local\bin\graphify.cmd


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$l=Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl; 
$l[42..140]; $l[413..477]; rg -n '"'HUD|Hud|flowPx|FlowSize|gather' crates/flowscale-gpu/shaders/motion_smooth.hlsl 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -First 55; "'$l=Get-Content 
crates/flowscale-gpu/src/lib.rs; $l[3010..3036]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "graphify query 'MotionEstimator dispatch_motion_est motion 
smoothing projection measure_fg_stages' --budget 700; "'$d="$env:TEMP/flowscale-q5"; Get-Content "$d/build.log" -Tail 
16; Get-ChildItem $d -Name; Get-Content "$d/q4-quality.log" -Tail 20' in D:\flowscale
 succeeded in 720ms:
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

float PrevAt(int2 position, bool isCoarse)
{
    float value = 0.0f;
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
                {
                    int2 nCoord = clamp(coarseCoord + nDirs[ni], int2(0, 0), int2(coarseDim) - 1);
                    float4 nMv = CoarseMotion.Load(int3(nCoord, 0));
crates/flowscale-gpu/shaders/frame_interp.hlsl:295:    // Protect opaque and semi-transparent/anti-aliased HUDs via 
axial luma gradient agreement.
crates/flowscale-gpu/shaders/frame_interp.hlsl:325:        float transHud = smoothstep(0.03f, 0.10f, edge)
crates/flowscale-gpu/shaders/frame_interp.hlsl:330:        staticMask = max(opaqueMask, transHud);
crates/flowscale-gpu/shaders/frame_interp.hlsl:338:    // Slight motion (<=8 px): thin HUD glyphs and their AA/shadow 
pixels share 8x8 flow blocks with
crates/flowscale-gpu/shaders/frame_interp.hlsl:383:    // Translucent HUD pixels show moving scenery through the 
overlay: the crossfade keeps it on the
crates/flowscale-gpu/shaders/frame_interp.hlsl:385:    // Exactly static pixels have Prev == Curr, so this is 
unchanged for opaque HUD.
crates/flowscale-gpu/shaders/frame_interp.hlsl:445:    // Gated 4-tap clamped high-frequency restore on confident 
moving non-HUD pixels with fractional sampling blur.
crates/flowscale-gpu/shaders/motion_smooth.hlsl:5:    uint2 FlowSize;
crates/flowscale-gpu/shaders/motion_smooth.hlsl:71:    if (tid.x >= FlowSize.x || tid.y >= FlowSize.y)
crates/flowscale-gpu/shaders/motion_smooth.hlsl:83:            bool inBounds = (p.x >= 0 && p.y >= 0 && p.x < 
(int)FlowSize.x && p.y < (int)FlowSize.y);
crates/flowscale-gpu/shaders/motion_smooth.hlsl:134:        float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
crates/flowscale-gpu/shaders/motion_smooth.hlsl:151:        uint2 mid = FlowSize / 2;
crates/flowscale-gpu/shaders/motion_smooth.hlsl:159:                float2 offset = 
RawMotion.Load(int3(int2(float2(FlowSize) * positions[k]), 0)) - pan;
crates/flowscale-gpu/shaders/motion_smooth.hlsl:162:            float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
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

 succeeded in 704ms:
C:\Python314\python.exe: No module named graphify
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
bench
q4-map100
q4-map50
build.log
q4-breakdown.log
q4-map100.log
q4-map50.log
q4-quality.log
b100   speed    8: expect (-8,-2) mean (-2.37,1.26) within 0.5px 12.6%
b100   speed   -8: expect (8,2) mean (4.11,2.08) within 0.5px 20.8%
b100   speed   16: expect (-16,-4) mean (-4.76,1.38) within 0.5px 4.1%
b100   speed  -16: expect (16,4) mean (5.05,1.44) within 0.5px 5.0%
b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
b25    speed    8: expect (-8,-2) mean (-2.32,-0.56) within 0.5px 19.1%
b25    speed   -8: expect (8,2) mean (5.10,0.75) within 0.5px 6.2%
b25    speed   16: expect (-16,-4) mean (-8.37,1.12) within 0.5px 8.4%
b25    speed  -16: expect (16,4) mean (3.47,3.64) within 0.5px 4.9%
b25    speed   48: expect (-48,-12) mean (-3.61,1.40) within 0.5px 0.0%
low25  speed    8: expect (-8,-2) mean (-2.46,-0.49) within 0.5px 5.8%
low25  speed   -8: expect (8,2) mean (5.23,1.46) within 0.5px 1.8%
low25  speed   16: expect (-16,-4) mean (-3.29,0.74) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.45,5.75) within 0.5px 0.4%
low25  speed   48: expect (-48,-12) mean (-2.20,-0.45) within 0.5px 0.0%

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$d="$env:TEMP/flowscale-q5"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu 
--offline --release --no-run *> "$d/q4-test-build.log"; $code=$LASTEXITCODE; Get-Content "$d/q4-test-build.log" -Tail 
15; exit $code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-ChildItem $d -Name; foreach 
($name in '"'q4-quality','q4-map100','q4-map50','q4-breakdown','q4-real','build','q4-test-build') { Get-Content 
\""'$d/$name.log" -Tail 14 -ErrorAction SilentlyContinue }; Get-Content "$env:USERPROFILE/.local/bin/graphify.cmd"; 
Get-ChildItem target/release/deps -Filter '"'flowscale_gpu*.exe' | Sort-Object LastWriteTime -Descending | 
Select-Object Name,LastWriteTime" in D:\flowscale
 succeeded in 658ms:
bench
q4-map100
q4-map50
build.log
q4-breakdown.log
q4-map100.log
q4-map50.log
q4-quality.log
q4-test-build.log
b100   speed   -8: expect (8,2) mean (4.11,2.08) within 0.5px 20.8%
b100   speed   16: expect (-16,-4) mean (-4.76,1.38) within 0.5px 4.1%
b100   speed  -16: expect (16,4) mean (5.05,1.44) within 0.5px 5.0%
b100   speed   48: expect (-48,-12) mean (-5.05,1.70) within 0.5px 0.0%
b25    speed    8: expect (-8,-2) mean (-2.32,-0.56) within 0.5px 19.1%
b25    speed   -8: expect (8,2) mean (5.10,0.75) within 0.5px 6.2%
b25    speed   16: expect (-16,-4) mean (-8.37,1.12) within 0.5px 8.4%
b25    speed  -16: expect (16,4) mean (3.47,3.64) within 0.5px 4.9%
b25    speed   48: expect (-48,-12) mean (-3.61,1.40) within 0.5px 0.0%
low25  speed    8: expect (-8,-2) mean (-2.46,-0.49) within 0.5px 5.8%
low25  speed   -8: expect (8,2) mean (5.23,1.46) within 0.5px 1.8%
low25  speed   16: expect (-16,-4) mean (-3.29,0.74) within 0.5px 0.0%
low25  speed  -16: expect (16,4) mean (0.45,5.75) within 0.5px 0.4%
low25  speed   48: expect (-48,-12) mean (-2.20,-0.45) within 0.5px 0.0%
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Blocking waiting for file lock on build directory
@echo off
"C:\Python314\python.exe" -m graphify %*

Name                               LastWriteTime
----                               -------------
flowscale_gpu-d1d70165b1fb898c.exe 11/22/2026 4:24:15 AM
flowscale_gpu-11e95defa930f5fe.exe 11/21/2026 11:48:02 AM
flowscale_gpu-f29630d37f47147b.exe 11/16/2026 7:22:58 AM


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$l=Get-Content crates/flowscale-gpu/src/lib.rs; $l[2005..2078]; 
Get-Content crates/flowscale-gpu/shaders/motion_smooth.hlsl | Select-Object -Skip 62 -First 130; rg -n '"'graphify' 
.codex .agents flowscale-hub -g '*.ps1' -g '*.md' | Select-Object -First 15" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-ChildItem $d -File | 
Select-Object Name,Length; Get-Content "$d/q4-breakdown.log" -Tail 22; Get-ChildItem 
'"'D:/flowscale-wgc-20261118/dumps' -Filter 'dump3*' | Select-Object -First 10 Name; Get-Process 
cargo,rustc,fxc,fg_quality,fg_breakdown -ErrorAction SilentlyContinue | Select-Object Name,CPU" in D:\flowscale
 exited 1 in 711ms:

Name                   Length
----                   ------
build.log                 148
q4-breakdown.log          155
q4-map100.log               0
q4-map50.log                0
q4-quality.log           1065
q4-real.log                 0
q4-test-build.log          55
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.72   20.88   25.26        0/48
dump3_0_1920x1080.bgra      1
dump3_1_1920x1080.bgra      1
dump3_2_1920x1080.bgra      1
dump3_3_1920x1080.bgra      1
cargo                       1
cargo                       1
fxc                         1


 succeeded in 935ms:
        }
        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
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
flowscale-hub\.sol_stage1_mission.md:32:- Query `graphify-out/` (`.\flowscale-hub\graph.ps1 ...`) to navigate 
connections cleanly; read source files in full around suspicious modules (`crates/flowscale-gpu`, `shaders`, 
`flowscale-capture`, `flowscale-core`, `flowscale-config/src/pacer.rs`, `flowscale-overlay`, `flowscale-app`, 
`apps/flowscale-ui`).
flowscale-hub\.sol_mission.md:10:- Query `graphify-out/` BEFORE reading large files:
flowscale-hub\AUDIT_LOG.md:12:3. Update `graphify-out/` after structural code changes and verify cleanly across all 
targets (`verify.ps1`).
flowscale-hub\CODEX_FRAMEGEN_PROMPT.md:17:- **graphify**: query `graphify-out/` before reading big files 
(`.\flowscale-hub\graph.ps1 query|path|explain ...`). Refresh after structural edits with `.\flowscale-hub\graph.ps1 
update . --force`. HLSL and CSS are not indexed, so read shaders directly.
flowscale-hub\codex_abq.md:76:Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md -TotalCount 65
flowscale-hub\codex_abq.md:97:name: graphify
flowscale-hub\codex_abq.md:99:especially when graphify-out/ exists, where the question should be treated as a graphify 
query first. Turns any input 
flowscale-hub\codex_abq.md:104:# /graphify
flowscale-hub\codex_abq.md:112:/graphify                                             # full pipeline on current 
directory (HTML viz; add --obsidian 
flowscale-hub\codex_abq.md:114:/graphify <path>                                      # full pipeline on specific path
flowscale-hub\codex_abq.md:115:/graphify https://github.com/<owner>/<repo>           # clone repo then run full 
pipeline on it
flowscale-hub\codex_abq.md:116:/graphify https://github.com/<owner>/<repo> --branch <branch>  # clone a specific branch
flowscale-hub\codex_abq.md:117:/graphify <url1> <url2> ...                           # clone multiple repos, build 
each, merge into one cross-repo 
flowscale-hub\codex_abq.md:119:/graphify <path> --mode deep                          # thorough extraction, richer 
INFERRED edges
flowscale-hub\codex_abq.md:120:/graphify <path> --update                             # incremental - re-extract only 
new/changed files

 succeeded in 103291ms:
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/build.log","$d/q4-test-build.log","$d/q4-real.log" -Tail 18; Get-Item target/release/fg_quality.exe -ErrorAction 
SilentlyContinue | Select-Object LastWriteTime; Get-Process fxc,cargo,rustc -ErrorAction SilentlyContinue | 
Format-Table Name,Id,CPU; Get-ChildItem target/release/build -Directory -Filter '"'flowscale-gpu-*' | Sort-Object 
LastWriteTime -Descending | Select-Object -First 6 Name,LastWriteTime" in D:\flowscale
 succeeded in 644ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Blocking waiting for file lock on build directory
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

LastWriteTime
-------------
11/22/2026 2:47:41 AM


Name     Id   CPU
----     --   ---
cargo  8524  0.12
cargo 30784  0.22
fxc     480 78.72


Name                           LastWriteTime
----                           -------------
flowscale-gpu-6135228bf0e2e0e6 11/22/2026 4:43:05 AM
flowscale-gpu-52898b635e90ddc3 11/22/2026 4:22:01 AM
flowscale-gpu-b60bcd542fbef017 11/21/2026 9:00:08 PM
flowscale-gpu-143f73625ffbb7d5 11/14/2026 12:13:02 PM


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-CimInstance Win32_Process -Filter \"name='fxc.exe'\" | 
Select-Object -ExpandProperty CommandLine; Get-ChildItem target/release/build/flowscale-gpu-6135228bf0e2e0e6/out | 
Select-Object Name,Length; rg -n 'flow|confidence' crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object 
-First 32; rg -n 'name = \"flowscale-gpu\"' Cargo.toml crates/flowscale-gpu/Cargo.toml" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; 
$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Remove-Item Env:MV_CHECK -ErrorAction SilentlyContinue; & \""'$b/target/release/fg_quality.exe" *> "$d/q4-psnr.log"; 
$exe='"'D:/flowscale/target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'; foreach("'$p in 
'"'Balanced:100','Balanced:50','Balanced:25','Performance:25','Low:25') { 
"'$env:FLOWSCALE_BENCH_PRESET,$env:FLOWSCALE_BENCH_FLOW_SCALE=$p.Split('"':'); 1..3 | ForEach-Object { & "'$exe 
balanced_1080p_motion_interp_timing --ignored --nocapture } } *> "$d/q4-timing.log"; Select-String -Path 
"$d/q4-timing.log" -Pattern '"'median|FAILED'" in D:\flowscale
 succeeded in 921ms:
Get-CimInstance: 
Line |
   2 |  Get-CimInstance Win32_Process -Filter "name='fxc.exe'" | Select-Objec …
     |  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 
Get-ChildItem: 
Line |
   2 |  … ommandLine; Get-ChildItem target/release/build/flowscale-gpu-6135228b …
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'D:\flowscale\target\release\build\flowscale-gpu-6135228bf0e2e0e6\out' because it does not 
exist.
6:    float UiThreshold; // static-UI confidence threshold (0 disables)
37:    float confidence = saturate(OcclusionMask.SampleLevel(LinearClamp, uv, 0));
41:    OutputFrame[tid.xy] = lerp(direct, warped, smoothstep(0.2f, 0.7f, confidence));
54:float SourceFlowError(float2 uv, float2 candidate, float2 invFrame, uint2 flowSize)
57:    int2 cell = clamp(int2(round(source * float2(flowSize) - 0.5f)), int2(0,0), int2(flowSize)-1);
98:void ProjectFlow(uint2 cell, uint2 flowSize)
100:    if (any(cell >= flowSize))
103:    float2 uv = (float2(cell) + 0.5f) / float2(flowSize);
108:    float2 target = float2(cell) + Alpha * motion * float2(flowSize) / float2(FrameSize);
113:    if (all(dest >= 0) && all(dest < int2(flowSize)))
115:    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
116:    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
117:        InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
123:    uint2 flowSize;
124:    MotionVectors.GetDimensions(flowSize.x, flowSize.y);
127:        ProjectFlow(tid.xy, flowSize);
141:    float2 fc = uv * float2(flowSize) - 0.5f;
144:    int2 maxFlow = int2(flowSize) - 1;
190:    int2 advFlow = clamp(int2(round(uvAdv * float2(flowSize) - 0.5f)), int2(0, 0), maxFlow);
202:        float advSupport = SourceFlowError(uv,mvAdv,invFrame,flowSize);
217:    // Resolve unsupported local flow before considering a projected trajectory.
232:            float candidateSupport = SourceFlowError(uv,candidate,invFrame,flowSize);
252:        float2 gridMotion = abs(mvPx) * invFrame * float2(flowSize);
280:            float support = SourceFlowError(uv, candidate, invFrame, flowSize);
338:    // Slight motion (<=8 px): thin HUD glyphs and their AA/shadow pixels share 8x8 flow blocks with
342:    // A nearly exact match with coherent source flow is stronger evidence than a shared hue.
412:        int2 cell = clamp(int2(round(uvPrev * float2(flowSize) - 0.5f)), int2(0,0), maxFlow);
437:        if (SourceFlowError(uvCurr - (1.0f - Alpha) * alt, alternateMotion, invFrame, flowSize) < 2.0f)
439:        if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
441:        if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
474:        int2 prevCell = clamp(int2(uvPrev * float2(flowSize)), int2(0, 0), maxFlow);
475:        int2 currCell = clamp(int2(uvCurr * float2(flowSize)), int2(0, 0), maxFlow);
crates/flowscale-gpu/Cargo.toml:2:name = "flowscale-gpu"

 succeeded in 113382ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 52s

 succeeded in 79237ms:
    Blocking waiting for file lock on build directory
    Finished `release` profile [optimized] target(s) in 1m 18s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

codex
The q4 replay reproduced the 37.24 dB CS2 result and the 20.72 dB worst synthetic frame. The shader uses nine SAD taps 
across a five-pixel span. I’ll test whether wider support and fewer repeated searches improve the four-pixel grid.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/q4-psnr.log","$d/build.log","$d/q4-test-build.log","$d/q4-timing.log" -Tail 18; Get-ChildItem target/release/build 
-Directory -Filter '"'flowscale-gpu-*' | ForEach-Object { Get-ChildItem \""'$($_.FullName)/out" -Filter '"'*.cso' 
-ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1 FullName,LastWriteTime 
}; "'$p='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; Test-Path "'$p' in D:\flowscale
 succeeded in 751ms:
Get-Content: 
Line |
   2 |  … wscale-q5"; Get-Content "$d/q4-psnr.log","$d/build.log","$d/q4-test-b …
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log' because it does not exist.
perf25        48 |   20.63   99.00     20.12     22.50
low25         48 |   14.12   70.68     20.06     14.44
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.13
b50            3 |       -       -         -         -      32.40
b25            3 |       -       -         -         -      32.11
perf25         3 |       -       -         -         -      32.32
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.51   99.00     22.79     21.48      33.13
b50        |   24.92   99.00     22.93     23.59      32.40
b25        |   23.93   99.00     22.60     21.66      32.11
perf25     |   23.99   99.00     22.59     21.92      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 52s
    Blocking waiting for file lock on build directory
    Finished `release` profile [optimized] target(s) in 1m 18s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

FullName                                                                              LastWriteTime
--------                                                                              -------------
D:\flowscale\target\release\build\flowscale-gpu-143f73625ffbb7d5\out\sdr_to_scrgb.cso 11/22/2026 4:24:10 AM
D:\flowscale\target\release\build\flowscale-gpu-b60bcd542fbef017\out\sdr_to_scrgb.cso 11/22/2026 4:44:48 AM
True


 exited 1 in 36337ms:

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.026 ms (motion 3.590, 
interpolation 0.436, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 2.03s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.012 ms (motion 3.581, 
interpolation 0.431, upscale 0.043) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 2.47s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 3.428 ms (motion 3.058, 
interpolation 0.371, upscale 0.036) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.71s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.455 ms (motion 1.025, 
interpolation 0.430, upscale 0.037) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.53s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.201, 
interpolation 0.503, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.53s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.705 ms (motion 1.202, 
interpolation 0.503, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.51s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.545 ms (motion 1.064, 
interpolation 0.481, upscale 0.043) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.59s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.545 ms (motion 1.064, 
interpolation 0.481, upscale 0.043) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.57s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.548 ms (motion 1.070, 
interpolation 0.478, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.53s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.254 ms (motion 0.777, 
interpolation 0.477, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.56s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.252 ms (motion 0.772, 
interpolation 0.480, upscale 0.043) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.68s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.257 ms (motion 0.780, 
interpolation 0.477, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.59s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.675 ms (motion 0.368, interpolation 
0.307, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.70s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.676 ms (motion 0.364, interpolation 
0.311, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.53s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.677 ms (motion 0.365, interpolation 
0.312, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.59s

*>: 
Line |
   2 |  … anced_1080p_motion_interp_timing --ignored --nocapture } } *> "$d/q4- …
     |                                                               ~~
     | The term '*>' is not recognized as a name of a cmdlet, function, script file, or executable program.
Check the spelling of the name, or if a path was included, verify that the path is correct and try again.
Select-String: 
Line |
   2 |  … iming.log"; Select-String -Path "$d/q4-timing.log" -Pattern 'median|F …
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Cannot find path 'C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log' because it does not exist.

apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\shaders\motion_est.hlsl
D:\flowscale\crates\flowscale-gpu\src\lib.rs
diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
index 8bf5e7dbb49bf6010f83596133901c2f8add9371..af9e3d262195aa188c747ad7d8fa209b1e5347dd
--- a/crates/flowscale-gpu/shaders/motion_est.hlsl
+++ b/crates/flowscale-gpu/shaders/motion_est.hlsl
@@ -21,7 +21,7 @@
 RWTexture2D<float4> CoarseOutput : register(u2);
 
 #define MAX_SEARCH_RADIUS 16
-#define MAX_BLOCK_RADIUS 2
+#define MAX_BLOCK_RADIUS 4
 #define CACHE_MAX_DIM 96
 #define FLOW_GROUP_SIZE 8
 
@@ -201,7 +201,7 @@
     bool useLowSeed = ((mode & 8u) != 0u);
     int stride = isCoarse ? max(1, (int)CoarseStride) : 1;
     int patchStep = isCoarse ? max(1, stride >> 1) : 1;
-    int searchRad = usePyramidSeed ? min(radius, 8) : radius;
+    int searchRad = usePyramidSeed ? min(radius, BlockRadius > 2u ? 4 : 8) : radius;
 
     uint2 firstFlow = groupId.xy * FLOW_GROUP_SIZE;
     uint2 lastFlow = min(firstFlow + FLOW_GROUP_SIZE - 1, FlowSize - 1);
@@ -432,7 +432,9 @@
             {
                 uint2 coarseDim;
                 CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
-                int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
+                uint2 coarseCell = all(coarseDim * 2u + 1u >= FlowSize)
+                    ? min(tid.xy >> 1, coarseDim - 1u) : tid.xy * coarseDim / FlowSize;
+                int2 coarseCoord = int2(coarseCell);
                 float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                 int2 coarseSeed = int2(round(coarseMv.xy));
                 int2 wideSeed = int2(round(coarseMv.zw));
@@ -517,7 +519,9 @@
             {
                 uint2 coarseDim;
                 CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
-                int2 seed = int2(CoarseMotion.Load(int3(min(tid.xy >> 1, coarseDim - 1u), 0)).zw);
+                uint2 coarseCell = all(coarseDim * 2u + 1u >= FlowSize)
+                    ? min(tid.xy >> 1, coarseDim - 1u) : tid.xy * coarseDim / FlowSize;
+                int2 seed = int2(CoarseMotion.Load(int3(coarseCell, 0)).zw);
                 [loop] for (int y = -2; y <= 2; y += 2)
                 {
                     [loop] for (int x = -2; x <= 2; x += 2)
@@ -571,7 +575,9 @@
             {
                 uint2 cd;
                 CoarseMotion.GetDimensions(cd.x, cd.y);
-                float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
+                uint2 coarseCell = all(cd * 2u + 1u >= FlowSize)
+                    ? min(tid.xy >> 1, cd - 1u) : tid.xy * cd / FlowSize;
+                float4 seeds = CoarseMotion.Load(int3(coarseCell, 0));
                 anchors[0] = int2(round(seeds.xy));
                 anchors[1] = int2(round(seeds.zw));
             }
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
index c03d264120fffc5552b9d0d90df344f0acc25b77..91e8d9971c027882694ec85f10ee2de2dc1883ac
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -1637,8 +1637,9 @@
         let pct = flow_scale_pct.clamp(25, 100) as u32;
         let flow_width = ((width.max(1) * pct / 100) / 4).max(8);
         let flow_height = ((height.max(1) * pct / 100) / 4).max(8);
-        let coarse_width = (flow_width / 2).max(4);
-        let coarse_height = (flow_height / 2).max(4);
+        let coarse_divisor = if pct == 100 { 4 } else { 2 };
+        let coarse_width = (flow_width / coarse_divisor).max(4);
+        let coarse_height = (flow_height / coarse_divisor).max(4);
         let (_coarse_motion_tex, coarse_motion_srv, coarse_motion_uav) =
             ctx.create_rw_texture(coarse_width, coarse_height, DXGI_FORMAT_R32G32B32A32_FLOAT)?;
         let luma_width = width.max(1).div_ceil(4);
@@ -1966,7 +1967,7 @@
             frame_size: [w, h],
             flow_size: [self.flow_width, self.flow_height],
             search_radius: clamped_radius,
-            block_radius: 2,
+            block_radius: if self.flow_width * 4 > w.saturating_sub(4) && clamped_radius == 8 { 4 } else { 2 },
             pass_mode: (if use_pyramid { 1 } else { 2 })
                 | (u32::from(use_history) << 2)
                 | (u32::from(use_low_seed) << 3),

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
$d="$env:TEMP/flowscale-q5"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build --release 
--offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin fg_quality --bin fg_real --bin 
fg_errmap --bin fg_breakdown *> "$d/a-build.log"; if ($LASTEXITCODE) { Get-Content "$d/a-build.log" -Tail 25; exit 1 
}; Get-Content "$d/a-build.log" -Tail 6; target/release/fg_quality.exe b100 *> "$d/a-quality.log"; 
target/release/fg_real.exe *> "$d/a-real.log"; target/release/fg_breakdown.exe b100 *> "$d/a-breakdown.log"; 
Get-Content "$d/a-quality.log","$d/a-real.log","$d/a-breakdown.log" -Tail 8' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content "$d/q4-timing.log" 
-ErrorAction SilentlyContinue | Select-String '"'median|FAILED'; Get-ChildItem \""'$d/q4-map100" -Name; Get-Content 
'"'crates/flowscale-gpu/shaders/frame_interp.hlsl' | Select-Object -Skip 136 -First 155; Get-ChildItem -Path 
C:/Python314/Lib/site-packages -Name -Filter '*graph*'" in D:\flowscale
 succeeded in 564ms:
a.bgra
b.bgra
meta.txt
mv.f32
mvsize.txt
out.bgra
truth.bgra
    }

    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);
    // Edge-preserving 4-tap bilateral MV + occlusion upsampling removes 8x8 block stepping without blurring motion 
edges.
    float2 fc = uv * float2(flowSize) - 0.5f;
    int2 i0 = int2(floor(fc));
    float2 f = fc - float2(i0);
    int2 maxFlow = int2(flowSize) - 1;

    int2 p00 = clamp(i0, int2(0, 0), maxFlow);
    int2 p10 = clamp(i0 + int2(1, 0), int2(0, 0), maxFlow);
    int2 p01 = clamp(i0 + int2(0, 1), int2(0, 0), maxFlow);
    int2 p11 = clamp(i0 + int2(1, 1), int2(0, 0), maxFlow);

    int2 nearestFlow = clamp(int2(round(fc)), int2(0, 0), maxFlow);
    float2 mvNearest = MotionVectors.Load(int3(nearestFlow, 0));
    float occNearest = saturate(OcclusionMask.Load(int3(nearestFlow, 0)));

    float2 mv00 = MotionVectors.Load(int3(p00, 0));
    float2 mv10 = MotionVectors.Load(int3(p10, 0));
    float2 mv01 = MotionVectors.Load(int3(p01, 0));
    float2 mv11 = MotionVectors.Load(int3(p11, 0));

    float occ00 = saturate(OcclusionMask.Load(int3(p00, 0)));
    float occ10 = saturate(OcclusionMask.Load(int3(p10, 0)));
    float occ01 = saturate(OcclusionMask.Load(int3(p01, 0)));
    float occ11 = saturate(OcclusionMask.Load(int3(p11, 0)));

    float2 d00 = mv00 - mvNearest;
    float2 d10 = mv10 - mvNearest;
    float2 d01 = mv01 - mvNearest;
    float2 d11 = mv11 - mvNearest;

    float w00 = (1.0f - f.x) * (1.0f - f.y) * saturate(1.0f - dot(d00, d00) / 4.0f) * lerp(0.25f, 1.0f, occ00);
    float w10 = f.x * (1.0f - f.y) * saturate(1.0f - dot(d10, d10) / 4.0f) * lerp(0.25f, 1.0f, occ10);
    float w01 = (1.0f - f.x) * f.y * saturate(1.0f - dot(d01, d01) / 4.0f) * lerp(0.25f, 1.0f, occ01);
    float w11 = f.x * f.y * saturate(1.0f - dot(d11, d11) / 4.0f) * lerp(0.25f, 1.0f, occ11);

    float wSum = w00 + w10 + w01 + w11;
    float2 mvPx = (wSum > 1e-4f) ? (mv00 * w00 + mv10 * w10 + mv01 * w01 + mv11 * w11) / wSum : mvNearest;
    float occConf = (wSum > 1e-4f) ? (occ00 * w00 + occ10 * w10 + occ01 * w01 + occ11 * w11) / wSum : occNearest;
    float2 invFrame = 1.0f / float2(FrameSize);
    float2 mv = mvPx * invFrame;

    float2 uvPrev = saturate(uv - mv * Alpha);
    float2 uvCurr = saturate(uv + mv * (1.0f - Alpha));

    float4 prevSample = PrevFrame.SampleLevel(LinearClamp, uvPrev, 0);
    float4 currSample = CurrFrame.SampleLevel(LinearClamp, uvCurr, 0);
    float diff = length(prevSample.rgb - currSample.rgb);

    // 1-step forward advection check along Prev(p)->Curr(p+mv) at motion boundaries.
    float2 uvAdv = saturate(uv - Alpha * mv);
    int2 advFlow = clamp(int2(round(uvAdv * float2(flowSize) - 0.5f)), int2(0, 0), maxFlow);
    float2 mvAdv = MotionVectors.Load(int3(advFlow, 0));
    float2 advDelta = mvAdv - mvPx;
    float supportError = length(advDelta);
    [branch]
    if (dot(advDelta, advDelta) > 1.0f)
    {
        float2 advUvPrev = saturate(uv - (mvAdv * invFrame) * Alpha);
        float2 advUvCurr = saturate(uv + (mvAdv * invFrame) * (1.0f - Alpha));
        float4 advPrev = PrevFrame.SampleLevel(LinearClamp, advUvPrev, 0);
        float4 advCurr = CurrFrame.SampleLevel(LinearClamp, advUvCurr, 0);
        float advDiff = length(advPrev.rgb - advCurr.rgb);
        float advSupport = SourceFlowError(uv,mvAdv,invFrame,flowSize);
        if (advDiff + min(advSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.01f)
        {
            supportError = advSupport;
            mvPx = mvAdv;
            mv = mvPx * invFrame;
            uvPrev = advUvPrev;
            uvCurr = advUvCurr;
            prevSample = advPrev;
            currSample = advCurr;
            diff = advDiff;
            occConf = max(occConf, saturate(OcclusionMask.Load(int3(advFlow, 0))));
        }
    }

    // Resolve unsupported local flow before considering a projected trajectory.
    [branch] if ((occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f))
    {
        const int2 repairDirs[4] = { int2(-2,0), int2(2,0), int2(0,-2), int2(0,2) };
        [unroll] for (int ri = 0; ri < 4; ++ri)
        {
            int2 nc = clamp(nearestFlow + repairDirs[ri], int2(0,0), maxFlow);
            float2 candidate = MotionVectors.Load(int3(nc,0));
            if (all(candidate == mvPx)) continue;
            float2 p = uv - candidate * invFrame * Alpha;
            float2 q = uv + candidate * invFrame * (1.0f-Alpha);
            if (any(p < 0) || any(p > 1) || any(q < 0) || any(q > 1)) continue;
            float4 ps = PrevFrame.SampleLevel(LinearClamp,p,0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp,q,0);
            float error = length(ps.rgb-qs.rgb);
            float candidateSupport = SourceFlowError(uv,candidate,invFrame,flowSize);
            if (error + min(candidateSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.005f)
            {
                supportError = candidateSupport;
                mvPx = candidate; mv = candidate * invFrame;
                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
                occConf = saturate(OcclusionMask.Load(int3(nc,0)));
            }
        }
    }

    float2 alternateMotion = 0.0f;
    float alternateScore = 1.0f;
    uint2 projectedSize;
    ProjectedFlow.GetDimensions(projectedSize.x, projectedSize.y);
    float gridVariation = max(max(dot(d00, d00), dot(d10, d10)), max(dot(d01, d01), dot(d11, d11)));
    [branch] if (projectedSize.x > 0 && diff > 0.025f && (diff > 0.12f || supportError > 2.0f
        || (diff > 0.05f && gridVariation > 4.0f)))
    {
        // Follow the local trajectory across the gap before looking across its edge.
        float2 gridMotion = abs(mvPx) * invFrame * float2(flowSize);
        int2 axis = gridMotion.x >= gridMotion.y ? int2(1, 0) : int2(0, 1);
        int2 nearby[3] = { int2(0, 0), -axis, axis };
        [loop] for (int k = 0; k < 3; ++k)
        {
            int2 cell = clamp(nearestFlow + nearby[k], int2(0,0), maxFlow);
            uint packed = ProjectedFlow.Load(int3(cell, 0));
            if (packed == 0xffffffffu) continue;
            int2 at = int2(packed & 0xfffu, (packed >> 12) & 0xfffu);
            float2 candidate = MotionVectors.Load(int3(at, 0));
            float2 change = candidate - mvPx;
            float distanceSquared = dot(change, change);
            if (distanceSquared < 4.0f) continue;
            float score = float(packed >> 24) / 254.0f;
            if (distanceSquared > 16.0f && score < alternateScore && dot(candidate, candidate) > 16.0f)
            {
                alternateMotion = candidate;
                alternateScore = score;
            }
            float2 p = uv - candidate * invFrame * Alpha;
            float2 q = uv + candidate * invFrame * (1.0f - Alpha);
            if (any(p < 0) || any(p > 1) || any(q < 0) || any(q > 1)) continue;
            float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
            float error = length(ps.rgb - qs.rgb);
            float bestScore = diff + 0.035f * min(supportError, 4.0f);
            // Flow disagreement alone cannot justify replacing an agreeing endpoint pair.
            if (error + 0.025f >= diff) continue;
            float support = SourceFlowError(uv, candidate, invFrame, flowSize);
            if (error + 0.015f + 0.035f * min(support, 4.0f) < bestScore)
            {
                supportError = min(support, 2.0f);
                mvPx = candidate; mv = candidate * invFrame;
                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
                if (diff <= 0.025f) break;
            }
        }
    }


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/q4-map100/meta.txt","$d/q4-map100/mvsize.txt","$d/q4-map50/mvsize.txt"; $b="$d/bench"; Get-Content 
"$b/src/bin/fg_errmap.rs" -TotalCount 100; Get-Content "$b/src/bin/fg_quality.rs" | Select-Object -Skip 44 -First 70; 
Get-ChildItem "$d" -File | Select-Object Name,Length; Get-Process fxc,flowscale_gpu* -ErrorAction SilentlyContinue | 
Select-Object Name,CPU' in D:\flowscale
 succeeded in 644ms:
1920 1080 16 320 336 352
480 270
240 135
//! Error-map dump for analysis: renders the fg_quality scene at `speed` px/f (frame `f`), runs `config`
//! with a warm-up pair, writes truth/out/a/b BGRA (1280x720 raw) plus a pillar-phase mask to `dir`.
//! Run: `cargo run --release --bin fg_errmap <dir> <speed> [config=b50] [f=10]`.

#[allow(dead_code)]
#[path = "../scene.rs"]
mod scene;

use flowscale_gpu::{ComputePipeline, D3d11Context};
use scene::{Scene, H, W};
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

fn save(path: std::path::PathBuf, px: &[u32]) {
    std::fs::write(path, px.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&args[1]);
    let speed: f64 = args[2].parse().unwrap();
    let config = args.get(3).map_or("b50", String::as_str);
    let f: f64 = args.get(4).map_or(10.0, |s| s.parse().unwrap());
    let (flow, radius) = match config {
        "b50" => (50, 8), "b25" => (25, 8), "perf25" => (25, 5), "low25" => (25, 4), _ => (100, 8),
    };
    std::fs::create_dir_all(&dir).unwrap();
    let ctx = D3d11Context::new(-1).expect("GPU");
    let scene = Scene::new();
    let render = |t: f64| { let mut v = vec![0u32; (W * H) as usize]; scene.render(t, speed, &mut v); v };
    let (p, a, b, truth) = (render(f - 1.0), render(f), render(f + 1.0), render(f + 0.5));
    let up = |px: &[u32]| {
        let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
        srv
    };
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, W, H, flow).unwrap();
    let (sp, sa, sb) = (up(&p), up(&a), up(&b));
    pipe.dispatch_motion_est(&ctx, &sp, &sa, W, H, radius).unwrap();
    pipe.dispatch_motion_est(&ctx, &sa, &sb, W, H, radius).unwrap();
    let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    pipe.dispatch_frame_interp_ex(&ctx, &sa, &sb, &out_uav, W, H, 0.5, 0.5).unwrap();
    let out = readback(&ctx, &out_tex);
    // Motion field (prev-grid, px) as raw f32 pairs, flow_width x flow_height.
    let (fw, fh) = (pipe.flow_width, pipe.flow_height);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: fw, Height: fh, MipLevels: 1, ArraySize: 1,
        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32G32_FLOAT,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default()
    };
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut mv = Vec::with_capacity((fw * fh * 8) as usize);
    unsafe {
        ctx.context.CopyResource(&staging, &pipe.motion_tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        for y in 0..fh as usize {
            mv.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), (fw * 
8) as usize));
        }
        ctx.context.Unmap(&staging, 0);
    }
    std::fs::write(dir.join("mv.f32"), mv).unwrap();
    std::fs::write(dir.join("mvsize.txt"), format!("{fw} {fh}")).unwrap();
    for (name, px) in [("a", &a), ("b", &b), ("truth", &truth), ("out", &out)] {
        save(dir.join(format!("{name}.bgra")), px);
    }
    // Pillar x-phase per frame (pillars span phase 0..72 of a 360 px period, moving 2*speed px/f).
    let phase = |t: f64| (2.0 * speed * t).round() as i64;
    std::fs::write(dir.join("meta.txt"), format!("{W} {H} {speed} {} {} {}\n", phase(f), phase(f + 0.5), phase(f + 
1.0))).unwrap();
}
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
            out[y * w as usize..(y + 1) * w as usize].copy_from_slice(src);
        }
        ctx.context.Unmap(&staging, 0);
    }
    out
}

/// Sum of squared RGB error and pixel count inside `r` (or everywhere outside the HUD when `None`).
fn sse(a: &[u32], b: &[u32], r: Option<Rect>) -> (f64, f64) {
    let inside = |rc: Rect, x: u32, y: u32| x >= rc.x && x < rc.x + rc.w && y >= rc.y && y < rc.y + rc.h;
    let (mut s, mut n) = (0.0, 0.0);
    for y in 0..H {
        for x in 0..W {
            let keep = match r {
                Some(rc) => inside(rc, x, y),
                None => ![HUD_OPAQUE, HUD_PANEL, CROSSHAIR].iter().any(|rc| inside(*rc, x, y)),
            };
            if !keep { continue; }
            let (p, q) = (a[(y * W + x) as usize], b[(y * W + x) as usize]);
            for sh in [0, 8, 16] {
                let d = f64::from((p >> sh) & 0xff) - f64::from((q >> sh) & 0xff);
                s += d * d;
            }
            n += 3.0;
        }
    }
    (s, n)
}

fn psnr((s, n): (f64, f64)) -> f64 {
    if s == 0.0 { 99.0 } else { 10.0 * (255.0f64 * 255.0 * n / s).log10() }
}

fn main() {

Name              Length
----              ------
a-build.log            0
build.log            379
q4-breakdown.log     155
q4-map100.log          0
q4-map50.log           0
q4-psnr.log         2231
q4-quality.log      1065
q4-real.log          192
q4-test-build.log    303
fxc                    1


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Copy-Item 
target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe "$d/q4-test.exe" -Force; Stop-Process -Name flowscale 
-ErrorAction SilentlyContinue; & { foreach($p in 
'"'Balanced:100','Balanced:50','Balanced:25','Performance:25','Low:25') { 
"'$env:FLOWSCALE_BENCH_PRESET,$env:FLOWSCALE_BENCH_FLOW_SCALE=$p.Split('"':'); 1..3 | ForEach-Object { & 
\""'$d/q4-test.exe" balanced_1080p_motion_interp_timing --ignored --nocapture } } } *> "$d/q4-timing.log"; 
Select-String -Path "$d/q4-timing.log" -Pattern '"'median|FAILED'" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; rg -n 
'"'CROSSHAIR|PILLAR|speed|cloud|ground|layer' \""'$d/bench/src/scene.rs" | Select-Object -First 65; Get-Content 
"$d/a-build.log" -Tail 22; Get-Command rg,git,rtk | Select-Object Source; Get-ChildItem "$env:USERPROFILE/.cache" 
-Filter '"'*graph*' -ErrorAction SilentlyContinue" in D:\flowscale
 succeeded in 694ms:
1://! Deterministic benchmark scene (BGRA u32): panning textured background, parallax foreground
2://! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
3://! text, crosshair. `render(f, speed)` at frame `f` (60 Hz units) with background `speed` px/frame;
4://! integer motion at half frames when `speed` is even, so `render(f + 0.5)` is exact ground truth.
15:pub const CROSSHAIR: Rect = Rect { x: W / 2 - 16, y: H / 2 - 16, w: 32, h: 32 };
25:pub struct Scene { tex: Vec<u32>, pub layers: bool }
46:        Self { tex, layers: std::env::var_os("SCENE_PLAIN").is_none() }
49:    /// Renders frame `f` with background pan `speed` px/frame (diagonal 4:1).
50:    pub fn render(&self, f: f64, speed: f64, out: &mut [u32]) {
51:        let bx = (speed * f).round() as i64;
52:        let by = (speed * f * 0.25).round() as i64;
64:        if !self.layers {
67:        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) warm-tinted texture with dark
68:        // edges; moving over the background they cover/uncover it (occlusion + disocclusion).
69:        let fx = (2.0 * speed * f).round() as i64;
95:        fill(out, CROSSHAIR, |x, y, under| {
101:    /// Renders horizontal background pan (`speed` px/frame, subpixel-sampled for exact midpoint
103:    pub fn render_hud_slight(&self, f: f64, speed: f64, out: &mut [u32]) {
104:        let bx = speed * f;
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Source
------
C:\Users\garvana\.codex\packages\standalone\releases\0.169.0-x86_64-pc-windows-msvc\codex-path\rg.exe
C:\Program Files\Git\cmd\git.exe
C:\Users\garvana\.local\bin\rtk.exe



hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/a-build.log","$d/a-quality.log","$d/q4-timing.log" -Tail 18 -ErrorAction SilentlyContinue; python -c '"'import 
numpy; print(numpy.__version__)'; py -3.12 -m graphify --help 2>&1 | Select-Object -First 3; Get-Process 
fxc,rustc,fg_quality,flowscale_gpu* -ErrorAction SilentlyContinue | Select-Object Name,CPU" in D:\flowscale
 exited 1 in 899ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.84s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.547 ms (motion 1.066, 
interpolation 0.481, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 2.07s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.547 ms (motion 1.066, 
interpolation 0.481, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.96s


running 1 test
Traceback (most recent call last):
  File "<string>", line 1, in <module>
    import numpy; print(numpy.__version__)
    ^^^^^^^^^^^^
ModuleNotFoundError: No module named 'numpy'
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
--help': Access is denied.



Name   CPU
----   ---
fxc  54.44


 succeeded in 30061ms:

C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:3:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 4.015 ms (motion 3.579, interpolation 0.436, upscale 0.043) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:6:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.90s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:10:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 4.022 ms (motion 3.586, interpolation 0.436, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:13:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 2.05s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:17:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
100% motion + interpolation median 3.506 ms (motion 3.127, interpolation 0.379, upscale 0.038) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:20:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.85s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:24:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
50% motion + interpolation median 1.703 ms (motion 1.200, interpolation 0.503, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:27:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.76s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:31:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
50% motion + interpolation median 1.704 ms (motion 1.201, interpolation 0.503, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:34:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.79s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:38:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
50% motion + interpolation median 1.704 ms (motion 1.202, interpolation 0.502, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:41:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.71s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:45:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
25% motion + interpolation median 1.539 ms (motion 1.062, interpolation 0.477, upscale 0.043) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:48:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.84s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:52:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
25% motion + interpolation median 1.547 ms (motion 1.066, interpolation 0.481, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:55:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 2.07s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:59:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 
25% motion + interpolation median 1.547 ms (motion 1.066, interpolation 0.481, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:62:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.96s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:66:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.261 ms (motion 0.779, interpolation 0.482, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:69:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 2.11s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:73:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.258 ms (motion 0.781, interpolation 0.477, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:76:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.73s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:80:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p 
Performance 25% motion + interpolation median 1.256 ms (motion 0.775, interpolation 0.481, upscale 0.043) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:83:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.86s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:87:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.675 ms (motion 0.363, interpolation 0.311, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:90:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.95s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:94:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.673 ms (motion 0.362, interpolation 0.311, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:97:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.78s
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:101:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% 
motion + interpolation median 0.673 ms (motion 0.362, interpolation 0.311, upscale 0.042) (28 samples)
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-timing.log:104:test result: ok. 1 passed; 0 failed; 0 ignored; 0 
measured; 33 filtered out; finished in 1.78s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/a-build.log","$d/a-quality.log","$d/a-real.log","$d/q4-timing.log" -Tail 12 -ErrorAction SilentlyContinue; rg -n 
'"'motion_est|MAX_BLOCK_RADIUS|MotionParams|refine' crates/flowscale-gpu/tests; Get-ChildItem 
'C:/Users/garvana/.codex/memories/rollout_summaries' -Filter '*flowscale*' | Select-Object -First 6 Name; rg -n 
'"'^rollout_path|''^# Task Group'"' C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -First 9" in 
D:\flowscale
 succeeded in 729ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.673 ms (motion 0.362, interpolation 
0.311, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.78s


running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.673 ms (motion 0.362, interpolation 
0.311, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.78s


Name
----
2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md
2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md
1:# Task Group: D:\flowscale / frame generation audit, HUD and GPU timing
35:# Task Group: D:\flowscale / backend progress graph and custom fixture
73:# Task Group: D:\Deskpet1 / DeskPet OpenCode integration, GG-style composer, Downloads repair, and handoff
169:# Task Group: D:\Deskpet1 / feature implementation and standalone redesign preview
209:# Task Group: D:\flowscale / capture, pacing and Lossless Scaling parity
250:# Task Group: D:\LarpVPN / one-click providers and Mullvad GUI clone
292:# Task Group: Windows / FACEIT VBS, Memory Integrity and Phison boot driver
333:# Task Group: D:\Whop / Momentum book storefront, delivery and promotion
401:# Task Group: C:\Users\garvana\Documents\Codex\2026-11-07\hel / Momentum educational books and cover editing


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
import math, struct, sys
from pathlib import Path
for directory in sys.argv[1:]:
 p=Path(directory)
 w,h,s,a,m,b=map(int,(p/'meta.txt').read_text().split())
 fw,fh=map(int,(p/'mvsize.txt').read_text().split())
 vectors=list(struct.iter_unpack('<ff',(p/'mv.f32').read_bytes()))
 def layer(x, phase): return (x-phase)%360
 bg=[]; fg=[]
 for j in range(fh):
  for i in range(fw):
   x=(i+.5)*w/fw
   y=(j+.5)*h/fh
   if abs(x-w/2)<200 and abs(y-h/2)<150: continue
   phase=layer(x,a)
   v=vectors[j*fw+i]
   if 8 < phase < 64: fg.append(math.hypot(v[0]-2*s,v[1]))
   elif 72+2*s+8 < phase < 352: bg.append(math.hypot(v[0]+s,v[1]+s/4))
 out=(p/'out.bgra').read_bytes(); truth=(p/'truth.bgra').read_bytes()
 def psnr(xs,ys):
  error=sum((out[(y*w+x)*4+c]-truth[(y*w+x)*4+c])**2 for y in ys for x in xs for c in range(3))
  return 10*math.log10(255**2*len(xs)*len(ys)*3/max(1,error))
 print(p.name, fw,fh, 'pillar/core within 1px',round(100*sum(e<1 for e in fg)/len(fg),1), 'background within 
1px',round(100*sum(e<1 for e in bg)/len(bg),1),'crosshair 
PSNR',round(psnr(range(w//2-16,w//2+16),range(h//2-16,h//2+16)),2))
'@ | Set-Content \""'$d/maps.py"
python "$d/maps.py" "$d/q4-map100" "$d/q4-map50"
Select-String -Path "$d/q4-timing.log" -Pattern '"'median' | ForEach-Object Line
Get-Content \""'$d/a-build.log" -Tail 10' in D:\flowscale
 succeeded in 975ms:
q4-map100 480 270 pillar/core within 1px 0.0 background within 1px 76.1 crosshair PSNR 21.25
q4-map50 240 135 pillar/core within 1px 0.0 background within 1px 75.9 crosshair PSNR 21.35
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.015 ms (motion 3.579, 
interpolation 0.436, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.022 ms (motion 3.586, 
interpolation 0.436, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 3.506 ms (motion 3.127, 
interpolation 0.379, upscale 0.038) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.703 ms (motion 1.200, 
interpolation 0.503, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.201, 
interpolation 0.503, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.704 ms (motion 1.202, 
interpolation 0.502, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.539 ms (motion 1.062, 
interpolation 0.477, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.547 ms (motion 1.066, 
interpolation 0.481, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 25% motion + interpolation median 1.547 ms (motion 1.066, 
interpolation 0.481, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.261 ms (motion 0.779, 
interpolation 0.482, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.258 ms (motion 0.781, 
interpolation 0.477, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Performance 25% motion + interpolation median 1.256 ms (motion 0.775, 
interpolation 0.481, upscale 0.043) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.675 ms (motion 0.363, interpolation 
0.311, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.673 ms (motion 0.362, interpolation 
0.311, upscale 0.042) (28 samples)
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.673 ms (motion 0.362, interpolation 
0.311, upscale 0.042) (28 samples)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/bench/src/scene.rs" | Select-Object -Skip 47 -First 55; Get-Content 
"$d/a-build.log","$d/a-quality.log","$d/a-real.log","$d/a-breakdown.log" -Tail 20 -ErrorAction SilentlyContinue; 
$l=Get-Content crates/flowscale-gpu/src/lib.rs; $l[1570..1621]' in D:\flowscale
 succeeded in 658ms:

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
                    let edge = !(3..=68).contains(&px);
                    out[y * W as usize + x] = if edge { 0xff10_1010 } else { 0xff00_0000 | (t & 0x00ff_ffff) | 
0x0060_0000 };
                }
            }
        }
        // HUD: opaque box with text bars.
        let text = |x: u32, y: u32| !(x / 6 + (y / 10) * 7).is_multiple_of(5) && (x / 6) % 7 != 6 && (y % 20) < 12;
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
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 34s
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   28.32   99.00     25.57     24.02
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   26.22   99.00     22.27     22.12
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   20.65   99.00     19.56     23.23
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      32.71

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.81   99.00     21.81     23.05      32.71
    cs_xbr_pixel: ID3D11ComputeShader,
    cs_motion_est: ID3D11ComputeShader,
    cs_motion_est_coarse: ID3D11ComputeShader,
    cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
    cs_motion_luma: ID3D11ComputeShader,
    cs_motion_smooth: ID3D11ComputeShader,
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
    match value {
        None => 1,
        Some(v) => v.trim().parse::<u32>().ok().filter(|f| *f >= 2).unwrap_or(10).min(50),
    }

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/a-real.log","$d/a-breakdown.log" -Tail 12; $env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process 
-Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-gpu --offline --release --no-run *> 
"$d/a-test-build.log"; if ($LASTEXITCODE) { Get-Content "$d/a-test-build.log" -Tail 20; exit 1 }; 
$env:FLOWSCALE_BENCH_FLOW_SCALE='"'100'; "'$exe=(Get-ChildItem 
target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe).FullName; & $exe balanced_1080p_motion_interp_timing --ignored 
--nocapture *> "$d/a-timing.log"; Get-Content "$d/a-timing.log" -Tail 10' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/a-timing.log","$d/a-breakdown.log","$d/a-test-build.log" -Tail 9 -ErrorAction SilentlyContinue; rg -n 
'"'dispatch_motion_smooth|struct MotionParams|pub coarse_width' crates/flowscale-gpu/src/lib.rs; rg -n 
'\\.coarse_width|\\.coarse_height' crates -g '*.rs' | Select-Object -First 25; Get-ChildItem 
target/release/build/flowscale-gpu-b60bcd542fbef017/out -Filter 'motion_est*' | Select-Object 
Name,Length,LastWriteTime" in D:\flowscale
 succeeded in 797ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
1375:struct MotionParams {
1593:    pub coarse_width: u32,
2008:        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
2022:    fn dispatch_motion_smooth(
3295:        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr).unwrap();
crates\flowscale-gpu\src\lib.rs:1934:                flow_size: [self.coarse_width, self.coarse_height],
crates\flowscale-gpu\src\lib.rs:1956:                self.dispatch_fg(ctx, self.coarse_width.div_ceil(8), 
self.coarse_height.div_ceil(8));

Name                        Length LastWriteTime
----                        ------ -------------
motion_est_coarse_layer.cso  47504 11/22/2026 4:47:21 AM
motion_est_coarse.cso        21304 11/22/2026 4:47:13 AM
motion_est.cso              280008 11/22/2026 4:47:07 AM


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Copy-Item crates/flowscale-gpu/src/lib.rs "$d/a-lib.rs"
Copy-Item crates/flowscale-gpu/shaders/motion_est.hlsl "$d/a-motion.hlsl"
Copy-Item D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/src/lib.rs crates/flowscale-gpu/src/lib.rs
Copy-Item D:/flowscale-snapshots/accepted-4-q4/crates/flowscale-gpu/shaders/motion_est.hlsl 
crates/flowscale-gpu/shaders/motion_est.hlsl
' in D:\flowscale
 succeeded in 542ms:
 succeeded in 176370ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 34s
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      32.71

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.81   99.00     21.81     23.05      32.71
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.38
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.14   20.32   24.65        0/48

apply patch
 succeeded in 96861ms:
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.38
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.027 ms (motion 3.591, 
interpolation 0.436, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.87s


patch: completed
D:\flowscale\crates\flowscale-gpu\build.rs
D:\flowscale\crates\flowscale-gpu\shaders\motion_est.hlsl
D:\flowscale\crates\flowscale-gpu\shaders\motion_refine.hlsl
D:\flowscale\crates\flowscale-gpu\src\lib.rs
diff --git a/crates/flowscale-gpu/build.rs b/crates/flowscale-gpu/build.rs
index 66f25f9dc032e57e990b03052824783f5e82aec6..5a68d69044e39807d62960f31575ee678f5b2264
--- a/crates/flowscale-gpu/build.rs
+++ b/crates/flowscale-gpu/build.rs
@@ -15,6 +15,7 @@
     "motion_est.hlsl",
     "motion_luma.hlsl",
     "motion_smooth.hlsl",
+    "motion_refine.hlsl",
     "frame_interp.hlsl",
     "overlay_blend.hlsl",
     "sdr_to_scrgb.hlsl",
diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
index 8bf5e7dbb49bf6010f83596133901c2f8add9371..89278dc573e68913296f4ce15c1201583259fe55
--- a/crates/flowscale-gpu/shaders/motion_est.hlsl
+++ b/crates/flowscale-gpu/shaders/motion_est.hlsl
@@ -432,6 +432,7 @@
             {
                 uint2 coarseDim;
                 CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
+                coarseDim = min(coarseDim, max(4u, FlowSize / 2u));
                 int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                 float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                 int2 coarseSeed = int2(round(coarseMv.xy));
@@ -571,6 +572,7 @@
             {
                 uint2 cd;
                 CoarseMotion.GetDimensions(cd.x, cd.y);
+                cd = min(cd, max(4u, FlowSize / 2u));
                 float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
                 anchors[0] = int2(round(seeds.xy));
                 anchors[1] = int2(round(seeds.zw));
diff --git a/crates/flowscale-gpu/shaders/motion_refine.hlsl b/crates/flowscale-gpu/shaders/motion_refine.hlsl
new file mode 100644
index 0000000000000000000000000000000000000000..c5dfdf73347bd4eaf4130fb73e6ad29b492b026f
--- /dev/null
+++ b/crates/flowscale-gpu/shaders/motion_refine.hlsl
@@ -0,0 +1,68 @@
+cbuffer MotionParams : register(b0)
+{
+    uint2 FrameSize;
+    uint2 FlowSize;
+};
+
+Texture2D<float4> PrevFrame : register(t0);
+Texture2D<float4> CurrFrame : register(t1);
+Texture2D<float2> GuideMotion : register(t2);
+Texture2D<float> GuideConfidence : register(t3);
+RWTexture2D<float2> OutMotion : register(u0);
+RWTexture2D<float> OutConfidence : register(u1);
+
+float3 ColorAt(Texture2D<float4> frame, int2 p)
+{
+    return frame.Load(int3(clamp(p, int2(0, 0), int2(FrameSize) - 1), 0)).rgb;
+}
+
+float PatchSad(int2 center, int2 motion, float3 reference[9])
+{
+    float sad = 0.0f;
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            sad += dot(abs(reference[(y + 1) * 3 + x + 1]
+                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f));
+    return sad;
+}
+
+[numthreads(8, 8, 1)]
+void main(uint3 tid : SV_DispatchThreadID)
+{
+    if (any(tid.xy >= FlowSize))
+        return;
+    uint2 guideSize;
+    GuideMotion.GetDimensions(guideSize.x, guideSize.y);
+    float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
+    float2 guidePos = uv * float2(guideSize);
+    int2 cell = int2(guidePos);
+    float2 motion = GuideMotion.Load(int3(cell, 0));
+    float confidence = GuideConfidence.Load(int3(cell, 0));
+    int2 center = int2(uv * float2(FrameSize));
+    int2 direction = int2(frac(guidePos) >= 0.5f) * 2 - 1;
+    const int2 offsets[3] = { int2(1, 0), int2(0, 1), int2(1, 1) };
+    float3 reference[9];
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
+    float sad = PatchSad(center, int2(round(motion)), reference);
+    [branch] if (sad > 0.015f)
+    {
+        [unroll] for (int i = 0; i < 3; ++i)
+        {
+            int2 p = clamp(cell + offsets[i] * direction, int2(0, 0), int2(guideSize) - 1);
+            float2 candidate = GuideMotion.Load(int3(p, 0));
+            if (all(round(candidate) == round(motion)))
+                continue;
+            float cost = PatchSad(center, int2(round(candidate)), reference);
+            if (cost + 0.025f < 0.85f * sad)
+            {
+                sad = cost;
+                motion = candidate;
+                confidence = GuideConfidence.Load(int3(p, 0));
+            }
+        }
+    }
+    OutMotion[tid.xy] = motion;
+    OutConfidence[tid.xy] = confidence;
+}
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
index c03d264120fffc5552b9d0d90df344f0acc25b77..cc377b26b693314890915c2c42fbc6ec575b9521
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -1574,6 +1574,7 @@
     cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
     cs_motion_luma: ID3D11ComputeShader,
     cs_motion_smooth: ID3D11ComputeShader,
+    dense_guide: Option<DenseFlowGuide>,
     cs_frame_interp: ID3D11ComputeShader,
     projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
     /// Keep midpoint projection off on the low-end budget rung.
@@ -1613,6 +1614,15 @@
     emulate_repeat: u32,
 }
 
+struct DenseFlowGuide {
+    size: [u32; 2],
+    motion_srv: ID3D11ShaderResourceView,
+    motion_uav: ID3D11UnorderedAccessView,
+    confidence_srv: ID3D11ShaderResourceView,
+    confidence_uav: ID3D11UnorderedAccessView,
+    refine: ID3D11ComputeShader,
+}
+
 /// Parses `FLOWSCALE_EMULATE_IGPU`: unset = 1 (off), a factor >= 2 is used as-is, any other
 /// set value means 10x (Iris Xe vs RTX 4060 is ~1/9 compute, ~1/4 bandwidth).
 fn emulate_igpu_repeat(value: Option<&str>) -> u32 {
@@ -1653,6 +1663,24 @@
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32G32_FLOAT)?;
         let (occlusion_tex, occlusion_srv, occlusion_uav) =
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
+        let dense_guide = if pct == 100 {
+            let width = (flow_width / 2).max(8);
+            let height = (flow_height / 2).max(8);
+            let (_, motion_srv, motion_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32G32_FLOAT)?;
+            let (_, confidence_srv, confidence_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32_FLOAT)?;
+            Some(DenseFlowGuide {
+                size: [width, height],
+                motion_srv,
+                motion_uav,
+                confidence_srv,
+                confidence_uav,
+                refine: ctx.create_compute_shader(include_bytes!(concat!(env!("OUT_DIR"), "/motion_refine.cso")))?,
+            })
+        } else {
+            None
+        };
         let projected_flow = if pct >= 25 {
             // The two halves hold the midpoint and current-frame projections.
             let (_, srv, uav) =
@@ -1700,6 +1728,7 @@
                 .transpose()?,
             cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
             cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
+            dense_guide,
             cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
             projected_flow,
             projection_motion: AtomicBool::new(true),
@@ -1905,6 +1934,8 @@
         }
 
         let use_pyramid = clamped_radius >= 5;
+        let guide = self.dense_guide.as_ref().filter(|_| clamped_radius == 8);
+        let flow_size = guide.map_or([self.flow_width, self.flow_height], |guide| guide.size);
         self.projection_motion.store(use_pyramid, Ordering::Relaxed);
         // Keep radius-4 output on the first pair; save wide seeds for its successor.
         let acquire_low = !use_pyramid && !use_history;
@@ -1928,9 +1959,10 @@
                 ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
             }
             // Pass 0: Coarse pyramid level into `coarse_motion_uav` for large shifts (> 8 px).
+            let coarse_size = flow_size.map(|size| (size / 2).max(4));
             let coarse_params = MotionParams {
                 frame_size: [w, h],
-                flow_size: [self.coarse_width, self.coarse_height],
+                flow_size: coarse_size,
                 search_radius: clamped_radius,
                 block_radius: 2,
                 pass_mode: 0,
@@ -1938,7 +1970,7 @@
             };
             ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
             let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
-                .filter(|_| use_pyramid)
+                .filter(|_| use_pyramid && guide.is_none())
                 .unwrap_or(&self.cs_motion_est_coarse);
             unsafe {
                 ctx.context.CSSetShader(coarse_shader, None);
@@ -1952,7 +1984,7 @@
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(coarse_uavs.as_ptr()), None);
                 ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-                self.dispatch_fg(ctx, self.coarse_width.div_ceil(8), self.coarse_height.div_ceil(8));
+                self.dispatch_fg(ctx, coarse_size[0].div_ceil(8), coarse_size[1].div_ceil(8));
                 let null_uavs = [None, None, None];
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(null_uavs.as_ptr()), None);
@@ -1964,7 +1996,7 @@
         // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
         let fine_params = MotionParams {
             frame_size: [w, h],
-            flow_size: [self.flow_width, self.flow_height],
+            flow_size,
             search_radius: clamped_radius,
             block_radius: 2,
             pass_mode: (if use_pyramid { 1 } else { 2 })
@@ -1985,8 +2017,8 @@
                     (use_pyramid || use_low_seed).then(|| self.coarse_motion_srv.clone()),
                     None,
                     // The fine pass writes the raw field, leaving the last smoothed field readable.
-                    use_history.then(|| self.motion_srv.clone()),
-                    use_history.then(|| self.occlusion_srv.clone()),
+                    use_history.then(|| guide.map_or(&self.motion_srv, |guide| &guide.motion_srv).clone()),
+                    use_history.then(|| guide.map_or(&self.occlusion_srv, |guide| &guide.confidence_srv).clone()),
                 ]),
             );
             let raw_uavs = [
@@ -1996,7 +2028,7 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(raw_uavs.as_ptr()), None);
             ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, flow_size[0].div_ceil(8), flow_size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
@@ -2004,7 +2036,26 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
         }
-        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
+        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv, guide)?;
+        if let Some(guide) = guide {
+            let params = MotionParams {
+                flow_size: [self.flow_width, self.flow_height],
+                ..fine_params
+            };
+            ctx.update_constant_buffer(&self.motion_cb, &params)?;
+            unsafe {
+                ctx.context.CSSetShader(&guide.refine, None);
+                ctx.context.CSSetShaderResources(0, Some(&[
+                    Some(prev_srv.clone()), Some(curr_srv.clone()),
+                    Some(guide.motion_srv.clone()), Some(guide.confidence_srv.clone()),
+                ]));
+                let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
+                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+                ctx.context.CSSetShaderResources(0, Some(&[None, None, None, None]));
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some([None, None].as_ptr()), None);
+            }
+        }
         *history = Some(MotionHistory {
             frame: curr_srv.clone(),
             size: [w, h],
@@ -2023,6 +2074,7 @@
         ctx: &D3d11Context,
         prev_srv: &ID3D11ShaderResourceView,
         curr_srv: &ID3D11ShaderResourceView,
+        guide: Option<&DenseFlowGuide>,
     ) -> Result<(), GpuError> {
         unsafe {
             ctx.context.CSSetShader(&self.cs_motion_smooth, None);
@@ -2037,12 +2089,16 @@
                     Some(curr_srv.clone()),
                 ]),
             );
-            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+            let (size, motion, confidence) = guide.map_or(
+                ([self.flow_width, self.flow_height], &self.motion_uav, &self.occlusion_uav),
+                |guide| (guide.size, &guide.motion_uav, &guide.confidence_uav),
+            );
+            let uavs = [Some(motion.clone()), Some(confidence.clone())];
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
             ctx.context
                 .CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, size[0].div_ceil(8), size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None]));
@@ -3291,7 +3347,7 @@
                 0,
             );
         }
-        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr).unwrap();
+        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr, None).unwrap();
 
         let mut mv_desc = D3D11_TEXTURE2D_DESC::default();
         unsafe { pipeline.motion_tex.GetDesc(&mut mv_desc) };

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; 
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real --bin fg_errmap --bin fg_breakdown *> "$d/b-build.log"; if ($LASTEXITCODE) { Get-Content 
"$d/b-build.log" -Tail 25; exit 1 }; target/release/fg_quality.exe b100 *> "$d/b-quality.log"; 
target/release/fg_real.exe *> "$d/b-real.log"; target/release/fg_breakdown.exe b100 *> "$d/b-breakdown.log"; 
Get-Content "$d/b-quality.log","$d/b-real.log","$d/b-breakdown.log" -Tail 10' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/a-timing.log","$d/a-breakdown.log","$d/a-test-build.log" -Tail 12 -ErrorAction SilentlyContinue; Select-String 
-Path "$d/q4-psnr.log" -Pattern '"'"'^(b100|b50)'"'; "'$fxc='"'C:/Program Files (x86)/Windows 
Kits/10/bin/10.0.26100.0/x64/fxc.exe'; & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$d/refine.cso" 
crates/flowscale-gpu/shaders/motion_refine.hlsl' in D:\flowscale
 succeeded in 761ms:

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 100% motion + interpolation median 4.027 ms (motion 3.591, 
interpolation 0.436, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 1.87s

config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.14   20.32   24.65        0/48
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 33s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:4:b100           8 |   28.72   99.00     27.31     21.77
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:5:b50            8 |   30.24   99.00     27.39     24.32
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:11:b100          16 |   27.38   99.00     23.76     20.87
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:12:b50           16 |   28.33   99.00     23.91     23.17
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:18:b100          48 |   21.28   99.00     20.13     21.88
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:19:b50           48 |   21.40   99.00     20.28     23.37
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:25:b100           3 |       -       -         -         - 
     33.13
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:26:b50            3 |       -       -         -         - 
     32.40
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:34:b100       |   24.51   99.00     22.79     21.48      
33.13
C:\Users\garvana\AppData\Local\Temp\flowscale-q5\q4-psnr.log:35:b50        |   24.92   99.00     22.93     23.59      
32.40
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q5\refine.cso


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
use std::{collections::hash_map::DefaultHasher, env, fs, hash::{Hash, Hasher}, path::Path, process::{self, Command}};
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let output = args.iter().position(|arg| arg == \"/Fo\").unwrap() + 1;
    let source = args.last().unwrap();
    let mut hash = DefaultHasher::new();
    fs::read(source).unwrap().hash(&mut hash);
    args[..output].hash(&mut hash);
    let cache = env::current_exe().unwrap().with_file_name(format"'!("fxc-{:016x}.cso", hash.finish()));
    let fxc = r"C:'"\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe\";
    let target = Path::new(&args[output]);
    if let Some(seed) = env::var_os(\"FLOW_Q5_SEED_FXC\") {
        let seed = Path::new(&seed).join(target.file_name().unwrap());
        if seed.is_file() { fs::copy(seed, &cache).unwrap(); }
    }
    if fs::copy(&cache, target).is_ok() { return; }
    let status = Command::new(fxc).args(&args).status().unwrap();
    if status.success() { fs::copy(target, cache).unwrap(); }
    process::exit(status.code().unwrap_or(1));
}
'@ | Set-Content \""'$d/fxc-cache.rs"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
rustc "$d/fxc-cache.rs" -o "$d/fxc-cache.exe"' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p="$d/maps.py"; (Get-Content $p 
-Raw).Replace('"'(x-phase)%360','(x+phase)%360').Replace('v[0]-2*s','v[0]+2*s').Replace('72+2*s+8 < phase < 352','80 < 
phase < 352-2*s') | Set-Content "'$p
python "$d/maps.py" "$d/q4-map100" "$d/q4-map50"
Get-Content "$d/b-build.log" -Tail 12
Get-ChildItem target/release/build -Directory -Filter '"'flowscale-gpu-*' | Select-Object Name" in D:\flowscale
 succeeded in 1005ms:
q4-map100 480 270 pillar/core within 1px 93.3 background within 1px 94.6 crosshair PSNR 21.25
q4-map50 240 135 pillar/core within 1px 93.0 background within 1px 94.7 crosshair PSNR 21.35
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name
----
flowscale-gpu-143f73625ffbb7d5
flowscale-gpu-52898b635e90ddc3
flowscale-gpu-6135228bf0e2e0e6
flowscale-gpu-b60bcd542fbef017


 succeeded in 1322ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/b-build.log","$d/b-quality.log" -Tail 14 -ErrorAction SilentlyContinue; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Skip 293 -First 94; Get-ChildItem target/debug/build 
-Directory -Filter '"'flowscale-gpu-*' | Select-Object Name; Get-Content C:/Users/garvana/.codex/memories/MEMORY.md 
-TotalCount 10" in D:\flowscale
 succeeded in 642ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

    // Protect opaque and semi-transparent/anti-aliased HUDs via axial luma gradient agreement.
    float staticDiff = length(linearPrev.rgb - linearCurr.rgb);
    float uiGate = min(UiThreshold * 0.45f, 0.22f);
    float staticMask = 0.0f;
    [branch]
    if (UiThreshold > 0.0f && staticDiff < uiGate)
    {
        const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
        float4 pAxial = AxialLumaDelta(PrevFrame, uv, invFrame, dot(linearPrev.rgb, luma));
        float4 qAxial = AxialLumaDelta(CurrFrame, uv, invFrame, dot(linearCurr.rgb, luma));
        float2 gPrev = pAxial.xz - pAxial.yw;
        float2 gCurr = qAxial.xz - qAxial.yw;
        float4 pMagnitude = abs(pAxial);
        float4 qMagnitude = abs(qAxial);
        float cPrev = max(max(pMagnitude.x, pMagnitude.y), max(pMagnitude.z, pMagnitude.w));
        float cCurr = max(max(qMagnitude.x, qMagnitude.y), max(qMagnitude.z, qMagnitude.w));
        float edge = min(length(gPrev), length(gCurr));
        float gradErr = length(gPrev - gCurr) / (length(gPrev) + length(gCurr) + 0.02f);

        float diffThresh = min(UiThreshold, 0.025f);
        float contrast = max(cPrev, cCurr);
        float staticSteady = (staticDiff < 0.004f) ? 1.0f : saturate(1.0f - staticDiff / max(contrast * 0.35f, 
0.005f));
        // Opposing edges cancel the centered gradient of thin opaque lines.
        float lineContrast = min(cPrev, cCurr);
        float thinLine = smoothstep(0.08f, 0.16f, lineContrast);
        float opaqueMask = (1.0f - saturate(staticDiff / max(diffThresh, 1e-4f))) * staticSteady
            * max(thinLine, 1.0f - smoothstep(0.02f, 0.10f, gradErr));

        float transUpper = max(0.09f, uiGate);
        float transLo = min(0.08f, transUpper - 0.01f);
        float transHud = smoothstep(0.03f, 0.10f, edge)
            * (1.0f - smoothstep(0.28f, 0.62f, gradErr))
            * (1.0f - smoothstep(transLo, transUpper, staticDiff))
            * smoothstep(0.01f, 0.06f, diff - staticDiff);

        staticMask = max(opaqueMask, transHud);
        // At an opaque boundary, the moving exterior can disagree while the interior stays flat.
        float4 flat = max(pMagnitude, qMagnitude);
        if (projectedSize.x > 0 && staticDiff < 0.002f
            && min(flat.x, flat.y) < 0.001f && min(flat.z, flat.w) < 0.001f)
            staticMask = 1.0f;
    }

    // Slight motion (<=8 px): thin HUD glyphs and their AA/shadow pixels share 8x8 flow blocks with
    // moving scenery. Pin a pixel when its 3x3 neighbourhood holds stationary high-contrast
    // structure and the unwarped blend explains it better than the warp.
    float mvLen2 = dot(mvPx, mvPx);
    // A nearly exact match with coherent source flow is stronger evidence than a shared hue.
    bool coherentWarp = diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f
        && occConf > 0.7f && gridVariation < 1.0f;
    [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
        && diff > staticDiff && staticDiff < 0.3f)
    {
        const float3 lumaW = float3(0.2126f, 0.7152f, 0.0722f);
        float centerLuma = dot(linearPrev.rgb, lumaW);
        float stableEdges = 0.0f;
        [unroll] for (int dy = -1; dy <= 1; ++dy)
        {
            [unroll] for (int dx = -1; dx <= 1; ++dx)
            {
                int2 q = clamp(int2(tid.xy) + int2(dx, dy), int2(0, 0), int2(FrameSize) - 1);
                float3 a = PrevFrame.Load(int3(q, 0)).rgb;
                float3 b = CurrFrame.Load(int3(q, 0)).rgb;
                float still = 1.0f - smoothstep(0.02f, 0.06f, length(a - b));
                stableEdges += still * smoothstep(0.06f, 0.14f, abs(dot(a, lumaW) - centerLuma));
            }
        }
        float pinned = smoothstep(1.5f, 3.0f, stableEdges)
            * smoothstep(0.0f, 0.03f, diff - staticDiff)
            * (1.0f - smoothstep(0.12f, 0.3f, staticDiff));
        staticMask = max(staticMask, pinned);
    }

    // Visibility is explicit: clamping a coordinate does not make an unavailable source valid.
    float2 sourcePrev = uv - mv * Alpha;
    float2 sourceCurr = uv + mv * (1.0f - Alpha);
    float prevValid = all(sourcePrev >= 0.5f * invFrame) && all(sourcePrev <= 1.0f - 0.5f * invFrame) ? 1.0f : 0.0f;
    float currValid = all(sourceCurr >= 0.5f * invFrame) && all(sourceCurr <= 1.0f - 0.5f * invFrame) ? 1.0f : 0.0f;
    float archWeight = 4.0f * Alpha * (1.0f - Alpha);
    // A disoccluding edge can disagree in both warps. Compare against the error
    // of the unwarped samples before blending back to them.
    float chromaMismatch = length(Chroma(prevSample.rgb - currSample.rgb));
    float warpRelief = 0.75f * staticDiff * (1.0f - smoothstep(0.03f, 0.12f, chromaMismatch));
    float warpResidual = max(0.0f, diff - warpRelief);
    float badPhoto = smoothstep(0.06f, 0.22f, warpResidual);
    float badFlow = (1.0f - occConf) * smoothstep(0.045f, 0.16f, warpResidual);
    float bad = max(badPhoto, badFlow);
    float4 unwarped = lerp(linearPrev, linearCurr, Alpha);
    // Translucent HUD pixels show moving scenery through the overlay: the crossfade keeps it on the
    // midpoint in time (Curr showed it a half frame late: 18.6 vs 22.3 dB on fg_quality hud_panel).
    // Exactly static pixels have Prev == Curr, so this is unchanged for opaque HUD.
    float4 hudTarget = unwarped;
    float4 nearestReal = lerp(linearPrev, linearCurr, smoothstep(0.0f, 1.0f, Alpha));

Name
----
flowscale-gpu-36a0335cb0aff257
flowscale-gpu-9fb1e7d724791953
flowscale-gpu-b024d757f91604b5
flowscale-gpu-c05cb5d6397b0411
# Task Group: D:\flowscale / frame generation audit, HUD and GPU timing

scope: Continue the FG-only D3D11 quality, capture wakeup, timing and pacing audit; translucent HUD and real-game 
quality remain unresolved.
applies_to: cwd=D:\flowscale; reuse_rule=checkout, test state and RTX 4060 Laptop GPU measurements are historical; 
inspect current code and rerun before claiming current results.

## Task 1: Repair and verify FG pipeline regressions, partial

### rollout_summary_files

- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md (cwd=\\?\D:\flowscale, r
ollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e511-fea5-7460-b2b0-401496e
33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/b-build.log","$d/b-quality.log","$d/b-real.log","$d/b-breakdown.log" -Tail 16 -ErrorAction SilentlyContinue; 
Get-Process fxc,cargo,rustc,fg_quality,fg_real -ErrorAction SilentlyContinue | Select-Object Name,CPU; Get-ChildItem 
target/release/build/flowscale-gpu-b60bcd542fbef017/out -Filter '"'motion_refine.cso' | Select-Object Name,Length; 
Get-Date" in D:\flowscale
 succeeded in 645ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name    CPU
----    ---
cargo  0.23
fxc   59.00
           


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl 
-TotalCount 138; Get-ChildItem D:/flowscale -Filter '*graphify*' -Recurse -Directory -Depth 2 | Select-Object -First 
12 FullName; "'$d="$env:TEMP/flowscale-q5"; Get-Content "$d/b-build.log","$d/b-quality.log" -Tail 10 -ErrorAction 
SilentlyContinue' in D:\flowscale
 exited 1 in 641ms:
// Clean-room bidirectional motion-compensated frame interpolation with occlusion & static-UI protection (cs_5_0).
cbuffer InterpParams : register(b0)
{
    uint2 FrameSize;
    float Alpha;       // interpolation factor in [0, 1]
    float UiThreshold; // static-UI confidence threshold (0 disables)
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> MotionVectors : register(t2);
Texture2D<float> OcclusionMask : register(t3);
Texture2D<uint> ProjectedFlow : register(t4);
RWTexture2D<uint> Projection : register(u1);
RWTexture2D<float4> OutputFrame : register(u0);
SamplerState LinearClamp : register(s0);

// CPU Vulkan trades boundary-repair searches for a bounded bilinear warp.
[numthreads(8, 8, 1)]
void cpu(uint3 tid : SV_DispatchThreadID)
{
    if (any(tid.xy >= FrameSize)) return;
    float4 p = PrevFrame.Load(int3(tid.xy, 0));
    float4 c = CurrFrame.Load(int3(tid.xy, 0));
    if (Alpha <= 0) { OutputFrame[tid.xy] = p; return; }
    if (Alpha >= 1) { OutputFrame[tid.xy] = c; return; }
    float4 direct = lerp(p, c, Alpha);
    float3 delta = abs(p.rgb - c.rgb);
    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);
    float2 motionPixels = MotionVectors.SampleLevel(LinearClamp, uv, 0);
    if (max(delta.r, max(delta.g, delta.b)) < 0.002f && dot(motionPixels, motionPixels) < 0.25f)
    {
        OutputFrame[tid.xy] = direct;
        return;
    }
    float2 motion = motionPixels / float2(FrameSize);
    float confidence = saturate(OcclusionMask.SampleLevel(LinearClamp, uv, 0));
    float4 warped = lerp(
        PrevFrame.SampleLevel(LinearClamp, uv - motion * Alpha, 0),
        CurrFrame.SampleLevel(LinearClamp, uv + motion * (1.0f - Alpha), 0), Alpha);
    OutputFrame[tid.xy] = lerp(direct, warped, smoothstep(0.2f, 0.7f, confidence));
}

float4 AxialLumaDelta(Texture2D<float4> frame, float2 uv, float2 texel, float centerLuma)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float rx = dot(frame.SampleLevel(LinearClamp, uv + float2(texel.x, 0.0f), 0).rgb, luma);
    float lx = dot(frame.SampleLevel(LinearClamp, uv - float2(texel.x, 0.0f), 0).rgb, luma);
    float dy = dot(frame.SampleLevel(LinearClamp, uv + float2(0.0f, texel.y), 0).rgb, luma);
    float uy = dot(frame.SampleLevel(LinearClamp, uv - float2(0.0f, texel.y), 0).rgb, luma);
    return float4(rx, lx, dy, uy) - centerLuma;
}

float SourceFlowError(float2 uv, float2 candidate, float2 invFrame, uint2 flowSize)
{
    float2 source = uv - Alpha * candidate * invFrame;
    int2 cell = clamp(int2(round(source * float2(flowSize) - 0.5f)), int2(0,0), int2(flowSize)-1);
    return length(MotionVectors.Load(int3(cell,0)) - candidate);
}

float2 WarpBarrier(float2 uv, float2 warp)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float2 delta = warp - uv;
    float2 step = delta / 4.0f;
    float2 result = float2(0.0f, 1.0f);
    float p0 = dot(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    float c0 = dot(CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    [unroll] for (int i = 1; i <= 4; ++i)
    {
        float2 at = uv + step * i;
        float p = dot(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
        float c = dot(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
        float g0 = p - p0;
        float g1 = c - c0;
        float strength = g0 * g1 > 0.0f ? min(abs(g0), abs(g1)) : 0.0f;
        if (strength > result.x)
            result = float2(strength, g0 > 0.0f ? saturate((p0 + c0) / max(0.01f, p + c)) : 1.0f);
        p0 = p;
        c0 = c;
    }
    return float2(smoothstep(0.08f, 0.19f, result.x), result.y);
}

float3 Chroma(float3 rgb)
{
    return rgb - (rgb.r + rgb.g + rgb.b) / 3.0f;
}

float StationaryChroma(float3 a, float3 b)
{
    float aa = dot(a, a);
    float bb = dot(b, b);
    float cosine = dot(a, b) * rsqrt(max(1e-5f, aa * bb));
    return smoothstep(0.005f, 0.015f, min(aa, bb)) * smoothstep(0.93f, 0.99f, cosine);
}

void ProjectFlow(uint2 cell, uint2 flowSize)
{
    if (any(cell >= flowSize))
        return;
    float2 motion = MotionVectors.Load(int3(cell, 0));
    float2 uv = (float2(cell) + 0.5f) / float2(flowSize);
    float2 end = uv + motion / float2(FrameSize);
    float3 p = PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb;
    float3 q = CurrFrame.SampleLevel(LinearClamp, end, 0).rgb;
    float residual = length(p - q) + 0.10f * (1.0f - OcclusionMask.Load(int3(cell, 0)));
    float2 target = float2(cell) + Alpha * motion * float2(flowSize) / float2(FrameSize);
    int2 dest = int2(round(target));
    // Both projections rank competing sources by photometric residual.
    uint score = uint(254.0f * saturate(residual));
    uint packed = (score << 24) | (cell.y << 12) | cell.x;
    if (all(dest >= 0) && all(dest < int2(flowSize)))
        InterlockedMin(Projection[dest], packed);
    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
        InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    uint2 flowSize;
    MotionVectors.GetDimensions(flowSize.x, flowSize.y);
    if (UiThreshold < 0.0f)
    {
        ProjectFlow(tid.xy, flowSize);
        return;
    }
    if (tid.x >= FrameSize.x || tid.y >= FrameSize.y)
        return;

    if (Alpha <= 0.0f || Alpha >= 1.0f)
    {
        OutputFrame[tid.xy] = Alpha <= 0.0f ? PrevFrame.Load(int3(tid.xy, 0)) : CurrFrame.Load(int3(tid.xy, 0));
        return;
    }


FullName
--------
D:\flowscale\graphify-out
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)


codex
The wider-patch trial raised crosshair PSNR from 21.48 to 23.05 dB and CS2 from 37.24 to 37.38 dB, but scene PSNR fell 
to 23.81 dB. I’ve moved on to testing a shared 8-pixel search with a separate 4-pixel refinement pass.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/b-build.log","$d/b-quality.log","$d/b-real.log","$d/b-breakdown.log" -Tail 16 -ErrorAction SilentlyContinue; 
Get-ChildItem target/release/build/flowscale-gpu-b60bcd542fbef017/out -Filter '"'motion_refine.cso' | Select-Object 
Name,Length; Get-Process fxc,cargo,rustc,fg_quality,fg_real -ErrorAction SilentlyContinue | Select-Object Name,CPU" in 
D:\flowscale
 exited 1 in 644ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 28s
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)

Name              Length
----              ------
motion_refine.cso  12856
fg_quality             1


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Copy-Item target/release/build/flowscale-gpu-b60bcd542fbef017/out "$d/b-cso" -Recurse -Force
$env:FLOW_Q5_SEED_FXC="$d/b-cso"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --offline --release --no-run *> "$d/b-test-build.log"
if ($LASTEXITCODE) { Get-Content "$d/b-test-build.log" -Tail 25; exit 1 }
Copy-Item target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe "$d/b-test.exe" -Force
Get-Content "$d/b-test-build.log" -Tail 8' in D:\flowscale
 succeeded in 6895ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 5.68s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
  Executable tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/b-quality.log","$d/b-real.log","$d/b-breakdown.log" -Tail 18 -ErrorAction SilentlyContinue; Get-Process 
fg_quality,fg_real,fg_breakdown -ErrorAction SilentlyContinue | Select-Object Name,CPU' in D:\flowscale
 exited 1 in 656ms:
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   30.35   99.00     26.27     24.17
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   28.41   99.00     23.00     23.32
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   21.43   99.00     19.68     24.11
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.18

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.96   99.00     22.19     23.85      33.18
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.50
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

Name           CPU
----           ---
fg_breakdown 38.47


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content "$d/b-breakdown.log" 
-Tail 8; Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Skip 387 -First 118; rg -n 
'"'D3D11_SHADER|readback_rg|readback_f2|make.*frame' crates/flowscale-gpu/src/lib.rs | Select-Object -Last 29; 
Get-Process fg_breakdown -ErrorAction SilentlyContinue | Select-Object CPU" in D:\flowscale
 succeeded in 697ms:
    float visibilityWeight = prevValid * (1.0f - Alpha) + currValid * Alpha;
    float4 baseWarped = visibilityWeight > 0.0f
        ? (prevSample * prevValid * (1.0f - Alpha) + currSample * currValid * Alpha) / visibilityWeight
        : nearestReal;
    float4 warped = lerp(baseWarped, nearestReal, bad * archWeight);

    // Prefer the warp that stays on the same side of a screen-stationary edge.
    [branch] if (UiThreshold > 0.0f && diff > 0.15f && occConf > 0.4f && dot(mvPx, mvPx) > 64.0f
        && staticDiff < diff * 0.8f && prevValid * currValid > 0.0f)
    {
        float2 prevBarrier = WarpBarrier(uv, uvPrev);
        float2 currBarrier = WarpBarrier(uv, uvCurr);
        float edge = prevBarrier.x - currBarrier.x;
        warped = lerp(warped, edge > 0.0f ? currSample : prevSample, abs(edge));
        float paired = min(prevBarrier.x, currBarrier.x)
            * (1.0f - smoothstep(0.15f, 0.40f, abs(prevBarrier.y - currBarrier.y)));
        float3 attenuated = lerp(prevSample.rgb * prevBarrier.y, currSample.rgb * currBarrier.y, Alpha);
        warped.rgb = lerp(warped.rgb, attenuated, paired);
    }

    // Resolve uncertain visibility without snapping between screen positions.
    float uncovered = smoothstep(2.0f, 3.0f, supportError);
    [branch] if (uncovered > 0.0f)
    {
        int2 cell = clamp(int2(round(uvPrev * float2(flowSize) - 0.5f)), int2(0,0), maxFlow);
        float2 sourceMotion = MotionVectors.Load(int3(cell, 0));
        float useWarp = currValid * smoothstep(0.25f, 1.0f, dot(sourceMotion, sourceMotion));
        // Do not advect a stationary colored feature through a disocclusion.
        if (UiThreshold > 0.0f && useWarp > 0.0f)
        {
            float3 fixedCurrent = Chroma(linearCurr.rgb);
            float3 movingCurrent = Chroma(currSample.rgb);
            float center = StationaryChroma(fixedCurrent, Chroma(linearPrev.rgb));
            float passed = StationaryChroma(movingCurrent, Chroma(PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb));
            float chromaMove = smoothstep(0.05f, 0.16f, length(fixedCurrent - movingCurrent));
            useWarp *= 1.0f - chromaMove * max(center, passed);
        }
        warped = lerp(warped, lerp(linearCurr, currSample, useWarp), uncovered);
    }

    // A disagreeing endpoint can be occupied by a different projected motion layer.
    [branch] if (diff > 0.12f && alternateScore < 0.05f && prevValid * currValid > 0.0f
        && length(alternateMotion - mvPx) > 4.0f && dot(mvPx, mvPx) > 16.0f)
    {
        float2 alt = alternateMotion * invFrame;
        float2 prevMatchAt = uvCurr - alt;
        float2 currMatchAt = uvPrev + alt;
        bool currCovered = false;
        bool prevCovered = false;
        if (SourceFlowError(uvCurr - (1.0f - Alpha) * alt, alternateMotion, invFrame, flowSize) < 2.0f)
            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.008f;
        if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 0.008f;
        if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
            warped = currCovered ? prevSample : currSample;
    }

    // Gated 4-tap clamped high-frequency restore on confident moving non-HUD pixels with fractional sampling blur.
    [branch]
    if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f && 
archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
    {
        float2 fp = frac(uvPrev * float2(FrameSize) - 0.5f);
        float2 fc2 = frac(uvCurr * float2(FrameSize) - 0.5f);
        float2 bp = 2.0f * min(fp, 1.0f - fp);
        float2 bc = 2.0f * min(fc2, 1.0f - fc2);
        float subBlur = max(max(bp.x, bp.y), max(bc.x, bc.y));
        [branch]
        if (subBlur > 0.28f)
        {
            float3 cR = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + float2(invFrame.x, 0.0f)), 0).rgb;
            float3 cL = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr - float2(invFrame.x, 0.0f)), 0).rgb;
            float3 cD = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + float2(0.0f, invFrame.y)), 0).rgb;
            float3 cU = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr - float2(0.0f, invFrame.y)), 0).rgb;
            float3 nMin = min(min(cR, cL), min(cD, cU));
            float3 nMax = max(max(cR, cL), max(cD, cU));
            float3 detail = currSample.rgb - 0.25f * (cR + cL + cD + cU);
            float crispGain = 0.22f * subBlur * archWeight * (1.0f - bad)
                * smoothstep(0.60f, 0.85f, occConf)
                * (1.0f - smoothstep(0.0f, 0.25f, staticMask));
            warped.rgb = clamp(warped.rgb + detail * crispGain, min(warped.rgb, nMin), max(warped.rgb, nMax));
        }
    }

    // A tap explained by another trajectory belongs to the occluder. Use the other tap.
    [branch] if (projectedSize.x > 0 && diff > 0.08f && mvLen2 >= 144.0f && prevValid * currValid > 0.0f)
    {
        int2 prevCell = clamp(int2(uvPrev * float2(flowSize)), int2(0, 0), maxFlow);
        int2 currCell = clamp(int2(uvCurr * float2(flowSize)), int2(0, 0), maxFlow);
        float2 prevMotion = MotionVectors.Load(int3(prevCell, 0));
        float2 prevDelta = prevMotion - mvPx;
        uint packed = ProjectedFlow.Load(int3(currCell + int2(0, flowSize.y), 0));
        float2 currMotion = mvPx;
        if (packed != 0xffffffffu)
            currMotion = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
        float2 currDelta = currMotion - mvPx;
        bool prevCovered = false;
        bool currCovered = false;
        if (dot(prevDelta, prevDelta) > 100.0f)
        {
            float2 at = uvPrev + prevMotion * invFrame;
            prevCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - prevSample.rgb) < 0.008f;
        }
        if (dot(currDelta, currDelta) > 100.0f)
        {
            float2 at = uvCurr - currMotion * invFrame;
            currCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - currSample.rgb) < 0.008f;
        }
        if (currCovered && !prevCovered)
            warped = prevSample;
        else if (prevCovered && !currCovered)
        {
            float prevLen2 = dot(prevMotion, prevMotion);
            float along = dot(mvPx, prevMotion);
            if (uncovered < 0.05f)
                warped = currSample;
            // Parallel, slower motion can carry the layer revealed behind the unsupported warp.
38:    D3D11_SHADER_RESOURCE_VIEW_DESC, D3D11_SHADER_RESOURCE_VIEW_DESC_0, D3D11_TEX2D_SRV,
340:    let desc = D3D11_SHADER_RESOURCE_VIEW_DESC {
343:        Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {

  CPU
  ---
73.36


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Copy-Item crates/flowscale-gpu/shaders/motion_refine.hlsl "$d/b-refine.hlsl"
Copy-Item target/release/fg_quality.exe "$d/b-quality.exe"
Copy-Item target/release/fg_errmap.exe "$d/b-map.exe"
$p='"'crates/flowscale-gpu/shaders/motion_refine.hlsl'
(Get-Content "'$p -Raw).Replace('"'if (sad > 0.015f)','if (sad > 100.0f)') | Set-Content "'$p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality *> "$d/b0-build.log"
if ($LASTEXITCODE) { Get-Content "$d/b0-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/b0-quality.log"
Get-Content "$d/b0-quality.log" -Tail 7' in D:\flowscale
 succeeded in 166111ms:
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   21.43   99.00     19.68     24.11
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.18

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.96   99.00     22.19     23.85      33.18
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.50
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.85   21.01   26.03        0/48

 succeeded in 14774ms:
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      32.01

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.93   99.00     21.70     23.16      32.01

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/b-breakdown.log","$d/b0-build.log","$d/b0-quality.log" -Tail 10 -ErrorAction SilentlyContinue; Get-Process 
fg_quality,fg_breakdown,fxc -ErrorAction SilentlyContinue | Select-Object Name,CPU; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Last 38; rg -n '"'enum 
FrameGenerationSize|BALANCED_SEARCH_RADIUS|fn search_radius_for_fg_size' crates/flowscale-gpu/src/lib.rs" in 
D:\flowscale
 succeeded in 649ms:
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      20.85   21.01   26.03        0/48
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 9.62s
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   21.39   99.00     19.31     23.21
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      32.01

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.93   99.00     21.70     23.16      32.01
            float currStill = 1.0f - smoothstep(0.002f, 0.012f, length(currSample.rgb - currOther));
            float centerStill = 1.0f - smoothstep(0.002f, 0.012f, staticDiff);
            float2 edge = smoothstep(0.18f, 0.38f, float2(length(prevLayer - unwarped.rgb),
                                                           length(currLayer - unwarped.rgb)));
            // An agreeing warp or resolved disocclusion needs a persistent color boundary as corroboration.
            if (diff <= 0.012f || uncovered > 0.0f)
            {
                float2 prevBoundary = float2(length(Chroma(prevSample.rgb - linearPrev.rgb)),
                                             length(Chroma(currOther - linearPrev.rgb)));
                float2 currBoundary = float2(length(Chroma(prevOther - linearCurr.rgb)),
                                             length(Chroma(currSample.rgb - linearCurr.rgb)));
                edge *= smoothstep(0.003f, 0.025f, min(prevBoundary, currBoundary));
            }
            float2 blocked = edge * float2(prevStill, currStill);
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
            // One uncovered tap can supply background hidden by a stationary glyph in the other.
            float preferCurr = blocked.x - blocked.y;
            float3 clear = preferCurr > 0.0f ? currSample.rgb : prevSample.rgb;
            separated = lerp(separated, clear, (preferCurr > 0.0f ? 1.0f - Alpha : Alpha) * abs(preferCurr) * (1.0f - 
centerStill));
            float evidence = max(max(blocked.x, blocked.y), centerStill * max(edge.x, edge.y));
            warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);
        }

        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }


    // Nearly identical direct samples are better evidence than an unreliable warp.
    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.05f, staticDiff));
    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}
1296:pub fn search_radius_for_fg_size(size: FrameGenerationSize) -> i32 {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Copy-Item "$d/b-refine.hlsl" crates/flowscale-gpu/shaders/motion_refine.hlsl
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
"'$s=Get-Content $p -Raw
$s=$s.Replace('"'int2 maxFlow = int2(flowSize) - 1;', 'int2 maxFlow = int2(flowSize) - 1;
    int repairStep = all(flowSize * 4u + 3u >= FrameSize) ? 2 : 1;')
"'$s=$s.Replace('"'nearestFlow + repairDirs[ri]', 'nearestFlow + repairDirs[ri] * repairStep')
"'$s=$s.Replace('"'nearestFlow + nearby[k]', 'nearestFlow + nearby[k] * repairStep')
"'$s | Set-Content $p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real *> "$d/c-build.log"
if ($LASTEXITCODE) { Get-Content "$d/c-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/c-quality.log"
target/release/fg_real.exe *> "$d/c-real.log"
Get-Content "$d/c-quality.log","$d/c-real.log" -Tail 7' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'
Get-Content \""'$d/c-build.log","$d/c-quality.log" -Tail 8 -ErrorAction SilentlyContinue
& "$b/target/release/fg_errmap.exe" "$d/q4-map48" 48 b100
& "$b/target/release/fg_errmap.exe" "$d/q4-map50-48" 48 b50
& "$d/b-map.exe" "$d/b-map48" 48 b100
rg -n '"'HUD_PANEL|HUD_OPAQUE' \""'$d/bench/src/scene.rs" | Select-Object -First 4
' in D:\flowscale
 succeeded in 28460ms:
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.22

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.94   99.00     22.30     23.74      33.22
repeat       30.98
crossfade    33.63
b100         37.53
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

 succeeded in 5889ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 11.55s
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.22

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.94   99.00     22.30     23.74      33.22
13:pub const HUD_OPAQUE: Rect = Rect { x: 40, y: H - 130, w: 360, h: 90 };
14:pub const HUD_PANEL: Rect = Rect { x: W - 460, y: 40, w: 420, h: 160 };
84:        fill(out, HUD_OPAQUE, |x, y, _| if text(x - HUD_OPAQUE.x, y - HUD_OPAQUE.y) && y > HUD_OPAQUE.y + 10 && y < 
HUD_OPAQUE.y + 80 && x > HUD_OPAQUE.x + 10 { 0xffe8_e8e8 } else { 0xff20_2028 });
86:        fill(out, HUD_PANEL, |x, y, under| {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl | 
Select-Object -Skip 508 -First 70; $d="$env:TEMP/flowscale-q5"; Get-Content "$d/c-quality.log","$d/c-real.log" | 
Select-String '"'b100|b50'; Get-ChildItem \""'$d/q4-map48" -Name' in D:\flowscale
 succeeded in 591ms:
                float2 tap = uv + (1.0f - Alpha) * prevMotion * invFrame;
                if (all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame))
                {
                    float4 revealed = CurrFrame.SampleLevel(LinearClamp, tap, 0);
                    // A screen-fixed glyph can be visible at the tap in both frames.
                    float3 previousAtTap = PrevFrame.SampleLevel(LinearClamp, tap, 0).rgb;
                    if (UiThreshold <= 0.0f || length(previousAtTap - revealed.rgb) > 0.015f)
                        warped = revealed;
                }
            }
        }
    }

    [branch] if (UiThreshold > 0.0f && !coherentWarp)
    {
        // Estimate the common screen-space layer from paired samples at each warp tap.
        // Transport only the endpoint's deviation from that layer across a stationary edge.
        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
        {
            float3 prevOther = CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb;
            float3 currOther = PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb;
            float3 prevLayer = lerp(prevSample.rgb, prevOther, Alpha);
            float3 currLayer = lerp(currOther, currSample.rgb, Alpha);
            float prevStill = 1.0f - smoothstep(0.002f, 0.012f, length(prevSample.rgb - prevOther));
            float currStill = 1.0f - smoothstep(0.002f, 0.012f, length(currSample.rgb - currOther));
            float centerStill = 1.0f - smoothstep(0.002f, 0.012f, staticDiff);
            float2 edge = smoothstep(0.18f, 0.38f, float2(length(prevLayer - unwarped.rgb),
                                                           length(currLayer - unwarped.rgb)));
            // An agreeing warp or resolved disocclusion needs a persistent color boundary as corroboration.
            if (diff <= 0.012f || uncovered > 0.0f)
            {
                float2 prevBoundary = float2(length(Chroma(prevSample.rgb - linearPrev.rgb)),
                                             length(Chroma(currOther - linearPrev.rgb)));
                float2 currBoundary = float2(length(Chroma(prevOther - linearCurr.rgb)),
                                             length(Chroma(currSample.rgb - linearCurr.rgb)));
                edge *= smoothstep(0.003f, 0.025f, min(prevBoundary, currBoundary));
            }
            float2 blocked = edge * float2(prevStill, currStill);
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
            // One uncovered tap can supply background hidden by a stationary glyph in the other.
            float preferCurr = blocked.x - blocked.y;
            float3 clear = preferCurr > 0.0f ? currSample.rgb : prevSample.rgb;
            separated = lerp(separated, clear, (preferCurr > 0.0f ? 1.0f - Alpha : Alpha) * abs(preferCurr) * (1.0f - 
centerStill));
            float evidence = max(max(blocked.x, blocked.y), centerStill * max(edge.x, edge.y));
            warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);
        }

        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }


    // Nearly identical direct samples are better evidence than an unreliable warp.
    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.05f, staticDiff));
    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}

b100           8 |   30.33   99.00     26.45     23.92
b100          16 |   28.48   99.00     23.13     23.37
b100          48 |   21.38   99.00     19.78     23.94
b100           3 |       -       -         -         -      33.22
b100       |   24.94   99.00     22.30     23.74      33.22
b100         37.53
b50          37.13
a.bgra
b.bgra
meta.txt
mv.f32
mvsize.txt
out.bgra
truth.bgra


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
import math,sys
from pathlib import Path
for arg in sys.argv[1:]:
 d=Path(arg); w,h,s,a,m,b=map(int,(d/'meta.txt').read_text().split())
 p,q,t,o=[(d/(k+'.bgra')).read_bytes() for k in ['a','b','truth','out']]
 print(d.name)
 for region in ['border','inside','opaque','pan','occlusion']:
  sums=[0]*6; n=0
  for y in range(40,200):
   for x in range(w-460,w-40):
    i=(y*w+x)*4
    near=min(y-40,199-y,x-(w-460),w-41-x)<s/2
    opaque=t[i]==255 and t[i+1]==255 and t[i+2]==255
    occlusion=((x+a)%360<72)"'!=((x+b)%360<72)
    if not {'"'border':near,'inside':not near and not opaque,'opaque':opaque,'pan':not opaque and not 
occlusion,'occlusion':not opaque and occlusion}[region]:continue
    n+=3
    for c in range(3):
     j=i+c
     mid=(p[j]+q[j])/2
     for k, weight in enumerate([0,.25,.5,.75,1]):
      sums[k]+= (o[j]*(1-weight)+mid*weight-t[j])**2
     sums[5]+=(q[j]-t[j])**2
  print(region,n,[round(10*math.log10(n*255**2/max(e,1)),2) for e in sums])
'@ | Set-Content \""'$d/panel.py"
python "$d/panel.py" "$d/q4-map48" "$d/q4-map50-48" "$d/b-map48"
' in D:\flowscale
 succeeded in 5302ms:
q4-map48
border 76608 [19.76, 20.19, 20.33, 20.16, 19.7, 17.93]
inside 73080 [18.03, 18.42, 18.68, 18.75, 18.65, 17.35]
opaque 63108 [96.13, 96.13, 96.13, 96.13, 96.13, 96.13]
pan 70728 [19.51, 19.89, 20.08, 20.05, 19.79, 18.52]
occlusion 67764 [17.63, 18.06, 18.28, 18.26, 17.99, 16.31]
q4-map50-48
border 76608 [20.12, 20.44, 20.47, 20.21, 19.7, 17.93]
inside 73080 [18.33, 18.64, 18.8, 18.81, 18.65, 17.35]
opaque 63108 [96.13, 96.13, 96.13, 96.13, 96.13, 96.13]
pan 70728 [19.76, 20.06, 20.17, 20.08, 19.79, 18.52]
occlusion 67764 [18.01, 18.33, 18.44, 18.32, 17.99, 16.31]
b-map48
border 76608 [19.87, 20.31, 20.43, 20.22, 19.7, 17.93]
inside 73080 [17.52, 18.12, 18.54, 18.73, 18.65, 17.35]
opaque 63108 [96.13, 96.13, 96.13, 96.13, 96.13, 96.13]
pan 70728 [19.03, 19.61, 19.96, 20.03, 19.79, 18.52]
occlusion 67764 [17.52, 18.03, 18.3, 18.29, 17.99, 16.31]

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
Copy-Item "'$p "$d/c-interp.hlsl"
$s=Get-Content D:/flowscale-snapshots/accepted-4-q4/$p -Raw
$s=$s.Replace('"'int2 maxFlow = int2(flowSize) - 1;', 'int2 maxFlow = int2(flowSize) - 1;
    bool denseFlow = all(flowSize * 4u + 3u >= FrameSize);')
"'$s=$s.Replace('"'float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;', 'float stationaryColor 
= StationaryChroma(prevChroma, currChroma);
        float colorAnchor = stationaryColor * changedHue;
        if (denseFlow)
        {
            float hueMismatch = length(warpedChroma - lerp(prevChroma, currChroma, Alpha));
            float unreliableWarp = max(bad, smoothstep(1.0f, 3.0f, supportError));
            colorAnchor = max(colorAnchor, 0.75f * stationaryColor * unreliableWarp * smoothstep(0.01f, 0.05f, 
hueMismatch));
        }')
"'$s | Set-Content $p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real *> "$d/d-build.log"
if ($LASTEXITCODE) { Get-Content "$d/d-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/d-quality.log"
target/release/fg_real.exe *> "$d/d-real.log"
Select-String -Path "$d/d-quality.log","$d/d-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/d-build.log","$d/d-quality.log","$d/d-real.log" -Tail 9 -ErrorAction SilentlyContinue; Get-Process 
fg_quality,fg_real,fxc -ErrorAction SilentlyContinue | Select-Object Name,CPU; Get-ChildItem 
D:/flowscale/target/debug/deps -Filter '"'flowscale_gpu*.exe' | Sort-Object LastWriteTime -Descending | Select-Object 
-First 3 Name,LastWriteTime; Get-ChildItem Env: | Where-Object Name -Match 'CARGO|RUST' | Select-Object 
-ExpandProperty Name" in D:\flowscale
 succeeded in 658ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 11.59s
b100          48 |   21.44   99.00     19.69     24.30
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.18

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.97   99.00     22.20     23.90      33.18

Name                                 CPU
----                                 ---
fg_real                            23.09
flowscale_gpu-998d10db679b684f.exe      
flowscale_gpu-f600b3ec843fcb04.exe      
flowscale_gpu-666d2c8b2697d20b.exe      
NODE_REPL_TRUSTED_BROWSER_CLIENT_SHA256S


 succeeded in 28151ms:
b100           8 |   30.35   99.00     26.29     24.17
b100          16 |   28.41   99.00     23.01     23.30
b100          48 |   21.44   99.00     19.69     24.30
b100           3 |       -       -         -         -      33.18
b100       |   24.97   99.00     22.20     23.90      33.18
b100         37.52

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
import sys, math
from pathlib import Path
for arg in sys.argv[1:]:
 d=Path(arg); w,h,*_=map(int,(d/'meta.txt').read_text().split())
 p,q,t,o=[(d/(k+'.bgra')).read_bytes() for k in ['a','b','truth','out']]
 for region in ['panel','scene']:
  sums=[0.]*7; n=0; gates=[0.]*4
  for y in range(40,200) if region=='panel' else range(0,h,3):
   for x in range(w-460,w-40) if region=='panel' else range(0,w,3):
    if region=='scene' and (40<=y<200 and w-460<=x<w-40): continue
    i=(y*w+x)*4
    a,b,r,z=[[v[i+j]/255 for j in range(3)] for v in [p,q,t,o]]
    if region=='panel' and r==[1.]*3: continue
    chroma = lambda c: [v-sum(c)/3 for v in c]
    ac,bc,zc=map(chroma,[a,b,z]); uc=[(x+y)*.5 for x,y in zip(ac,bc)]
    dot=lambda a,b:sum(x*y for x,y in zip(a,b))
    sq=lambda a,b:sum((x-y)**2 for x,y in zip(a,b))
    norm=min(dot(ac,ac),dot(bc,bc)); cos=dot(ac,bc)/max(1e-5,dot(ac,ac)*dot(bc,bc))**.5
    sm=lambda l,u,x: (z:=min(1,max(0,(x-l)/(u-l))))**2*(3-2*z)
    stable=sm(.005,.015,norm)*sm(.93,.99,cos)
    dd=sq(a,b)**.5
    du=sq(z,[(u+v)*.5 for u,v in zip(a,b)])**.5
    hue=sq(uc,zc)**.5
    weights=[0,.45*stable,.65*stable*sm(.03,.20,du),.6*stable*sm(.015,.10,hue),.55*sm(.04,.30,du),.6*stable*sm(.04,.25,
dd),.6]
    for k,c in enumerate(weights): sums[k]+=sq(r,[zj+c*((aj+bj)*.5-zj) for aj,bj,zj in zip(a,b,z)])
    for k,c in enumerate([stable,dd,du,hue]): gates[k]+=c
    n+=1
  print(d.name,region,[round(10*math.log10(n*3/s),3) for s in sums], [round(g/n,3) for g in gates])
'@ | Set-Content \""'$d/panel-strategy.py"
python "$d/panel-strategy.py" "$d/b-map48"
' in D:\flowscale
 succeeded in 9976ms:
b-map48 panel [18.226, 18.243, 18.245, 18.241, 19.008, 18.243, 19.113] [0.084, 0.213, 0.079, 0.045]
b-map48 scene [20.858, 20.636, 20.424, 20.486, 16.695, 20.605, 16.092] [0.062, 0.426, 0.341, 0.22]

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
Copy-Item "'$p "$d/d-interp.hlsl"
$s=Get-Content D:/flowscale-snapshots/accepted-4-q4/$p -Raw
$s=$s.Replace('"'int2 maxFlow = int2(flowSize) - 1;', 'int2 maxFlow = int2(flowSize) - 1;
    bool denseFlow = all(flowSize * 4u + 3u >= FrameSize);')
"'$s=$s.Replace('"'    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);', '    if (denseFlow && UiThreshold 
> 0.0f)
    {
        float stable = 1.0f - smoothstep(0.16f, 0.50f, staticDiff);
        float unreliable = max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff);
        staticMask = max(staticMask, 0.75f * stable * unreliable);
    }
    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);')
"'$s | Set-Content $p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real *> "$d/e-build.log"
if ($LASTEXITCODE) { Get-Content "$d/e-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/e-quality.log"
target/release/fg_real.exe *> "$d/e-real.log"
Select-String -Path "$d/e-quality.log","$d/e-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content 
"$d/e-build.log","$d/e-quality.log","$d/e-real.log" -Tail 7 -ErrorAction SilentlyContinue; $l=Get-Content 
crates/flowscale-gpu/src/lib.rs; $l[3210..3285]; rg -n '"'fn read|readback|fn .*texture' 
crates/flowscale-gpu/src/lib.rs | Select-Object -Last 23; rg -n '"'^fn '"' crates/flowscale-gpu/src/stage2_tests.rs | 
Select-Object -First 18" in D:\flowscale
 succeeded in 754ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 11.63s
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.23

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.95   99.00     22.45     23.51      33.23
        let (fps_ptr_1, cursor_ptr_1) = {
            let guard = fps.scratch.lock().unwrap();
            let g = guard.gpu.as_ref().unwrap();
            (
                g.fps_cache.as_ref().unwrap()._tex.as_raw() as usize,
                g.cursor_cache.as_ref().unwrap().tex.as_raw() as usize,
            )
        };

        // Repeat with identical FPS and cursor: both offscreen textures must be reused.
        fps.draw_overlays(&bb, sc.format, Some((70, 140, 8.0, 8.0)), Some((&cursor, 84.0, 42.0, 1.0)))
            .unwrap();
        // Change FPS value: offscreen fps texture stays the same COM object, only re-rendered.
        fps.draw_overlays(&bb, sc.format, Some((71, 142, 8.0, 8.0)), Some((&cursor, 84.0, 42.0, 1.0)))
            .unwrap();
        let (fps_ptr_2, cursor_ptr_2, last_fps) = {
            let guard = fps.scratch.lock().unwrap();
            let g = guard.gpu.as_ref().unwrap();
            (
                g.fps_cache.as_ref().unwrap()._tex.as_raw() as usize,
                g.cursor_cache.as_ref().unwrap().tex.as_raw() as usize,
                g.fps_cache.as_ref().unwrap().last_fps,
            )
        };
        assert_eq!(fps_ptr_1, fps_ptr_2);
        assert_eq!(cursor_ptr_1, cursor_ptr_2);
        assert_eq!(last_fps, Some((71, 142)));

        // Verify FPS pixels actually composited onto the backbuffer.
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { bb.GetDesc(&mut desc) };
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
        let staging = staging.unwrap();
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        let mut lit_fps_pixels = 0u32;
        unsafe {
            ctx.context.CopyResource(&staging, &bb);
            ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
            for y in 8..36usize {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                for x in 8..76usize {
                    let b = *row.add(x * 4);
                    let g = *row.add(x * 4 + 1);
                    let r = *row.add(x * 4 + 2);
                    if r > 32 || g > 32 || b > 32 {
                        lit_fps_pixels += 1;
                    }
                }
            }
            ctx.context.Unmap(&staging, 0);
        }
        assert!(lit_fps_pixels > 20, "expected rendered FPS pixels on backbuffer, got {lit_fps_pixels}");

        drop(bb);
        sc.resize(200, 120).expect("resize must succeed after cached UAV release and FpsOverlay draws");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion() {
        use windows::Win32::Graphics::Direct3D11::{
            D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_USAGE_STAGING,
        };

        let Ok(ctx) = D3d11Context::new(0) else {
            return;
        };
        const SIDE: u32 = 128;
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 100).unwrap();
        let bg = |x: i32, y: i32| -> u32 {
265:    pub fn create_rw_texture(
2395:            eprintln!("Motion readback requires a D3D11 adapter");
2564:        eprintln!("D3D11 readback on {}: midpoint error {warped_error}, crossfade error {unwarped_error}", 
ctx.caps.adapter_name);
3137:    fn fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly() {
5:fn upload(ctx: &D3d11Context, w: u32, h: u32, pixels: &[u32]) -> ID3D11ShaderResourceView {
34:fn scene(x: f32, y: f32) -> f32 {
40:fn image(w: u32, h: u32, dx: f32, dy: f32, opacity: f32) -> Vec<u32> {
54:fn stage2_translation_range_and_grid_phases() {
95:fn stage2_low_flow_keeps_fast_narrow_foreground() {
142:fn low_end_single_pass_matches_balanced_within_radius() {
179:fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
207:fn stage2_dark_pill_midpoint() {
247:fn translating_color_is_not_anchored_to_the_screen() {
283:fn hud_protection_does_not_pin_matching_world_intensities() {
317:fn stage2_all_group_phases_have_no_coherent_motion_bands() {
356:fn stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16() {
382:fn stage2_pending_timer_slots_are_never_overwritten() {
397:fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
448:fn moving_bar_leading_edge_follows_projected_flow() {
509:fn current_occluder_leaves_previous_background_visible() {
554:fn projected_color_match_does_not_override_a_consistent_local_warp() {
606:fn stage2_pan_preserves_separately_moving_world_edges() {

 succeeded in 28360ms:
b100           8 |   30.35   99.00     26.47     23.56
b100          16 |   28.40   99.00     23.26     22.95
b100          48 |   21.40   99.00     19.96     24.10
b100           3 |       -       -         -         -      33.23
b100       |   24.95   99.00     22.45     23.51      33.23
b100         37.52

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Select-String -Path 
"$d/e-quality.log","$d/e-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line; Get-Content 
crates/flowscale-gpu/src/stage2_tests.rs -TotalCount 99; Select-String -Path 
target/release/build/flowscale-gpu-*/output -Pattern 'motion_refine' | Select-Object -First 4" in D:\flowscale
 succeeded in 580ms:
b100           8 |   30.35   99.00     26.47     23.56
b100          16 |   28.40   99.00     23.26     22.95
b100          48 |   21.40   99.00     19.96     24.10
b100           3 |       -       -         -         -      33.23
b100       |   24.95   99.00     22.45     23.51      33.23
b100         37.52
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
fn stage2_low_flow_keeps_fast_narrow_foreground() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (640, 256);
    let render = |frame: i32| {
        let left = 122 + frame * 96;

target\release\build\flowscale-gpu-143f73625ffbb7d5\output:15:cargo:rerun-if-changed=D:\flowscale\crates\flowscale-gpu\
shaders\motion_refine.hlsl
target\release\build\flowscale-gpu-b60bcd542fbef017\output:15:cargo:rerun-if-changed=D:\flowscale\crates\flowscale-gpu\
shaders\motion_refine.hlsl


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
Copy-Item "'$p "$d/e-interp.hlsl"
$s=Get-Content $p -Raw
$s=$s.Replace('"'smoothstep(0.16f, 0.50f, staticDiff)', 'smoothstep(0.26f, 0.60f, staticDiff)')
"'$s=$s.Replace('"'max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff)', 'max(bad, uncovered) * smoothstep(0.015f, 
0.12f, diff)')
"'$s=$s.Replace('"'0.75f * stable * unreliable', 'stable * unreliable')
"'$s | Set-Content $p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real *> "$d/f-build.log"
if ($LASTEXITCODE) { Get-Content "$d/f-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/f-quality.log"
target/release/fg_real.exe *> "$d/f-real.log"
Select-String -Path "$d/f-quality.log","$d/f-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'MOTION_EST_DXBC|motion_est\\.hlsl|MotionParams' 
crates/flowscale-vulkan crates/flowscale-gpu/tests; "'$d="$env:TEMP/flowscale-q5"; Select-String -Path 
"$d/f-quality.log","$d/f-real.log" -Pattern '"'"'^b100'"' -ErrorAction SilentlyContinue | ForEach-Object Line; 
Get-Content Cargo.toml -TotalCount 33; "'$l=Get-Content crates/flowscale-gpu/src/lib.rs; $l[1288..1310] ' in 
D:\flowscale
 succeeded in 704ms:
b100           8 |   30.15   99.00     26.54     23.07
b100          16 |   28.03   99.00     23.34     22.08
b100          48 |   21.03   99.00     20.03     23.74
b100           3 |       -       -         -         -      33.26
b100       |   24.59   99.00     22.52     22.91      33.26
[workspace]
resolver = "2"
members = [
    "crates/flowscale-abi",
    "crates/flowscale-config",
    "crates/flowscale-capture",
    "crates/flowscale-gpu",
    "crates/flowscale-vulkan",
    "crates/flowscale-overlay",
    "crates/flowscale-core",
    "crates/flowscale-cli",
    "crates/flowscale-app",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
flowscale-abi = { path = "crates/flowscale-abi" }
flowscale-config = { path = "crates/flowscale-config" }
flowscale-capture = { path = "crates/flowscale-capture" }
flowscale-gpu = { path = "crates/flowscale-gpu" }
flowscale-overlay = { path = "crates/flowscale-overlay" }
flowscale-core = { path = "crates/flowscale-core" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
roxmltree = "0.21"
webview2-com = "0.39.1"
winresource = "0.1"

[workspace.dependencies.windows]
                [(ow - dw) / 2, (oh - dh) / 2, dw, dh]
            }
        }
    }
}

/// Maps `FrameGenerationSize` to optical-flow block search radius (`Balanced=8`, `Performance=5`).
pub fn search_radius_for_fg_size(size: FrameGenerationSize) -> i32 {
    match size {
        FrameGenerationSize::Balanced => 8,
        FrameGenerationSize::Performance => 5,
    }
}

/// Low-end radius: use fine + smooth in steady state, with a wide seed pass on the first pair.
pub const LOW_END_SEARCH_RADIUS: i32 = 4;

/// Median GPU ms per generated frame for one FG configuration.
#[derive(Debug, Clone, Copy)]
pub struct FgStageTiming {
    pub motion_ms: f32,
    pub interpolation_ms: f32,
    pub upscale_ms: f32,

 succeeded in 28125ms:
b100           8 |   30.15   99.00     26.54     23.07
b100          16 |   28.03   99.00     23.34     22.08
b100          48 |   21.03   99.00     20.03     23.74
b100           3 |       -       -         -         -      33.26
b100       |   24.59   99.00     22.52     22.91      33.26
b100         37.54

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Copy-Item crates/flowscale-gpu/shaders/frame_interp.hlsl "$d/f-interp.hlsl"
Copy-Item "$d/e-interp.hlsl" crates/flowscale-gpu/shaders/frame_interp.hlsl
$p='"'crates/flowscale-gpu/shaders/motion_refine.hlsl'
"'$s=Get-Content $p -Raw
$s=$s.Replace('"'sad += dot(abs(reference[(y + 1) * 3 + x + 1]
                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f));', 'sad += 
min(0.15f, dot(abs(reference[(y + 1) * 3 + x + 1]
                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f)));')
"'$s=$s.Replace('"'const int2 offsets[3] = { int2(1, 0), int2(0, 1), int2(1, 1) };', 'const int2 offsets[7] = { 
int2(1, 0), int2(0, 1), int2(1, 1), int2(2, 0), int2(-2, 0), int2(0, 2), int2(0, -2) };')
"'$s=$s.Replace('"'[unroll] for (int i = 0; i < 3; ++i)', '[loop] for (int i = 0; i < (sad > 0.15f ? 7 : 3); ++i)')
"'$s | Set-Content $p -NoNewline
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real *> "$d/g-build.log"
if ($LASTEXITCODE) { Get-Content "$d/g-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/g-quality.log"
target/release/fg_real.exe *> "$d/g-real.log"
Select-String -Path "$d/g-quality.log","$d/g-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line" in D:\flowscale
 succeeded in 24804ms:
b100           8 |   31.52   99.00     28.11     25.01
b100          16 |   28.88   99.00     23.78     23.36
b100          48 |   21.51   99.00     20.28     25.23
b100           3 |       -       -         -         -      33.20
b100       |   25.20   99.00     22.98     24.45      33.20
b100         37.61

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content "$d/g-build.log" -Tail 
10; Select-String -Path "$d/g-quality.log","$d/g-real.log" -Pattern '"'"'^b100'"' -ErrorAction SilentlyContinue | 
ForEach-Object Line; Get-Process fg_quality,fg_real,flowscale -ErrorAction SilentlyContinue | Select-Object Name,CPU; 
rg -n 'name = \"graphify|graphifyy' C:/Users/garvana/.local -g 'pyproject.toml' -g 'METADATA' -m 1 --max-filesize 
300k" in D:\flowscale
 exited 1 in 644ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 8.72s
b100           8 |   31.52   99.00     28.11     25.01
b100          16 |   28.88   99.00     23.78     23.36
b100          48 |   21.51   99.00     20.28     25.23
b100           3 |       -       -         -         -      33.20
b100       |   25.20   99.00     22.98     24.45      33.20
b100         37.61
rg: error parsing flag --max-filesize: invalid size: invalid format for size '300k', which should be a non-empty 
sequence of digits followed by an optional 'K', 'M' or 'G' suffix

codex
The 4-pixel refinement now scores 25.20 dB on the synthetic scene and 37.61 dB on the CS2 replay. I’ll check whether 
it still clears the HUD thresholds with the interpolation shader untouched, then run the timing and regression gates.
apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\src\stage2_tests.rs
diff --git a/crates/flowscale-gpu/build.rs b/crates/flowscale-gpu/build.rs
index 66f25f9dc032e57e990b03052824783f5e82aec6..5a68d69044e39807d62960f31575ee678f5b2264
--- a/crates/flowscale-gpu/build.rs
+++ b/crates/flowscale-gpu/build.rs
@@ -15,6 +15,7 @@
     "motion_est.hlsl",
     "motion_luma.hlsl",
     "motion_smooth.hlsl",
+    "motion_refine.hlsl",
     "frame_interp.hlsl",
     "overlay_blend.hlsl",
     "sdr_to_scrgb.hlsl",
diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
index 8bf5e7dbb49bf6010f83596133901c2f8add9371..89278dc573e68913296f4ce15c1201583259fe55
--- a/crates/flowscale-gpu/shaders/motion_est.hlsl
+++ b/crates/flowscale-gpu/shaders/motion_est.hlsl
@@ -432,6 +432,7 @@
             {
                 uint2 coarseDim;
                 CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
+                coarseDim = min(coarseDim, max(4u, FlowSize / 2u));
                 int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                 float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                 int2 coarseSeed = int2(round(coarseMv.xy));
@@ -571,6 +572,7 @@
             {
                 uint2 cd;
                 CoarseMotion.GetDimensions(cd.x, cd.y);
+                cd = min(cd, max(4u, FlowSize / 2u));
                 float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
                 anchors[0] = int2(round(seeds.xy));
                 anchors[1] = int2(round(seeds.zw));
diff --git a/crates/flowscale-gpu/shaders/motion_refine.hlsl b/crates/flowscale-gpu/shaders/motion_refine.hlsl
new file mode 100644
index 0000000000000000000000000000000000000000..c5dfdf73347bd4eaf4130fb73e6ad29b492b026f
--- /dev/null
+++ b/crates/flowscale-gpu/shaders/motion_refine.hlsl
@@ -0,0 +1,68 @@
+cbuffer MotionParams : register(b0)
+{
+    uint2 FrameSize;
+    uint2 FlowSize;
+};
+
+Texture2D<float4> PrevFrame : register(t0);
+Texture2D<float4> CurrFrame : register(t1);
+Texture2D<float2> GuideMotion : register(t2);
+Texture2D<float> GuideConfidence : register(t3);
+RWTexture2D<float2> OutMotion : register(u0);
+RWTexture2D<float> OutConfidence : register(u1);
+
+float3 ColorAt(Texture2D<float4> frame, int2 p)
+{
+    return frame.Load(int3(clamp(p, int2(0, 0), int2(FrameSize) - 1), 0)).rgb;
+}
+
+float PatchSad(int2 center, int2 motion, float3 reference[9])
+{
+    float sad = 0.0f;
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            sad += dot(abs(reference[(y + 1) * 3 + x + 1]
+                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f));
+    return sad;
+}
+
+[numthreads(8, 8, 1)]
+void main(uint3 tid : SV_DispatchThreadID)
+{
+    if (any(tid.xy >= FlowSize))
+        return;
+    uint2 guideSize;
+    GuideMotion.GetDimensions(guideSize.x, guideSize.y);
+    float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
+    float2 guidePos = uv * float2(guideSize);
+    int2 cell = int2(guidePos);
+    float2 motion = GuideMotion.Load(int3(cell, 0));
+    float confidence = GuideConfidence.Load(int3(cell, 0));
+    int2 center = int2(uv * float2(FrameSize));
+    int2 direction = int2(frac(guidePos) >= 0.5f) * 2 - 1;
+    const int2 offsets[3] = { int2(1, 0), int2(0, 1), int2(1, 1) };
+    float3 reference[9];
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
+    float sad = PatchSad(center, int2(round(motion)), reference);
+    [branch] if (sad > 0.015f)
+    {
+        [unroll] for (int i = 0; i < 3; ++i)
+        {
+            int2 p = clamp(cell + offsets[i] * direction, int2(0, 0), int2(guideSize) - 1);
+            float2 candidate = GuideMotion.Load(int3(p, 0));
+            if (all(round(candidate) == round(motion)))
+                continue;
+            float cost = PatchSad(center, int2(round(candidate)), reference);
+            if (cost + 0.025f < 0.85f * sad)
+            {
+                sad = cost;
+                motion = candidate;
+                confidence = GuideConfidence.Load(int3(p, 0));
+            }
+        }
+    }
+    OutMotion[tid.xy] = motion;
+    OutConfidence[tid.xy] = confidence;
+}
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
index c03d264120fffc5552b9d0d90df344f0acc25b77..cc377b26b693314890915c2c42fbc6ec575b9521
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -1574,6 +1574,7 @@
     cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
     cs_motion_luma: ID3D11ComputeShader,
     cs_motion_smooth: ID3D11ComputeShader,
+    dense_guide: Option<DenseFlowGuide>,
     cs_frame_interp: ID3D11ComputeShader,
     projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
     /// Keep midpoint projection off on the low-end budget rung.
@@ -1613,6 +1614,15 @@
     emulate_repeat: u32,
 }
 
+struct DenseFlowGuide {
+    size: [u32; 2],
+    motion_srv: ID3D11ShaderResourceView,
+    motion_uav: ID3D11UnorderedAccessView,
+    confidence_srv: ID3D11ShaderResourceView,
+    confidence_uav: ID3D11UnorderedAccessView,
+    refine: ID3D11ComputeShader,
+}
+
 /// Parses `FLOWSCALE_EMULATE_IGPU`: unset = 1 (off), a factor >= 2 is used as-is, any other
 /// set value means 10x (Iris Xe vs RTX 4060 is ~1/9 compute, ~1/4 bandwidth).
 fn emulate_igpu_repeat(value: Option<&str>) -> u32 {
@@ -1653,6 +1663,24 @@
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32G32_FLOAT)?;
         let (occlusion_tex, occlusion_srv, occlusion_uav) =
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
+        let dense_guide = if pct == 100 {
+            let width = (flow_width / 2).max(8);
+            let height = (flow_height / 2).max(8);
+            let (_, motion_srv, motion_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32G32_FLOAT)?;
+            let (_, confidence_srv, confidence_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32_FLOAT)?;
+            Some(DenseFlowGuide {
+                size: [width, height],
+                motion_srv,
+                motion_uav,
+                confidence_srv,
+                confidence_uav,
+                refine: ctx.create_compute_shader(include_bytes!(concat!(env!("OUT_DIR"), "/motion_refine.cso")))?,
+            })
+        } else {
+            None
+        };
         let projected_flow = if pct >= 25 {
             // The two halves hold the midpoint and current-frame projections.
             let (_, srv, uav) =
@@ -1700,6 +1728,7 @@
                 .transpose()?,
             cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
             cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
+            dense_guide,
             cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
             projected_flow,
             projection_motion: AtomicBool::new(true),
@@ -1905,6 +1934,8 @@
         }
 
         let use_pyramid = clamped_radius >= 5;
+        let guide = self.dense_guide.as_ref().filter(|_| clamped_radius == 8);
+        let flow_size = guide.map_or([self.flow_width, self.flow_height], |guide| guide.size);
         self.projection_motion.store(use_pyramid, Ordering::Relaxed);
         // Keep radius-4 output on the first pair; save wide seeds for its successor.
         let acquire_low = !use_pyramid && !use_history;
@@ -1928,9 +1959,10 @@
                 ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
             }
             // Pass 0: Coarse pyramid level into `coarse_motion_uav` for large shifts (> 8 px).
+            let coarse_size = flow_size.map(|size| (size / 2).max(4));
             let coarse_params = MotionParams {
                 frame_size: [w, h],
-                flow_size: [self.coarse_width, self.coarse_height],
+                flow_size: coarse_size,
                 search_radius: clamped_radius,
                 block_radius: 2,
                 pass_mode: 0,
@@ -1938,7 +1970,7 @@
             };
             ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
             let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
-                .filter(|_| use_pyramid)
+                .filter(|_| use_pyramid && guide.is_none())
                 .unwrap_or(&self.cs_motion_est_coarse);
             unsafe {
                 ctx.context.CSSetShader(coarse_shader, None);
@@ -1952,7 +1984,7 @@
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(coarse_uavs.as_ptr()), None);
                 ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-                self.dispatch_fg(ctx, self.coarse_width.div_ceil(8), self.coarse_height.div_ceil(8));
+                self.dispatch_fg(ctx, coarse_size[0].div_ceil(8), coarse_size[1].div_ceil(8));
                 let null_uavs = [None, None, None];
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(null_uavs.as_ptr()), None);
@@ -1964,7 +1996,7 @@
         // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
         let fine_params = MotionParams {
             frame_size: [w, h],
-            flow_size: [self.flow_width, self.flow_height],
+            flow_size,
             search_radius: clamped_radius,
             block_radius: 2,
             pass_mode: (if use_pyramid { 1 } else { 2 })
@@ -1985,8 +2017,8 @@
                     (use_pyramid || use_low_seed).then(|| self.coarse_motion_srv.clone()),
                     None,
                     // The fine pass writes the raw field, leaving the last smoothed field readable.
-                    use_history.then(|| self.motion_srv.clone()),
-                    use_history.then(|| self.occlusion_srv.clone()),
+                    use_history.then(|| guide.map_or(&self.motion_srv, |guide| &guide.motion_srv).clone()),
+                    use_history.then(|| guide.map_or(&self.occlusion_srv, |guide| &guide.confidence_srv).clone()),
                 ]),
             );
             let raw_uavs = [
@@ -1996,7 +2028,7 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(raw_uavs.as_ptr()), None);
             ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, flow_size[0].div_ceil(8), flow_size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
@@ -2004,7 +2036,26 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
         }
-        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
+        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv, guide)?;
+        if let Some(guide) = guide {
+            let params = MotionParams {
+                flow_size: [self.flow_width, self.flow_height],
+                ..fine_params
+            };
+            ctx.update_constant_buffer(&self.motion_cb, &params)?;
+            unsafe {
+                ctx.context.CSSetShader(&guide.refine, None);
+                ctx.context.CSSetShaderResources(0, Some(&[
+                    Some(prev_srv.clone()), Some(curr_srv.clone()),
+                    Some(guide.motion_srv.clone()), Some(guide.confidence_srv.clone()),
+                ]));
+                let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
+                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+                ctx.context.CSSetShaderResources(0, Some(&[None, None, None, None]));
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some([None, None].as_ptr()), None);
+            }
+        }
         *history = Some(MotionHistory {
             frame: curr_srv.clone(),
             size: [w, h],
@@ -2023,6 +2074,7 @@
         ctx: &D3d11Context,
         prev_srv: &ID3D11ShaderResourceView,
         curr_srv: &ID3D11ShaderResourceView,
+        guide: Option<&DenseFlowGuide>,
     ) -> Result<(), GpuError> {
         unsafe {
             ctx.context.CSSetShader(&self.cs_motion_smooth, None);
@@ -2037,12 +2089,16 @@
                     Some(curr_srv.clone()),
                 ]),
             );
-            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+            let (size, motion, confidence) = guide.map_or(
+                ([self.flow_width, self.flow_height], &self.motion_uav, &self.occlusion_uav),
+                |guide| (guide.size, &guide.motion_uav, &guide.confidence_uav),
+            );
+            let uavs = [Some(motion.clone()), Some(confidence.clone())];
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
             ctx.context
                 .CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, size[0].div_ceil(8), size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None]));
@@ -3291,7 +3347,7 @@
                 0,
             );
         }
-        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr).unwrap();
+        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr, None).unwrap();
 
         let mut mv_desc = D3D11_TEXTURE2D_DESC::default();
         unsafe { pipeline.motion_tex.GetDesc(&mut mv_desc) };
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index cc40e0098faf7edb4c4287657f02c1e95397a54d..aab49d152ed098109f1708c532edde94244d398d
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -51,6 +51,40 @@
 }
 
 #[test]
+fn full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required");
+    let [w, h] = [160, 96];
+    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
+    let render = |next: bool| -> Vec<u32> {
+        (0..w * h)
+            .map(|i| {
+                let x = (i % w) as i32;
+                let y = (i / w) as i32;
+                let shift = if y < 52 { 4 } else { -4 };
+                let x = if next { x - shift } else { x };
+                let bits = (x as u32).wrapping_mul(0x45d9_f3b)
+                    ^ (y as u32).wrapping_mul(0x119d_e1f3);
+                0xff00_0000 | (bits ^ (bits >> 13)) & 0x00ff_ffff
+            })
+            .collect()
+    };
+    let prev = upload(&ctx, w, h, &render(false));
+    let curr = upload(&ctx, w, h, &render(true));
+    pipe.dispatch_motion_est(&ctx, &prev, &curr, w, h, 8).unwrap();
+    assert_eq!([pipe.flow_width, pipe.flow_height], [40, 24]);
+    let vectors: Vec<[f32; 2]> = read(&ctx, &pipe.motion_tex);
+    // Both rows sample the same 8px guide cell, but see different layers.
+    let correct = (6..34)
+        .filter(|&x| {
+            let a = vectors[(12 * pipe.flow_width + x) as usize];
+            let b = vectors[(13 * pipe.flow_width + x) as usize];
+            (a[0] - 4.0).hypot(a[1]) <= 1.0 && (b[0] + 4.0).hypot(b[1]) <= 1.0
+        })
+        .count();
+    assert!(correct >= 24, "{correct}/28 column pairs resolved both layers");
+}
+
+#[test]
 fn stage2_translation_range_and_grid_phases() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required for Stage2 quality gate");
     let mut failures = Vec::new();

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
Copy-Item "'$p "$d/g-interp.hlsl"
Copy-Item D:/flowscale-snapshots/accepted-4-q4/$p $p
Get-Content crates/flowscale-gpu/shaders/motion_refine.hlsl
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real --bin fg_breakdown --bin fg_errmap *> "$d/g0-build.log"
if ($LASTEXITCODE) { Get-Content "$d/g0-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe b100 *> "$d/g0-quality.log"
target/release/fg_real.exe *> "$d/g0-real.log"
Select-String -Path "$d/g0-quality.log","$d/g0-real.log" -Pattern '"'"'^b100'"' | ForEach-Object Line" in D:\flowscale
 succeeded in 17002ms:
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
    const int2 offsets[7] = { int2(1, 0), int2(0, 1), int2(1, 1), int2(2, 0), int2(-2, 0), int2(0, 2), int2(0, -2) };
    float3 reference[9];
    [unroll] for (int y = -1; y <= 1; ++y)
        [unroll] for (int x = -1; x <= 1; ++x)
            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
    float sad = PatchSad(center, int2(round(motion)), reference);
    [branch] if (sad > 0.015f)
    {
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
b100           8 |   31.52   99.00     28.11     25.01
b100          16 |   28.88   99.00     23.78     23.36
b100          48 |   21.51   99.00     20.28     25.23
b100           3 |       -       -         -         -      33.20
b100       |   25.20   99.00     22.98     24.45      33.20
b100         37.61

apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\shaders\motion_est.hlsl
D:\flowscale\crates\flowscale-gpu\shaders\motion_refine.hlsl
D:\flowscale\crates\flowscale-gpu\src\lib.rs
D:\flowscale\crates\flowscale-gpu\src\stage2_tests.rs
diff --git a/crates/flowscale-gpu/build.rs b/crates/flowscale-gpu/build.rs
index 66f25f9dc032e57e990b03052824783f5e82aec6..5a68d69044e39807d62960f31575ee678f5b2264
--- a/crates/flowscale-gpu/build.rs
+++ b/crates/flowscale-gpu/build.rs
@@ -15,6 +15,7 @@
     "motion_est.hlsl",
     "motion_luma.hlsl",
     "motion_smooth.hlsl",
+    "motion_refine.hlsl",
     "frame_interp.hlsl",
     "overlay_blend.hlsl",
     "sdr_to_scrgb.hlsl",
diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
index 8bf5e7dbb49bf6010f83596133901c2f8add9371..53e4f1bd81c7fbfd5341dc391dd5886c88405a46
--- a/crates/flowscale-gpu/shaders/motion_est.hlsl
+++ b/crates/flowscale-gpu/shaders/motion_est.hlsl
@@ -432,6 +432,8 @@
             {
                 uint2 coarseDim;
                 CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
+                // Dense-flow guides use the top-left of the shared coarse texture.
+                coarseDim = min(coarseDim, max(4u, FlowSize / 2u));
                 int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                 float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                 int2 coarseSeed = int2(round(coarseMv.xy));
@@ -571,6 +573,7 @@
             {
                 uint2 cd;
                 CoarseMotion.GetDimensions(cd.x, cd.y);
+                cd = min(cd, max(4u, FlowSize / 2u));
                 float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
                 anchors[0] = int2(round(seeds.xy));
                 anchors[1] = int2(round(seeds.zw));
diff --git a/crates/flowscale-gpu/shaders/motion_refine.hlsl b/crates/flowscale-gpu/shaders/motion_refine.hlsl
new file mode 100644
index 0000000000000000000000000000000000000000..46a4522cb16f9aa5ce4b08e4b5ab9e4a618824c6
--- /dev/null
+++ b/crates/flowscale-gpu/shaders/motion_refine.hlsl
@@ -0,0 +1,72 @@
+cbuffer MotionParams : register(b0)
+{
+    uint2 FrameSize;
+    uint2 FlowSize;
+};
+
+Texture2D<float4> PrevFrame : register(t0);
+Texture2D<float4> CurrFrame : register(t1);
+Texture2D<float2> GuideMotion : register(t2);
+Texture2D<float> GuideConfidence : register(t3);
+RWTexture2D<float2> OutMotion : register(u0);
+RWTexture2D<float> OutConfidence : register(u1);
+
+float3 ColorAt(Texture2D<float4> frame, int2 p)
+{
+    return frame.Load(int3(clamp(p, int2(0, 0), int2(FrameSize) - 1), 0)).rgb;
+}
+
+float PatchSad(int2 center, int2 motion, float3 reference[9])
+{
+    float sad = 0.0f;
+    // Cap the influence of a tap occluded by a different layer.
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            sad += min(0.15f, dot(abs(reference[(y + 1) * 3 + x + 1]
+                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f)));
+    return sad;
+}
+
+[numthreads(8, 8, 1)]
+void main(uint3 tid : SV_DispatchThreadID)
+{
+    if (any(tid.xy >= FlowSize))
+        return;
+    uint2 guideSize;
+    GuideMotion.GetDimensions(guideSize.x, guideSize.y);
+    float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
+    float2 guidePos = uv * float2(guideSize);
+    int2 cell = int2(guidePos);
+    float2 motion = GuideMotion.Load(int3(cell, 0));
+    float confidence = GuideConfidence.Load(int3(cell, 0));
+    int2 center = int2(uv * float2(FrameSize));
+    int2 direction = int2(frac(guidePos) >= 0.5f) * 2 - 1;
+    const int2 offsets[7] = {
+        int2(1, 0), int2(0, 1), int2(1, 1), int2(2, 0), int2(-2, 0), int2(0, 2), int2(0, -2)
+    };
+    float3 reference[9];
+    [unroll] for (int y = -1; y <= 1; ++y)
+        [unroll] for (int x = -1; x <= 1; ++x)
+            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
+    float sad = PatchSad(center, int2(round(motion)), reference);
+    [branch] if (sad > 0.015f)
+    {
+        // Look beyond the immediate neighbors while none explain the patch.
+        [loop] for (int i = 0; i < (sad > 0.15f ? 7 : 3); ++i)
+        {
+            int2 p = clamp(cell + offsets[i] * direction, int2(0, 0), int2(guideSize) - 1);
+            float2 candidate = GuideMotion.Load(int3(p, 0));
+            if (all(round(candidate) == round(motion)))
+                continue;
+            float cost = PatchSad(center, int2(round(candidate)), reference);
+            if (cost + 0.025f < 0.85f * sad)
+            {
+                sad = cost;
+                motion = candidate;
+                confidence = GuideConfidence.Load(int3(p, 0));
+            }
+        }
+    }
+    OutMotion[tid.xy] = motion;
+    OutConfidence[tid.xy] = confidence;
+}
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
index c03d264120fffc5552b9d0d90df344f0acc25b77..194d65c6153303ccce97afb9ce436d00b9e1a467
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -74,6 +74,7 @@
 pub const SGSR_MOBILE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sgsr_mobile.cso"));
 pub const XBR_PIXEL_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xbr_pixel.cso"));
 const MOTION_EST_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion_est_coarse.cso"));
+const MOTION_REFINE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion_refine.cso"));
 const MOTION_EST_COARSE_LAYER_DXBC: &[u8] =
     include_bytes!(concat!(env!("OUT_DIR"), "/motion_est_coarse_layer.cso"));
 pub const MOTION_EST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion_est.cso"));
@@ -1574,6 +1575,7 @@
     cs_motion_est_coarse_layer: Option<ID3D11ComputeShader>,
     cs_motion_luma: ID3D11ComputeShader,
     cs_motion_smooth: ID3D11ComputeShader,
+    dense_guide: Option<DenseFlowGuide>,
     cs_frame_interp: ID3D11ComputeShader,
     projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
     /// Keep midpoint projection off on the low-end budget rung.
@@ -1613,6 +1615,15 @@
     emulate_repeat: u32,
 }
 
+struct DenseFlowGuide {
+    size: [u32; 2],
+    motion_srv: ID3D11ShaderResourceView,
+    motion_uav: ID3D11UnorderedAccessView,
+    confidence_srv: ID3D11ShaderResourceView,
+    confidence_uav: ID3D11UnorderedAccessView,
+    refine: ID3D11ComputeShader,
+}
+
 /// Parses `FLOWSCALE_EMULATE_IGPU`: unset = 1 (off), a factor >= 2 is used as-is, any other
 /// set value means 10x (Iris Xe vs RTX 4060 is ~1/9 compute, ~1/4 bandwidth).
 fn emulate_igpu_repeat(value: Option<&str>) -> u32 {
@@ -1653,6 +1664,24 @@
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32G32_FLOAT)?;
         let (occlusion_tex, occlusion_srv, occlusion_uav) =
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
+        let dense_guide = if pct == 100 {
+            let width = (flow_width / 2).max(8);
+            let height = (flow_height / 2).max(8);
+            let (_, motion_srv, motion_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32G32_FLOAT)?;
+            let (_, confidence_srv, confidence_uav) =
+                ctx.create_rw_texture(width, height, DXGI_FORMAT_R32_FLOAT)?;
+            Some(DenseFlowGuide {
+                size: [width, height],
+                motion_srv,
+                motion_uav,
+                confidence_srv,
+                confidence_uav,
+                refine: ctx.create_compute_shader(MOTION_REFINE_DXBC)?,
+            })
+        } else {
+            None
+        };
         let projected_flow = if pct >= 25 {
             // The two halves hold the midpoint and current-frame projections.
             let (_, srv, uav) =
@@ -1700,6 +1729,7 @@
                 .transpose()?,
             cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
             cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
+            dense_guide,
             cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
             projected_flow,
             projection_motion: AtomicBool::new(true),
@@ -1905,6 +1935,9 @@
         }
 
         let use_pyramid = clamped_radius >= 5;
+        // Share the expensive search at 8px pitch, then resolve layer boundaries at 4px pitch.
+        let guide = self.dense_guide.as_ref().filter(|_| clamped_radius == 8);
+        let flow_size = guide.map_or([self.flow_width, self.flow_height], |guide| guide.size);
         self.projection_motion.store(use_pyramid, Ordering::Relaxed);
         // Keep radius-4 output on the first pair; save wide seeds for its successor.
         let acquire_low = !use_pyramid && !use_history;
@@ -1928,9 +1961,12 @@
                 ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
             }
             // Pass 0: Coarse pyramid level into `coarse_motion_uav` for large shifts (> 8 px).
+            let coarse_size = guide.map_or([self.coarse_width, self.coarse_height], |guide| {
+                guide.size.map(|size| (size / 2).max(4))
+            });
             let coarse_params = MotionParams {
                 frame_size: [w, h],
-                flow_size: [self.coarse_width, self.coarse_height],
+                flow_size: coarse_size,
                 search_radius: clamped_radius,
                 block_radius: 2,
                 pass_mode: 0,
@@ -1938,7 +1974,7 @@
             };
             ctx.update_constant_buffer(&self.motion_cb, &coarse_params)?;
             let coarse_shader = self.cs_motion_est_coarse_layer.as_ref()
-                .filter(|_| use_pyramid)
+                .filter(|_| use_pyramid && guide.is_none())
                 .unwrap_or(&self.cs_motion_est_coarse);
             unsafe {
                 ctx.context.CSSetShader(coarse_shader, None);
@@ -1952,7 +1988,7 @@
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(coarse_uavs.as_ptr()), None);
                 ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-                self.dispatch_fg(ctx, self.coarse_width.div_ceil(8), self.coarse_height.div_ceil(8));
+                self.dispatch_fg(ctx, coarse_size[0].div_ceil(8), coarse_size[1].div_ceil(8));
                 let null_uavs = [None, None, None];
                 ctx.context
                     .CSSetUnorderedAccessViews(0, 3, Some(null_uavs.as_ptr()), None);
@@ -1960,11 +1996,10 @@
         }
 
         // Pass 1 (pyramid fine) or Pass 2 (single-pass fine):
-        // outputs `raw_motion_uav` + `raw_occlusion_uav`, then `cs_motion_smooth`
-        // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
+        // The raw field also serves as scratch for the smaller guide search.
         let fine_params = MotionParams {
             frame_size: [w, h],
-            flow_size: [self.flow_width, self.flow_height],
+            flow_size,
             search_radius: clamped_radius,
             block_radius: 2,
             pass_mode: (if use_pyramid { 1 } else { 2 })
@@ -1985,8 +2020,12 @@
                     (use_pyramid || use_low_seed).then(|| self.coarse_motion_srv.clone()),
                     None,
                     // The fine pass writes the raw field, leaving the last smoothed field readable.
-                    use_history.then(|| self.motion_srv.clone()),
-                    use_history.then(|| self.occlusion_srv.clone()),
+                    use_history.then(|| {
+                        guide.map_or(&self.motion_srv, |guide| &guide.motion_srv).clone()
+                    }),
+                    use_history.then(|| {
+                        guide.map_or(&self.occlusion_srv, |guide| &guide.confidence_srv).clone()
+                    }),
                 ]),
             );
             let raw_uavs = [
@@ -1996,7 +2035,7 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(raw_uavs.as_ptr()), None);
             ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, flow_size[0].div_ceil(8), flow_size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None, None, None]));
@@ -2004,7 +2043,29 @@
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
         }
-        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv)?;
+        self.dispatch_motion_smooth(ctx, prev_srv, curr_srv, guide)?;
+        if let Some(guide) = guide {
+            let params = MotionParams {
+                flow_size: [self.flow_width, self.flow_height],
+                ..fine_params
+            };
+            ctx.update_constant_buffer(&self.motion_cb, &params)?;
+            unsafe {
+                ctx.context.CSSetShader(&guide.refine, None);
+                ctx.context.CSSetShaderResources(0, Some(&[
+                    Some(prev_srv.clone()),
+                    Some(curr_srv.clone()),
+                    Some(guide.motion_srv.clone()),
+                    Some(guide.confidence_srv.clone()),
+                ]));
+                let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
+                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+                ctx.context.CSSetShaderResources(0, Some(&[None, None, None, None]));
+                let null_uavs = [None, None];
+                ctx.context.CSSetUnorderedAccessViews(0, 2, Some(null_uavs.as_ptr()), None);
+            }
+        }
         *history = Some(MotionHistory {
             frame: curr_srv.clone(),
             size: [w, h],
@@ -2023,6 +2084,7 @@
         ctx: &D3d11Context,
         prev_srv: &ID3D11ShaderResourceView,
         curr_srv: &ID3D11ShaderResourceView,
+        guide: Option<&DenseFlowGuide>,
     ) -> Result<(), GpuError> {
         unsafe {
             ctx.context.CSSetShader(&self.cs_motion_smooth, None);
@@ -2037,12 +2099,16 @@
                     Some(curr_srv.clone()),
                 ]),
             );
-            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
+            let (size, motion, confidence) = guide.map_or(
+                ([self.flow_width, self.flow_height], &self.motion_uav, &self.occlusion_uav),
+                |guide| (guide.size, &guide.motion_uav, &guide.confidence_uav),
+            );
+            let uavs = [Some(motion.clone()), Some(confidence.clone())];
             ctx.context
                 .CSSetUnorderedAccessViews(0, 2, Some(uavs.as_ptr()), None);
             ctx.context
                 .CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
-            self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
+            self.dispatch_fg(ctx, size[0].div_ceil(8), size[1].div_ceil(8));
 
             ctx.context
                 .CSSetShaderResources(0, Some(&[None, None, None, None]));
@@ -3291,7 +3357,7 @@
                 0,
             );
         }
-        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr).unwrap();
+        pipeline.dispatch_motion_smooth(&ctx, &prev, &curr, None).unwrap();
 
         let mut mv_desc = D3D11_TEXTURE2D_DESC::default();
         unsafe { pipeline.motion_tex.GetDesc(&mut mv_desc) };
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index cc40e0098faf7edb4c4287657f02c1e95397a54d..65bdaefcc396f9591ace40e8a5c51984226f3148
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -51,6 +51,40 @@
 }
 
 #[test]
+fn full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required");
+    let [w, h] = [160, 96];
+    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
+    let render = |next: bool| -> Vec<u32> {
+        (0..w * h)
+            .map(|i| {
+                let x = (i % w) as i32;
+                let y = (i / w) as i32;
+                let shift = if y < 52 { 4 } else { -4 };
+                let x = if next { x - shift } else { x };
+                let bits = (x as u32).wrapping_mul(0x045d_9f3b)
+                    ^ (y as u32).wrapping_mul(0x119d_e1f3);
+                0xff00_0000 | (bits ^ (bits >> 13)) & 0x00ff_ffff
+            })
+            .collect()
+    };
+    let prev = upload(&ctx, w, h, &render(false));
+    let curr = upload(&ctx, w, h, &render(true));
+    pipe.dispatch_motion_est(&ctx, &prev, &curr, w, h, 8).unwrap();
+    assert_eq!([pipe.flow_width, pipe.flow_height], [40, 24]);
+    let vectors: Vec<[f32; 2]> = read(&ctx, &pipe.motion_tex);
+    // Both rows sample the same 8px guide cell, but see different layers.
+    let correct = (6..34)
+        .filter(|&x| {
+            let a = vectors[(12 * pipe.flow_width + x) as usize];
+            let b = vectors[(13 * pipe.flow_width + x) as usize];
+            (a[0] - 4.0).hypot(a[1]) <= 1.0 && (b[0] + 4.0).hypot(b[1]) <= 1.0
+        })
+        .count();
+    assert!(correct >= 24, "{correct}/28 column pairs resolved both layers");
+}
+
+#[test]
 fn stage2_translation_range_and_grid_phases() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required for Stage2 quality gate");
     let mut failures = Vec::new();

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"; Get-Content "$d/g0-build.log" 
-Tail 9; Select-String -Path "$d/g0-quality.log","$d/g0-real.log" -Pattern '"'"'^b100'"' -ErrorAction SilentlyContinue 
| ForEach-Object Line; Get-Process fg_quality,fg_real -ErrorAction SilentlyContinue | Select-Object Name,CPU; 
Get-ChildItem flowscale-hub/patches -Filter 'q5*'; Get-Content crates/flowscale-gpu/tests/shader_audit.rs -TotalCount 
45" in D:\flowscale
 succeeded in 586ms:
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1.27s
b100           8 |   31.52   99.00     28.11     25.01
b100          16 |   28.88   99.00     23.78     23.36
b100          48 |   21.51   99.00     20.28     25.23
b100           3 |       -       -         -         -      33.20
b100       |   25.20   99.00     22.98     24.45      33.20
b100         37.61
#![cfg(windows)]

use flowscale_abi::ScalingType;
use flowscale_gpu::{ComputePipeline, D3d11Context};
use flowscale_gpu::FpsOverlay;
use flowscale_overlay::CursorSnapshot;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32G32B32A32_FLOAT;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R16G16B16A16_FLOAT;

const SIDE: u32 = 8;

#[test]
fn hdr_overlay_preserves_exact_finite_black() {
    let Ok(ctx) = D3d11Context::new(0) else {
        eprintln!("HDR overlay audit requires a D3D11 adapter");
        return;
    };
    let format = DXGI_FORMAT_R16G16B16A16_FLOAT;
    let (texture, _, uav) = ctx.create_rw_texture(1, 1, format).unwrap();
    unsafe { ctx.context.ClearUnorderedAccessViewFloat(&uav, &[1.0; 4]) };
    let cursor = CursorSnapshot {
        visible: true, screen_x: 0, screen_y: 0, hotspot_x: 0, hotspot_y: 0,
        width: 1, height: 1, rgba: vec![0, 0, 0, 255],
    };
    FpsOverlay::new(18.0).unwrap()
        .draw_cursor(&texture, format, &cursor, 0.0, 0.0, 1.0).unwrap();
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    let pixel = unsafe {
        ctx.context.CopyResource(&staging, &texture);
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
        let pixel = mapped.pData.cast::<[u16; 4]>().read_unaligned();
        ctx.context.Unmap(&staging, 0);
        pixel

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
fg_quality --bin fg_real --bin fg_breakdown --bin fg_errmap *> "$d/h-build.log"
if ($LASTEXITCODE) { Get-Content "$d/h-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe *> "$d/h-quality.log"
target/release/fg_real.exe *> "$d/h-real.log"
target/release/fg_breakdown.exe b100 *> "$d/h-breakdown.log"
Select-String -Path "$d/h-quality.log","$d/h-real.log","$d/h-breakdown.log" -Pattern '"'"'^b100'"' | ForEach-Object 
Line" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m graphify update .
Get-Command uv,pip,graphify -ErrorAction SilentlyContinue | Select-Object Name,Source
rg -n 'dispatch_motion_est|measure_fg_stages|dispatch_motion_smooth' graphify-out/GRAPH_REPORT.md | Select-Object 
-First 8
"'$d="$env:TEMP/flowscale-q5"
Get-ChildItem "$d" -File -Filter '"'fxc-*.cso' | Measure-Object | Select-Object Count" in D:\flowscale
 succeeded in 741ms:
C:\Python314\python.exe: No module named graphify

Name         Source
----         ------
uv.exe       C:\Users\garvana\.local\bin\uv.exe
pip.exe      C:\Python314\Scripts\pip.exe
graphify.cmd C:\Users\garvana\.local\bin\graphify.cmd
             


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --offline --release full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell -- 
--nocapture *> "$d/focused.log"
$code=$LASTEXITCODE
Get-Content "$d/focused.log" -Tail 25
exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'uv cache dir
$roots=@("$env:LOCALAPPDATA/uv/cache","$env:USERPROFILE/.cache/uv","$env:USERPROFILE/.local/share/uv")
foreach($directory in $roots) { if (Test-Path $directory) { rg --files --hidden $directory -g '"'*graphify*' | 
Select-Object -First 8 } }
"'$d="$env:TEMP/flowscale-q5"
Get-Content "$d/h-build.log" -Tail 10' in D:\flowscale
 succeeded in 779ms:
C:\Users\garvana\AppData\Local\uv\cache
rg: C:\Users\garvana\AppData\Local/uv/cache: IO error for operation on C:\Users\garvana\AppData\Local/uv/cache: Access 
is denied. (os error 5)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Get-Content "$d/h-build.log","$d/h-quality.log","$d/h-real.log","$d/focused.log" -Tail 13 -ErrorAction SilentlyContinue
Get-Process fxc,cargo,fg_quality,fg_real -ErrorAction SilentlyContinue | Select-Object Name,CPU' in D:\flowscale
 exited 1 in 601ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory

Name    CPU
----    ---
cargo  0.20
cargo  0.14
fxc   40.09


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
cargo clippy --workspace --all-targets --offline -- -D warnings *> "$d/clippy.log"
$code=$LASTEXITCODE
Get-Content "$d/clippy.log" -Tail 22
exit $code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Get-Content "$d/h-build.log","$d/h-quality.log","$d/h-real.log","$d/focused.log","$d/clippy.log" -Tail 11 -ErrorAction 
SilentlyContinue
Get-Process fxc,cargo,fg_quality,fg_real,fg_breakdown -ErrorAction SilentlyContinue | Select-Object Name,CPU
Get-ChildItem target/release/build/flowscale-gpu-b60bcd542fbef017/out -Filter '"'motion*.cso' | Select-Object 
Name,LastWriteTime" in D:\flowscale
 succeeded in 644ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name                          CPU
----                          ---
cargo                        0.05
cargo                        0.20
cargo                        0.67
cargo                        0.14
fxc                          0.89
fxc                         16.86
motion_est_coarse_layer.cso      
motion_est_coarse.cso            
motion_est.cso                   
motion_luma.cso                  
motion_refine.cso                
motion_smooth.cso                


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
import math,sys
from pathlib import Path
for entry in sys.argv[1:]:
 p=Path(entry)
 w,h,s,a,m,b=map(int,(p/'meta.txt').read_text().split())
 truth=(p/'truth.bgra').read_bytes(); out=(p/'out.bgra').read_bytes()
 sums=[0,0,0]; counts=[0,0,0]
 for y in range(0,h,2):
  for x in range(0,w,2):
   if (40<=x<400 and h-130<=y<h-40) or (w-460<=x<w-40 and 40<=y<200) or (abs(x-w//2)<=16 and abs(y-h//2)<=16): continue
   t=(x+m)%360
   group=0 if min(t,abs(t-72),360-t)<16 else (1 if t<72 else 2)
   i=4*(y*w+x)
   sums[group]+=sum((out[i+c]-truth[i+c])**2 for c in range(3))
   counts[group]+=3
 print(p.name, 'pillar edge / core / background PSNR', [round(10*math.log10(n*255**2/max(e,1)),3) for n,e in 
zip(counts,sums)])
'@ | Set-Content \""'$d/edges.py"
python "$d/edges.py" "$d/q4-map100" "$d/q4-map50" "$d/q4-map48" "$d/b-map48"
Get-Content "$d/h-build.log","$d/focused.log" -Tail 12' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 5667ms:
q4-map100 pillar edge / core / background PSNR [20.997, 31.727, 35.987]
q4-map50 pillar edge / core / background PSNR [21.17, 31.001, 35.931]
q4-map48 pillar edge / core / background PSNR [16.773, 18.352, 23.281]
b-map48 pillar edge / core / background PSNR [16.871, 19.002, 23.46]
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 39s

running 1 test
test stage2_tests::full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 2.20s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


 succeeded in 83555ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 19s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
test stage2_tests::full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 2.20s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Get-Content "$d/h-build.log","$d/h-quality.log","$d/h-real.log","$d/focused.log","$d/clippy.log" -Tail 10 -ErrorAction 
SilentlyContinue
Get-Process fxc,cargo,fg_quality,fg_real,fg_breakdown -ErrorAction SilentlyContinue | Select-Object Name,CPU' in 
D:\flowscale
 exited 1 in 680ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
    Finished `release` profile [optimized] target(s) in 1m 39s
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   25.22   99.00     22.66     25.04      33.16
b50        |   24.92   99.00     22.93     23.59      32.40
b25        |   23.93   99.00     22.60     21.66      32.11
perf25     |   23.99   99.00     22.59     21.92      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
test stage2_tests::full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 2.20s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

Name      CPU
----      ---
cargo    0.05
cargo    0.67
fg_real 11.14
fxc     55.75


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Select-String -Path "$d/h-quality.log","$d/h-real.log","$d/h-breakdown.log" -Pattern '"'"'^b100'"' -ErrorAction 
SilentlyContinue | ForEach-Object Line
rg -n 'struct InterpParams|InterpParams \\{' crates/flowscale-gpu/src/lib.rs
Get-Content \""'$d/clippy.log" -Tail 24' in D:\flowscale
 succeeded in 671ms:
b100           8 |   31.53   99.00     27.81     26.16
b100          16 |   28.87   99.00     23.48     23.90
b100          48 |   21.54   99.00     19.95     25.35
b100           3 |       -       -         -         -      33.16
b100       |   25.22   99.00     22.66     25.04      33.16
b100         37.59
1387:struct InterpParams {
1771:        let params = InterpParams { frame_size: [w,h], alpha: white_scale, ui_threshold: 0.0 };
2148:        let params = InterpParams {
2157:            ctx.update_constant_buffer(cb, &InterpParams { ui_threshold: -1.0, ..params })?;
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 96208ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 35s

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'
"'$s=Get-Content "$d/g-interp.hlsl" -Raw
$s=$s.Replace('"'    bool denseFlow = all(flowSize * 4u + 3u >= FrameSize);' + [Environment]::NewLine,'')
"'$s=$s -replace '"'(?m)"'^    bool denseFlow = all'"\\(flowSize \\* 4u \\+ 3u >= FrameSize\\);\\r?\\n',''
"'$s=$s.Replace('"'    if (denseFlow && UiThreshold > 0.0f)', '    // A brief loss of dense-flow support should not 
pull a screen-fixed overlay to an endpoint.
    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))')
[IO.File]::WriteAllText((Resolve-Path "'$p).Path, $s)
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --release --offline --manifest-path "$d/bench/Cargo.toml" --target-dir D:/flowscale/target --bin 
fg_quality --bin fg_real --bin fg_breakdown --bin fg_errmap *> "$d/final-bench-build.log"
if ($LASTEXITCODE) { Get-Content "$d/final-bench-build.log" -Tail 25; exit 1 }
target/release/fg_quality.exe *> "$d/final-quality.log"
$env:MV_CHECK='"'1'
target/release/fg_quality.exe *> \""'$d/final-mv.log"
Remove-Item Env:MV_CHECK
target/release/fg_errmap.exe "$d/final-map100" 16 b100
target/release/fg_errmap.exe "$d/final-map48" 48 b100
target/release/fg_real.exe *> "$d/final-real.log"
target/release/fg_breakdown.exe b100 *> "$d/final-breakdown.log"
Select-String -Path "$d/final-quality.log","$d/final-real.log","$d/final-breakdown.log" -Pattern '"'"'^b100'"' | 
ForEach-Object Line" in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
 exited 1 in 14728ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
error: failed to remove file `D:/flowscale/target\release\fg_breakdown.exe`

Caused by:
  Access is denied. (os error 5)
warning: build failed, waiting for other jobs to finish...

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --workspace --release --offline *> "$d/release.log"
$code=$LASTEXITCODE
Get-Content "$d/release.log" -Tail 17
exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --workspace --no-fail-fast --offline -- --skip stage2_dark_pill_midpoint *> "$d/workspace.log"
$code=$LASTEXITCODE
Get-Content "$d/workspace.log" -Tail 24
exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
Get-Content "$d/clippy.log","$d/h-breakdown.log" -Tail 15 -ErrorAction SilentlyContinue
rg -n '"'live_capture|test.*live|has been running' crates/flowscale-capture/src crates/flowscale-gpu/src -g '*.rs' | 
Select-Object -First 20
Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Last 15
" in D:\flowscale
 succeeded in 701ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 35s
    }


    // Nearly identical direct samples are better evidence than an unreliable warp.
    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.05f, staticDiff));
    // A brief loss of dense-flow support should not pull a screen-fixed overlay to an endpoint.
    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))
    {
        float stable = 1.0f - smoothstep(0.16f, 0.50f, staticDiff);
        float unreliable = max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff);
        staticMask = max(staticMask, 0.75f * stable * unreliable);
    }
    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
@'"'
from pathlib import Path
import re, shutil, subprocess, sys
base = Path(r'D:\\flowscale-snapshots\\accepted-4-q4')
working = Path(r'D:\\flowscale')
temp = Path(sys.argv[1])
crate = Path('crates/flowscale-gpu')
roots = (base / crate, working / crate)
paths = {p.relative_to(root) for root in roots for p in root.rglob('*') if p.is_file()}
for path in sorted(paths):
    for label, root in zip(('q4', 'q5'), roots):
        src = root / path
        if src.is_file():
            dst = temp / label / crate / path
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dst)
cmd = ['git', '-c', 'core.autocrlf=false', 'diff', '--no-index', '--', 'q4/crates/flowscale-gpu', 
'q5/crates/flowscale-gpu']
diff = subprocess.run(cmd, cwd=temp, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
if diff.returncode "'!= 1:
    sys.exit(diff.stderr.decode(errors='"'replace'))
patch = re.sub(rb'(?m)"'^(diff --git |--- |'"\\+\\+\\+ )(.*)"'$'"', lambda m: m[1] + re.sub(rb'([ab]/)q[45]/', 
rb'\\1', m[2]), diff.stdout)
dst = working / 'flowscale-hub/patches/q5-full-flow.diff'
dst.write_bytes(patch)
for check, source in (([], temp / 'q4'), (['--reverse'], working)):
    subprocess.run(['git', '-c', 'core.autocrlf=false', 'apply', '--check', *check, str(dst)], cwd=source, check=True)
print(len(patch), 'bytes; forward q4 and reverse applied tree verified')
print('\\n'.join(l.decode() for l in patch.splitlines() if l.startswith(b'diff --git')))
'@ | Set-Content \""'$d/patch.py"
python "$d/patch.py" $d' in D:\flowscale
 succeeded in 27184ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 26.19s

 succeeded in 201450ms:
b100           8 |   31.53   99.00     27.81     26.16
b100          16 |   28.87   99.00     23.48     23.90
b100          48 |   21.54   99.00     19.95     25.35
b100           3 |       -       -         -         -      33.16
b100       |   25.22   99.00     22.66     25.04      33.16
b100         37.59
b100      21.00   21.15   26.59        0/48

 exited 1 in 4511ms:
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/alt.cso' without full index line
error: crates/flowscale-gpu/target/q3/alt.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/applied.cso' without full index line
error: crates/flowscale-gpu/target/q3/applied.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/both.cso' without full index line
error: crates/flowscale-gpu/target/q3/both.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/c80.cso' without full index line
error: crates/flowscale-gpu/target/q3/c80.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/c90.cso' without full index line
error: crates/flowscale-gpu/target/q3/c90.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/c95.cso' without full index line
error: crates/flowscale-gpu/target/q3/c95.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/candidate.cso' without full index line
error: crates/flowscale-gpu/target/q3/candidate.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/chroma.cso' without full index line
error: crates/flowscale-gpu/target/q3/chroma.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/coarse.cso' without full index line
error: crates/flowscale-gpu/target/q3/coarse.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/coloronly.cso' without full index line
error: crates/flowscale-gpu/target/q3/coloronly.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/confirm.cso' without full index line
error: crates/flowscale-gpu/target/q3/confirm.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/diagnostic.cso' without full index line
error: crates/flowscale-gpu/target/q3/diagnostic.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/direct.cso' without full index line
error: crates/flowscale-gpu/target/q3/direct.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/end.cso' without full index line
error: crates/flowscale-gpu/target/q3/end.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/exact.cso' without full index line
error: crates/flowscale-gpu/target/q3/exact.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/final.cso' without full index line
error: crates/flowscale-gpu/target/q3/final.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/fixture-tests.exe' without full index line
error: crates/flowscale-gpu/target/q3/fixture-tests.exe: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/fxc-cache.exe' without full index line
error: crates/flowscale-gpu/target/q3/fxc-cache.exe: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/guard.cso' without full index line
error: crates/flowscale-gpu/target/q3/guard.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/hudboth.cso' without full index line
error: crates/flowscale-gpu/target/q3/hudboth.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/hudchroma.cso' without full index line
error: crates/flowscale-gpu/target/q3/hudchroma.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/hudmask.cso' without full index line
error: crates/flowscale-gpu/target/q3/hudmask.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/infer.cso' without full index line
error: crates/flowscale-gpu/target/q3/infer.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/interior.cso' without full index line
error: crates/flowscale-gpu/target/q3/interior.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/m1.cso' without full index line
error: crates/flowscale-gpu/target/q3/m1.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/m2.cso' without full index line
error: crates/flowscale-gpu/target/q3/m2.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/m3.cso' without full index line
error: crates/flowscale-gpu/target/q3/m3.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/m4.cso' without full index line
error: crates/flowscale-gpu/target/q3/m4.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/matched.cso' without full index line
error: crates/flowscale-gpu/target/q3/matched.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/medium.cso' without full index line
error: crates/flowscale-gpu/target/q3/medium.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/neighbors.cso' without full index line
error: crates/flowscale-gpu/target/q3/neighbors.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/occlusion.cso' without full index line
error: crates/flowscale-gpu/target/q3/occlusion.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/own.cso' without full index line
error: crates/flowscale-gpu/target/q3/own.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/par10.cso' without full index line
error: crates/flowscale-gpu/target/q3/par10.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/par12.cso' without full index line
error: crates/flowscale-gpu/target/q3/par12.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/par16.cso' without full index line
error: crates/flowscale-gpu/target/q3/par16.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/par20.cso' without full index line
error: crates/flowscale-gpu/target/q3/par20.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/q1-fxc-cache/coarse-D4-DB-44-FE-FE-0E-F5-E5-32-69-E
9-07-B5-93-C9-BD-F0-7D-C3-C8-A0-68-04-8A-F0-27-27-53-DB-21-74-33.cso' without full index line
error: crates/flowscale-gpu/target/q3/q1-fxc-cache/coarse-D4-DB-44-FE-FE-0E-F5-E5-32-69-E9-07-B5-93-C9-BD-F0-7D-C3-C8-A
0-68-04-8A-F0-27-27-53-DB-21-74-33.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/q1-fxc-cache/main-D4-DB-44-FE-FE-0E-F5-E5-32-69-E9-
07-B5-93-C9-BD-F0-7D-C3-C8-A0-68-04-8A-F0-27-27-53-DB-21-74-33.cso' without full index line
error: crates/flowscale-gpu/target/q3/q1-fxc-cache/main-D4-DB-44-FE-FE-0E-F5-E5-32-69-E9-07-B5-93-C9-BD-F0-7D-C3-C8-A0-
68-04-8A-F0-27-27-53-DB-21-74-33.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/r12.cso' without full index line
error: crates/flowscale-gpu/target/q3/r12.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/r14.cso' without full index line
error: crates/flowscale-gpu/target/q3/r14.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/r16.cso' without full index line
error: crates/flowscale-gpu/target/q3/r16.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/remap.cso' without full index line
error: crates/flowscale-gpu/target/q3/remap.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/remap2.cso' without full index line
error: crates/flowscale-gpu/target/q3/remap2.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/rgb.cso' without full index line
error: crates/flowscale-gpu/target/q3/rgb.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/strong.cso' without full index line
error: crates/flowscale-gpu/target/q3/strong.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/tap15.cso' without full index line
error: crates/flowscale-gpu/target/q3/tap15.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/tap40.cso' without full index line
error: crates/flowscale-gpu/target/q3/tap40.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/tap80.cso' without full index line
error: crates/flowscale-gpu/target/q3/tap80.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/taps.cso' without full index line
error: crates/flowscale-gpu/target/q3/taps.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/texture.cso' without full index line
error: crates/flowscale-gpu/target/q3/texture.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/verified-s16/mv.f32' without full index line
error: crates/flowscale-gpu/target/q3/verified-s16/mv.f32: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/verified-s48/mv.f32' without full index line
error: crates/flowscale-gpu/target/q3/verified-s48/mv.f32: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/verified-s8/mv.f32' without full index line
error: crates/flowscale-gpu/target/q3/verified-s8/mv.f32: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/verified.cso' without full index line
error: crates/flowscale-gpu/target/q3/verified.cso: patch does not apply
error: cannot apply binary patch to 'crates/flowscale-gpu/target/q3/wide.cso' without full index line
error: crates/flowscale-gpu/target/q3/wide.cso: patch does not apply
Traceback (most recent call last):
  File "C:\Users\garvana\AppData\Local\Temp/flowscale-q5/patch.py", line 24, in <module>
    subprocess.run(['git', '-c', 'core.autocrlf=false', 'apply', '--check', *check, str(dst)], cwd=source, check=True)
    ~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "C:\Python314\Lib\subprocess.py", line 577, in run
    raise CalledProcessError(retcode, process.args,
                             output=stdout, stderr=stderr)
subprocess.CalledProcessError: Command '['git', '-c', 'core.autocrlf=false', 'apply', '--check', 
'D:\\flowscale\\flowscale-hub\\patches\\q5-full-flow.diff']' returned non-zero exit status 1.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
foreach ($n in '"'final-bench-build','final-quality','final-real','final-breakdown','workspace','release') { \""'$n"; 
Get-Content "$d/$n.log" -Tail 7 -ErrorAction SilentlyContinue }
Get-Process fxc,cargo,fg_quality,fg_real,fg_breakdown,flowscale_gpu* -ErrorAction SilentlyContinue | Select-Object 
Name,CPU
rg -n '"'"'^(#'"\\[test\\]|fn )' crates/flowscale-capture/src/lib.rs | Select-Object -Last 14" in D:\flowscale
 succeeded in 670ms:
final-bench-build
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q5\bench)
error: failed to remove file `D:/flowscale/target\release\fg_breakdown.exe`

Caused by:
  Access is denied. (os error 5)
warning: build failed, waiting for other jobs to finish...
final-quality
final-real
final-breakdown
workspace
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
release
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 26.19s

Name   CPU
----   ---
cargo 0.45
759:fn crop_to_texture(region: CaptureRegion, width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
777:fn qpc_from_100ns(timestamp_100ns: i64, qpc_frequency: i64) -> Option<i64> {
786:fn has_complete_dib_rows(read_rows: i32, requested_rows: u32) -> bool {
798:fn probe_rows_changed<'a>(
813:fn rects_touch_region(rects: impl IntoIterator<Item = RECT>, region: CaptureRegion) -> bool {
823:fn frame_touches_region(
854:fn poll_dxgi_frame(timeout_ms: u32, mut acquire: impl FnMut(u32) -> WinResult<()>) -> WinResult<()> {
1199:fn qpc_now() -> i64 {
1207:fn wgc_pixel_format(hdr: bool) -> DirectXPixelFormat {
1215:fn capture_copy_format(hdr: bool) -> DXGI_FORMAT {
1223:fn clamp_monotonic_qpc(raw_qpc: i64, last_qpc: &AtomicI64) -> i64 {
1293:fn wgc_capture_box(
1335:fn wgc_window_rects(
2110:fn print_window_bgra(hwnd: HWND, width: u32, height: u32) -> Option<Vec<u8>> {


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$p="$d/patch.py"
$s=(Get-Content $p -Raw).Replace('"'temp = Path(sys.argv[1])','temp = Path(sys.argv[1]) / 
\"source-diff\"').Replace(\"if p.is_file()}\",\"if p.is_file() and 'target' not in p.relative_to(root).parts}\")
"'$s | Set-Content $p -NoNewline
python $p $d' in D:\flowscale
 succeeded in 1091ms:
19496 bytes; forward q4 and reverse applied tree verified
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
rg -n '"'live|dxgi' crates/flowscale-core/src/lib.rs -g '*.rs' | Select-Object -Last 18" in D:\flowscale
 succeeded in 907ms:
 crates/flowscale-gpu/build.rs                   |    1 
 crates/flowscale-gpu/shaders/frame_interp.hlsl  |    9 ++
 crates/flowscale-gpu/shaders/motion_est.hlsl    |    3 +
 crates/flowscale-gpu/shaders/motion_refine.hlsl |   72 ++++++++++++++++++
 crates/flowscale-gpu/src/lib.rs                 |   92 ++++++++++++++++++++---
 crates/flowscale-gpu/src/stage2_tests.rs        |   34 +++++++++
 6 files changed, 197 insertions(+), 14 deletions(-)
test tests::multi_display_clamping_and_enumeration_helpers ... ok
test tests::stage2_fresh_capture_never_unpaces_an_old_real_output ... ok
test tests::stage2_pipeline_invalidation_discards_incompatible_history_on_empty_polls ... ok
test tests::stage2_worker_unwind_publishes_failure_and_finishes ... ok
test tests::step_scheduling_never_drops_real_frame_and_skips_fg_on_multi_frame_gap ... ok
test tests::telemetry_json_roundtrip_and_game_profile_application ... ok
test tests::thread_priority_guard_constructs_and_drops ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... FAILED
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      21.00   21.15   26.59        0/48
3476:        // swapchain frame so DWM has a live surface for WGC fallback capture.
3538:    fn dxgi_crop_maps_partial_client_to_the_output() {
3557:        let crop = dxgi_crop(client, desktop, requested).unwrap();
3609:    fn live_session_activate_toggle_and_uninit() {
3743:    fn live_session_temp_disables_when_unfocused_and_stops_on_destroy() {
3830:        assert!(saw_crop, "live crop was not applied to the restarted capture backend: {:?}", rt.telemetry());
4223:    fn capture_producer_survives_dxgi_desktop_unavailable_and_resumes() {
4400:    fn dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested() {
4404:        assert!(dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Gdi, true, due, now, false));
4405:        assert!(dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Wgc, true, due, now, false));
4406:        assert!(!dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Gdi, true, pending, now, false));
4407:        assert!(!dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Gdi, true, None, now, false));
4408:        assert!(!dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Dxgi, true, due, now, false));
4409:        assert!(!dxgi_retry_due(CaptureApi::Wgc, CaptureApi::Gdi, true, due, now, false));
4411:        assert!(!dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Gdi, false, due, now, false));
4415:    fn dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden() {
4419:        assert!(!dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Wgc, true, due, now, true));
4421:        assert!(dxgi_retry_due(CaptureApi::Dxgi, CaptureApi::Wgc, true, due, now, false));

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
cargo clippy --workspace --all-targets --offline -- -D warnings *> "$d/final-clippy.log"
$code=$LASTEXITCODE
Get-Content "$d/final-clippy.log" -Tail 14
exit $code' in D:\flowscale
 succeeded in 9190ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.27s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
rg -n '"'FAILED|has been running|test result|running [0-9]' \""'$d/workspace.log" | Select-Object -Last 24
Get-Content "$d/final-quality.log","$d/final-real.log","$d/final-clippy.log" -Tail 10 -ErrorAction SilentlyContinue
Get-Process cargo,fg_quality,final-fg_quality,final-fg_real,final-fg_breakdown,flowscale_core* -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU
rg -n '"'fn fixed_2x_hybrid_pacer_steady_output_intervals' crates/flowscale-core/src/lib.rs" in D:\flowscale
 succeeded in 813ms:
9:running 3 tests
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
18:running 25 tests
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
Name                               Id   CPU
----                               --   ---
cargo                            1164  0.45
final-fg_quality                 2408 42.02
flowscale_core-f4b33c9c54742505  6268      
flowscale_core-f4b33c9c54742505 23668  4.53


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$d="$env:TEMP/flowscale-q5"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:FXC_PATH="$d/fxc-cache.exe"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test -p flowscale-gpu --offline --release --no-run *> "$d/final-test-build.log"
if ($LASTEXITCODE) { Get-Content "$d/final-test-build.log" -Tail 25; exit 1 }
Copy-Item target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe "$d/final-test.exe" -Force
Get-Content "$d/final-test-build.log" -Tail 8
' in D:\flowscale
ERROR: You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit 
https://chatgpt.com/settings/usage to purchase more credits or try again at 5:37 AM.
ERROR: You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit 
https://chatgpt.com/settings/usage to purchase more credits or try again at 5:37 AM.
2026-11-22T03:05:20.554298Z ERROR codex_core::tools::router: error=exec_command failed: UnknownProcessId { process_id: 
11866 }
2026-11-22T03:05:21.190508Z ERROR codex_core::session: failed to record rollout items: thread 
01a20121-1c87-7f02-9e3e-5cdf21f71c14 not found
2026-11-22T03:05:21.190646Z ERROR codex_core::session: failed to record rollout items: thread 
01a20121-1c87-7f02-9e3e-5cdf21f71c14 not found
2026-11-22T03:05:21.190679Z ERROR codex_core::session: failed to record rollout items: thread 
01a20121-1c87-7f02-9e3e-5cdf21f71c14 not found
tokens used
176,168

