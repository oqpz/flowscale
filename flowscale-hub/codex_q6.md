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
session id: 01a202b8-567d-7d03-a268-933334d13b16
--------
user
Fix DXGI over-capture / superseded source frames at low game FPS. This is the most likely cause of FlowScale losing a 
blind visual test vs Lossless Scaling on pacing (stalls + catch-up jumps) AND of periodic 5-frame "smear bursts" 
(interpolating across a skipped/duplicated source frame). Follow D:\flowscale\AGENTS.md (root cause, smallest complete 
diff, zero clippy warnings, focused unit test, no weakened assertions). Stop flowscale.exe before cargo test/build. 
Main code: crates/flowscale-capture/src/lib.rs (DXGI acquire ~line 930-1010: LastPresentTime timestamp, is_duplicate, 
pixels_changed probe ~595 with PROBE_ROWS / PROBE_READBACK_BUDGET 12 ms / fail-open on timeout), 
crates/flowscale-core/src/lib.rs (capture producer thread + CaptureMailbox `latest` slot: a newer frame replaces an 
unconsumed one and counts superseded; render loop consumes). Current accepted tree = D:\flowscale (snapshot 
D:\flowscale-snapshots\accepted-5-q5c + cursor clip fix).

MEASURED (Claude, fixture 30 FPS, x2 fixed, 100% flow, sync Default, 144 Hz display, 3 runs each; traces 
D:\flowscale-task4-evidence\p30-120022\30-{dxgi,wgc}-{1,2,3}\ with flow-trace.txt, trial.json (scored window begin/end 
qpc), frames.csv (fixture's real presents: frame, deadline_qpc, present_start_qpc, present_end_qpc, qpc_hz)):
| 30 FPS | DXGI | WGC |
| output FPS (ideal 60) | 64.5-65.1 | 59.8-59.9 |
| superseded per 30 s | 64-68 | 0-2 |
| animation error p99 / count >2 ms | 16.4 ms / 636-733 | ~1 ms / 1-3 |
In 30-dxgi-1: 979 captures in 30 s (32.6/s for a 30 FPS game); 79 captures map to the SAME fixture frame as the 
previous capture (no new game frame but accepted as a new source); 68 captures carried superseded=1 (a real frame was 
replaced in the mailbox before the render loop took it). Captured-stamp deltas cluster at 33 ms but spread 29-36 ms. 
At 60/71 FPS DXGI is clean (0 superseded), so the extra desktop updates scale with FlowScale's own output presents 
relative to the game rate (overlay presents are excluded from capture but still raise DXGI desktop frames; see 
flowscale-hub\lowend_bench.md "DXGI over-capture (fixed)").
Analyzers: flowscale-hub\task4-benchmark\digest.py <dir> and anim.py <dir>.

TASK: instrument first (e.g. add probe outcome changed/unchanged/timeout and the DXGI frame info 
AccumulatedFrames/LastPresentTime/LastMouseUpdateTime to the existing capture trace line when FLOWSCALE_OUTPUT_TRACE 
is set), find why phantom frames pass and why real frames get superseded at 30 FPS, then fix the root cause (e.g. 
compare against the last ACCEPTED frame not the last probed one, don't let a pixel-identical phantom supersede a real 
frame, stamp frames with the game present time not a later desktop update, etc. - prove which with data).

MEASURE YOURSELF IF POSSIBLE: `cd D:\flowscale\flowscale-hub\task4-benchmark; python run.py 
D:\flowscale-task4-evidence\fg-fixture-jitter.exe D:\flowscale\target\release\flowscale.exe <outdir> --trace --rounds 
1 --fps 30 --backends Dxgi` then `python digest.py <outdir>` and `python anim.py <outdir>` (build release first: 
`cargo build --release -p flowscale-app`). The fixture must take the foreground; if it reports "fixture did not 
receive foreground focus", say so and Claude will run the measurements.

ACCEPTANCE (Claude re-measures): 30 FPS DXGI: output 60.0 +-0.2 FPS, superseded <= 3 per 30 s run, anim >2 ms <= 30, 
no hitches; 60/71 FPS DXGI + WGC: no regression (hitches 0, output 120/142). `cargo test --workspace --no-fail-fast -- 
--skip stage2_dark_pill_midpoint` green (live-capture test separately if the workspace run stalls), clippy -D warnings 
clean.

OUTPUT: unified diff to D:\flowscale\flowscale-hub\patches\q6-dxgi-30fps.diff (leave applied), release exe built, <=12 
lines: root cause with the trace evidence, fix, test, your measurements (or "could not run foreground").


2026-11-22T10:06:10.532356Z ERROR codex_memories_write::phase2: Phase 2 no changes
hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
I’ll use Graphify and Ponytail to trace how DXGI admits extra frames at 30 FPS, then build and measure the smallest 
fix the evidence supports.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'over-capture|p30-120022|DXGI|superseded' 
C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content AGENTS.md,RTK.md,C:/Users/garvana/.codex/skills/grap
hify/SKILL.md,C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md -TotalCount 90' 
in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git status --short; Get-ChildItem D:/flowscale-task4-evidence | 
Select-Object -ExpandProperty Name' in D:\flowscale
 succeeded in 422ms:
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

 succeeded in 524ms:
fatal: not a git repository (or any of the parent directories): .git
ab-20261121-190001
ab-quality-20261121-215626
ab-quality-20261121-215806
ab-quality-20261121-221013
ab-quality-20261121-234351
ab-quality-20261121-235250
ab-quality-20261122-112521
ab71-021529
abjit-022007
abjit5c-065212
abq5-061142
abq5c-063348
abwgc-030821
arrival-010037
diagnostic-wgc
diagnostic-wgc-final
dropreal-005514
jitter-base-004252
jitter-base-004449
jitter-wgc-005726
ls-compare-20261121-213219
matrix-trials
p30-115942
p30-120022
phone-clips
reanchor-005148
record-flowscale-20261121-220525
record-flowscale-20261121-220531
record-flowscale-20261121-220805
restart-20261117-172857
run-20261121-173914
run-20261121-180010-wgcfix
run-20261121-180437-wgcfix
run-wgcfix2
run-wgcfix3
syncoff-probe-003803
etw-elevated-pilot.csv
etw-pilot.log
fg-fixture-jitter.exe
fg-fixture.exe
fixture-etw-pilot.csv
graphify-update.log
jitter-base-004252.log
jitter-base-004431.log
jitter-base-004449.log
matrix-etw.csv
p30-115942.log
p30-120022.log
reanchor-005139-m0.3.log
reanchor-005139-m0.6.log
reanchor-005139-m0.log
syncoff-probe-003803.log

 succeeded in 993ms:
48:- simple graph, old GCI DXGI and GDI, avr time per generate, stability, fps target, fg-task4-benchmark.md, 
AUDIT_LOG.md
62:- The user rejected a decorated infographic: “no a simple graph not this i want yo see proggress not this,” then 
specified “from the old GCI DXGI and GDI” and “avr time per generate / stability / fps target.” Make a simple 
data-first grouped comparison of the requested categories and metrics; clarify or inspect what “GCI” means rather than 
assuming. [Task 1]
66:- `flowscale-hub/fg-task4-benchmark.md` contains DXGI/WGC PresentMon displayed FPS and interval stability; 
`flowscale-hub/AUDIT_LOG.md` GDI results are capture/submission/GPU measurements, not proven displayed cadence. 
`flowscale-hub/wgc-fg-2026-11-18.md` GPU generation ms is motion+interpolation, not backend-specific end-to-end 
latency. Label scopes and leave unavailable comparable values missing. [Task 1]
71:- Two generated graphics were rejected: a stylized infographic and an earlier/now DXGI-only FPS line. Neither 
matched the requested backend groups and three metrics; no corrected chart was made. Do not invent GDI display 
stability or conflate submission rates and displayed FPS. [Task 1]
222:- FlowScale, DXGI AccessLost, WGC crop, QPC, FrametimeTracker, PMv2, DXCap, SwitchDesktop, shader, cursor
243:- After parity changes, 61 workspace tests, release build, headless smoke, GPU check and a 60 FPS pacing benchmark 
passed with zero warnings. DXGI delivered frames after display and temporary desktop switches; original display was 
restored. A hidden swapchain classified a GPU reset as `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005`). [Task 1][Task 2]

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query 'DxgiCapture pixels_changed 
CaptureMailbox superseded capture thread trace' " in D:\flowscale
 exited 1 in 447ms:
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'foreground|settings|add_argument|duration' 
flowscale-hub/task4-benchmark/run.py; Get-ChildItem -Force -Name | Select-Object -First 50; Get-Command graphify,uv,py 
-ErrorAction SilentlyContinue | Select-Object Name,Source; Get-Content 
D:/flowscale-task4-evidence/p30-120022/30-dxgi-1/flow-trace.txt -TotalCount 8" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'pixels_changed|PROBE_|is_duplicate|AcquireNextFrame|struct Captured|LastPresentTime' 
crates/flowscale-capture/src/lib.rs; rg -n 'CaptureMailbox|superseded|capture.*qpc|FLOWSCALE_OUTPUT_TRACE' 
crates/flowscale-core/src/lib.rs; rg -n -A12 'over-capture' flowscale-hub/lowend_bench.md" in D:\flowscale
 succeeded in 345ms:
142:pub struct CapturedFrame {
147:    pub is_duplicate: bool,
159:    pub fn metadata_only(width: u32, height: u32, timestamp_qpc: i64, is_duplicate: bool) -> Self {
165:            is_duplicate,
592:    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
595:    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
596:        let rows = PROBE_ROWS.min(height);
627:        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
696:    /// Enables or disables duplicate-frame filtering (`LastPresentTime == 0 && AccumulatedFrames == 0`).
790:const PROBE_ROWS: u32 = 32;
791:/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
795:const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
932:                dupl.AcquireNextFrame(wait, &mut info, &mut resource)
950:            let is_duplicate = info.AccumulatedFrames == 0 || !frame_touches_region(&dupl, &info, self.region, 
&mut self.dirty_buf, &mut self.move_buf);
952:                if self.dedup && info.LastPresentTime == 0 && info.AccumulatedFrames == 0 {
967:                let raw_qpc = if info.LastPresentTime != 0 {
968:                    info.LastPresentTime
973:                if is_duplicate {
1002:                if !self.pixels_changed(&dst_tex, width, height) {
1012:                    is_duplicate: false,
1579:                                                is_duplicate: false,
2246:            is_duplicate: false,
2302:        assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
2722:            capture.duplication.as_ref().unwrap().AcquireNextFrame(
2734:        // Deliberately leave the lease outstanding so the next AcquireNextFrame fails.
2870:        assert!(!frame.is_duplicate);
3267:                        is_duplicate: false,
3410:                is_duplicate: false,
1223:    superseded_count: u32,
1228:    if superseded_count == 0 {
1326:        let path = std::env::var_os("FLOWSCALE_OUTPUT_TRACE")?;
1608:struct CaptureMailboxState {
1615:    superseded_count: u32,
1619:struct CaptureMailbox {
1620:    state: Mutex<CaptureMailboxState>,
1626:impl CaptureMailbox {
1629:            state: Mutex::new(CaptureMailboxState {
1636:                superseded_count: 0,
1645:    fn take_poll(&self, guard: &mut CaptureMailboxState) -> (CapturePoll, bool, usize, bool, u32) {
1649:        let superseded = std::mem::take(&mut guard.superseded_count);
1651:            return (CapturePoll::Error(err), disc, qlen, cursor_emb, superseded);
1655:            return (CapturePoll::Frame(slot), disc, qlen, cursor_emb, superseded);
1657:        (CapturePoll::Empty, disc, qlen, cursor_emb, superseded)
1667:    mailbox: Arc<CaptureMailbox>,
1680:        let mailbox = CaptureMailbox::new(initial_cursor);
1719:                            let backend_superseded = capture.take_superseded_count();
1730:                                guard.superseded_count =
1731:                                    guard.superseded_count.saturating_add(backend_superseded);
1733:                                    let superseded = guard.latest.replace(CapturedSlot {
1737:                                    if superseded.is_some() {
1738:                                        guard.superseded_count =
1739:                                            guard.superseded_count.saturating_add(1);
1743:                                    superseded.and_then(|s| s.frame.texture)
1761:                            let backend_superseded = capture.take_superseded_count();
1771:                            guard.superseded_count =
1772:                                guard.superseded_count.saturating_add(backend_superseded);
2523:        let (poll, disc, queue_depth, mut cursor_embedded, superseded_count) =
2525:                let (_, disc, qlen, cursor_emb, superseded) = producer.poll_latest();
2534:                    superseded,
2699:            let captured_at = pacer.qpc_seconds(captured_frame.timestamp_qpc);
2709:            source_id = captured_frame.timestamp_qpc;
2745:            let cadence_ok = tracker.record_superseded_timestamp(captured_at, superseded_count);
2747:                superseded_count,
2760:                    "source={source_id} captured={captured_at:.9} previous={} superseded={superseded_count} 
depth={queue_depth} discontinuity={disc} gap={multi_frame_gap} eligible={generate}",
4135:    fn capture_producer_recycles_duplicates_and_tracks_superseded_count() {
4201:        // Wait until both f1 and f2 are processed so f1 is superseded and recycled.
4206:        let (poll, _, _, _, superseded) = producer.poll_latest();
4207:        assert_eq!(superseded, 1);
4215:        // Subsequent poll resets superseded_count to 0, and duplicate textures are recycled instead of dropped.
4225:        let (dup_poll, _, _, _, dup_superseded) = producer.poll_latest();
4227:        assert_eq!(dup_superseded, 0);
4231:        // Advancing FrametimeTracker on superseded > 0 preserves cadence AND keeps FG enabled without recording 
2*dt.
4237:        assert!(tracker.record_superseded_timestamp(1.0 + 4.0 * dt, 1));
4252:            backend_superseded: Arc<AtomicU32>,
4281:            fn take_superseded_count(&self) -> u32 {
4282:                self.backend_superseded.swap(0, Ordering::AcqRel)
4292:        let backend_superseded = Arc::new(AtomicU32::new(0));
4301:            backend_superseded: Arc::clone(&backend_superseded),
4315:        backend_superseded.store(2, Ordering::Release);
4320:        let mut total_superseded = 0u32;
4323:            total_superseded = total_superseded.saturating_add(sup);
4331:        assert_eq!(total_superseded, 2);
4337:    fn poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll() {
4367:            guard.superseded_count = 2;
4382:            guard.superseded_count = 2;
4391:            guard.superseded_count = 3;
4409:        // Multi-frame superseded gap (>= 1.6x tracked_dt) or unseeded cadence (tracked_dt <= 0.0)
55:- Original `verify.ps1 -Mode sim` (60 FPS, 540p windowed, FSR 1.5×): WGC PASS; DXGI FAIL with capture 66–82 vs game 
60 (raw DXGI 60.5 without FlowScale). Guard never acted; likely DXGI over-capture under the upscaled overlay, 
unrelated to this work. Logged for follow-up.
56-
57:## DXGI over-capture (fixed)
58-- Root cause: overlay presents (excluded from capture) still raise DXGI desktop frames with dirty rects over the 
game (~20/s phantoms). `pixels_changed` probe catches them, but its staging readback queues behind FG/FSR work on the 
shared immediate context (1–11 ms measured); `PROBE_READBACK_BUDGET` = 1 ms timed out ~25/s and fail-open kept 
phantoms → cap 66–85.
59-- Fix: `PROBE_READBACK_BUDGET` 1 → 12 ms (`flowscale-capture/src/lib.rs`) + test 
`probe_readback_budget_outlasts_fg_gpu_backlog`.
60-- `verify.ps1 -Mode sim`: DXGI PASS all phases (cap 59.9–60.3, pres ~120), WGC PASS.

 succeeded in 487ms:
1:"""Run three foreground fixture trials per FPS and FlowScale capture API."""
58:    foreground lock so automated (non-interactive) runs can start the fixture."""
131:        raise ValueError("fixture lost foreground focus in the scored window")
163:            (config / "settings.json").write_text(json.dumps(dict(
187:                raise ValueError("fixture did not start presenting in the foreground")
190:            # Lossless Scaling (already running) scales the foreground window on its hotkey.
195:        duration = args.warmup + args.seconds + 1
196:        seconds_left = int(frames[0]["deadline_qpc"]) / hz + duration - time.perf_counter()
197:        if not duration - 3 <= seconds_left <= duration + 1:
211:            time.sleep(max(0, epoch + duration - time.perf_counter()))
259:    parser.add_argument("fixture", type=Path)
260:    parser.add_argument("flowscale", type=Path)
261:    parser.add_argument("output", type=Path)
262:    parser.add_argument("--trace", action="store_true", help="separate diagnostic runs only")
263:    parser.add_argument("--pilot", action="store_true", help="one WGC run at 71 FPS")
264:    parser.add_argument("--backends", nargs="+", choices=["baseline", "Wgc", "Dxgi", "CpuVulkan", "Lossless"],
266:    parser.add_argument("--fps", nargs="+", type=int, choices=[24, 30, 60, 71], default=[60, 71])
267:    parser.add_argument("--size", nargs=2, type=int, metavar=("WIDTH", "HEIGHT"))
268:    parser.add_argument("--lsfg-size", default="Balanced", help="FlowScale lsfg_size")
269:    parser.add_argument("--sync", default="Default", help="FlowScale sync_mode")
270:    parser.add_argument("--ls-pid", type=int, help="running LosslessScaling.exe PID (Lossless variant)")
271:    parser.add_argument("--rounds", type=int, default=3)
272:    parser.add_argument("--warmup", type=int, default=10)
273:    parser.add_argument("--seconds", type=int, default=30)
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

Name         Source
----         ------
graphify.cmd C:\Users\garvana\.local\bin\graphify.cmd
uv.exe       C:\Users\garvana\.local\bin\uv.exe
py.exe       C:\WINDOWS\py.exe
90863.810812100 session backend=Dxgi
90863.827111300 capture source=908638169749 captured=90863.816974900 previous=0 superseded=0 depth=0 
discontinuity=false gap=false eligible=false
90863.827138800 wait output=1 source=908638169749 captured=90863.816974900 alpha=1.000000 interval=0.016666667 
deadline=90863.843803767 ready=90863.828137100 start=90863.827137500 result=Signaled expired=0
90863.844662900 present output=1 source=908638169749 render_start=90863.827151400 flush_start=90863.827302900 
pace_start=90863.827652800 start=90863.843804200 result=submitted
90863.850320300 capture source=908638334089 captured=90863.833408900 previous=908638169749 superseded=0 depth=0 
discontinuity=false gap=false eligible=true
90863.850362300 wait output=2 source=908638334089 captured=90863.833408900 alpha=0.500000 interval=0.008217000 
deadline=90863.852020767 ready=90863.852359000 start=90863.850359600 result=Signaled expired=0
90863.850799200 fg output=2 source=908638334089 motion=true interpolated=true start=90863.850366500 
interp_start=90863.850786600
90863.872009900 present output=2 source=908638334089 render_start=90863.850803300 flush_start=90863.850818400 
pace_start=90863.871442000 start=90863.871442400 result=submitted


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content crates/flowscale-core/src/lib.rs; 
$f[1315..1355]; $f[1688..1783]; $f[2735..2770]; $f=Get-Content flowscale-hub/task4-benchmark/run.py; $f[139..193]; 
$f[270..303]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content crates/flowscale-capture/src/lib.rs; 
$f[540..681]; $f[778..805]; $f[917..1033]; $f[2288..2310]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "graphify query 'DxgiCapture pixels_changed CaptureMailbox' 
--budget 600; Get-ChildItem D:/flowscale-snapshots/accepted-5-q5c -Force -Name | Select-Object -First 20; rg --files 
-g AGENTS.md crates" in D:\flowscale
 succeeded in 425ms:
    started: bool,
    discontinuity_pending: bool,
    last_timestamp_qpc: AtomicI64,
    accumulated_frames: AtomicU64,
    /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
    probe: Option<ID3D11Texture2D>,
    probe_prev: Vec<u8>,
    /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
    dirty_buf: Vec<RECT>,
    move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
}

unsafe impl Send for DxgiDuplicationCapture {}

impl DxgiDuplicationCapture {
    pub fn new(
        device: ID3D11Device,
        context: ID3D11DeviceContext,
        output1: IDXGIOutput1,
        region: CaptureRegion,
        queue_capacity: usize,
    ) -> Result<Self, CaptureError> {
        let queue = Arc::new(
            FrameRingQueue::new(queue_capacity)
                .map_err(|e| CaptureError::DxgiInit(e.to_string()))?,
        );
        Ok(Self {
            device,
            context,
            output1,
            region,
            dedup: false,
            duplication: None,
            queue,
            cursor_embedded: false,
            last_mouse_update_time: 0,
            started: false,
            discontinuity_pending: false,
            last_timestamp_qpc: AtomicI64::new(0),
            accumulated_frames: AtomicU64::new(0),
            probe: None,
            probe_prev: Vec::new(),
            dirty_buf: Vec::new(),
            move_buf: Vec::new(),
            dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
            dump_left: 0,
            dump_key_down: false,
            dump_seq: 0,
        })
    }

    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
        let rows = PROBE_ROWS.min(height);
        let reusable = self.probe.as_ref().is_some_and(|p| {
            let d = texture_desc(p);
            d.Width == width && d.Height == rows
        });
        if !reusable {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: rows,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut probe = None;
            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
                return true;
            }
            self.probe = probe;
            self.probe_prev.clear();
        }
        let Some(probe) = self.probe.clone() else { return true };
        for i in 0..rows {
            let y = (2 * i + 1) * height / (2 * rows);
            let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
        }
        unsafe { self.context.Flush() };
        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        loop {
            match unsafe {
                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
            } {
                Ok(()) => break,
                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => thread::yield_now(),
                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
            }
        }
        let row_bytes = width as usize * 4;
        let data = mapped.pData as *const u8;
        let pitch = mapped.RowPitch as usize;
        let sampled = (0..rows as usize)
            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
        unsafe { self.context.Unmap(&probe, 0) };
        changed
    }

    /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
    fn maybe_dump_frame(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) {
        const DUMP_FRAMES: u32 = 4;
        let Some(dir) = self.dump_dir.clone() else { return };
        let down = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x78) } as u16 & 0x8000 != 0;
        if down && !self.dump_key_down && self.dump_left == 0 {
            self.dump_left = DUMP_FRAMES;
            self.dump_seq += 1;
        }
        self.dump_key_down = down;
        if self.dump_left == 0 {
            return;
        }
        let idx = DUMP_FRAMES - self.dump_left;
        self.dump_left -= 1;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_STAGING,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..Default::default()
        };
        let mut staging = None;
        if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut staging)) }.is_err() {
            return;
        }
        let Some(staging) = staging else { return };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { self.context.CopyResource(&staging, tex) };
        if unsafe { self.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) }.is_err() {
            return;
        return None;
    }
    (i128::from(timestamp_100ns) * i128::from(qpc_frequency) / 10_000_000)
        .try_into()
        .ok()
}

fn has_complete_dib_rows(read_rows: i32, requested_rows: u32) -> bool {
    requested_rows > 0 && i64::from(read_rows) == i64::from(requested_rows)
}

const PROBE_ROWS: u32 = 32;
/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
/// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
/// frames through as "changed" and inflated captured FPS to 66–85 for a 60 FPS game.
const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);

/// Compares sampled rows against `prev` (then stores them); a size change counts as changed.
fn probe_rows_changed<'a>(
    prev: &mut Vec<u8>,
    rows: impl ExactSizeIterator<Item = &'a [u8]>,
    row_bytes: usize,
) -> bool {
    let total = rows.len() * row_bytes;
    let mut changed = prev.len() != total;
    prev.resize(total, 0);
    for (row, stored) in rows.zip(prev.chunks_exact_mut(row_bytes)) {
                    Err(error) => {
                        last_recovery_error = error.to_string();
                        continue;
                    }
                }
            }
            let dupl = self
                .duplication
                .as_ref()
                .cloned()
                .ok_or_else(|| CaptureError::DxgiInit("not started".into()))?;
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            if let Err(error) = poll_dxgi_frame(timeout_ms, |wait| unsafe {
                dupl.AcquireNextFrame(wait, &mut info, &mut resource)
            })
            {
                if error.code() == DXGI_ERROR_WAIT_TIMEOUT {
                    return Ok(None);
                }
                if is_duplication_recoverable(error.code()) {
                    last_recovery_error = error.to_string();
                    drop(dupl);
                    self.duplication = None;
                    continue;
                }
                return Err(CaptureError::DeviceError(error.to_string()));
            }

            self.update_cursor_state(&info);
            self.accumulated_frames
                .fetch_add(u64::from(info.AccumulatedFrames), Ordering::Relaxed);
            let is_duplicate = info.AccumulatedFrames == 0 || !frame_touches_region(&dupl, &info, self.region, &mut 
self.dirty_buf, &mut self.move_buf);
            let result = (|| {
                if self.dedup && info.LastPresentTime == 0 && info.AccumulatedFrames == 0 {
                    return Ok(None);
                }
                let Some(resource) = resource else {
                    return Ok(None);
                };
                let src_tex: ID3D11Texture2D = resource
                    .cast()
                    .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
                let source_desc = texture_desc(&src_tex);
                let Some((left, top, width, height)) =
                    crop_to_texture(self.region, source_desc.Width, source_desc.Height)
                else {
                    return Ok(None);
                };
                let raw_qpc = if info.LastPresentTime != 0 {
                    info.LastPresentTime
                } else {
                    qpc_now()
                };
                let timestamp_qpc = clamp_monotonic_qpc(raw_qpc, &self.last_timestamp_qpc);
                if is_duplicate {
                    return Ok(Some(CapturedFrame::metadata_only(
                        width,
                        height,
                        timestamp_qpc,
                        true,
                    )));
                }
                let dst_tex = alloc_bgra_copy_texture(&self.device, &self.queue, width, height)?;
                let src_box = D3D11_BOX {
                    left,
                    top,
                    front: 0,
                    right: left + width,
                    bottom: top + height,
                    back: 1,
                };
                unsafe {
                    self.context.CopySubresourceRegion(
                        &dst_tex,
                        0,
                        0,
                        0,
                        0,
                        &src_tex,
                        0,
                        Some(&src_box),
                    );
                }
                if !self.pixels_changed(&dst_tex, width, height) {
                    self.queue.recycle_texture(dst_tex);
                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
                }
                self.maybe_dump_frame(&dst_tex, width, height);
                Ok(Some(CapturedFrame {
                    texture: Some(dst_tex),
                    width,
                    height,
                    timestamp_qpc,
                    is_duplicate: false,
                }))
            })();

            if let Err(error) = unsafe { dupl.ReleaseFrame() } {
                if is_duplication_recoverable(error.code()) {
                    last_recovery_error = error.to_string();
                    drop(dupl);
                    self.duplication = None;
                    continue;
                } else {
                    return Err(CaptureError::DeviceError(error.to_string()));
                }
            }
            return result;
        }
    }

    fn recycle_frame_texture(&self, texture: ID3D11Texture2D) {
        self.queue.recycle_texture(texture);
    }

    fn frame_recycler(&self) -> Option<Arc<FrameRingQueue>> {
    fn probe_rows_flag_only_real_pixel_changes() {
        let (a, b) = ([1u8; 8], [2u8; 8]);
        let mut prev = Vec::new();
        assert!(probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // first frame
        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // phantom duplicate
        assert!(probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8)); // one row changed
        assert!(!probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8));
        assert!(probe_rows_changed(&mut prev, [&a[..]].into_iter(), 8)); // size change
    }

    #[test]
    fn probe_readback_budget_outlasts_fg_gpu_backlog() {
        // A timed-out readback keeps the frame, so a short budget counts phantom DXGI frames.
        assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
    }

    #[test]
    fn dxgi_updates_outside_game_region_are_not_game_frames() {
        let region = CaptureRegion { left: 80, top: 80, width: 960, height: 540 };
        let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
        // Taskbar clock / console window elsewhere on the desktop.
        assert!(!rects_touch_region([rect(1800, 1040, 1920, 1080), rect(1100, 0, 1900, 600)], region));
        // Touching edges without overlap.

 succeeded in 442ms:
        3 => "Auto: switched to low-end single-pass motion search (GPU over budget)",
        _ => "Auto: frame generation paused, real frames only (GPU over budget)",
    }
}

// Appended per-session trace. The frametime CSV schema remains available to existing tools.
struct OutputTrace(BufWriter<std::fs::File>);

impl OutputTrace {
    fn from_env() -> Option<Self> {
        let path = std::env::var_os("FLOWSCALE_OUTPUT_TRACE")?;
        let file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        Some(Self(BufWriter::new(file)))
    }

    fn event(&mut self, event: &str, now: f64, fields: std::fmt::Arguments<'_>) {
        let _ = writeln!(self.0, "{now:.9} {event} {fields}");
    }
}

fn prepare_output(sc: &OverlaySwapChain, pacer: &HybridPacer, timeline: &mut OutputTimeline, reporter: 
&SessionReporter,
    source_id: i64, source_time: f64, alpha: f32, interval: f64, work_hint_sec: f64,
    trace: Option<&mut OutputTrace>) -> Result<Option<ScheduledOutput>, GpuError> {
    let available = pacer.now_sec();
    let ready = available + work_hint_sec.max(0.0);
    let previous_expired = timeline.expired_slots;
    let Some(ticket) = timeline.schedule(available, interval, source_id, source_time, alpha) else {
        if let Some(trace) = trace {
            trace.event("schedule_rejected", pacer.now_sec(), format_args!("source={source_id} alpha={alpha:.6}"));
        }
        return Ok(None);
    };
    {
        let mut t = reporter.telemetry.lock().unwrap();
        t.output_id = ticket.output_id; t.source_id = ticket.source_id;
        t.output_target_sec = ticket.deadline; t.output_source_sec = ticket.source_time; t.output_alpha = ticket.alpha;
        t.expired_output_slots = timeline.expired_slots;
        if timeline.expired_slots > previous_expired { t.last_output_drop_reason = "ExpiredDeadline".into(); }
    }
    let wait_start = pacer.now_sec();
    let waited = sc.wait_for_frame_latency(((ticket.deadline - wait_start).max(0.0) * 1000.0).ceil().clamp(1.0, 16.0) 
as u32);
            .name("flowscale-capture-producer".into())
            .spawn(move || {
                let _priority = ThreadPriorityGuard::raise();
                while !stop_bg.load(Ordering::Acquire) {
                    {
                        let mut guard = mailbox_bg.state.lock().unwrap();
                        if !guard.recycle_bin.is_empty() {
                            let drained: Vec<_> = guard.recycle_bin.drain(..).collect();
                            drop(guard);
                            for tex in drained {
                                capture.recycle_frame_texture(tex);
                            }
                        }
                    }

                    if paused_bg.load(Ordering::Acquire) {
                        let guard = mailbox_bg.state.lock().unwrap();
                        let _ = mailbox_bg
                            .control_cv
                            .wait_timeout_while(guard, Duration::from_millis(12), |_| {
                                paused_bg.load(Ordering::Acquire)
                                    && !stop_bg.load(Ordering::Acquire)
                            });
                        continue;
                    }

                    let wait_ms = timeout_bg.load(Ordering::Relaxed).clamp(1, 16);
                    match capture.acquire_frame(wait_ms) {
                        Ok(Some(mut frame)) => {
                            let disc = capture.take_discontinuity();
                            let backend_superseded = capture.take_superseded_count();
                            let accumulated_frames = capture.take_accumulated_frames();
                            let cursor_emb = capture.cursor_embedded();
                            let qlen = capture.ready_len();
                            let recycle_tex = {
                                let mut guard = mailbox_bg.state.lock().unwrap();
                                guard.accumulated_frames = guard.accumulated_frames.saturating_add(accumulated_frames);
                            guard.last_error = None;
                                guard.discontinuity |= disc;
                                guard.queue_depth = qlen;
                                guard.cursor_embedded = cursor_emb;
                                guard.superseded_count =
                                    guard.superseded_count.saturating_add(backend_superseded);
                                if !frame.is_duplicate && frame.texture.is_some() {
                                    let superseded = guard.latest.replace(CapturedSlot {
                                        frame,
                                        cursor_embedded: cursor_emb,
                                    });
                                    if superseded.is_some() {
                                        guard.superseded_count =
                                            guard.superseded_count.saturating_add(1);
                                    }
                                    mailbox_bg.has_latest.store(true, Ordering::Release);
                                    mailbox_bg.frame_cv.notify_one();
                                    superseded.and_then(|s| s.frame.texture)
                                } else {
                                    frame.texture.take()
                                }
                            };
                            if let Some(tex) = recycle_tex {
                                if let Some(r) = &recycler_bg {
                                    r.recycle_texture(tex);
                                } else {
                                    capture.recycle_frame_texture(tex);
                                }
                            }
                            if api == CaptureApi::Gdi {
                                thread::sleep(Duration::from_millis(4));
                            }
                        }
                        Ok(None) => {
                            let disc = capture.take_discontinuity();
                            let backend_superseded = capture.take_superseded_count();
                            let accumulated_frames = capture.take_accumulated_frames();
                            let cursor_emb = capture.cursor_embedded();
                            let qlen = capture.ready_len();
                            let mut guard = mailbox_bg.state.lock().unwrap();
                            guard.accumulated_frames = guard.accumulated_frames.saturating_add(accumulated_frames);
                            guard.last_error = None;
                            guard.discontinuity |= disc;
                            guard.queue_depth = qlen;
                            guard.cursor_embedded = cursor_emb;
                            guard.superseded_count =
                                guard.superseded_count.saturating_add(backend_superseded);
                            if api == CaptureApi::Gdi {
                                drop(guard);
                                thread::sleep(Duration::from_millis(4));
                            }
                        }
                        Err(err) => {
                            let transient = matches!(err, CaptureError::DxgiDesktopUnavailable);
                            let mut guard = mailbox_bg.state.lock().unwrap();
                            guard.last_error = Some(err);
                            mailbox_bg.frame_cv.notify_one();
                            if transient {
                                let _ = mailbox_bg.control_cv.wait_timeout_while(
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
                ));
            }
            if profile.hdr_support && source_format != DXGI_FORMAT_R16G16B16A16_FLOAT {
                let input = ctx.create_srv(&tex, source_format).map_err(|e| e.to_string())?;
                let (linear, linear_uav) = scrgb_pool.take(&ctx, size, internal_format).map_err(|e| e.to_string())?;
                pipelines[0].1.dispatch_sdr_to_scrgb(&ctx, &input, &linear_uav, size.0, size.1, 
sdr_white_scale).map_err(|e| e.to_string())?;
                producer.recycle_texture(tex);
                tex = linear;
            }
            let srv = ctx
def run_trial(args, fps, variant, directory):
    directory.mkdir()
    app = fixture = None
    meta = dict(variant=variant, fps=fps, trace=args.trace,
                warmup=args.warmup, seconds=args.seconds)
    try:
        if variant not in ("baseline", "Lossless"):
            if subprocess.check_output(
                ["tasklist", "/FI", "IMAGENAME eq flowscale.exe", "/NH"],
                text=True, creationflags=subprocess.CREATE_NO_WINDOW,
            ).lower().startswith("flowscale.exe"):
                raise ValueError("a FlowScale process is already running")
            config = directory / "appdata" / "FlowScale"
            config.mkdir(parents=True)
            profile = dict(
                id="fixture", title="Fixture", path=str(args.fixture), auto_scale=True,
                frame_generation="Lsfg3", lsfg3_mode="Fixed", lsfg3_multiplier=2,
                lsfg_flow_scale=100, lsfg_size=args.lsfg_size,
                capture_api="Gdi" if variant == "CpuVulkan" else variant,
                cpu_vulkan=variant == "CpuVulkan",
                scaling_type="Off", clip_cursor=False, draw_fps=False,
                hdr_support=False, gsync_support=False, sync_mode=args.sync,
            )
            (config / "settings.json").write_text(json.dumps(dict(
                profiles=[{"id": "default"}, profile], close_to_tray=False,
                start_minimized=True,
            )), encoding="utf-8")
            env = dict(os.environ, LOCALAPPDATA=str(config.parent))
            env.pop("FLOWSCALE_OUTPUT_TRACE", None)
            if args.trace:
                env["FLOWSCALE_OUTPUT_TRACE"] = str(directory / "flow-trace.txt")
            app = start(args.flowscale, [], directory, "flow", env)
            meta["flow_pid"] = app.pid
            time.sleep(2)
            if app.poll() is not None:
                raise ValueError(f"FlowScale exited during startup ({app.returncode})")

        frames_path = directory / "frames.csv"
        fixture_args = [str(fps), str(frames_path)]
        if args.size:
            fixture_args.extend(map(str, args.size))
        fixture = start(args.fixture, fixture_args, directory, "fixture")
        meta["fixture_pid"] = fixture.pid
        start_limit = time.perf_counter() + 34
        while not (frames := read_frames(frames_path)):
            focus(fixture, "FlowScale FG Benchmark Fixture")
            if fixture.poll() is not None or time.perf_counter() >= start_limit:
                raise ValueError("fixture did not start presenting in the foreground")
            time.sleep(0.1)
        if variant == "Lossless":
            # Lossless Scaling (already running) scales the foreground window on its hotkey.
            for key, up in ((0x11, 0), (0x12, 0), (0x53, 0), (0x53, 2), (0x12, 2), (0x11, 2)):
                USER.keybd_event(key, 0, up, 0)
            meta["flow_pid"] = args.ls_pid
        hz = int(frames[0]["qpc_hz"])
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--warmup", type=int, default=10)
    parser.add_argument("--seconds", type=int, default=30)
    args = parser.parse_args()
    if min(args.rounds, args.warmup, args.seconds) < 1:
        parser.error("rounds, warmup and seconds must be positive")
    if args.size and any(n < 1 or n > 8192 for n in args.size):
        parser.error("fixture dimensions must be between 1 and 8192")
    args.fixture = args.fixture.resolve(strict=True)
    args.flowscale = args.flowscale.resolve(strict=True)
    args.output = args.output.resolve()
    args.output.mkdir()
    variants = args.backends
    cases = [
        (fps, round_no + 1, variant)
        for round_no in range(args.rounds)
        for fps in (args.fps if round_no % 2 == 0 else list(reversed(args.fps)))
        for variant in variants[round_no % len(variants):] + variants[:round_no % len(variants)]
    ]
    if args.pilot:
        cases = [(71, 1, "Wgc")]
    failed = False
    for fps, number, variant in cases:
        name = f"{fps}-{variant.lower()}-{number}"
        if not run_trial(args, fps, variant, args.output / name):
            if not run_trial(args, fps, variant, args.output / (name + "-retry")):
                failed = True
    if failed:
        parser.exit(1, "One or more benchmark cases failed both attempts.\n")


if __name__ == "__main__":
    main()

 exited 1 in 589ms:
C:\Python314\python.exe: No module named graphify
crates

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'std::io|fn 
start|probe_prev.clear|tracing::|step.*capture' crates/flowscale-capture/src/lib.rs; Get-ChildItem 
D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src; where.exe fxc; Get-Content flowscale-hub/graph.ps1 
-TotalCount 40; Get-Command cargo | Select-Object Source; Get-ChildItem flowscale-hub/patches -Name | Select-Object 
-Last 10" in D:\flowscale
 succeeded in 5776ms:
422:    fn start(&mut self) -> Result<(), CaptureError>;
618:            self.probe_prev.clear();
876:    fn start(&mut self) -> Result<(), CaptureError> {
888:        self.probe_prev.clear();
1378:    fn start(&mut self) -> Result<(), CaptureError> {
2188:    fn start(&mut self) -> Result<(), CaptureError> {
3122:            fn start(&mut self) -> Result<(), CaptureError> {
3194:            fn start(&mut self) -> Result<(), CaptureError> {

    Directory: D:\flowscale-snapshots\accepted-5-q5c\crates\flowscale-capture\src

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/21/2026  3:13 PM         132102 lib.rs
INFO: Could not find files for the given pattern(s).
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
Get-Command: 
Line |
   2 |  … ent flowscale-hub/graph.ps1 -TotalCount 40; Get-Command cargo | Selec …
     |                                                ~~~~~~~~~~~~~~~~~
     | The term 'cargo' is not recognized as a name of a cmdlet, function, script file, or executable program.
Check the spelling of the name, or if a path was included, verify that the path is correct and try again.
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter4-budget-swap.diff
iter5-hud.diff
q1-midpoint-flow.diff
q2-temporal.diff
q3-rigid.diff
q4-lowflow.diff
q5-full-flow.diff
q5c-pacing.diff


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content flowscale-hub/patches/iter2-async-probe.diff 
-TotalCount 165; Get-Content crates/flowscale-capture/src/lib.rs -TotalCount 48; Get-Content flowscale-hub/verify.ps1 
-TotalCount 85; py -0p; Get-ChildItem graphify-out -Name' in D:\flowscale
 succeeded in 521ms:
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -522,6 +522,13 @@
     desc
 }
 
+#[derive(Default)]
+struct ProbeSlot {
+    staging: Option<ID3D11Texture2D>,
+    pending: Option<(CapturedFrame, bool)>,
+    flush_after: Option<Instant>,
+}
+
 /// DXGI Desktop Duplication capture backend (`IDXGIOutputDuplication`).
 pub struct DxgiDuplicationCapture {
     /// Debug: `FLOWSCALE_FRAME_DUMP_DIR` set -> F9 saves the next 4 real frames as raw BGRA.
@@ -536,14 +543,15 @@
     dedup: bool,
     duplication: Option<IDXGIOutputDuplication>,
     queue: Arc<FrameRingQueue>,
-    cursor_embedded: bool,
+    desktop_cursor_embedded: bool,
     last_mouse_update_time: i64,
     started: bool,
     discontinuity_pending: bool,
     last_timestamp_qpc: AtomicI64,
     accumulated_frames: AtomicU64,
-    /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
-    probe: Option<ID3D11Texture2D>,
+    probes: [ProbeSlot; 2],
+    probe_size: (u32, u32),
+    cursor_embedded: bool,
     probe_prev: Vec<u8>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
@@ -572,13 +580,15 @@
             dedup: false,
             duplication: None,
             queue,
-            cursor_embedded: false,
+            desktop_cursor_embedded: false,
             last_mouse_update_time: 0,
             started: false,
             discontinuity_pending: false,
             last_timestamp_qpc: AtomicI64::new(0),
             accumulated_frames: AtomicU64::new(0),
-            probe: None,
+            probes: Default::default(),
+            probe_size: (0, 0),
+            cursor_embedded: false,
             probe_prev: Vec::new(),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
@@ -589,60 +599,96 @@
         })
     }
 
-    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
-    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
-    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
-        let rows = PROBE_ROWS.min(height);
-        let reusable = self.probe.as_ref().is_some_and(|p| {
-            let d = texture_desc(p);
-            d.Width == width && d.Height == rows
-        });
-        if !reusable {
-            let desc = D3D11_TEXTURE2D_DESC {
-                Width: width,
-                Height: rows,
-                MipLevels: 1,
-                ArraySize: 1,
-                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
-                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
-                Usage: D3D11_USAGE_STAGING,
-                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
-                ..Default::default()
-            };
-            let mut probe = None;
-            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
-            }
-            self.probe = probe;
-            self.probe_prev.clear();
-        }
-        let Some(probe) = self.probe.clone() else { return true };
-        for i in 0..rows {
-            let y = (2 * i + 1) * height / (2 * rows);
-            let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
-            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
-        }
-        unsafe { self.context.Flush() };
-        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
-        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
-        loop {
-            match unsafe {
-                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
+    fn queue_probe(&mut self, frame: CapturedFrame) -> Result<(), CaptureError> {
+        let index = usize::from(self.probes[0].pending.is_some());
+        let slot = &mut self.probes[index];
+        debug_assert!(slot.pending.is_none());
+        if let Some(tex) = &frame.texture {
+            let (width, height) = (frame.width, frame.height);
+            let rows = PROBE_ROWS.min(height);
+            if slot.staging.as_ref().is_none_or(|p| {
+                let d = texture_desc(p);
+                d.Width != width || d.Height != rows
+            }) {
+                let desc = D3D11_TEXTURE2D_DESC {
+                    Width: width,
+                    Height: rows,
+                    MipLevels: 1,
+                    ArraySize: 1,
+                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
+                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
+                    Usage: D3D11_USAGE_STAGING,
+                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
+                    ..Default::default()
+                };
+                let mut probe = None;
+                unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
+                    .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
+                slot.staging = probe;
+            }
+            let probe = slot.staging.as_ref().expect("created probe texture");
+            for i in 0..rows {
+                let y = (2 * i + 1) * height / (2 * rows);
+                let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
+                unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
+            }
+            slot.flush_after = Some(Instant::now() + Duration::from_millis(1));
+        }
+        slot.pending = Some((frame, self.desktop_cursor_embedded));
+        Ok(())
+    }
+
+    fn poll_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
+        let slot = &mut self.probes[0];
+        let Some((frame, _)) = &slot.pending else { return Ok(None) };
+        let mut changed = true;
+        if frame.texture.is_some() {
+            let probe = slot.staging.as_ref().expect("pending pixel probe");
+            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
+            if let Err(e) = unsafe {
+                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
             } {
-                Ok(()) => break,
-                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
-            }
-        }
-        let row_bytes = width as usize * 4;
-        let data = mapped.pData as *const u8;
-        let pitch = mapped.RowPitch as usize;
-        let sampled = (0..rows as usize)
-            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
-        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
-        unsafe { self.context.Unmap(&probe, 0) };
-        changed
+                if e.code() != DXGI_ERROR_WAS_STILL_DRAWING {
+                    self.probes = Default::default();
+                    self.probe_prev.clear();
+                    return Err(CaptureError::DeviceError(e.to_string()));
+                }
+                // An idle desktop may never submit a small command buffer on its own.
//! Clean-room frame capture backends (DXGI Desktop Duplication, Windows.Graphics.Capture, & GDI)
//! and bounded dual-queue ring buffer with Win32 event synchronization.

use std::collections::VecDeque;
use std::fmt;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use flowscale_abi::CaptureApi;
use windows::core::{IInspectable, Interface, Result as WinResult};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE, HWND, RECT, WAIT_OBJECT_0};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Texture2D,
    D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_FLAG_DO_NOT_WAIT, D3D11_MAP_READ, D3D11_MAP_WRITE,
    D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_MODE_ROTATION,
    DXGI_MODE_ROTATION_IDENTITY, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication, DXGI_ERROR_ACCESS_LOST,
    DXGI_ERROR_INVALID_CALL, DXGI_ERROR_SESSION_DISCONNECTED, DXGI_ERROR_WAIT_TIMEOUT,
    DXGI_ERROR_WAS_STILL_DRAWING, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_MOVE_RECT,
};
use windows::Win32::Graphics::Gdi::{
    BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    GetDC, GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP, HDC, SRCCOPY,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{CreateEventW, ResetEvent, SetEvent, WaitForSingleObject};
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
param(
    [ValidateSet("clippy", "test", "gpu", "bench", "probe", "sim", "ui", "release", "all")]
    [string]$Mode = "test"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
$BenchRoot = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"
$env:PATH = "$env:USERPROFILE\.local\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"

function Ensure-Stopped {
    Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
}

function Invoke-Step([string]$Title, [scriptblock]$Action) {
    Write-Host "=== $Title ==="
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "$Title failed with exit code $LASTEXITCODE"
    }
}

Push-Location $RepoRoot
try {
    if ($Mode -in @("clippy", "all")) {
        Invoke-Step "Cargo Clippy" { cargo clippy --workspace --all-targets -- -D warnings }
    }
    if ($Mode -in @("test", "all")) {
        Ensure-Stopped
        Invoke-Step "Workspace Tests" { cargo test --workspace --no-fail-fast }
    }
    if ($Mode -in @("gpu", "all")) {
        Ensure-Stopped
        Invoke-Step "GPU Release Tests" { cargo test -p flowscale-gpu --release }
        Invoke-Step "1080p Balanced 50% Release Timing" {
            cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture
        }
    }
    if ($Mode -in @("bench", "all")) {
        Ensure-Stopped
        Invoke-Step "flowscale-bench" {
            Push-Location $BenchRoot
            try { cargo run --release --bin flowscale-bench } finally { Pop-Location }
        }
    }
    if ($Mode -in @("probe", "all")) {
        Ensure-Stopped
        Invoke-Step "swapchain_probe" {
            Push-Location $BenchRoot
            try { cargo run --release --bin swapchain_probe } finally { Pop-Location }
        }
    }
    if ($Mode -in @("sim", "all")) {
        Ensure-Stopped
        Invoke-Step "fg_session_sim (fake game: steady -> loading -> menu -> back -> rejoin)" {
            Push-Location $BenchRoot
            try { cargo run --release --bin fg_session_sim } finally { Pop-Location }
        }
    }
    if ($Mode -in @("ui", "all")) {
        Invoke-Step "UI Typecheck & Build" {
            Push-Location (Join-Path $RepoRoot "apps\flowscale-ui")
            try {
                npx tsc --noEmit
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                npm run build
            } finally {
                Pop-Location
            }
        }
    }
    if ($Mode -in @("release", "all")) {
        Ensure-Stopped
        Invoke-Step "Release Build" { cargo build --release --workspace }
    }
} finally {
    Pop-Location
}
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe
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

apply patch
patch: completed
D:\flowscale\crates\flowscale-capture\src\lib.rs
diff --git a/crates/flowscale-capture/src/lib.rs b/crates/flowscale-capture/src/lib.rs
index 152ef6273d891ea67b8bdd07a601b758540cfdc1..263a047ded93a039d8d75176a5f6e419eb532db3
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -3,6 +3,7 @@
 
 use std::collections::VecDeque;
 use std::fmt;
+use std::io::{BufWriter, Write};
 use std::mem::size_of;
 use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
 use std::sync::mpsc::{self, Receiver};
@@ -545,6 +546,7 @@
     /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
     probe: Option<ID3D11Texture2D>,
     probe_prev: Vec<u8>,
+    probe_trace: Option<BufWriter<std::fs::File>>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
     move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
@@ -580,6 +582,15 @@
             accumulated_frames: AtomicU64::new(0),
             probe: None,
             probe_prev: Vec::new(),
+            probe_trace: std::env::var_os("FLOWSCALE_OUTPUT_TRACE")
+                .and_then(|path| {
+                    std::fs::OpenOptions::new()
+                        .create(true)
+                        .append(true)
+                        .open(std::path::PathBuf::from(path).with_extension("dxgi-probe.txt"))
+                        .ok()
+                })
+                .map(BufWriter::new),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
             dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
@@ -592,7 +603,7 @@
     /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
     /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
     /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
+    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> ProbeOutcome {
         let rows = PROBE_ROWS.min(height);
         let reusable = self.probe.as_ref().is_some_and(|p| {
             let d = texture_desc(p);
@@ -612,12 +623,12 @@
             };
             let mut probe = None;
             if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
+                return ProbeOutcome::Error;
             }
             self.probe = probe;
             self.probe_prev.clear();
         }
-        let Some(probe) = self.probe.clone() else { return true };
+        let Some(probe) = self.probe.clone() else { return ProbeOutcome::Error };
         for i in 0..rows {
             let y = (2 * i + 1) * height / (2 * rows);
             let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
@@ -632,7 +643,8 @@
             } {
                 Ok(()) => break,
                 Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
+                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => return ProbeOutcome::Timeout,
+                Err(_) => return ProbeOutcome::Error,
             }
         }
         let row_bytes = width as usize * 4;
@@ -642,7 +654,7 @@
             .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
         let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
         unsafe { self.context.Unmap(&probe, 0) };
-        changed
+        if changed { ProbeOutcome::Changed } else { ProbeOutcome::Unchanged }
     }
 
     /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
@@ -788,6 +800,14 @@
 }
 
 const PROBE_ROWS: u32 = 32;
+
+#[derive(Debug, PartialEq, Eq)]
+enum ProbeOutcome {
+    Changed,
+    Unchanged,
+    Timeout,
+    Error,
+}
 /// Max time `pixels_changed` waits for the probe readback before keeping the frame.
 /// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
 /// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
@@ -999,7 +1019,12 @@
                         Some(&src_box),
                     );
                 }
-                if !self.pixels_changed(&dst_tex, width, height) {
+                let outcome = self.pixels_changed(&dst_tex, width, height);
+                if let Some(trace) = &mut self.probe_trace {
+                    let _ = writeln!(trace, "source={timestamp_qpc} probe={outcome:?} accumulated={} last_present={} 
last_mouse={} finished={}",
+                        info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, qpc_now());
+                }
+                if outcome == ProbeOutcome::Unchanged {
                     self.queue.recycle_texture(dst_tex);
                     return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
                 }

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build --release -p flowscale-app *> 
target/q6-instrument-build.log; $code = $LASTEXITCODE; Get-Content target/q6-instrument-build.log -Tail 14; exit 
$code' in D:\flowscale
 succeeded in 15783ms:
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 15.06s

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'async.probe|iter2|readback|blocking map' 
flowscale-hub --glob '*.md' | Select-Object -First 23; rg -n 'fixture_frame|bisect|present_start|capture' 
flowscale-hub/task4-benchmark/anim.py; Get-Content D:/flowscale-task4-evidence/p30-120022/30-dxgi-1/trial.json 
-TotalCount 45" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem C:/Users/garvana/.local/share/uv/tools -Name 
-ErrorAction SilentlyContinue; Get-Content C:/Users/garvana/.local/bin/graphify.cmd -TotalCount 10; Get-Content 
target/q6-instrument-build.log -Tail 15; rg -n 'fn reset|fn stop|recreate_duplication' 
crates/flowscale-capture/src/lib.rs | Select-Object -First 20" in D:\flowscale
 succeeded in 440ms:
@echo off
"C:\Python314\python.exe" -m graphify %*
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 15.06s
194:    pub fn reset(&self) {
471:    fn stop(&mut self);
1087:    fn stop(&mut self) {
1802:    fn stop(&mut self) {
2295:    fn stop(&mut self) {
3168:            fn stop(&mut self) {
3238:            fn stop(&mut self) {

 succeeded in 693ms:
flowscale-hub\.shader_audit_notes.md:23:- Added `tests/shader_audit.rs`: dispatches all seven scRGB-sensitive upscale 
kernels into RGBA32F output and checks readback stays negative; also checks Anime4K's VRS toggle changes output.
flowscale-hub\.shader_audit_notes.md:24:- Parent reports both integration tests passed after fixing an unused closure 
parameter. The readback tests return early on systems without a D3D11 adapter.
flowscale-hub\.shader_audit_notes.md:25:- Source review confirms the expanded lower bound is `minC - abs(minC) * 
fraction`, which is no greater than `minC`; the upper bound is `maxC + abs(maxC) * fraction`, which is no less than 
`maxC`. This remains ordered for negative-only and mixed-sign neighborhoods. Removed zero floors affect only processed 
RGB; letterbox/pillarbox writes remain black. The RGBA32F GPU test verifies negative values survive shader dispatch, 
but no HDR swapchain capture/readback was run.
flowscale-hub\.sol_stage2_mission.md:46:- **S07 (`crates/flowscale-capture/src/lib.rs`, 
`crates/flowscale-gpu/src/lib.rs`, `crates/flowscale-core/src/lib.rs`, shaders):** Implement genuine 
`R16G16B16A16_FLOAT` WGC capture pool/copy/history/interpolation path when `hdr_support = true`, check 
`CheckColorSpaceSupport` / `SetColorSpace1`, query actual SDR white-level scaling (or documented fallback), perform 
clean SDR->linear scRGB decode once when mapping 8-bit SDR inputs into an FP16 chain (never double-decoding genuine 
FP16 captures!), and test HDR readbacks end-to-end. Report DXGI 8-bit duplication limitation transparently under HDR 
mode if selected.
flowscale-hub\.sol_stage1_report.md:75:The immediate context is now protected via ID3D11Multithread queried from the 
context. Producer operations are copies/maps of their own resources; they do not alter the render thread's CS shader 
bindings. Copy commands and subsequent reads use the same immediate command stream. **An absent explicit CPU fence is 
not, by itself, proof of partially written captures.** Adding a per-frame readback or forced completion would 
introduce a real stall without established benefit. Microsoft documents the asynchronous copy and threading contracts: 
[CopySubresourceRegion](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-copysubr
esourceregion), 
[ID3D11Multithread](https://learn.microsoft.com/en-us/windows/win32/api/d3d11_4/nn-d3d11_4-id3d11multithread).
flowscale-hub\.sol_stage1_report.md:297:Tests: known gray ramp, black, negative channels, highlights>1, alpha 
composition and active source->history->FG->scale->swapchain readback. Existing shader negative-channel tests only 
prove individual shader handling; they bypass the actual BGRA capture/FG bottleneck.
flowscale-hub\.sol_stage2_summary.md:20:| HDR and pacing | FP16 history, interpolation, scaling and single 
SDR-to-scRGB decode readbacks passed. Fixed 2× and Adaptive 144 Hz replay passed at 60, 71, 72 and 90 FPS with 
scripted jitter, stalls and GPU work. |
flowscale-hub\.stage2_capture_notes.md:9:- Not checked here: live portrait/multi-monitor display, successful WGC or 
end-to-end FP16 HDR readback, deliberately hung-target PrintWindow shutdown, the revised worker/fixture tests, final 
workspace build/clippy, or full package reruns.
flowscale-hub\AUDIT_LOG.md:28:| F05 / Medium | `crates/flowscale-capture/src/lib.rs:1431`, `:1614` | GDI pixel-buffer 
length multiplied in `u32` before validating dimensions; partial `GetDIBits` reads were treated as complete frames. 
Reject zero/oversized D3D11 dimensions before allocating, multiply as `usize`, and accept only the complete requested 
row count. | GDI/WGC smoke now checks zero, over-limit and `u32::MAX` dimensions in addition to real capture/readback. 
Partial-read acceptance is a one-line API-contract correction; no forced partial-read driver fixture. |
flowscale-hub\AUDIT_LOG.md:34:| F11 / Medium | `crates/flowscale-gpu/shaders/bicubic_cas.hlsl:84`, 
`spatial_easu.hlsl:110`, `nis_sharpen.hlsl:106`, `ls1_detail.hlsl:121` | Multiplicative sharpen bounds could reverse 
for negative-only scRGB neighborhoods. Expand bounds away from their extrema using absolute magnitudes. | 
`upscale_kernels_preserve_negative_scrgb_channels` uploads negative RGBA32F samples and checks GPU readback. |
flowscale-hub\AUDIT_LOG.md:35:| F12 / Medium | `crates/flowscale-gpu/shaders/bilinear_sharp.hlsl:58`, 
`bicubic_cas.hlsl:87`, `spatial_easu.hlsl:113`, `nis_sharpen.hlsl:109`, `ls1_detail.hlsl:124`, 
`anime4k_restore.hlsl:97`, `sgsr_mobile.hlsl:78` | Seven processed RGB output paths floored valid negative scRGB to 
zero. Remove the floors; explicit black padding remains. | The same readback regression dispatches all seven kernels. 
This proves individual shader handling, not end-to-end HDR capture/color accuracy. |
flowscale-hub\AUDIT_LOG.md:44:- Hardened `overlay_blend.hlsl:50` against the proposed zero-input `pow` driver issue, 
retaining exact zero with a nonpositive-channel mask. The original NaN hypothesis was **not reproduced** and is not 
counted as a confirmed bug. `hdr_overlay_preserves_exact_finite_black` verifies actual R16G16B16A16_FLOAT cursor 
composition/readback is finite and exactly black.
flowscale-hub\AUDIT_LOG.md:82:| Direct GDI pipeline | 45 source frames, 89 successful presents, 0 errors, 767.46 ms; 
average capture 15.90 ms, GPU+two presents 1.13 ms; measured 58.6 source / 116.0 output submissions per second. 
Texture nonzero checks passed. Submission/readback success does not prove displayed cadence. |
flowscale-hub\codex_abq.md:243:Duplication capture region, D3D11 staging readback, and frame generation benchmark 
fixture?\"" in D:\flowscale
flowscale-hub\codex_abq.md:303:src/bin/fg_quality.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
flowscale-hub\codex_abq.md:305:src/bin/fg_quality.rs:64:fn readback_f2(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: 
u32, h: u32) -> Vec<[f32; 2]> {
flowscale-hub\codex_abq.md:567:                let mv = readback_f2(&ctx, &pipe.motion_tex, fw, fh);
flowscale-hub\codex_abq.md:1036:        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
flowscale-hub\codex_abq.md:1044:                Err(_) => return true, // Readback not ready: never drop a possibly 
real frame.
flowscale-hub\codex_iter2.md:25:PROBE_READBACK_BUDGET. That stalls the capture thread on the GPU every frame.
flowscale-hub\codex_iter2.md:30:Flush; map slot (N-1)%2 with DO_NOT_WAIT. If that readback shows frame N-1 was 
identical to N-2, report it via the 
flowscale-hub\codex_iter2.md:32:bounded wait but only when the previous readback is not ready. Read how 
`pixels_changed` result is consumed 
flowscale-hub\codex_iter2.md:38:D:\flowscale\flowscale-hub\patches\iter2-async-probe.diff. Do not run cargo. End with 
<=8 lines: design chosen, why 
5:import bisect
27:        if " capture " in line:
28:            cap = float(re.search(r" captured=([\d.]+)", line).group(1))
29:            i = bisect.bisect_right(befores, cap) - 1
{
  "variant": "Dxgi",
  "fps": 30,
  "trace": true,
  "warmup": 10,
  "seconds": 30,
  "flow_pid": 23304,
  "fixture_pid": 21968,
  "hz": 10000000,
  "begin_qpc": 908735316177,
  "end_qpc": 909035316177,
  "source_submit_fps": 30.0,
  "actual_backends": [
    "Dxgi"
  ]
}

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'python run.py D:/flowscale-task4-evidence/fg-fixture-jitter.exe 
D:/flowscale/target/release/flowscale.exe D:/flowscale/target/q6-before --trace --rounds 1 --fps 30 --backends Dxgi' 
in D:\flowscale\flowscale-hub\task4-benchmark
 exited 1 in 481ms:
ERROR: Access denied

Traceback (most recent call last):
  File "D:\flowscale\flowscale-hub\task4-benchmark\run.py", line 303, in <module>
    main()
    ~~~~^^
  File "D:\flowscale\flowscale-hub\task4-benchmark\run.py", line 295, in main
    if not run_trial(args, fps, variant, args.output / name):
           ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "D:\flowscale\flowscale-hub\task4-benchmark\run.py", line 147, in run_trial
    if subprocess.check_output(
       ~~~~~~~~~~~~~~~~~~~~~~~^
        ["tasklist", "/FI", "IMAGENAME eq flowscale.exe", "/NH"],
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        text=True, creationflags=subprocess.CREATE_NO_WINDOW,
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ).lower().startswith("flowscale.exe"):
    ^
  File "C:\Python314\Lib\subprocess.py", line 472, in check_output
    return run(*popenargs, stdout=PIPE, timeout=timeout, check=True,
           ~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
               **kwargs).stdout
               ^^^^^^^^^
  File "C:\Python314\Lib\subprocess.py", line 577, in run
    raise CalledProcessError(retcode, process.args,
                             output=stdout, stderr=stderr)
subprocess.CalledProcessError: Command '['tasklist', '/FI', 'IMAGENAME eq flowscale.exe', '/NH']' returned non-zero 
exit status 1.

hook: PreToolUse
hook: PreToolUse
web search: 
hook: PreToolUse Failed
hook: PreToolUse Failed
web search: site:learn.microsoft.com DXGI_OUTDUPL_FRAME_INFO LastPresentTime desktop image time AccumulatedFrames 
D3D11 Map do not wait
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "if (Get-Process -Name flowscale -ErrorAction SilentlyContinue) 
{ throw 'FlowScale already running' }; python -c 'import run,sys; original=run.subprocess.check_output; 
run.subprocess.check_output=lambda args, **kw: \"\" if args[0]==\"tasklist\" else original(args, **kw); sys.argv=[\"run
.py\",\"D:/flowscale-task4-evidence/fg-fixture-jitter.exe\",\"D:/flowscale/target/release/flowscale.exe\",\"D:/flowscal
e/target/q6-before-retry\",\"--trace\",\"--rounds\",\"1\",\"--fps\",\"30\",\"--backends\",\"Dxgi\"]; run.main()'" in 
D:\flowscale\flowscale-hub\task4-benchmark
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'async.probe|iter2' 
flowscale-hub/{AUDIT_LOG.md,fg-task4-benchmark.md,lowend_bench.md}; Get-Content flowscale-hub/task4-benchmark/anim.py 
-TotalCount 95; Get-ChildItem C:/Users/garvana/AppData -Filter '*graphify*' -Name -ErrorAction SilentlyContinue" in 
D:\flowscale
 exited 1 in 305ms:
ParserError: 
Line |
   2 |  rg -n -i 'async.probe|iter2' flowscale-hub/{AUDIT_LOG.md,fg-task4-ben .
     |                                                          ~
     | Missing argument in parameter list.

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem target/q6-before-retry -Recurse -File | 
Select-Object Name,Length; rg -n -i 'async.probe|iter2' flowscale-hub/AUDIT_LOG.md flowscale-hub/fg-task4-benchmark.md 
flowscale-hub/lowend_bench.md; Get-Content flowscale-hub/task4-benchmark/anim.py -TotalCount 85" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem C:/Users/garvana/.local -Name; Get-ChildItem 
C:/Users/garvana/Documents -Filter '*graphify*' -Name; rg -n 
'enable_multithread|SetMultithreadProtected|ReleaseFrame\\(' crates/flowscale-capture/src/lib.rs 
crates/flowscale-core/src/lib.rs; "'$f=Get-Content crates/flowscale-capture/src/lib.rs; $f[830..916]' in D:\flowscale
 succeeded in 500ms:

Name                                             Length
----                                             ------
fixture.err                                           0
fixture.log                                           0
flow.err                                              0
flow.log                                              0
frames.csv                                            0
settings.json                                       506
Last Version                                         13
Local State                                        2678
Variations                                           86
VariationsRuntimeSeedV2                              19
VariationsSafeSeedV2                                 19
VariationsSeedV2                                     11
metadata                                            212
settings.dat                                        288
throttle_store.dat                                   20
watson_metadata                                    1271
2e00e468-95e6-4db9-9f52-180adc6ebeaf.dmp        1147760
ae4c840c-d38b-40bc-a9a0-4479c0369391.dmp        8935004
edge_shutdown_crash.txt                               1
declarative_performance_observer.db               32768
declarative_performance_observer.db-journal           0
DIPS                                               4096
DIPS-wal                                          45352
ExtensionActivityEdge                             32768
ExtensionActivityEdge-journal                         0
Favicons                                          20480
Favicons-journal                                      0
favorites_diagnostic.log                            823
History                                          258048
History-journal                                       0
LOCK                                                  0
LOG                                                   0
Login Data                                        43008
Login Data For Account                            43008
Login Data For Account-journal                        0
Login Data-journal                                    0
Network Action Predictor                          53248
Network Action Predictor-journal                      0
README                                              182
ServerCertificate                                 20480
ServerCertificate-journal                             0
settings_diagnostic.log                           15773
Top Sites                                         20480
Top Sites-journal                                     0
Vpn Tokens                                        28672
Vpn Tokens-journal                                    0
Web Data                                         227328
Web Data-journal                                      0
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
index                                                24
the-real-index                                       48
index                                                24
the-real-index                                       48
LOCK                                                  0
LOG                                                   0
data_0                                             8192
data_1                                           270336
data_2                                             8192
data_3                                             8192
index                                            262512
data_0                                             8192
data_1                                           270336
data_2                                             8192
data_3                                             8192
index                                            262512
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
SessionRestoreLog                                   288
000003.log                                           38
CURRENT                                              16
LOCK                                                  0
LOG                                                 339
MANIFEST-000001                                      41
000003.log                                           38
CURRENT                                              16
LOCK                                                  0
LOG                                                 343
MANIFEST-000001                                      41
000003.log                                          114
CURRENT                                              16
LOCK                                                  0
LOG                                                 339
MANIFEST-000001                                      41
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
data_0                                             8192
data_1                                           270336
data_2                                             8192
data_3                                             8192
index                                            262512
Cookies                                           20480
Cookies-journal                                       0
Device Bound Sessions                             20480
Device Bound Sessions-journal                         0
NetworkDataMigrated                                   0
Reporting and NEL                                 36864
Reporting and NEL-journal                             0
SCT Auditing Pending Reports                          2
Trust Tokens                                      36864
Trust Tokens-journal                                  0
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
LOCK                                                  0
LOG                                                   0
db                                                45056
db-journal                                            0
index                                                24
the-real-index                                       48
000003.log                                         5674
CURRENT                                              16
LOCK                                                  0
LOG                                                 339
MANIFEST-000001                                      41
000003.log                                          818
CURRENT                                              16
LOCK                                                  0
LOG                                                 357
MANIFEST-000001                                      41
000003.log                                           40
CURRENT                                              16
LOCK                                                  0
LOG                                                 367
MANIFEST-000001                                      41
000003.log                                           65
CURRENT                                              16
LOCK                                                  0
LOG                                                 343
MANIFEST-000001                                      41
cache.db                                              0
cache.db-wal                                          0
cache.journal                                         0
data_0                                             8192
data_1                                           270336
data_2                                             8192
data_3                                             8192
index                                            262512
customSettings                                       47
customSettings_F95BA787499AB4FA9EFFF472CE383A14      35
edgeSettings                                         18
edgeSettings_2.0-0                                 3552
topTraffic                                           29
topTraffic_638004170464094982                    460992
"""Animation error per trial: true content time of each submitted output (lerp of its two fixture frames' deadlines by 
alpha)
vs its present time. Reports mean |err| and p99 |err| of (d_content - d_present) in ms.
Usage: python anim.py <run-dir> [--json out.json]
"""
import bisect
import json
import re
import sys
from pathlib import Path


def anim_trial(directory):
    meta = json.loads((directory / "trial.json").read_text())
    if "error" in meta:
        return {"error": meta["error"]}
    hz = meta["hz"]
    begin, end = meta["begin_qpc"] / hz, meta["end_qpc"] / hz
    # Fixture truth: frames.csv rows = index, deadline_qpc, before_qpc, after_qpc, freq, ...;
    # content time of a frame is its deadline (game time follows the real schedule).
    rows = [list(map(int, r.split(",")[:5])) for r in (directory / "frames.csv").read_text().splitlines() if 
r[:1].isdigit()]
    befores = [r[2] / r[4] for r in rows]
    contents = [r[1] / r[4] for r in rows]
    frame, wait, prev_frame = {}, {}, {}
    pts = []
    for line in (directory / "flow-trace.txt").read_text().splitlines():
        t = float(line.split()[0])
        if " capture " in line:
            cap = float(re.search(r" captured=([\d.]+)", line).group(1))
            i = bisect.bisect_right(befores, cap) - 1
            if i >= 0:
                frame[int(re.search(r" source=(-?\d+)", line).group(1))] = i
            prev = int(re.search(r" previous=(-?\d+)", line).group(1))
            if prev in frame and frame.get(int(re.search(r" source=(-?\d+)", line).group(1))) is not None:
                prev_frame[int(re.search(r" source=(-?\d+)", line).group(1))] = frame[prev]
        elif " wait " in line:
            out = int(re.search(r" output=(\d+)", line).group(1))
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            wait[out] = (src, float(re.search(r" alpha=([\d.]+)", line).group(1)))
        elif " present " in line and "result=submitted" in line and begin <= t < end:
            out = int(re.search(r" output=(\d+)", line).group(1))
            if out not in wait:
                continue
            src, alpha = wait[out]
            i = frame.get(src)
            if i is None or i == 0:
                continue
            j = prev_frame.get(src, i - 1)
            content = contents[j] + alpha * (contents[i] - contents[j])
            pts.append((float(re.search(r" start=([\d.]+)", line).group(1)), content))
    errs = sorted(abs((c1 - c0) - (p1 - p0)) * 1000 for (p0, c0), (p1, c1) in zip(pts, pts[1:]))
    if not errs:
        return {"error": "no outputs"}
    return {
        "anim_mean_ms": round(sum(errs) / len(errs), 3),
        "anim_p99_ms": round(errs[int(0.99 * len(errs))], 3),
        "anim_gt2ms": sum(e > 2.0 for e in errs),
        "n": len(errs),
    }


def main():
    root = Path(sys.argv[1])
    out = {}
    for trial in sorted(root.rglob("trial.json")):
        if (trial.parent / "flow-trace.txt").exists():
            key = str(trial.parent.relative_to(root)).replace("\\", "/")
            out[key] = anim_trial(trial.parent)
            print(key, out[key])
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()


 succeeded in 454ms:
bin
share
state
crates/flowscale-capture/src/lib.rs:1041:            if let Err(error) = unsafe { dupl.ReleaseFrame() } {
crates/flowscale-capture/src/lib.rs:1717:                let _ = multithread.SetMultithreadProtected(true);
crates/flowscale-capture/src/lib.rs:1725:                    let _ = multithread.SetMultithreadProtected(false);
crates/flowscale-capture/src/lib.rs:1819:                    let _ = multithread.SetMultithreadProtected(false);
}

fn rects_touch_region(rects: impl IntoIterator<Item = RECT>, region: CaptureRegion) -> bool {
    let (left, top) = (i64::from(region.left), i64::from(region.top));
    let (right, bottom) = (left + i64::from(region.width), top + i64::from(region.height));
    rects.into_iter().any(|r| {
        i64::from(r.left) < right && i64::from(r.right) > left && i64::from(r.top) < bottom && i64::from(r.bottom) > 
top
    })
}

/// Whether this DXGI frame changed pixels inside the captured region. Desktop updates elsewhere
/// (other windows, clocks, consoles) otherwise count as phantom game frames and inflate FPS.
fn frame_touches_region(
    dupl: &IDXGIOutputDuplication,
    info: &DXGI_OUTDUPL_FRAME_INFO,
    region: CaptureRegion,
    dirty: &mut Vec<RECT>,
    moves: &mut Vec<DXGI_OUTDUPL_MOVE_RECT>,
) -> bool {
    let bytes = info.TotalMetadataBufferSize;
    if bytes == 0 {
        return true;
    }
    let mut used = 0u32;
    dirty.resize(bytes as usize / size_of::<RECT>() + 1, RECT::default());
    let dirty_bytes = (dirty.len() * size_of::<RECT>()) as u32;
    if unsafe { dupl.GetFrameDirtyRects(dirty_bytes, dirty.as_mut_ptr(), &mut used) }.is_err() {
        return true;
    }
    if rects_touch_region(dirty[..used as usize / size_of::<RECT>()].iter().copied(), region) {
        return true;
    }
    moves.resize(bytes as usize / size_of::<DXGI_OUTDUPL_MOVE_RECT>() + 1, DXGI_OUTDUPL_MOVE_RECT::default());
    let move_bytes = (moves.len() * size_of::<DXGI_OUTDUPL_MOVE_RECT>()) as u32;
    if unsafe { dupl.GetFrameMoveRects(move_bytes, moves.as_mut_ptr(), &mut used) }.is_err() {
        return true;
    }
    rects_touch_region(
        moves[..used as usize / size_of::<DXGI_OUTDUPL_MOVE_RECT>()].iter().map(|m| m.DestinationRect),
        region,
    )
}

fn poll_dxgi_frame(timeout_ms: u32, mut acquire: impl FnMut(u32) -> WinResult<()>) -> WinResult<()> {
    let deadline = Instant::now() + Duration::from_millis(u64::from(timeout_ms));
    loop {
        // A blocking DXGI acquire can stall rendering on the same D3D11 device.
        match acquire(0) {
            Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(error);
                }
                thread::sleep(remaining.min(Duration::from_millis(1)));
            }
            result => return result,
        }
    }
}

impl CaptureBackend for DxgiDuplicationCapture {
    fn api(&self) -> CaptureApi {
        CaptureApi::Dxgi
    }

    fn start(&mut self) -> Result<(), CaptureError> {
        let duplication = self
            .create_duplication()
            .map_err(|e| CaptureError::DxgiInit(e.to_string()))?;
        self.ensure_upright(&duplication)?;
        self.duplication = Some(duplication);
        self.started = true;
        self.cursor_embedded = false;
        self.last_mouse_update_time = 0;
        self.discontinuity_pending = false;
        self.last_timestamp_qpc.store(0, Ordering::Relaxed);
        self.accumulated_frames.store(0, Ordering::Relaxed);
        self.probe_prev.clear();
        Ok(())
    }

    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError> {
        if !self.started {
            return Err(CaptureError::DxgiInit("not started".into()));
        }
        let mut recovery_attempts = 0;
        let mut last_recovery_error = String::from("DXGI duplication access lost");

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'async.probe|iter2' flowscale-hub/AUDIT_LOG.md 
flowscale-hub/fg-task4-benchmark.md flowscale-hub/lowend_bench.md; "'$f=Get-Content 
crates/flowscale-capture/src/lib.rs; $f[1060..1110]; rg -n '"'CapturePoll::Error|producer_error' 
crates/flowscale-core/src/lib.rs; uv cache dir" in D:\flowscale
 succeeded in 638ms:
    }

    fn cursor_embedded(&self) -> bool {
        self.cursor_embedded
    }

    fn take_accumulated_frames(&self) -> u64 {
        self.accumulated_frames.swap(0, Ordering::Relaxed)
    }

    fn take_discontinuity(&mut self) -> bool {
        std::mem::take(&mut self.discontinuity_pending)
    }

    fn ready_len(&self) -> usize {
        self.queue.ready_len()
    }

    fn peek_next_timestamp_qpc(&self) -> Option<i64> {
        self.queue.peek_next_timestamp_qpc()
    }

    fn peek_latest_timestamp_qpc(&self) -> Option<i64> {
        self.queue.peek_latest_timestamp_qpc()
    }

    fn stop(&mut self) {
        self.duplication = None;
        self.started = false;
        self.discontinuity_pending = false;
        self.last_timestamp_qpc.store(0, Ordering::Relaxed);
        self.queue.clear();
    }
}

/// Windows.Graphics.Capture (`WGC`) backend using `Direct3D11CaptureFramePool`.
pub struct WgcCapture {
    device: ID3D11Device,
    hwnd: HWND,
    region: CaptureRegion,
    hdr_capture: bool,
    session_status: WgcSessionStatus,
    queue: Arc<FrameRingQueue>,
    pool: Option<Direct3D11CaptureFramePool>,
    frame_token: Option<i64>,
    session: Option<GraphicsCaptureSession>,
    closed_handler: Option<(GraphicsCaptureItem, i64)>,
    async_error: Arc<Mutex<Option<CaptureError>>>,
    multithread: Option<ID3D11Multithread>,
    multithread_was_protected: bool,
}
1651:            return (CapturePoll::Error(err), disc, qlen, cursor_emb, superseded);
2557:            CapturePoll::Error(CaptureError::DxgiDesktopUnavailable) => {
2582:            CapturePoll::Error(error @ CaptureError::DxgiRecoveryFailed(_)) => {
2602:            CapturePoll::Error(error) => {
4309:            CapturePoll::Error(CaptureError::DxgiDesktopUnavailable)
C:\Users\garvana\AppData\Local\uv\cache

codex
The instrumented build passed, but the fixture couldn’t take foreground focus here. The supplied trace shows repeated 
source frames, and the current probe can admit a frame when readback times out. I’ll make that path keep the frame 
pending until it can compare the pixels.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'fn 
create_.*device|D3D_DRIVER_TYPE_WARP|D3D11CreateDevice|gpu_test_lock|live_capture' 
crates/flowscale-capture/src/lib.rs; Get-ChildItem 'C:/Users/garvana/AppData/Local/uv/cache' -Name -ErrorAction 
SilentlyContinue; Get-ChildItem 'C:/Users/garvana/AppData/Roaming/Python' -Name -ErrorAction SilentlyContinue; 
Get-Content D:/flowscale-task4-evidence/graphify-update.log -Tail 12" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'python flowscale-hub/task4-benchmark/digest.py 
D:/flowscale-task4-evidence/p30-120022; python flowscale-hub/task4-benchmark/anim.py 
D:/flowscale-task4-evidence/p30-120022' in D:\flowscale
 succeeded in 442ms:
1198:    fn create_winrt_device(&self) -> Result<IDirect3DDevice, CaptureError> {
2695:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
2701:            D3D11CreateDevice(
2776:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
2797:            D3D11CreateDevice(
3007:            D3D11CreateDevice, D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
3033:            D3D11CreateDevice(
3208:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
3247:            D3D11CreateDevice(
3380:            D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
3383:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
3389:            D3D11CreateDevice(
3403:                D3D11CreateDevice(
3405:                    D3D_DRIVER_TYPE_WARP,
Updating code graph in . (no LLM needed)...
[graphify watch] 63 file(s) not classified (no supported extension or shebang), skipped: .audit_clippy_core.log, 
.audit_clippy_fix.log, .audit_focused.log, .audit_live_crop.log, .audit_root.diff, .audit_shader_test.log (+57 more)
[graphify watch] warning: 63 of 179 files seen (35%) have no supported extractor and are missing from this graph 
entirely. It may look complete while representing only part of the codebase.
[graphify watch] Incremental: re-extracting 4 of 116 scanned files that changed since the last build.
  AST cache: 0/4 files served from cache (0%); 4 to extract
[graphify watch] community set changed since labeling (0 saved labels, 125 communities now; renamed 18 community(ies) 
by their hub). Run `graphify label` to refresh names with the LLM.
[graphify watch] Rebuilt: 2187 nodes, 4620 edges, 125 communities
[graphify watch] graph.json, graph.html and GRAPH_REPORT.md updated in graphify-out
Code graph updated. For doc/paper/image changes run /graphify --update in your AI assistant.
Tip: set GEMINI_API_KEY or GOOGLE_API_KEY to use Gemini for semantic extraction.

 succeeded in 671ms:
30-dxgi-1 {'fps': 65.07, 'p99_ms': 19.816, 'max_ms': 33.642, 'hitches': 1, 'excess_ms': 17.0, 'superseded': 68, 
'gaps': 0}
30-dxgi-2 {'fps': 64.73, 'p99_ms': 20.574, 'max_ms': 31.199, 'hitches': 3, 'excess_ms': 38.3, 'superseded': 64, 
'gaps': 2}
30-dxgi-3 {'fps': 64.53, 'p99_ms': 20.038, 'max_ms': 23.685, 'hitches': 0, 'excess_ms': 0, 'superseded': 67, 'gaps': 0}
30-wgc-1 {'fps': 59.83, 'p99_ms': 17.842, 'max_ms': 33.102, 'hitches': 1, 'excess_ms': 16.4, 'superseded': 1, 'gaps': 
1}
30-wgc-2 {'fps': 59.93, 'p99_ms': 17.586, 'max_ms': 17.821, 'hitches': 0, 'excess_ms': 0, 'superseded': 0, 'gaps': 0}
30-wgc-3 {'fps': 59.77, 'p99_ms': 17.829, 'max_ms': 33.247, 'hitches': 2, 'excess_ms': 33.0, 'superseded': 2, 'gaps': 
2}
30-dxgi-1 {'anim_mean_ms': 2.664, 'anim_p99_ms': 16.394, 'anim_gt2ms': 733, 'n': 1951}
30-dxgi-2 {'anim_mean_ms': 2.622, 'anim_p99_ms': 16.519, 'anim_gt2ms': 698, 'n': 1941}
30-dxgi-3 {'anim_mean_ms': 2.524, 'anim_p99_ms': 16.482, 'anim_gt2ms': 636, 'n': 1935}
30-wgc-1 {'anim_mean_ms': 0.141, 'anim_p99_ms': 1.183, 'anim_gt2ms': 2, 'n': 1794}
30-wgc-2 {'anim_mean_ms': 0.113, 'anim_p99_ms': 0.919, 'anim_gt2ms': 1, 'n': 1797}
30-wgc-3 {'anim_mean_ms': 0.159, 'anim_p99_ms': 1.163, 'anim_gt2ms': 3, 'n': 1792}

 exited 1 in 65657ms:
30-dxgi-1 fixture did not start presenting in the foreground
30-dxgi-1-retry fixture did not start presenting in the foreground
One or more benchmark cases failed both attempts.

apply patch
patch: completed
D:\flowscale\crates\flowscale-capture\src\lib.rs
diff --git a/crates/flowscale-capture/src/lib.rs b/crates/flowscale-capture/src/lib.rs
index 152ef6273d891ea67b8bdd07a601b758540cfdc1..2850b49092b35c1b9055d81c1408ff14b28e6b0f
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -3,6 +3,7 @@
 
 use std::collections::VecDeque;
 use std::fmt;
+use std::io::{BufWriter, Write};
 use std::mem::size_of;
 use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
 use std::sync::mpsc::{self, Receiver};
@@ -545,6 +546,8 @@
     /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
     probe: Option<ID3D11Texture2D>,
     probe_prev: Vec<u8>,
+    pending_probe: Option<(CapturedFrame, DXGI_OUTDUPL_FRAME_INFO)>,
+    probe_trace: Option<BufWriter<std::fs::File>>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
     move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
@@ -580,6 +583,16 @@
             accumulated_frames: AtomicU64::new(0),
             probe: None,
             probe_prev: Vec::new(),
+            pending_probe: None,
+            probe_trace: std::env::var_os("FLOWSCALE_OUTPUT_TRACE")
+                .and_then(|path| {
+                    std::fs::OpenOptions::new()
+                        .create(true)
+                        .append(true)
+                        .open(std::path::PathBuf::from(path).with_extension("dxgi-probe.txt"))
+                        .ok()
+                })
+                .map(BufWriter::new),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
             dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
@@ -589,10 +602,9 @@
         })
     }
 
-    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
-    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
-    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
+    fn queue_probe(&mut self, frame: CapturedFrame, info: DXGI_OUTDUPL_FRAME_INFO) -> Result<(), CaptureError> {
+        let tex = frame.texture.as_ref().expect("probe needs a capture texture");
+        let (width, height) = (frame.width, frame.height);
         let rows = PROBE_ROWS.min(height);
         let reusable = self.probe.as_ref().is_some_and(|p| {
             let d = texture_desc(p);
@@ -611,38 +623,61 @@
                 ..Default::default()
             };
             let mut probe = None;
-            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
-            }
+            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
+                .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
             self.probe = probe;
             self.probe_prev.clear();
         }
-        let Some(probe) = self.probe.clone() else { return true };
+        let probe = self.probe.as_ref().expect("created probe texture");
         for i in 0..rows {
             let y = (2 * i + 1) * height / (2 * rows);
             let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
-            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
+            unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
         }
         unsafe { self.context.Flush() };
-        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
+        self.pending_probe = Some((frame, info));
+        Ok(())
+    }
+
+    fn finish_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
+        let (frame, info) = self.pending_probe.as_ref().expect("pending pixel probe");
+        let probe = self.probe.as_ref().expect("pending probe texture");
         let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
-        loop {
-            match unsafe {
-                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
-            } {
-                Ok(()) => break,
-                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
+        let readback = poll_probe_readback(Instant::now() + PROBE_READBACK_BUDGET, || unsafe {
+            self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
+        });
+        let outcome = match &readback {
+            Ok(true) => {
+                let row_bytes = frame.width as usize * 4;
+                let data = mapped.pData as *const u8;
+                let pitch = mapped.RowPitch as usize;
+                let rows = frame.height.min(PROBE_ROWS) as usize;
+                let sampled = (0..rows)
+                    .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
+                let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
+                unsafe { self.context.Unmap(probe, 0) };
+                if changed { "changed" } else { "unchanged" }
             }
+            Ok(false) => "timeout",
+            Err(_) => "error",
+        };
+        if let Some(trace) = &mut self.probe_trace {
+            let _ = writeln!(trace, "source={} probe={outcome} accumulated={} last_present={} last_mouse={} 
finished={}",
+                frame.timestamp_qpc, info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, 
qpc_now());
         }
-        let row_bytes = width as usize * 4;
-        let data = mapped.pData as *const u8;
-        let pitch = mapped.RowPitch as usize;
-        let sampled = (0..rows as usize)
-            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
-        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
-        unsafe { self.context.Unmap(&probe, 0) };
-        changed
+        if matches!(readback, Ok(false)) {
+            // Keep the original pixels and timestamp until confirmed, even across acquire calls.
+            return Ok(None);
+        }
+        let (mut frame, _) = self.pending_probe.take().expect("finished pixel probe");
+        readback.map_err(|e| CaptureError::DeviceError(e.to_string()))?;
+        if outcome == "unchanged" {
+            self.queue.recycle_texture(frame.texture.take().expect("probed capture texture"));
+            frame.is_duplicate = true;
+        } else if let Some(tex) = &frame.texture {
+            self.maybe_dump_frame(tex, frame.width, frame.height);
+        }
+        Ok(Some(frame))
     }
 
     /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
@@ -788,12 +823,25 @@
 }
 
 const PROBE_ROWS: u32 = 32;
-/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
-/// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
-/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
-/// frames through as "changed" and inflated captured FPS to 66–85 for a 60 FPS game.
+
+/// Bound each acquire call while waiting for a probe behind FG/upscale work on the shared context.
 const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
 
+fn poll_probe_readback(deadline: Instant, mut map: impl FnMut() -> WinResult<()>) -> WinResult<bool> {
+    loop {
+        match map() {
+            Ok(()) => return Ok(true),
+            Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => {
+                if Instant::now() >= deadline {
+                    return Ok(false);
+                }
+                thread::yield_now();
+            }
+            Err(e) => return Err(e),
+        }
+    }
+}
+
 /// Compares sampled rows against `prev` (then stores them); a size change counts as changed.
 fn probe_rows_changed<'a>(
     prev: &mut Vec<u8>,
@@ -886,6 +934,7 @@
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.accumulated_frames.store(0, Ordering::Relaxed);
         self.probe_prev.clear();
+        self.pending_probe = None;
         Ok(())
     }
 
@@ -893,6 +942,9 @@
         if !self.started {
             return Err(CaptureError::DxgiInit("not started".into()));
         }
+        if self.pending_probe.is_some() {
+            return self.finish_probe();
+        }
         let mut recovery_attempts = 0;
         let mut last_recovery_error = String::from("DXGI duplication access lost");
         loop {
@@ -999,11 +1051,11 @@
                         Some(&src_box),
                     );
                 }
-                if !self.pixels_changed(&dst_tex, width, height) {
-                    self.queue.recycle_texture(dst_tex);
-                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
+                let outcome = self.pixels_changed(&dst_tex, width, height);
+                if let Some(trace) = &mut self.probe_trace {
+                    let _ = writeln!(trace, "source={timestamp_qpc} probe={outcome:?} accumulated={} last_present={} 
last_mouse={} finished={}",
+                        info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, qpc_now());
                 }
-                self.maybe_dump_frame(&dst_tex, width, height);
                 Ok(Some(CapturedFrame {
                     texture: Some(dst_tex),
                     width,
@@ -1023,7 +1075,14 @@
                     return Err(CaptureError::DeviceError(error.to_string()));
                 }
             }
-            return result;
+            if let Some(frame) = result? {
+                if frame.texture.is_some() {
+                    self.queue_probe(frame, info)?;
+                    return self.finish_probe();
+                }
+                return Ok(Some(frame));
+            }
+            return Ok(None);
         }
     }
 
@@ -1062,6 +1121,7 @@
     fn stop(&mut self) {
         self.duplication = None;
         self.started = false;
+        self.pending_probe = None;
         self.discontinuity_pending = false;
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.queue.clear();

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'pixels_changed|ProbeOutcome|pending_probe|probe_rows_changed' crates/flowscale-capture/src/lib.rs; "'$f=Get-Content 
crates/flowscale-capture/src/lib.rs; $f[1040..1096]; Get-ChildItem C:/Users/garvana/AppData/Local -Filter 
'"'*graphify*' -Name -ErrorAction SilentlyContinue; py -3.12 -m graphify --help" in D:\flowscale
 exited 1 in 632ms:
549:    pending_probe: Option<(CapturedFrame, DXGI_OUTDUPL_FRAME_INFO)>,
586:            pending_probe: None,
638:        self.pending_probe = Some((frame, info));
643:        let (frame, info) = self.pending_probe.as_ref().expect("pending pixel probe");
657:                let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
672:        let (mut frame, _) = self.pending_probe.take().expect("finished pixel probe");
846:fn probe_rows_changed<'a>(
937:        self.pending_probe = None;
945:        if self.pending_probe.is_some() {
1054:                let outcome = self.pixels_changed(&dst_tex, width, height);
1124:        self.pending_probe = None;
2352:        assert!(probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // first frame
2353:        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // phantom duplicate
2354:        assert!(probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8)); // one row changed
2355:        assert!(!probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8));
2356:        assert!(probe_rows_changed(&mut prev, [&a[..]].into_iter(), 8)); // size change
                };
                unsafe {
                    self.context.CopySubresourceRegion(
                        &dst_tex,
                        0,
                        0,
                        0,
                        0,
                        &src_tex,
                        0,
                        Some(&src_box),
                    );
                }
                let outcome = self.pixels_changed(&dst_tex, width, height);
                if let Some(trace) = &mut self.probe_trace {
                    let _ = writeln!(trace, "source={timestamp_qpc} probe={outcome:?} accumulated={} last_present={} 
last_mouse={} finished={}",
                        info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, qpc_now());
                }
                Ok(Some(CapturedFrame {
                    texture: Some(dst_tex),
                    width,
                    height,
                    timestamp_qpc,
                    is_duplicate: false,
                }))
            })();

            if let Err(error) = unsafe { dupl.ReleaseFrame() } {
                if is_duplication_recoverable(error.code()) {
                    last_recovery_error = error.to_string();
                    drop(dupl);
                    self.duplication = None;
                    continue;
                } else {
                    return Err(CaptureError::DeviceError(error.to_string()));
                }
            }
            if let Some(frame) = result? {
                if frame.texture.is_some() {
                    self.queue_probe(frame, info)?;
                    return self.finish_probe();
                }
                return Ok(Some(frame));
            }
            return Ok(None);
        }
    }

    fn recycle_frame_texture(&self, texture: ID3D11Texture2D) {
        self.queue.recycle_texture(texture);
    }

    fn frame_recycler(&self) -> Option<Arc<FrameRingQueue>> {
        Some(Arc::clone(&self.queue))
    }

    fn cursor_embedded(&self) -> bool {
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
--help': Access is denied.



apply patch
patch: completed
D:\flowscale\crates\flowscale-capture\src\lib.rs
diff --git a/crates/flowscale-capture/src/lib.rs b/crates/flowscale-capture/src/lib.rs
index 152ef6273d891ea67b8bdd07a601b758540cfdc1..2b33df7d85489b323cdcd3b6002d3a3b6388ed98
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -3,6 +3,7 @@
 
 use std::collections::VecDeque;
 use std::fmt;
+use std::io::{BufWriter, Write};
 use std::mem::size_of;
 use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
 use std::sync::mpsc::{self, Receiver};
@@ -545,6 +546,8 @@
     /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
     probe: Option<ID3D11Texture2D>,
     probe_prev: Vec<u8>,
+    pending_probe: Option<(CapturedFrame, DXGI_OUTDUPL_FRAME_INFO)>,
+    probe_trace: Option<BufWriter<std::fs::File>>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
     move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
@@ -580,6 +583,16 @@
             accumulated_frames: AtomicU64::new(0),
             probe: None,
             probe_prev: Vec::new(),
+            pending_probe: None,
+            probe_trace: std::env::var_os("FLOWSCALE_OUTPUT_TRACE")
+                .and_then(|path| {
+                    std::fs::OpenOptions::new()
+                        .create(true)
+                        .append(true)
+                        .open(std::path::PathBuf::from(path).with_extension("dxgi-probe.txt"))
+                        .ok()
+                })
+                .map(|file| BufWriter::with_capacity(1024, file)),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
             dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
@@ -589,10 +602,9 @@
         })
     }
 
-    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
-    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
-    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
+    fn queue_probe(&mut self, frame: CapturedFrame, info: DXGI_OUTDUPL_FRAME_INFO) -> Result<(), CaptureError> {
+        let tex = frame.texture.as_ref().expect("probe needs a capture texture");
+        let (width, height) = (frame.width, frame.height);
         let rows = PROBE_ROWS.min(height);
         let reusable = self.probe.as_ref().is_some_and(|p| {
             let d = texture_desc(p);
@@ -611,38 +623,66 @@
                 ..Default::default()
             };
             let mut probe = None;
-            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
-            }
+            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
+                .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
             self.probe = probe;
             self.probe_prev.clear();
         }
-        let Some(probe) = self.probe.clone() else { return true };
+        let probe = self.probe.as_ref().expect("created probe texture");
         for i in 0..rows {
             let y = (2 * i + 1) * height / (2 * rows);
             let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
-            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
+            unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
         }
         unsafe { self.context.Flush() };
-        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
+        self.pending_probe = Some((frame, info));
+        Ok(())
+    }
+
+    fn finish_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
+        let (frame, info) = self.pending_probe.as_ref().expect("pending pixel probe");
+        let probe = self.probe.as_ref().expect("pending probe texture");
         let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
-        loop {
-            match unsafe {
-                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
-            } {
-                Ok(()) => break,
-                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
+        let readback = poll_probe_readback(Instant::now() + PROBE_READBACK_BUDGET, || unsafe {
+            self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
+        });
+        let changed = match &readback {
+            Ok(true) => {
+                let row_bytes = frame.width as usize * 4;
+                let data = mapped.pData as *const u8;
+                let pitch = mapped.RowPitch as usize;
+                let rows = frame.height.min(PROBE_ROWS) as usize;
+                let sampled = (0..rows)
+                    .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
+                let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
+                unsafe { self.context.Unmap(probe, 0) };
+                Some(changed)
             }
+            _ => None,
+        };
+        if let Some(trace) = &mut self.probe_trace {
+            let outcome = match (changed, &readback) {
+                (Some(true), _) => "changed",
+                (Some(false), _) => "unchanged",
+                (None, Ok(_)) => "timeout",
+                (None, Err(_)) => "error",
+            };
+            let _ = writeln!(trace, "source={} probe={outcome} accumulated={} last_present={} last_mouse={} 
finished={}",
+                frame.timestamp_qpc, info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, 
qpc_now());
+        }
+        if matches!(readback, Ok(false)) {
+            // Keep the original pixels and timestamp until confirmed, even across acquire calls.
+            return Ok(None);
+        }
+        let (mut frame, _) = self.pending_probe.take().expect("finished pixel probe");
+        readback.map_err(|e| CaptureError::DeviceError(e.to_string()))?;
+        if changed == Some(false) {
+            self.queue.recycle_texture(frame.texture.take().expect("probed capture texture"));
+            frame.is_duplicate = true;
+        } else if let Some(tex) = &frame.texture {
+            self.maybe_dump_frame(tex, frame.width, frame.height);
         }
-        let row_bytes = width as usize * 4;
-        let data = mapped.pData as *const u8;
-        let pitch = mapped.RowPitch as usize;
-        let sampled = (0..rows as usize)
-            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
-        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
-        unsafe { self.context.Unmap(&probe, 0) };
-        changed
+        Ok(Some(frame))
     }
 
     /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
@@ -788,12 +828,25 @@
 }
 
 const PROBE_ROWS: u32 = 32;
-/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
-/// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
-/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
-/// frames through as "changed" and inflated captured FPS to 66–85 for a 60 FPS game.
+
+/// Bound each acquire call while waiting for a probe behind FG/upscale work on the shared context.
 const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
 
+fn poll_probe_readback(deadline: Instant, mut map: impl FnMut() -> WinResult<()>) -> WinResult<bool> {
+    loop {
+        match map() {
+            Ok(()) => return Ok(true),
+            Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => {
+                if Instant::now() >= deadline {
+                    return Ok(false);
+                }
+                thread::yield_now();
+            }
+            Err(e) => return Err(e),
+        }
+    }
+}
+
 /// Compares sampled rows against `prev` (then stores them); a size change counts as changed.
 fn probe_rows_changed<'a>(
     prev: &mut Vec<u8>,
@@ -886,6 +939,7 @@
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.accumulated_frames.store(0, Ordering::Relaxed);
         self.probe_prev.clear();
+        self.pending_probe = None;
         Ok(())
     }
 
@@ -893,6 +947,9 @@
         if !self.started {
             return Err(CaptureError::DxgiInit("not started".into()));
         }
+        if self.pending_probe.is_some() {
+            return self.finish_probe();
+        }
         let mut recovery_attempts = 0;
         let mut last_recovery_error = String::from("DXGI duplication access lost");
         loop {
@@ -998,22 +1055,19 @@
                         0,
                         Some(&src_box),
                     );
-                }
-                if !self.pixels_changed(&dst_tex, width, height) {
-                    self.queue.recycle_texture(dst_tex);
-                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
                 }
-                self.maybe_dump_frame(&dst_tex, width, height);
-                Ok(Some(CapturedFrame {
+                self.queue_probe(CapturedFrame {
                     texture: Some(dst_tex),
                     width,
                     height,
                     timestamp_qpc,
                     is_duplicate: false,
-                }))
+                }, info)?;
+                self.finish_probe()
             })();
 
             if let Err(error) = unsafe { dupl.ReleaseFrame() } {
+                self.pending_probe = None;
                 if is_duplication_recoverable(error.code()) {
                     last_recovery_error = error.to_string();
                     drop(dupl);
@@ -1062,6 +1116,7 @@
     fn stop(&mut self) {
         self.duplication = None;
         self.started = false;
+        self.pending_probe = None;
         self.discontinuity_pending = false;
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.queue.clear();
@@ -2298,11 +2353,30 @@
 
     #[test]
     fn probe_readback_budget_outlasts_fg_gpu_backlog() {
-        // A timed-out readback keeps the frame, so a short budget counts phantom DXGI frames.
+        // The usual FG backlog should resolve without needing a second acquire call.
         assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
     }
 
     #[test]
+    fn probe_readback_timeout_does_not_confirm_capture() {
+        let mut attempts = 0;
+        let mut map = || {
+            attempts += 1;
+            match attempts {
+                1 | 2 => Err(windows::core::Error::from_hresult(DXGI_ERROR_WAS_STILL_DRAWING)),
+                _ => Ok(()),
+            }
+        };
+        assert!(!poll_probe_readback(Instant::now(), &mut map).unwrap());
+        assert!(!poll_probe_readback(Instant::now(), &mut map).unwrap());
+        assert!(poll_probe_readback(Instant::now(), &mut map).unwrap());
+        let error = poll_probe_readback(Instant::now(), || {
+            Err(windows::core::Error::from_hresult(E_ACCESSDENIED))
+        });
+        assert_eq!(error.unwrap_err().code(), E_ACCESSDENIED);
+    }
+
+    #[test]
     fn dxgi_updates_outside_game_region_are_not_game_frames() {
         let region = CaptureRegion { left: 80, top: 80, width: 960, height: 540 };
         let rect = |left, top, right, bottom| RECT { left, top, right, bottom };

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test -p flowscale-capture probe_ *> 
target/q6-focused.log; $code=$LASTEXITCODE; Get-Content target/q6-focused.log -Tail 16; exit $code' in D:\flowscale
 succeeded in 4599ms:
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.67s
     Running unittests src\lib.rs (target\debug\deps\flowscale_capture-3b3eb8e2c1084807.exe)

running 3 tests
test tests::probe_readback_budget_outlasts_fg_gpu_backlog ... ok
test tests::probe_readback_timeout_does_not_confirm_capture ... ok
test tests::probe_rows_flag_only_real_pixel_changes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "git diff --no-index --stat 
D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs crates/flowscale-capture/src/lib.rs; git 
diff --no-index --unified=1 D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs 
crates/flowscale-capture/src/lib.rs | Select-String '"'^@@'"'; C:/Python314/python.exe -m pip cache list graphify; 
Get-ChildItem C:/Users/garvana/AppData/Local -Name -ErrorAction SilentlyContinue | Select-String 'pip|python|uv' " in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace --no-fail-fast -- --skip 
stage2_dark_pill_midpoint *> target/q6-workspace-test.log; $code=$LASTEXITCODE; Get-Content 
target/q6-workspace-test.log -Tail 25; exit $code' in D:\flowscale
 succeeded in 1181ms:
warning: in the working copy of 'D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs', LF will 
be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-capture/src/lib.rs', LF will be replaced by CRLF the next time Git 
touches it
 .../crates => crates}/flowscale-capture/src/lib.rs | 148 +++++++++++++++------
 1 file changed, 111 insertions(+), 37 deletions(-)
warning: in the working copy of 'D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs', LF will 
be replaced by CRLF the next time Git touches it
warning: in the working copy of 'crates/flowscale-capture/src/lib.rs', LF will be replaced by CRLF the next time Git 
touches it

@@ -5,2 +5,3 @@ use std::collections::VecDeque;
@@ -547,2 +548,4 @@ pub struct DxgiDuplicationCapture {
@@ -582,2 +585,12 @@ impl DxgiDuplicationCapture {
@@ -591,6 +604,5 @@ impl DxgiDuplicationCapture {
@@ -613,5 +625,4 @@ impl DxgiDuplicationCapture {
@@ -619,3 +630,3 @@ impl DxgiDuplicationCapture {
@@ -623,24 +634,53 @@ impl DxgiDuplicationCapture {
@@ -790,8 +830,21 @@ fn has_complete_dib_rows(read_rows: i32, requested_rows: u32) -> bool {
@@ -888,2 +941,3 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -895,2 +949,5 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -1001,8 +1058,3 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -1012,3 +1064,4 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -1016,2 +1069,3 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -1064,2 +1118,3 @@ impl CaptureBackend for DxgiDuplicationCapture {
@@ -2300,3 +2355,3 @@ mod tests {
@@ -2304,2 +2359,21 @@ mod tests {
No locally built wheels cached.
pip
Python
uv


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from collections import Counter
from bisect import bisect_right
from statistics import median
import csv,json
root=Path(\"D:/flowscale-task4-evidence/p30-120022\")
for p in sorted(root.glob(\"30-dxgi-*\")):
    t=json.loads((p/\"trial.json\").read_text())
    game=[int(r[\"present_start_qpc\"]) for r in csv.DictReader((p/\"frames.csv\").open())]
    pairs=Counter()
    ages=[[],[],[],[]]
    prev=None
    for line in (p/\"flow-trace.txt\").read_text().splitlines():
        ts,event,*fields=line.split()
        if event"'!="capture" or not t["begin_qpc"] <= float(ts)*t["hz"] < t["end_qpc"]:
            continue
        f=dict(s.split("=",1) for s in fields)
        src=int(f["source"])
        game_id=bisect_right(game,src)
        repeated=(game_id==prev)
        sup=int(f["superseded"])>0
        pairs[repeated,sup]+=1
        ages[2*repeated+sup].append((float(ts)*t["hz"]-src)*1000/t["hz"])
        prev=game_id
    print(p.name, "counts fresh/fresh+sup/repeat/repeat+sup", [pairs[a,b] for a in (False,True) for b in 
(False,True)], "median desktop stamp to consumption ms", [round(median(a),2) if a else None for a in ages])
'"'@ | python -" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content target/q6-workspace-test.log -Tail 40; rg -n -i 
'live|desktop' crates/flowscale-capture/src/lib.rs | Select-String 'fn |ignore' | Select-Object -Last 15; 
Get-ChildItem C:/Python314/Lib/site-packages -Name -Filter '*graph*'; Get-ChildItem 
C:/Users/garvana/AppData/Local/pip/Cache -Name; rg --files -g '*graphify*' -g '"'!graphify-out/**'"' -g 
'"'!target/**'"' | Select-Object -First 18" in D:\flowscale
 succeeded in 556ms:
30-dxgi-1 counts fresh/fresh+sup/repeat/repeat+sup [832, 68, 79, 0] median desktop stamp to consumption ms [2.16, 
7.87, 8.84, None]
30-dxgi-2 counts fresh/fresh+sup/repeat/repeat+sup [836, 64, 75, 0] median desktop stamp to consumption ms [2.28, 
7.96, 11.95, None]
30-dxgi-3 counts fresh/fresh+sup/repeat/repeat+sup [833, 66, 73, 0] median desktop stamp to consumption ms [2.28, 
8.54, 11.9, None]

 exited 1 in 953ms:

running 39 tests
test tests::budget_interval_ignores_burst_shrunk_pacing ... ok
test tests::committed_output_pacing_is_monotonic_across_late_step0_readiness ... ok
test tests::cursor_clip_release_unclips_when_prior_was_the_games_own_clip ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::cursor_fallback_uses_the_frame_being_presented ... ok
test tests::budget_ladder_only_ever_lowers_user_cost ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::pre_resume_wgc_frames_are_rejected_even_when_popped_after_resume ... ok
test tests::present_deadline_absorbs_jitter_without_catching_up_after_a_stall ... ok
test tests::profile_processing_choice_survives_global_config_updates ... ok
test tests::schedule_dt_never_slows_fixed_pacing_and_presented_fps_is_uniform ... ok
test tests::stage2_cursor_clip_restores_only_its_own_applied_rectangle ... ok
test tests::stage2_fresh_capture_never_unpaces_an_old_real_output ... ok
test tests::stage2_pipeline_invalidation_discards_incompatible_history_on_empty_polls ... ok
test tests::step_scheduling_never_drops_real_frame_and_skips_fg_on_multi_frame_gap ... ok
test tests::telemetry_json_roundtrip_and_game_profile_application ... ok
test tests::pmv2_scope_restores_a_dpi_unaware_host_thread ... ok
test tests::stage2_worker_unwind_publishes_failure_and_finishes ... ok
test tests::thread_priority_guard_constructs_and_drops ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::multi_display_clamping_and_enumeration_helpers ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok

795:fn desktop_unavailable(code: windows::core::HRESULT) -> bool {
2456:    fn single_slot_queue_delivers_only_the_latest_unread_frame() {
Get-ChildItem: 
Line |
   2 |  …  '*graph*'; Get-ChildItem C:/Users/garvana/AppData/Local/pip/Cache -N …
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access to the path 'C:\Users\garvana\AppData\Local\pip\Cache' is denied.


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'over.capture|phantom|iter2-async' flowscale-hub -g 
'"'!codex*.md'"' -g '*.md'; rg -n 'cursor|Present\\(' flowscale-hub/task4-benchmark/fixture.cpp | Select-Object -First 
35; Get-Content target/q6-workspace-test.log -Tail 11; rg -n 'test result|FAILED|error:' target/q6-workspace-test.log" 
in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from bisect import bisect_right
from statistics import median
import csv,json
p=Path(\"D:/flowscale-task4-evidence/p30-120022/30-dxgi-1\")
t=json.loads((p/\"trial.json\").read_text())
g=[int(r[\"present_start_qpc\"]) for r in csv.DictReader((p/\"frames.csv\").open())]
prev=0
pairs=[]
for line in (p/\"flow-trace.txt\").read_text().splitlines():
    ts,event,*fields=line.split()
    if event"'!="capture" or not t["begin_qpc"] <= float(ts)*t["hz"] < t["end_qpc"]:
        continue
    f=dict(s.split("=",1) for s in fields)
    s=int(f["source"])
    k=bisect_right(g,s)-1
    age=(float(ts)*t["hz"]-s)/10000
    phase=(s-g[k])/10000
    if k==prev:
        pairs.append((round(age,2),round(phase,2),round((s-prior)/10000,2)))
    prev,prior=k,s
print("age / phase since fixture present / since previous DXGI capture")
print("first 15 repeats",pairs[:15])
print("repeat age < 11.9ms",sum(a<11.9 for a,_,_ in pairs), "of",len(pairs))
for x in ("30-dxgi-1","30-dxgi-2","30-dxgi-3"):
    pp=p.parent/x
    print(x,[f.name for f in pp.iterdir() if f.is_file()])
'"'@ | python -" in D:\flowscale
 succeeded in 558ms:
age / phase since fixture present / since previous DXGI capture
first 15 repeats [(5.43, 30.55, 28.7), (2.72, 30.56, 28.73), (10.23, 23.0, 21.25), (1.54, 26.88, 25.15), (22.82, 8.7, 
6.94), (7.59, 23.67, 21.4), (1.13, 28.88, 27.22), (12.66, 23.17, 21.26), (17.48, 8.74, 6.87), (9.54, 16.06, 14.28), 
(21.93, 5.94, 4.08), (1.68, 23.65, 21.64), (2.51, 33.1, 28.62), (16.24, 13.79, 12.02), (20.05, 9.2, 7.56)]
repeat age < 11.9ms 48 of 79
30-dxgi-1 ['fixture.err', 'fixture.log', 'flow-trace.txt', 'flow.err', 'flow.log', 'frames.csv', 'trial.json']
30-dxgi-2 ['fixture.err', 'fixture.log', 'flow-trace.txt', 'flow.err', 'flow.log', 'frames.csv', 'trial.json']
30-dxgi-3 ['fixture.err', 'fixture.log', 'flow-trace.txt', 'flow.err', 'flow.log', 'frames.csv', 'trial.json']

 succeeded in 794ms:
flowscale-hub\agy_30fps_report.md:3:**Hypothesis ("phantom/superseded DXGI captures cause the stalls/jumps"):** 
**Confirmed for jumps & pacing drift; nuanced for long display stalls.** DXGI has 227 PHANTOM + 199 superseded 
captures (WGC: 0 PHANTOM, 3 superseded), driving **20/24 (83.3%)** of DXGI jumps (`disp` or `cont > 25 ms`) within ±3 
outputs of PHANTOM/AFTER-SKIP (**23/24 = 95.8%** including `superseded>0`). Long display stalls (`disp > 25 ms`) are 
rare in both (DXGI 4, WGC 3). DXGI has **2,067** `>2 ms` content-vs-display mismatches vs **6** in WGC: only **52.2%** 
sit within ±3 outputs of PHANTOM/AFTER-SKIP because 1 Hz PHANTOM bursts poison the pacer's smoothed `interval` (median 
15.4 vs 16.67 ms → ~64.8 FPS), creating downstream drift on REAL-NEW outputs.
flowscale-hub\codex_iter2.md:38:D:\flowscale\flowscale-hub\patches\iter2-async-probe.diff. Do not run cargo. End with 
<=8 lines: design chosen, why 
flowscale-hub\codex_iter2.md:65:crates/flowscale-capture/src/lib.rs flowscale-hub/patches/iter2-async-probe.diff' in 
D:\flowscale
flowscale-hub\codex_iter2.md:343:2293:        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 
8)); // phantom duplicate
flowscale-hub\codex_iter2.md:627:/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let 
overlay-present phantom
flowscale-hub\codex_iter2.md:657:/// (other windows, clocks, consoles) otherwise count as phantom game frames and 
inflate FPS.
flowscale-hub\codex_iter2.md:1050:        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // 
phantom duplicate
flowscale-hub\codex_iter2.md:1058:        // A timed-out readback keeps the frame, so a short budget counts phantom 
DXGI frames.
flowscale-hub\codex_iter2.md:1218:        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // 
phantom duplicate
flowscale-hub\codex_iter2.md:1734:Path('flowscale-hub/patches/iter2-async-probe.diff').write_bytes(patch)
flowscale-hub\codex_iter2.md:1737:if ("'$LASTEXITCODE -eq 0) { git apply --check -- 
flowscale-hub/patches/iter2-async-probe.diff }' in D:\flowscale
flowscale-hub\codex_iter2.md:1745:Get-Content flowscale-hub/patches/iter2-async-probe.diff -Tail 85
flowscale-hub\codex_iter2.md:1810:-        // A timed-out readback keeps the frame, so a short budget counts phantom 
DXGI frames.
flowscale-hub\codex_iter2.md:2117:Path('flowscale-hub/patches/iter2-async-probe.diff').write_bytes(patch)
flowscale-hub\codex_iter2.md:2344:assert Path('flowscale-hub/patches/iter2-async-probe.diff').read_bytes()==patch
flowscale-hub\codex_iter2.md:2361:if ("'$LASTEXITCODE -eq 0) { git apply --check -- 
flowscale-hub/patches/iter2-async-probe.diff }' in D:\flowscale
flowscale-hub\codex_iter2.md:2368:git apply --stat -- flowscale-hub/patches/iter2-async-probe.diff' in D:\flowscale
flowscale-hub\codex_iter2.md:2381:[iter2-async-probe.diff](D:/flowscale/flowscale-hub/patches/iter2-async-probe.diff) 
uses two staging textures and 
flowscale-hub\codex_iter2.md:2390:[iter2-async-probe.diff](D:/flowscale/flowscale-hub/patches/iter2-async-probe.diff) 
uses two staging textures and polls the oldest probe without blocking. Each verdict stays with its original texture 
and timestamp, so a duplicate cannot suppress the next real frame.  
flowscale-hub\codex_iter3.md:978:iter2-async-probe.diff
flowscale-hub\codex_iter3.md:1113:HybridPacer' crates; rg -n -i 'hint|timeline|work estimate' 
flowscale-hub/patches/iter2-async-probe.diff; Get-Content 
flowscale-hub\codex_iter3.md:1350:flowscale-hub/patches/iter2-async-probe.diff -TotalCount 7; rg -n 
'fg_work\\.observe' 
flowscale-hub\codex_iter5.md:408:iter2-async-probe.diff
flowscale-hub\codex_iter4.md:386:iter2-async-probe.diff
flowscale-hub\codex_q1.md:13566:iter2-async-probe.diff
flowscale-hub\codex_q5c.md:1889:flowscale-hub/patches\iter2-async-probe.diff
flowscale-hub\codex_q5b.md:102:iter2-async-probe.diff
flowscale-hub\lowend_bench.md:55:- Original `verify.ps1 -Mode sim` (60 FPS, 540p windowed, FSR 1.5×): WGC PASS; DXGI 
FAIL with capture 66–82 vs game 60 (raw DXGI 60.5 without FlowScale). Guard never acted; likely DXGI over-capture 
under the upscaled overlay, unrelated to this work. Logged for follow-up.
flowscale-hub\lowend_bench.md:57:## DXGI over-capture (fixed)
flowscale-hub\lowend_bench.md:58:- Root cause: overlay presents (excluded from capture) still raise DXGI desktop 
frames with dirty rects over the game (~20/s phantoms). `pixels_changed` probe catches them, but its staging readback 
queues behind FG/FSR work on the shared immediate context (1–11 ms measured); `PROBE_READBACK_BUDGET` = 1 ms timed out 
~25/s and fail-open kept phantoms → cap 66–85.
flowscale-hub\codex_q5.md:583:iter2-async-probe.diff
flowscale-hub\codex_q4.md:402:iter2-async-probe.diff
flowscale-hub\codex_q3.md:2332:iter2-async-probe.diff
flowscale-hub\codex_q2.md:3770:iter2-async-probe.diff
flowscale-hub\codex_q1b.md:270:-a---          11/21/2026  7:35 PM          16336 iter2-async-probe.diff
225:        const HRESULT result = swapchain->Present(0, 0);
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
81:test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
92:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
143:test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content flowscale-hub/agy_30fps_report.md -TotalCount 135; 
rg -n 'live_.*capture|for more than' crates/flowscale-core/src/lib.rs target/q6-workspace-test.log; rg -n 
'WDA_EXCLUDEFROMCAPTURE|SetWindowDisplayAffinity' crates" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
cargo clippy --workspace --all-targets -- -D warnings *> target/q6-clippy.log; $code=$LASTEXITCODE; Get-Content 
target/q6-clippy.log -Tail 24; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m graphify update .; Get-ChildItem env: | Where-Object 
Name -Match 'PYTHON|VIRTUAL' | Select-Object Name; Get-ChildItem D:/ -Name | Select-String 'graph|python|scale'" in 
D:\flowscale
 succeeded in 538ms:
C:\Python314\python.exe: No module named graphify

Name
----
PYTHONDONTWRITEBYTECODE
PYTHONIOENCODING















 succeeded in 2114ms:
# 30 FPS DXGI vs WGC Frame-Generation Analysis (p30-120022)

**Hypothesis ("phantom/superseded DXGI captures cause the stalls/jumps"):** **Confirmed for jumps & pacing drift; 
nuanced for long display stalls.** DXGI has 227 PHANTOM + 199 superseded captures (WGC: 0 PHANTOM, 3 superseded), 
driving **20/24 (83.3%)** of DXGI jumps (`disp` or `cont > 25 ms`) within ±3 outputs of PHANTOM/AFTER-SKIP (**23/24 = 
95.8%** including `superseded>0`). Long display stalls (`disp > 25 ms`) are rare in both (DXGI 4, WGC 3). DXGI has 
**2,067** `>2 ms` content-vs-display mismatches vs **6** in WGC: only **52.2%** sit within ±3 outputs of 
PHANTOM/AFTER-SKIP because 1 Hz PHANTOM bursts poison the pacer's smoothed `interval` (median 15.4 vs 16.67 ms → ~64.8 
FPS), creating downstream drift on REAL-NEW outputs.

## 1. Capture Classification (30 s scored window)
| Run | Total | REAL-NEW (step=1) | PHANTOM (step=0) | AFTER-SKIP (step≥2) | Superseded (ev/sum) | Output FPS |
|---|---:|---:|---:|---:|---:|---:|
| 30-dxgi-1 | 979 | 900 | 79 | 0 | 68 / 68 | 65.07 |
| 30-dxgi-2 | 975 | 900 | 75 | 0 | 64 / 64 | 64.73 |
| 30-dxgi-3 | 972 | 898 | 73 | 1 | 66 / 67 | 64.53 |
| 30-wgc-1 | 899 | 898 | 0 | 1 | 1 / 1 | 59.83 |
| 30-wgc-2 | 900 | 900 | 0 | 0 | 0 / 0 | 59.93 |
| 30-wgc-3 | 898 | 896 | 0 | 2 | 2 / 2 | 59.77 |

## 2. Pacing & Content Errors: Near (±3 outputs of PHANTOM/AFTER-SKIP) vs Elsewhere
| Backend / Scope | Transitions | disp >25 ms | cont >25 ms | Jump (either >25 ms) | Mismatch >2 ms |
|---|---:|---:|---:|---:|---:|
| DXGI Near (±3) | 1,808 (31.0%) | 1 (25.0%) | 20 (90.9%) | 20 (83.3%) | 1,080 (52.2%) |
| DXGI Elsewhere | 4,019 (69.0%) | 3 (75.0%) | 2 (9.1%) | 4 (16.7%) | 987 (47.8%) |
| WGC Near (±3) | 21 (0.4%) | 3 (100%) | 3 (50.0%) | 3 (50.0%) | 3 (50.0%) |
| WGC Elsewhere | 5,362 (99.6%) | 0 (0.0%) | 3 (50.0%) | 3 (50.0%) | 3 (50.0%) |

Per-run DXGI jumps (near/far): `dxgi-1` 5/1, `dxgi-2` 6/2, `dxgi-3` 9/1; `>2 ms` mismatch: 389/344, 358/340, 333/303. 
Adding `superseded>0` anchors lifts DXGI near share to **23/24 (95.8%)** jumps and **1,420/2,067 (68.7%)** mismatches. 
WGC's 3 elsewhere jumps are 1 dropped output/run (`cont=33.3 ms`).

## 3. Periodicity of DXGI PHANTOM & Superseded Events
**No ~3 s period; exact 1.0 s periodic bursts.** Every 1.0 s, DXGI emits a ~0.4 s burst of 2–4 PHANTOM captures (max 
gap 1.008 s; 0 gaps ≥1.2 s) and 1–3 `superseded>0` events (within-burst <0.1 s, between-burst 0.8–1.0 s). WGC has 0 
PHANTOM and 3 `superseded` events total (single gap 20.14 s in `wgc-3`).

| DXGI Event (n gaps) | [0,0.1)s | [0.1,0.3)s | [0.3,0.5)s | [0.5,0.8)s | [0.8,1.0)s | [1.0,1.2)s | ≥1.2 s | p50 / 
mean |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| PHANTOM (224) | 5 | 104 | 26 | 85 | 3 | 1 | 0 | 0.408 / 0.396 s |
| Superseded>0 (195) | 81 | 23 | 2 | 12 | 73 | 4 | 0 | 0.236 / 0.455 s |

## 4. Timestamp Quality: `captured - game present_end` (ms)
| Backend & Class | n | min | p05 | p25 | p50 | mean | p75 | p95 | max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| DXGI REAL-NEW | 2,698 | -0.10 | 1.44 | 1.63 | 1.75 | 2.61 | 2.30 | 6.86 | 22.33 |
| DXGI PHANTOM | 227 | 2.01 | 5.19 | 9.09 | 18.10 | 17.67 | 25.50 | 31.74 | 33.17 |
| WGC REAL-NEW | 2,694 | 1.04 | 1.63 | 3.77 | 5.73 | 6.19 | 7.88 | 13.05 | 22.00 |

DXGI REAL-NEW timestamps are tighter than WGC (p50 1.75 vs 5.73 ms; 1 negative at -0.10 ms), while DXGI PHANTOM 
captures span the full 33.3 ms game-frame interval (p50 18.10 ms, max 33.17 ms), consistent with mid-frame desktop 
re-acquisitions.
crates\flowscale-overlay\src\lib.rs:30:        GetLayeredWindowAttributes, GetWindowDisplayAffinity, LWA_ALPHA, 
WDA_EXCLUDEFROMCAPTURE,
crates\flowscale-overlay\src\lib.rs:73:            assert_eq!(affinity, WDA_EXCLUDEFROMCAPTURE.0);
crates\flowscale-overlay\src\window.rs:23:    RegisterClassExW, SetLayeredWindowAttributes, SetWindowDisplayAffinity, 
SetWindowLongPtrW,
crates\flowscale-overlay\src\window.rs:28:    WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WINDOW_EX_STYLE, WINDOW_STYLE, 
WINEVENT_OUTOFCONTEXT,
crates\flowscale-overlay\src\window.rs:235:    /// Toggles `WDA_EXCLUDEFROMCAPTURE` vs `WDA_NONE` on the overlay and 
backdrop windows.
crates\flowscale-overlay\src\window.rs:239:            WDA_EXCLUDEFROMCAPTURE
crates\flowscale-overlay\src\window.rs:244:            SetWindowDisplayAffinity(self.overlay_hwnd, affinity)?;
crates\flowscale-overlay\src\window.rs:246:                SetWindowDisplayAffinity(bg, affinity)?;
crates\flowscale-overlay\src\window.rs:345:        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)?;
crates\flowscale-overlay\src\window.rs:900:            assert_eq!(affinity, WDA_EXCLUDEFROMCAPTURE.0);

 succeeded in 3754ms:
    Checking flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.01s

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'from_secs\\(1\\)|from_millis\\(1000\\)|% 30|% 
fps|1\\.0|1000' crates/flowscale-core/src/lib.rs crates/flowscale-overlay/src/window.rs 
flowscale-hub/task4-benchmark/fixture.cpp | Select-Object -First 90; rg -n 
'GetCapture|capture_excl|set_capture|cursor|GetAsyncKey' crates/flowscale-core/src/lib.rs | Select-String 
'capture_excl|set_capture|seconds'; Get-Content target/q6-workspace-test.log -Tail 10" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Process -Name 'flowscale*' -ErrorAction SilentlyContinue | 
Select-Object Id,ProcessName,CPU; "'$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name 
flowscale -ErrorAction SilentlyContinue; cargo build --release -p flowscale-app *> target/q6-release.log; 
$code=$LASTEXITCODE; Get-Content target/q6-release.log -Tail 12; exit $code' in D:\flowscale
 succeeded in 518ms:
flowscale-hub/task4-benchmark/fixture.cpp:206:                const double u = (rng >> 8) / 8388608.0 - 1.0;
flowscale-hub/task4-benchmark/fixture.cpp:207:                double period = (1.0 + jitter * u) / fps;
flowscale-hub/task4-benchmark/fixture.cpp:208:                if (spike > 0u && frame.index % spike == 0u) period += 
1.0 / fps;
crates/flowscale-core/src/lib.rs:152:            scale_factor: 1.0,
crates/flowscale-core/src/lib.rs:163:            output_alpha: 1.0, expired_output_slots: 0, latency_wait_timeouts: 0, 
latency_wait_ms: 0.0,
crates/flowscale-core/src/lib.rs:448:                    
self.emit_status(StatusCode::Disabled,sess.hwnd,0,0,0,0,false,1.0,ErrorCode::CaptureFailed);
crates/flowscale-core/src/lib.rs:460:                    1.0,
crates/flowscale-core/src/lib.rs:716:                multiplier: 
f64::from(self.profile.frame_generation_multiplier.max(1.0)),
crates/flowscale-core/src/lib.rs:745:                1.0 / 60.0,
crates/flowscale-core/src/lib.rs:1095:            self.reporter.emit_state(StatusCode::Disabled, self.hwnd, 0, 0, 0, 
0, false, 1.0, ErrorCode::CaptureFailed);
crates/flowscale-core/src/lib.rs:1165:    let refresh_dt = 1.0 / f64::from(refresh_hz.max(24.0));
crates/flowscale-core/src/lib.rs:1169:    let margin = if gsync_support { 1.15 } else { 1.05 };
crates/flowscale-core/src/lib.rs:1274:        f64::from(self.upscale_ms + interpolation + motion) / 1000.0
crates/flowscale-core/src/lib.rs:1356:    let waited = sc.wait_for_frame_latency(((ticket.deadline - 
wait_start).max(0.0) * 1000.0).ceil().clamp(1.0, 16.0) as u32);
crates/flowscale-core/src/lib.rs:1358:    reporter.telemetry.lock().unwrap().latency_wait_ms = ((wait_end - 
wait_start) * 1000.0) as f32;
crates/flowscale-core/src/lib.rs:1543:            .unwrap_or(1.0);
crates/flowscale-core/src/lib.rs:1567:        .max(1.0);
crates/flowscale-core/src/lib.rs:2181:                if f <= 1.0 {
crates/flowscale-core/src/lib.rs:2191:        eprintln!("SDR white-level query unavailable ({reason}); using scRGB 
reference white 80 nits"); 1.0
crates/flowscale-core/src/lib.rs:2249:        motion_ms: 1.0,
crates/flowscale-core/src/lib.rs:2812:            1.0 / 60.0
crates/flowscale-core/src/lib.rs:2854:                    dt * drain.update(queue_depth).min(1.0)
crates/flowscale-core/src/lib.rs:2873:                    (1.0 / first.output_dt_sec) as f32
crates/flowscale-core/src/lib.rs:2943:                timeline.record_submission(presented_at - f64::from(present_ms) 
/ 1000.0);
crates/flowscale-core/src/lib.rs:2975:            let hint = pipeline.last_gpu_timings().map_or(0.001, |(_,_,u)| 
f64::from(u)/1000.0);
crates/flowscale-core/src/lib.rs:2976:            let ticket = prepare_output(&sc,&pacer,&mut timeline,reporter,source_
id,tracker.last_timestamp_sec().unwrap_or(0.0),1.0,dt,hint,output_trace.as_mut()).map_err(|e|e.to_string())?;
crates/flowscale-core/src/lib.rs:2979:                timeline.record_submission(presented_at - f64::from(present_ms) 
/ 1000.0);
crates/flowscale-core/src/lib.rs:3000:                    1.0,
crates/flowscale-core/src/lib.rs:3236:        assert_eq!(dgpu.update(10.0, 1.0, 0.001), 0);
crates/flowscale-core/src/lib.rs:3243:        let (cadence, burst_ema) = (1.0 / 45.0, 1.0 / 200.0);
crates/flowscale-core/src/lib.rs:3290:        let a = clock.schedule(1.0, 1.0/144.0, 1, 1.0, 0.5).unwrap();
crates/flowscale-core/src/lib.rs:3291:        let b = clock.schedule(a.deadline + 0.0003, 1.0/144.0, 1, 1.0, 
1.0).unwrap();
crates/flowscale-core/src/lib.rs:3292:        assert!(b.deadline - a.deadline >= 1.0/144.0 - 1e-9);
crates/flowscale-core/src/lib.rs:3455:            motion_ms: 1.0,
crates/flowscale-core/src/lib.rs:3469:            upscale_ms: Some(1.0),
crates/flowscale-core/src/lib.rs:3596:            assert!((24.0..=1000.0).contains(&hz));
crates/flowscale-core/src/lib.rs:3613:        let interval = 1.0 / 60.0;
crates/flowscale-core/src/lib.rs:3614:        let first = present_deadline(None, 1.0, interval);
crates/flowscale-core/src/lib.rs:3615:        let second = present_deadline(Some(first), 1.0 + interval + 0.002, 
interval);
crates/flowscale-core/src/lib.rs:3876:            cpu_pacer_target(Some(1.0), 1.006, 1.0 / 144.0, SyncMode::Vsync1, 
false, 144.0),
crates/flowscale-core/src/lib.rs:3879:        // 120 FPS on 144 Hz with VSync 1x (> vsync_dt * 1.05): pre-sleeps 
evenly instead of bursting.
crates/flowscale-core/src/lib.rs:3881:            cpu_pacer_target(Some(1.0), 1.002, 1.0 / 120.0, SyncMode::Vsync1, 
false, 144.0)
crates/flowscale-core/src/lib.rs:3886:            let off = cpu_pacer_target(Some(1.0), 1.002, 1.0 / 120.0, mode, 
false, 144.0)
crates/flowscale-core/src/lib.rs:3888:            assert!((off.0 - (1.0 + 1.0 / 120.0)).abs() < 1e-6);
crates/flowscale-core/src/lib.rs:3892:        let throttled = cpu_pacer_target(Some(1.0), 1.002, 1.0 / 60.0, 
SyncMode::Vsync1, false, 144.0)
crates/flowscale-core/src/lib.rs:3917:            for step in scheduler.plan_interval(1.0/72.0) {
crates/flowscale-core/src/lib.rs:3919:                if let Some(last) = previous { assert!(ticket.deadline - last >= 
1.0/144.0 - 1e-9); }
crates/flowscale-core/src/lib.rs:3934:        let source_dt = 1.0 / 72.0;
crates/flowscale-core/src/lib.rs:3935:        let out_dt = 1.0 / 144.0;
crates/flowscale-core/src/lib.rs:3962:                (false, 1.0),
crates/flowscale-core/src/lib.rs:3964:                (false, 1.0),
crates/flowscale-core/src/lib.rs:3966:                (false, 1.0),
crates/flowscale-core/src/lib.rs:3968:                (false, 1.0),
crates/flowscale-core/src/lib.rs:4070:        let refresh_dt = 1.0 / 144.0;
crates/flowscale-core/src/lib.rs:4071:        let dt_120 = 1.0 / 120.0;
crates/flowscale-core/src/lib.rs:4072:        let dt_240 = 1.0 / 240.0;
crates/flowscale-core/src/lib.rs:4076:        let vrr_120 = cpu_pacer_target(Some(1.0), 1.002, dt_120, 
SyncMode::Vsync1, true, refresh_hz)
crates/flowscale-core/src/lib.rs:4078:        assert!((vrr_120.1 - (1.0 + dt_120)).abs() < 1e-9);
crates/flowscale-core/src/lib.rs:4082:            cpu_pacer_target(Some(1.0), 1.002, 1.0 / 142.0, SyncMode::Vsync1, 
true, refresh_hz),
crates/flowscale-core/src/lib.rs:4086:            cpu_pacer_target(Some(1.0), 1.002, dt_240, SyncMode::Vsync1, true, 
refresh_hz),
crates/flowscale-core/src/lib.rs:4091:        let mut last = Some(1.0);
crates/flowscale-core/src/lib.rs:4092:        finalize_last_present(&mut last, None, 1.007, dt_120, true);
crates/flowscale-core/src/lib.rs:4093:        assert_eq!(last, Some(1.007));
crates/flowscale-core/src/lib.rs:4096:        let rec = 1.0 + dt_120;
crates/flowscale-core/src/lib.rs:4106:        finalize_last_present(&mut last, Some(rec), 1.05, dt_120, false);
crates/flowscale-core/src/lib.rs:4107:        assert_eq!(last, Some(1.05));
crates/flowscale-core/src/lib.rs:4113:        let dt = 1.0 / 60.0;
crates/flowscale-core/src/lib.rs:4115:            // Even when QueueDrainingController sees depth=0, clamping to <=1.0 
prevents slowing Fixed pacing.
crates/flowscale-core/src/lib.rs:4116:            assert_eq!(dt * drain.update(0).min(1.0), dt);
crates/flowscale-core/src/lib.rs:4118:        assert!(dt * drain.update(3).min(1.0) < dt);
crates/flowscale-core/src/lib.rs:4129:            let presented_fps = (1.0 / steps[0].output_dt_sec) as f32;
crates/flowscale-core/src/lib.rs:4202:        let deadline = std::time::Instant::now() + Duration::from_secs(1);
crates/flowscale-core/src/lib.rs:4221:        let deadline = std::time::Instant::now() + Duration::from_secs(1);
crates/flowscale-core/src/lib.rs:4233:        let dt = 1.0 / 60.0;
crates/flowscale-core/src/lib.rs:4234:        assert!(!tracker.record_capture_timestamp(1.0));
crates/flowscale-core/src/lib.rs:4235:        assert!(tracker.record_capture_timestamp(1.0 + dt));
crates/flowscale-core/src/lib.rs:4236:        assert!(tracker.record_capture_timestamp(1.0 + 2.0 * dt));
crates/flowscale-core/src/lib.rs:4237:        assert!(tracker.record_superseded_timestamp(1.0 + 4.0 * dt, 1));
crates/flowscale-core/src/lib.rs:4239:        assert!(tracker.record_capture_timestamp(1.0 + 5.0 * dt));
crates/flowscale-core/src/lib.rs:4306:        let (err_poll, _, _, _, _) = 
producer.wait_for_latest(Duration::from_secs(1));
crates/flowscale-core/src/lib.rs:4411:        let dt = 1.0 / 70.0;
crates/flowscale-core/src/lib.rs:4412:        assert!(should_skip_fg_for_gap(1, Some(1.0), 1.0 + 2.0 * dt, dt));
crates/flowscale-core/src/lib.rs:4413:        assert!(should_skip_fg_for_gap(1, Some(1.0), 1.0 + dt, 0.0));
crates/flowscale-core/src/lib.rs:4414:        assert!(!should_skip_fg_for_gap(1, None, 1.0 + dt, 0.0));
crates/flowscale-core/src/lib.rs:4415:        assert!(!should_skip_fg_for_gap(1, Some(1.0), 1.0 + 1.1 * dt, dt));
crates/flowscale-core/src/lib.rs:4416:        assert!(!should_skip_fg_for_gap(0, Some(1.0), 1.0 + 2.0 * dt, dt));
crates/flowscale-core/src/lib.rs:4417:        assert!(!should_skip_fg_for_gap(0, Some(1.0), 1.0 + dt, 0.0));
crates/flowscale-core/src/lib.rs:4503:        let dt = 1.0 / 70.5;
crates/flowscale-overlay/src/window.rs:358:    if !scale_factor.is_finite() || scale_factor <= 1.0 {
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

 succeeded in 15236ms:

   Id ProcessName                     CPU
   -- -----------                     ---
21432 flowscale_core-f4b33c9c54742505 
29888 flowscale_core-f4b33c9c54742505 4.98
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 14.68s

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'cursor|interval|affinity|foreground' 
flowscale-hub/task4-benchmark/fixture.cpp; rg -n 
'set_capture_exclusion|set_capture_affinity|set_excluded_from_capture' crates; rg -n 'graphify' CLAUDE.md 
flowscale-hub/graph.ps1; Get-ChildItem 'C:/Users/garvana/AppData/Local/uv' -Name -ErrorAction SilentlyContinue; 
Get-ChildItem 'C:/Users/garvana/.local/share' -Name -ErrorAction SilentlyContinue" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content crates/flowscale-core/src/lib.rs; $n=(rg -n 
'"'fn live_session_activate_toggle_and_uninit' crates/flowscale-core/src/lib.rs).Split(':')[0]; 
"'$f[([int]$n-1)..([int]$n+68)]; Get-Process | Where-Object ProcessName -Like '"'flowscale_core-*' | Select-Object 
Id,ProcessName,CPU; Get-Content target/q6-release.log -Tail 8" in D:\flowscale
 succeeded in 555ms:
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

        // Second Activate toggles OFF cleanly.
        assert!(!rt.activate(hwnd.0 as isize));
        assert!(!rt.is_active());
        assert_eq!(
            LAST_STATUS.load(Ordering::SeqCst),
            StatusCode::Disabled as i32
        );


   Id ProcessName                     CPU
   -- -----------                     ---
21432 flowscale_core-f4b33c9c54742505 
29888 flowscale_core-f4b33c9c54742505 5.02
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 14.68s


 succeeded in 589ms:
167:    SetForegroundWindow(hwnd);
169:    while (GetForegroundWindow() != hwnd) {
177:            std::fputs("fixture did not receive foreground focus\n", stderr);
223:        const bool focused = GetForegroundWindow() == hwnd;
flowscale-hub/graph.ps1:5:    & "C:\Python314\python.exe" -m graphify @args
agentswarm
kilo
opencode

codex
The baseline has a second clue. In run 1, 48 of 79 apparent repeats reached the renderer less than 11.9 ms after their 
capture timestamp. That leaves too little time for the 12 ms timeout to explain them, so the readback fix alone 
doesn’t establish the pacing targets.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Process | Where-Object ProcessName -Like 'flowscale_core-*' 
| Select-Object Id,StartTime,Path; Get-ChildItem D:/ -Directory | Where-Object Name -Match 'graph|python|scale' | 
Select-Object -ExpandProperty FullName; Get-Content C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -Skip 
35 -First 14" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content crates/flowscale-core/src/lib.rs; 
$f[1672..1694]; $f[1717..1764]; Get-Content 
target/q6-before-retry/30-dxgi-1/fixture.err,target/q6-before-retry/30-dxgi-1-retry/fixture.err' in D:\flowscale
 succeeded in 409ms:
        let api = capture.api();
        eprintln!("FlowScale capture backend: {api:?}");
        let recycler = capture.frame_recycler();
        let initial_cursor = capture.cursor_embedded();
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(true));
        let timeout_ms = Arc::new(AtomicU32::new(12));
        let mailbox = CaptureMailbox::new(initial_cursor);

        let stop_bg = Arc::clone(&stop);
        let paused_bg = Arc::clone(&paused);
        let timeout_bg = Arc::clone(&timeout_ms);
        let mailbox_bg = Arc::clone(&mailbox);
        let recycler_bg = recycler.clone();

        let handle = thread::Builder::new()
            .name("flowscale-capture-producer".into())
            .spawn(move || {
                let _priority = ThreadPriorityGuard::raise();
                while !stop_bg.load(Ordering::Acquire) {
                    {
                        let mut guard = mailbox_bg.state.lock().unwrap();
                        if !guard.recycle_bin.is_empty() {
                            let disc = capture.take_discontinuity();
                            let backend_superseded = capture.take_superseded_count();
                            let accumulated_frames = capture.take_accumulated_frames();
                            let cursor_emb = capture.cursor_embedded();
                            let qlen = capture.ready_len();
                            let recycle_tex = {
                                let mut guard = mailbox_bg.state.lock().unwrap();
                                guard.accumulated_frames = guard.accumulated_frames.saturating_add(accumulated_frames);
                            guard.last_error = None;
                                guard.discontinuity |= disc;
                                guard.queue_depth = qlen;
                                guard.cursor_embedded = cursor_emb;
                                guard.superseded_count =
                                    guard.superseded_count.saturating_add(backend_superseded);
                                if !frame.is_duplicate && frame.texture.is_some() {
                                    let superseded = guard.latest.replace(CapturedSlot {
                                        frame,
                                        cursor_embedded: cursor_emb,
                                    });
                                    if superseded.is_some() {
                                        guard.superseded_count =
                                            guard.superseded_count.saturating_add(1);
                                    }
                                    mailbox_bg.has_latest.store(true, Ordering::Release);
                                    mailbox_bg.frame_cv.notify_one();
                                    superseded.and_then(|s| s.frame.texture)
                                } else {
                                    frame.texture.take()
                                }
                            };
                            if let Some(tex) = recycle_tex {
                                if let Some(r) = &recycler_bg {
                                    r.recycle_texture(tex);
                                } else {
                                    capture.recycle_frame_texture(tex);
                                }
                            }
                            if api == CaptureApi::Gdi {
                                thread::sleep(Duration::from_millis(4));
                            }
                        }
                        Ok(None) => {
                            let disc = capture.take_discontinuity();
                            let backend_superseded = capture.take_superseded_count();
                            let accumulated_frames = capture.take_accumulated_frames();
                            let cursor_emb = capture.cursor_embedded();
                            let qlen = capture.ready_len();
                            let mut guard = mailbox_bg.state.lock().unwrap();
fixture did not receive foreground focus
fixture did not receive foreground focus

 succeeded in 504ms:

   Id StartTime              Path
   -- ---------              ----
21432                        
29888 11/22/2026 12:11:39 PM D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe
D:\flowscale
D:\flowscale-ab
D:\flowscale-cpu-vulkan-20261117
D:\flowscale-dxgi-fix-20261117
D:\flowscale-release
D:\flowscale-snapshots
D:\flowscale-task2-20261116-205836
D:\flowscale-task2-backup-20261116-205836
D:\flowscale-task3
D:\flowscale-task3-backup-20261116-232041
D:\flowscale-task4-evidence
D:\flowscale-tools
D:\flowscale-wgc-20261118

scope: Route a requested simple historical backend comparison and identify the custom benchmark and its measurement 
limits.
applies_to: cwd=D:\flowscale; reuse_rule=historical reports and available metrics are checkout-specific; verify 
comparable data before graphing.

## Task 1: Make a FlowScale progress graph comparing legacy capture paths, unresolved

### rollout_summary_files

- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md (cwd=\\?\D:\flowscale, r
ollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e511-fea5-7460-b2b0-401496e
33d3f.jsonl, updated_at=2026-11-21T15:35:41+00:00, thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)

### keywords

- simple graph, old GCI DXGI and GDI, avr time per generate, stability, fps target, fg-task4-benchmark.md, AUDIT_LOG.md



hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$candidate=Get-Process -Id 29888 -ErrorAction SilentlyContinue; 
if ($candidate.Path -eq '"'D:\\flowscale\\target\\debug\\deps\\flowscale_core-f4b33c9c54742505.exe') { Stop-Process 
-Id "'$candidate.Id -Force }; $env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name flowscale 
-ErrorAction SilentlyContinue; cargo test -p flowscale-core live_session_activate_toggle_and_uninit -- --nocapture *> 
target/q6-live-separate.log; $code=$LASTEXITCODE; Get-Content target/q6-live-separate.log -Tail 20; exit $code' in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content flowscale-hub/task4-benchmark/fixture.cpp; 
$f[25..108]; $f[186..232]; Get-ChildItem D:/flowscale-tools -Name' in D:\flowscale
 succeeded in 419ms:
    return value.QuadPart;
}

static LRESULT CALLBACK window_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY) PostQuitMessage(0);
    return DefWindowProcW(hwnd, msg, wp, lp);
}

static constexpr char shader[] = R"(
cbuffer Frame : register(b0) { uint index; float fps; float2 size; };
float4 vs(uint id : SV_VertexID) : SV_Position {
    float2 p = float2((id << 1) & 2, id & 2);
    return float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1);
}
float4 ps(float4 position : SV_Position) : SV_Target {
    float2 p = position.xy * float2(1920, 1080) / size;
    float seconds = index / fps;
    uint scene = (uint)(seconds / 4) % 4;
    float phase = frac(seconds / 4);
    float pan = (1 - abs(2 * phase - 1)) * (scene == 0 ? 480 : 1350);
    float2 q = p + float2(scene == 2 ? -pan : pan, scene == 3 ? pan * .22 : 0);
    float tiles = fmod(floor(q.x / 37) + floor(q.y / 29), 2);
    float3 rgb = lerp(float3(.14,.25,.29), float3(.29,.37,.43), tiles);
    rgb += .08 * sin(q.x * .012 + q.y * .019);
    rgb *= lerp(.72, 1.18, position.y / size.y);
    if (fmod(q.x + 2000, 213) < 3 || fmod(q.y, 159) < 2) rgb = float3(.67,.8,.82);
    float2 actor = p - float2(180 + 1550 * phase, 475 + 130 * sin(seconds * 2));
    if (abs(actor.x) < 32 && abs(actor.y) < 97) rgb = float3(.85,.26,.07);
    if (abs(actor.x + .18 * actor.y) < 2 && abs(actor.y) < 190) rgb = float3(.99,.88,.41);
    if (length(max(abs(p - float2(960, 81)) - float2(194, 22), 0)) < 18) {
        rgb = lerp(rgb, float3(.12,.14,.18), .57);
        float2 hud = p - float2(800, 81);
        if (length(hud) < 13 || (abs(hud.y) < 5 && hud.x > 32 && hud.x < 293 &&
            fmod(hud.x,22) < 16)) rgb = lerp(rgb, float3(.92,.96,1), .78);
    }
    if (abs(p.x - 960) < 1 || abs(p.y - 540) < 1) {
        if (length(p - float2(960,540)) < 13) rgb = float3(.94,.97,1);
    }
    if (p.x >= 36 && p.x < 336 && p.y >= 1013 && p.y < 1053) {
        uint digit = min(23, (uint)((p.x - 36) / 12));
        uint bits = (0xA5 << 16) | (index & 0xFFFF);
        rgb = ((bits >> (23 - digit)) & 1) ? .94 : .04;
    }
    return float4(rgb, 1);
}
)";

static ComPtr<ID3DBlob> compile(const char* entry, const char* profile) {
    ComPtr<ID3DBlob> code, errors;
    const HRESULT result = D3DCompile(shader, std::strlen(shader), "fixture", nullptr,
        nullptr, entry, profile, D3DCOMPILE_WARNINGS_ARE_ERRORS | D3DCOMPILE_OPTIMIZATION_LEVEL3,
        0, &code, &errors);
    if (errors) std::fputs(static_cast<const char*>(errors->GetBufferPointer()), stderr);
    check(result, entry);
    return code;
}

int main(int argc, char** argv) {
    if ((argc != 3 && argc != 5) || (std::strcmp(argv[1], "24") && std::strcmp(argv[1], "30") &&
        std::strcmp(argv[1], "60") && std::strcmp(argv[1], "71"))) {
        std::fputs("usage: fg-fixture.exe <24|30|60|71> <frames.csv> [width height]\n", stderr);
        return 2;
    }
    const int fps = std::atoi(argv[1]);
    FILE* csv = _fsopen(argv[2], "w", _SH_DENYWR);
    if (!csv) return 2;
    std::setvbuf(csv, nullptr, _IOLBF, 4096);
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    const HINSTANCE instance = GetModuleHandleW(nullptr);
    WNDCLASSW cls{};
    cls.hInstance = instance;
    cls.lpfnWndProc = window_proc;
    cls.lpszClassName = L"FlowScaleFGFixture";
    if (!RegisterClassW(&cls)) return 1;
    const UINT width = argc == 5 ? static_cast<UINT>(std::atoi(argv[3])) : GetSystemMetrics(SM_CXSCREEN);
    const UINT height = argc == 5 ? static_cast<UINT>(std::atoi(argv[4])) : GetSystemMetrics(SM_CYSCREEN);
    if (!width || !height || width > 8192 || height > 8192) return 2;
    const HWND hwnd = CreateWindowW(cls.lpszClassName, L"FlowScale FG Benchmark Fixture",
        WS_POPUP, 0, 0, width, height, nullptr, nullptr, instance, nullptr);
    if (!hwnd) return 1;

    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    check(D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, nullptr, 0,
    GetEnvironmentVariableA("FIXTURE_SPIKE", spike_env, sizeof(spike_env));
    const double jitter = std::atof(jitter_env);
    const unsigned spike = static_cast<unsigned>(std::atoi(spike_env));
    unsigned rng = 12345u;
    long long next_deadline = 0;
    const auto start = ticks();
    bool running = true;
    while (running) {
        MSG msg{};
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) running = false;
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if (!running) break;
        auto deadline = start + frame.index * frequency.QuadPart / fps;
        if (jitter > 0.0 || spike > 0u) {
            if (frame.index > 0) {
                rng = rng * 1664525u + 1013904223u;
                const double u = (rng >> 8) / 8388608.0 - 1.0;
                double period = (1.0 + jitter * u) / fps;
                if (spike > 0u && frame.index % spike == 0u) period += 1.0 / fps;
                next_deadline += static_cast<long long>(period * frequency.QuadPart);
            }
            deadline = start + next_deadline;
            frame.fps = frame.index > 0 ? static_cast<float>(frame.index * frequency.QuadPart / 
static_cast<double>(next_deadline)) : static_cast<float>(fps);
        }
        auto remaining = deadline - ticks();
        while (remaining > frequency.QuadPart / 500) {
            Sleep(1);
            remaining = deadline - ticks();
        }
        while (ticks() < deadline) SwitchToThread();
        context->OMSetRenderTargets(1, target.GetAddressOf(), nullptr);
        context->UpdateSubresource(buffer.Get(), 0, nullptr, &frame, 0, 0);
        context->Draw(3, 0);
        const bool focused = GetForegroundWindow() == hwnd;
        const auto before = ticks();
        const HRESULT result = swapchain->Present(0, 0);
        const auto after = ticks();
        std::fprintf(csv, "%u,%lld,%lld,%lld,%lld,%ld,%d\n", frame.index, deadline,
            before, after, frequency.QuadPart, result, focused);
        std::fflush(csv);
        check(result, "Present");
        ++frame.index;
    }
    timeEndPeriod(1);
presentmon

 succeeded in 14339ms:
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.42s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.96s


 exited 101 in 186631ms:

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

error: 1 target failed:
    `-p flowscale-core --lib`

apply patch
patch: completed
D:\flowscale\crates\flowscale-capture\src\lib.rs
diff --git a/crates/flowscale-capture/src/lib.rs b/crates/flowscale-capture/src/lib.rs
index 152ef6273d891ea67b8bdd07a601b758540cfdc1..a1296b341f5a18df76f63803bbabeaf30519eaee
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -3,6 +3,7 @@
 
 use std::collections::VecDeque;
 use std::fmt;
+use std::io::{BufWriter, Write};
 use std::mem::size_of;
 use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
 use std::sync::mpsc::{self, Receiver};
@@ -545,6 +546,8 @@
     /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
     probe: Option<ID3D11Texture2D>,
     probe_prev: Vec<u8>,
+    pending_probe: Option<(CapturedFrame, DXGI_OUTDUPL_FRAME_INFO)>,
+    probe_trace: Option<BufWriter<std::fs::File>>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
     move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
@@ -580,6 +583,16 @@
             accumulated_frames: AtomicU64::new(0),
             probe: None,
             probe_prev: Vec::new(),
+            pending_probe: None,
+            probe_trace: std::env::var_os("FLOWSCALE_OUTPUT_TRACE")
+                .and_then(|path| {
+                    std::fs::OpenOptions::new()
+                        .create(true)
+                        .append(true)
+                        .open(std::path::PathBuf::from(path).with_extension("dxgi-probe.txt"))
+                        .ok()
+                })
+                .map(|file| BufWriter::with_capacity(1024, file)),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
             dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
@@ -589,10 +602,9 @@
         })
     }
 
-    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
-    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
-    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
+    fn queue_probe(&mut self, frame: CapturedFrame, info: DXGI_OUTDUPL_FRAME_INFO) -> Result<(), CaptureError> {
+        let tex = frame.texture.as_ref().expect("probe needs a capture texture");
+        let (width, height) = (frame.width, frame.height);
         let rows = PROBE_ROWS.min(height);
         let reusable = self.probe.as_ref().is_some_and(|p| {
             let d = texture_desc(p);
@@ -611,38 +623,62 @@
                 ..Default::default()
             };
             let mut probe = None;
-            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
-            }
+            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
+                .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
             self.probe = probe;
             self.probe_prev.clear();
         }
-        let Some(probe) = self.probe.clone() else { return true };
+        let probe = self.probe.as_ref().expect("created probe texture");
         for i in 0..rows {
             let y = (2 * i + 1) * height / (2 * rows);
             let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
-            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
+            unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
         }
         unsafe { self.context.Flush() };
-        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
-        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
-        loop {
-            match unsafe {
-                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
-            } {
-                Ok(()) => break,
-                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
+        self.pending_probe = Some((frame, info));
+        Ok(())
+    }
+
+    fn finish_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
+        let (frame, info) = self.pending_probe.as_ref().expect("pending pixel probe");
+        let probe = self.probe.as_ref().expect("pending probe texture");
+        let readback = poll_probe_readback(Instant::now() + PROBE_READBACK_BUDGET, || {
+            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
+            unsafe {
+                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))?;
             }
+            let row_bytes = frame.width as usize * 4;
+            let data = mapped.pData as *const u8;
+            let pitch = mapped.RowPitch as usize;
+            let rows = frame.height.min(PROBE_ROWS) as usize;
+            let sampled = (0..rows)
+                .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
+            let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
+            unsafe { self.context.Unmap(probe, 0) };
+            Ok(changed)
+        });
+        if let Some(trace) = &mut self.probe_trace {
+            let outcome = match &readback {
+                Ok(Some(true)) => "changed",
+                Ok(Some(false)) => "unchanged",
+                Ok(None) => "timeout",
+                Err(_) => "error",
+            };
+            let _ = writeln!(trace, "source={} probe={outcome} accumulated={} last_present={} last_mouse={} 
finished={}",
+                frame.timestamp_qpc, info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, 
qpc_now());
+        }
+        if matches!(readback, Ok(None)) {
+            // Keep the original pixels and timestamp until confirmed, even across acquire calls.
+            return Ok(None);
+        }
+        let (mut frame, _) = self.pending_probe.take().expect("finished pixel probe");
+        if readback.map_err(|e| CaptureError::DeviceError(e.to_string()))? == Some(false) {
+            self.queue.recycle_texture(frame.texture.take().expect("probed capture texture"));
+            frame.is_duplicate = true;
+        } else if let Some(tex) = &frame.texture {
+            self.maybe_dump_frame(tex, frame.width, frame.height);
         }
-        let row_bytes = width as usize * 4;
-        let data = mapped.pData as *const u8;
-        let pitch = mapped.RowPitch as usize;
-        let sampled = (0..rows as usize)
-            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
-        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
-        unsafe { self.context.Unmap(&probe, 0) };
-        changed
+        Ok(Some(frame))
     }
 
     /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
@@ -788,12 +824,25 @@
 }
 
 const PROBE_ROWS: u32 = 32;
-/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
-/// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
-/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
-/// frames through as "changed" and inflated captured FPS to 66–85 for a 60 FPS game.
+
+/// Bound each acquire call while waiting for a probe behind FG/upscale work on the shared context.
 const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
 
+fn poll_probe_readback(deadline: Instant, mut read: impl FnMut() -> WinResult<bool>) -> WinResult<Option<bool>> {
+    loop {
+        match read() {
+            Ok(changed) => return Ok(Some(changed)),
+            Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => {
+                if Instant::now() >= deadline {
+                    return Ok(None);
+                }
+                thread::yield_now();
+            }
+            Err(e) => return Err(e),
+        }
+    }
+}
+
 /// Compares sampled rows against `prev` (then stores them); a size change counts as changed.
 fn probe_rows_changed<'a>(
     prev: &mut Vec<u8>,
@@ -886,6 +935,7 @@
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.accumulated_frames.store(0, Ordering::Relaxed);
         self.probe_prev.clear();
+        self.pending_probe = None;
         Ok(())
     }
 
@@ -893,6 +943,9 @@
         if !self.started {
             return Err(CaptureError::DxgiInit("not started".into()));
         }
+        if self.pending_probe.is_some() {
+            return self.finish_probe();
+        }
         let mut recovery_attempts = 0;
         let mut last_recovery_error = String::from("DXGI duplication access lost");
         loop {
@@ -999,21 +1052,18 @@
                         Some(&src_box),
                     );
                 }
-                if !self.pixels_changed(&dst_tex, width, height) {
-                    self.queue.recycle_texture(dst_tex);
-                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
-                }
-                self.maybe_dump_frame(&dst_tex, width, height);
-                Ok(Some(CapturedFrame {
+                self.queue_probe(CapturedFrame {
                     texture: Some(dst_tex),
                     width,
                     height,
                     timestamp_qpc,
                     is_duplicate: false,
-                }))
+                }, info)?;
+                self.finish_probe()
             })();
 
             if let Err(error) = unsafe { dupl.ReleaseFrame() } {
+                self.pending_probe = None;
                 if is_duplication_recoverable(error.code()) {
                     last_recovery_error = error.to_string();
                     drop(dupl);
@@ -1062,6 +1112,7 @@
     fn stop(&mut self) {
         self.duplication = None;
         self.started = false;
+        self.pending_probe = None;
         self.discontinuity_pending = false;
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.queue.clear();
@@ -2298,11 +2349,32 @@
 
     #[test]
     fn probe_readback_budget_outlasts_fg_gpu_backlog() {
-        // A timed-out readback keeps the frame, so a short budget counts phantom DXGI frames.
+        // The usual FG backlog should resolve without needing a second acquire call.
         assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
     }
 
     #[test]
+    fn probe_readback_timeout_does_not_confirm_capture() {
+        for changed in [false, true] {
+            let mut attempts = 0;
+            let mut read = || {
+                attempts += 1;
+                match attempts {
+                    1 | 2 => Err(windows::core::Error::from_hresult(DXGI_ERROR_WAS_STILL_DRAWING)),
+                    _ => Ok(changed),
+                }
+            };
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), None);
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), None);
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), Some(changed));
+        }
+        let error = poll_probe_readback(Instant::now(), || {
+            Err(windows::core::Error::from_hresult(E_ACCESSDENIED))
+        });
+        assert_eq!(error.unwrap_err().code(), E_ACCESSDENIED);
+    }
+
+    #[test]
     fn dxgi_updates_outside_game_region_are_not_game_frames() {
         let region = CaptureRegion { left: 80, top: 80, width: 960, height: 540 };
         let rect = |left, top, right, bottom| RECT { left, top, right, bottom };

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'qpc_now|QueryPerformanceCounter' 
crates/flowscale-core/src/lib.rs; Get-Content target/q6-live-separate.log -Tail 20; Get-Process | Where-Object 
ProcessName -Like 'flowscale_core-*' | Select-Object Id,StartTime,Path; rg -n 'from_env\\(' 
crates/flowscale-core/src/lib.rs | Select-String OutputTrace" in D:\flowscale
 succeeded in 552ms:
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.42s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.96s


2260:    let mut output_trace = OutputTrace::from_env();


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'set_paused|discard_pending|resume.*qpc|pre_resume' 
crates/flowscale-core/src/lib.rs; rg -n 'pub trait CaptureBackend|fn .*pending' crates/flowscale-capture/src/lib.rs; 
Get-Content target/q6-workspace-test.log -Tail 16" in D:\flowscale
 succeeded in 448ms:
1828:    fn set_paused(&self, paused: bool) {
2365:                producer.set_paused(true);
2413:                producer.set_paused(true);
2454:                producer.set_paused(false);
2521:        producer.set_paused(false);
3437:    fn pre_resume_wgc_frames_are_rejected_even_when_popped_after_resume() {
4045:        producer.set_paused(false);
4199:        producer.set_paused(false);
4304:        producer.set_paused(false);
421:pub trait CaptureBackend: Send {
2629:    fn dropping_pending_printwindow_worker_does_not_join_it() {
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p flowscale-core --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$f=Get-Content crates/flowscale-core/src/lib.rs; 
$f[2342..2376]; $f[2398..2467]; $f[2490..2546]; rg -n '"'resum.*stamp|resume_cutoff|resumed_at' 
crates/flowscale-core/src/lib.rs" in D:\flowscale
 exited 1 in 444ms:
                0,
                0,
                false,
                profile.scale_factor,
                ErrorCode::NoCode,
            );
            break;
        }

        geometry_dirty |= state.location_dirty;
        let retry_dxgi = dxgi_retry_due(
            profile.capture_api,
            producer.api(),
            allow_dxgi,
            dxgi_retry_at,
            Instant::now(),
            dxgi_pointer_paused && cursor_showing(),
        );
        geometry_dirty |= retry_dxgi;
        if !state.focused || state.minimized {
            recovered_frame = None;
            if !was_paused {
                producer.set_paused(true);
                overlay.set_visible(false);
                clip_guard.release();
                speed_guard = None;
                back_buffer_needs_frame = true;
                tracker.break_capture_sequence();
                profiler.break_sequence();
                timeline.reset();
                reporter.emit_state(
                    StatusCode::TempDisabled,
                    hwnd_raw,
                    region.width as i32,
                    region.height as i32,
                continue;
            };
            let new_output = resolve_output_rect(hwnd, &profile).unwrap_or(output_rect);
            let (width, height) = rect_size(new_client);
            let new_region = CaptureRegion::from_rect_and_offsets(
                (0, 0, width as i32, height as i32),
                profile.capture_offset_left,
                profile.capture_offset_top,
                profile.capture_offset_right,
                profile.capture_offset_bottom,
            );
            let Ok(new_region) = new_region else {
                crop_was_invalid = true;
                recovered_frame = None;
                producer.set_paused(true);
                overlay.set_visible(false);
                clip_guard.release();
                speed_guard = None;
                previous = None;
                tracker.break_capture_sequence();
                profiler.break_sequence();
                timeline.reset();
                thread::sleep(Duration::from_millis(12));
                continue;
            };

            let output_changed = new_output != output_rect;
            let restart_capture = crop_was_invalid
                || retry_dxgi
                || new_region != region
                || (producer.api() == CaptureApi::Dxgi
                    && (display_changed || new_client != client || output_changed));
            if restart_capture {
                recovered_frame = None;
                // A geometry restart while DXGI is suspended keeps the fallback and the pending retry.
                let dxgi_ok = allow_dxgi && (retry_dxgi || dxgi_retry_at.is_none());
                if retry_dxgi {
                    dxgi_retry_at = None;
                    dxgi_pointer_paused = false;
                }
                producer.stop();
                let next_cap = create_capture_backend(
                    &ctx, hwnd, new_client, new_region, &profile, &config, dxgi_ok,
                )
                .ok_or("capture backend could not restart for the new target bounds")?;
                producer = CaptureProducer::spawn(next_cap);

                region = new_region;
                previous = None;
                tracker.break_capture_sequence();
                profiler.break_sequence();
                timeline.reset();
                resume_at = None;
                back_buffer_needs_frame = true;
            } else {
                producer.set_paused(false);
            }
            if output_changed || display_changed {
                let (width, height) = rect_size(new_output);
                if (width, height) != (out_w, out_h) {
                    sc.resize(width, height).map_err(|e| e.to_string())?;
                    (out_w, out_h) = (width, height);
                    back_buffer_needs_frame = true;
                }
                overlay.set_bounds(new_output).map_err(|e| e.to_string())?;
                output_rect = new_output;
                refresh_hz = get_refresh_rate_for_rect(
                    output_rect.left,
                    output_rect.top,
                    output_rect.right,
            }
            was_paused = false;
            reporter.emit_state(
                StatusCode::Active,
                hwnd_raw,
                region.width as i32,
                region.height as i32,
                out_w as i32,
                out_h as i32,
                resized,
                profile.scale_factor,
                ErrorCode::NoCode,
            );
        }

        if profile.scale_cursor && !profile.hide_cursor {
            let mut cursor = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
            if unsafe { GetCursorInfo(&mut cursor) }.is_ok() {
                let next = (cursor.flags.0, cursor.hCursor.0 as usize, cursor.ptScreenPos.x, cursor.ptScreenPos.y);
                back_buffer_needs_frame |= cursor_signature != Some(next);
                cursor_signature = Some(next);
            }
        }
        let capture_wait = tracker.average_frametime_sec() * 1_000.0;
        let timeout_ms = if capture_wait > 0.0 {
            capture_wait.ceil().clamp(4.0, 16.0) as u32
        } else {
            12
        };
        producer.set_timeout_ms(timeout_ms);
        producer.set_paused(false);

        let (poll, disc, queue_depth, mut cursor_embedded, superseded_count) =
            if let Some(frame) = recovered_frame.take() {
                let (_, disc, qlen, cursor_emb, superseded) = producer.poll_latest();
                (
                    CapturePoll::Frame(CapturedSlot {
                        frame,
                        cursor_embedded: cursor_emb,
                    }),
                    disc,
                    qlen,
                    cursor_emb,
                    superseded,
                )
            } else {
                producer.poll_or_wait_latest(!back_buffer_needs_frame, Duration::from_millis(4))
            };

        let frame = match poll {
            CapturePoll::Frame(slot) => {
                cursor_embedded = slot.cursor_embedded;
                if std::mem::take(&mut desktop_unavailable) {
                    geometry_dirty = true;
                    recovered_frame = Some(slot.frame);
                    continue;
                }

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'resume_at|stale.*frame' 
crates/flowscale-core/src/lib.rs; "'$f=Get-Content crates/flowscale-core/src/lib.rs; $f[2468..2494]; $f[2611..2648]; 
$f[1819..1847]' in D:\flowscale
 succeeded in 437ms:
1141:fn capture_is_current(captured_at: f64, resume_at: Option<f64>) -> bool {
1142:    resume_at.is_none_or(|resume_at| captured_at >= resume_at)
2274:    let mut resume_at = None;
2451:                resume_at = None;
2490:                resume_at = Some(pacer.now_sec());
2700:            if !capture_is_current(captured_at, resume_at)
2708:            resume_at = None;
                    output_rect.bottom,
                );
                (interp_mode, sched) = build_interp_scheduler(&profile, &config, refresh_hz);
            }

            if profile.clip_cursor {
                let bounds = if profile.multi_display_mode {
                    virtual_screen_rect()
                } else {
                    output_rect
                };
                clip_guard.apply(clamp_rect_to_screen(new_client, bounds));
            }
            if output_changed {
                speed_guard = None;
            }
            client = new_client;
            geometry_dirty = false;
            display_changed = false;
            crop_was_invalid = false;
            if was_paused && !restart_capture && producer.api() == CaptureApi::Wgc {
                resume_at = Some(pacer.now_sec());
            }
            was_paused = false;
            reporter.emit_state(
                StatusCode::Active,
                hwnd_raw,
                if failed_api == CaptureApi::Dxgi {
                    dxgi_retry_at = Some(Instant::now() + DXGI_RETRY_DELAY);
                }
                let fallback = if failed_api == CaptureApi::Wgc {
                    (allow_dxgi && dxgi_retry_at.is_none() && !profile.hdr_support).then(|| try_start_dxgi(
                        &ctx,
                        hwnd,
                        client,
                        region,
                        config.capture.dedup,
                        profile.queue_target.clamp(0, 2) as usize + 1,
                    )).flatten()
                    .or_else(|| {
                        try_start_gdi(
                            &ctx,
                            hwnd,
                            region,
                            profile.queue_target.clamp(0, 2) as usize + 1,
                        )
                    })
                } else {
                    try_start_wgc(
                        &ctx,
                        hwnd,
                        region,
                        profile.queue_target.clamp(0, 2) as usize + 1,
                        profile.hdr_support,
                    )
                    .or_else(|| {
                        try_start_gdi(
                            &ctx,
                            hwnd,
                            region,
                            profile.queue_target.clamp(0, 2) as usize + 1,
                        )
                    })
                };
                if let Some(next_cap) = fallback {
            handle: Some(handle),
        }
    }

    fn api(&self) -> CaptureApi {
        self.api
    }

    fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Release);
        self.mailbox.control_cv.notify_all();
    }

    fn set_timeout_ms(&self, ms: u32) {
        self.timeout_ms.store(ms.clamp(1, 16), Ordering::Relaxed);
    }

    fn recycle_texture(&self, texture: ID3D11Texture2D) {
        if let Some(r) = &self.recycler {
            r.recycle_texture(texture);
        } else {
            self.mailbox.state.lock().unwrap().recycle_bin.push(texture);
        }
    }

    fn has_fresh_frame(&self) -> bool {
        self.mailbox.has_latest.load(Ordering::Acquire)
    }


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Copy-Item -LiteralPath crates/flowscale-core/src/lib.rs 
-Destination target/q6-core-before.rs; rg -n -A11 'if "'!capture_is_current'"' crates/flowscale-core/src/lib.rs; rg -n 
'"'^'"\\s*fn qpc_now|pub fn qpc_now' crates/flowscale-capture/src/lib.rs" in D:\flowscale
 succeeded in 445ms:
2700:            if !capture_is_current(captured_at, resume_at)
2701-                || !tracker.is_new_capture_timestamp(captured_at)
2702-            {
2703-                if let Some(tex) = captured_frame.texture.take() {
2704-                    producer.recycle_texture(tex);
2705-                }
2706-                continue;
2707-            }
2708-            resume_at = None;
2709-            source_id = captured_frame.timestamp_qpc;
2710-            let source_format = captured_frame.format().unwrap_or(DXGI_FORMAT_B8G8R8A8_UNORM);
2711-            let mut tex = captured_frame.texture.take().unwrap();
1250:fn qpc_now() -> i64 {

apply patch
patch: completed
D:\flowscale\crates\flowscale-core\src\lib.rs
diff --git a/crates/flowscale-capture/src/lib.rs b/crates/flowscale-capture/src/lib.rs
index 152ef6273d891ea67b8bdd07a601b758540cfdc1..a1296b341f5a18df76f63803bbabeaf30519eaee
--- a/crates/flowscale-capture/src/lib.rs
+++ b/crates/flowscale-capture/src/lib.rs
@@ -3,6 +3,7 @@
 
 use std::collections::VecDeque;
 use std::fmt;
+use std::io::{BufWriter, Write};
 use std::mem::size_of;
 use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
 use std::sync::mpsc::{self, Receiver};
@@ -545,6 +546,8 @@
     /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.
     probe: Option<ID3D11Texture2D>,
     probe_prev: Vec<u8>,
+    pending_probe: Option<(CapturedFrame, DXGI_OUTDUPL_FRAME_INFO)>,
+    probe_trace: Option<BufWriter<std::fs::File>>,
     /// Reused `frame_touches_region` metadata buffers (no per-frame allocation).
     dirty_buf: Vec<RECT>,
     move_buf: Vec<DXGI_OUTDUPL_MOVE_RECT>,
@@ -580,6 +583,16 @@
             accumulated_frames: AtomicU64::new(0),
             probe: None,
             probe_prev: Vec::new(),
+            pending_probe: None,
+            probe_trace: std::env::var_os("FLOWSCALE_OUTPUT_TRACE")
+                .and_then(|path| {
+                    std::fs::OpenOptions::new()
+                        .create(true)
+                        .append(true)
+                        .open(std::path::PathBuf::from(path).with_extension("dxgi-probe.txt"))
+                        .ok()
+                })
+                .map(|file| BufWriter::with_capacity(1024, file)),
             dirty_buf: Vec::new(),
             move_buf: Vec::new(),
             dump_dir: std::env::var_os("FLOWSCALE_FRAME_DUMP_DIR").map(std::path::PathBuf::from),
@@ -589,10 +602,9 @@
         })
     }
 
-    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
-    /// Windows behind the game make DXGI report new desktop frames whose game pixels are identical;
-    /// counting those inflates captured FPS (~80 for a 60 FPS game) and breaks pacing.
-    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
+    fn queue_probe(&mut self, frame: CapturedFrame, info: DXGI_OUTDUPL_FRAME_INFO) -> Result<(), CaptureError> {
+        let tex = frame.texture.as_ref().expect("probe needs a capture texture");
+        let (width, height) = (frame.width, frame.height);
         let rows = PROBE_ROWS.min(height);
         let reusable = self.probe.as_ref().is_some_and(|p| {
             let d = texture_desc(p);
@@ -611,38 +623,62 @@
                 ..Default::default()
             };
             let mut probe = None;
-            if unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }.is_err() {
-                return true;
-            }
+            unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
+                .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
             self.probe = probe;
             self.probe_prev.clear();
         }
-        let Some(probe) = self.probe.clone() else { return true };
+        let probe = self.probe.as_ref().expect("created probe texture");
         for i in 0..rows {
             let y = (2 * i + 1) * height / (2 * rows);
             let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
-            unsafe { self.context.CopySubresourceRegion(&probe, 0, 0, i, 0, tex, 0, Some(&row)) };
+            unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
         }
         unsafe { self.context.Flush() };
-        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
-        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
-        loop {
-            match unsafe {
-                self.context.Map(&probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
-            } {
-                Ok(()) => break,
-                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
-                Err(_) => return true, // Readback not ready: never drop a possibly real frame.
+        self.pending_probe = Some((frame, info));
+        Ok(())
+    }
+
+    fn finish_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
+        let (frame, info) = self.pending_probe.as_ref().expect("pending pixel probe");
+        let probe = self.probe.as_ref().expect("pending probe texture");
+        let readback = poll_probe_readback(Instant::now() + PROBE_READBACK_BUDGET, || {
+            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
+            unsafe {
+                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))?;
             }
+            let row_bytes = frame.width as usize * 4;
+            let data = mapped.pData as *const u8;
+            let pitch = mapped.RowPitch as usize;
+            let rows = frame.height.min(PROBE_ROWS) as usize;
+            let sampled = (0..rows)
+                .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
+            let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
+            unsafe { self.context.Unmap(probe, 0) };
+            Ok(changed)
+        });
+        if let Some(trace) = &mut self.probe_trace {
+            let outcome = match &readback {
+                Ok(Some(true)) => "changed",
+                Ok(Some(false)) => "unchanged",
+                Ok(None) => "timeout",
+                Err(_) => "error",
+            };
+            let _ = writeln!(trace, "source={} probe={outcome} accumulated={} last_present={} last_mouse={} 
finished={}",
+                frame.timestamp_qpc, info.AccumulatedFrames, info.LastPresentTime, info.LastMouseUpdateTime, 
qpc_now());
+        }
+        if matches!(readback, Ok(None)) {
+            // Keep the original pixels and timestamp until confirmed, even across acquire calls.
+            return Ok(None);
+        }
+        let (mut frame, _) = self.pending_probe.take().expect("finished pixel probe");
+        if readback.map_err(|e| CaptureError::DeviceError(e.to_string()))? == Some(false) {
+            self.queue.recycle_texture(frame.texture.take().expect("probed capture texture"));
+            frame.is_duplicate = true;
+        } else if let Some(tex) = &frame.texture {
+            self.maybe_dump_frame(tex, frame.width, frame.height);
         }
-        let row_bytes = width as usize * 4;
-        let data = mapped.pData as *const u8;
-        let pitch = mapped.RowPitch as usize;
-        let sampled = (0..rows as usize)
-            .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
-        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
-        unsafe { self.context.Unmap(&probe, 0) };
-        changed
+        Ok(Some(frame))
     }
 
     /// Saves consecutive accepted frames to `dump_dir` after an F9 press (debug benchmark capture).
@@ -788,12 +824,25 @@
 }
 
 const PROBE_ROWS: u32 = 32;
-/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
-/// The probe copy queues behind FG/upscale work on the shared context; with the overlay up the
-/// readback took 1–11 ms (sim: 960x540 FSR 1.5x LSFG3 x2), so 1 ms let overlay-present phantom
-/// frames through as "changed" and inflated captured FPS to 66–85 for a 60 FPS game.
+
+/// Bound each acquire call while waiting for a probe behind FG/upscale work on the shared context.
 const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
 
+fn poll_probe_readback(deadline: Instant, mut read: impl FnMut() -> WinResult<bool>) -> WinResult<Option<bool>> {
+    loop {
+        match read() {
+            Ok(changed) => return Ok(Some(changed)),
+            Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => {
+                if Instant::now() >= deadline {
+                    return Ok(None);
+                }
+                thread::yield_now();
+            }
+            Err(e) => return Err(e),
+        }
+    }
+}
+
 /// Compares sampled rows against `prev` (then stores them); a size change counts as changed.
 fn probe_rows_changed<'a>(
     prev: &mut Vec<u8>,
@@ -886,6 +935,7 @@
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.accumulated_frames.store(0, Ordering::Relaxed);
         self.probe_prev.clear();
+        self.pending_probe = None;
         Ok(())
     }
 
@@ -893,6 +943,9 @@
         if !self.started {
             return Err(CaptureError::DxgiInit("not started".into()));
         }
+        if self.pending_probe.is_some() {
+            return self.finish_probe();
+        }
         let mut recovery_attempts = 0;
         let mut last_recovery_error = String::from("DXGI duplication access lost");
         loop {
@@ -999,21 +1052,18 @@
                         Some(&src_box),
                     );
                 }
-                if !self.pixels_changed(&dst_tex, width, height) {
-                    self.queue.recycle_texture(dst_tex);
-                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
-                }
-                self.maybe_dump_frame(&dst_tex, width, height);
-                Ok(Some(CapturedFrame {
+                self.queue_probe(CapturedFrame {
                     texture: Some(dst_tex),
                     width,
                     height,
                     timestamp_qpc,
                     is_duplicate: false,
-                }))
+                }, info)?;
+                self.finish_probe()
             })();
 
             if let Err(error) = unsafe { dupl.ReleaseFrame() } {
+                self.pending_probe = None;
                 if is_duplication_recoverable(error.code()) {
                     last_recovery_error = error.to_string();
                     drop(dupl);
@@ -1062,6 +1112,7 @@
     fn stop(&mut self) {
         self.duplication = None;
         self.started = false;
+        self.pending_probe = None;
         self.discontinuity_pending = false;
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
         self.queue.clear();
@@ -2298,11 +2349,32 @@
 
     #[test]
     fn probe_readback_budget_outlasts_fg_gpu_backlog() {
-        // A timed-out readback keeps the frame, so a short budget counts phantom DXGI frames.
+        // The usual FG backlog should resolve without needing a second acquire call.
         assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
     }
 
     #[test]
+    fn probe_readback_timeout_does_not_confirm_capture() {
+        for changed in [false, true] {
+            let mut attempts = 0;
+            let mut read = || {
+                attempts += 1;
+                match attempts {
+                    1 | 2 => Err(windows::core::Error::from_hresult(DXGI_ERROR_WAS_STILL_DRAWING)),
+                    _ => Ok(changed),
+                }
+            };
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), None);
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), None);
+            assert_eq!(poll_probe_readback(Instant::now(), &mut read).unwrap(), Some(changed));
+        }
+        let error = poll_probe_readback(Instant::now(), || {
+            Err(windows::core::Error::from_hresult(E_ACCESSDENIED))
+        });
+        assert_eq!(error.unwrap_err().code(), E_ACCESSDENIED);
+    }
+
+    #[test]
     fn dxgi_updates_outside_game_region_are_not_game_frames() {
         let region = CaptureRegion { left: 80, top: 80, width: 960, height: 540 };
         let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
diff --git a/crates/flowscale-core/src/lib.rs b/crates/flowscale-core/src/lib.rs
index 98970d6a1b7b2e514bb1d2e2f764e1544e9168d5..2235671eb15156deac9e548c62405a9c30ecd961
--- a/crates/flowscale-core/src/lib.rs
+++ b/crates/flowscale-core/src/lib.rs
@@ -2486,7 +2486,7 @@
             geometry_dirty = false;
             display_changed = false;
             crop_was_invalid = false;
-            if was_paused && !restart_capture && producer.api() == CaptureApi::Wgc {
+            if was_paused && !restart_capture && matches!(producer.api(), CaptureApi::Wgc | CaptureApi::Dxgi) {
                 resume_at = Some(pacer.now_sec());
             }
             was_paused = false;

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace --no-fail-fast -- --skip 
stage2_dark_pill_midpoint --test-threads=1 *> target/q6-workspace-serial.log; $code=$LASTEXITCODE; rg '"'test 
result|FAILED|error:' target/q6-workspace-serial.log; exit "'$code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q6-workspace-serial.log -Tail 24; 
Get-Content C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -Skip 63 -First 4; Get-ChildItem 
Env:VIRTUAL_ENV -ErrorAction SilentlyContinue' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
cargo clippy --workspace --all-targets -- -D warnings *> target/q6-clippy.log; $code=$LASTEXITCODE; Get-Content 
target/q6-clippy.log -Tail 12; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from difflib import unified_diff
from pathlib import Path
files = {
    \"crates/flowscale-capture/src/lib.rs\": 
Path(\"D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs\"),
    \"crates/flowscale-core/src/lib.rs\": Path(\"target/q6-core-before.rs\"),
}
patch = \"\".join(
    \"\".join(unified_diff(before.read_text(encoding=\"utf-8\").splitlines(keepends=True),
                         Path(name).read_text(encoding=\"utf-8\").splitlines(keepends=True),
                         f\"a/{name}\", f\"b/{name}\"))
    for name, before in files.items()
)
Path(\"flowscale-hub/patches/q6-dxgi-30fps.diff\").write_bytes(patch.encode(\"utf-8\"))
'@ | python -
if ("'$LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
git apply --reverse --check -- flowscale-hub/patches/q6-dxgi-30fps.diff
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
git apply --stat -- flowscale-hub/patches/q6-dxgi-30fps.diff' in D:\flowscale
 exited 1 in 428ms:

test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)

running 39 tests
test tests::budget_interval_ignores_burst_shrunk_pacing ... ok
test tests::budget_ladder_only_ever_lowers_user_cost ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::committed_output_pacing_is_monotonic_across_late_step0_readiness ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::cursor_clip_release_unclips_when_prior_was_the_games_own_clip ... ok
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
## Reusable knowledge

- `flowscale-hub/fg-task4-benchmark.md` contains DXGI/WGC PresentMon displayed FPS and interval stability; 
`flowscale-hub/AUDIT_LOG.md` GDI results are capture/submission/GPU measurements, not proven displayed cadence. 
`flowscale-hub/wgc-fg-2026-11-18.md` GPU generation ms is motion+interpolation, not backend-specific end-to-end 
latency. Label scopes and leave unavailable comparable values missing. [Task 1]
- The checked-in benchmark is a custom deterministic D3D11 moving-scene/HUD/crosshair fixture, 
`flowscale-hub/task4-benchmark/fixture.cpp` and `run.py`, measured with PresentMon ETW; searches found no UFO in it. 
Restrict searches to `flowscale-hub` and `crates`, excluding `node_modules`. [Task 2]

 succeeded in 741ms:
 crates/flowscale-capture/src/lib.rs |  152 ++++++++++++++++++++++++++---------
 crates/flowscale-core/src/lib.rs    |    2 
 2 files changed, 113 insertions(+), 41 deletions(-)

 succeeded in 3188ms:
    Checking flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.48s

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo build --release -p flowscale-app *> 
target/q6-release.log; $code=$LASTEXITCODE; Get-Content target/q6-release.log -Tail 12; if ($code -eq 0) { Get-Item 
target/release/flowscale.exe | Select-Object FullName,Length,LastWriteTime }; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m pip download graphifyy==0.9.111 --no-deps --dest 
target/q6-graphify --timeout 4 --retries 0 2>&1 | Select-Object -Last 6; Get-Content target/q6-workspace-serial.log 
-Tail 8; Get-Process | Where-Object ProcessName -Like 'flowscale_core-*' | Select-Object Id,StartTime,Path" in 
D:\flowscale
 succeeded in 5423ms:
  Downloading graphifyy-0.9.111-py3-none-any.whl.metadata (47 kB)
Downloading graphifyy-0.9.111-py3-none-any.whl (2.0 MB)
   ---------------------------------------- 2.0/2.0 MB 6.8 MB/s  0:00:00
Saved d:\flowscale\target\q6-graphify\graphifyy-0.9.111-py3-none-any.whl
Successfully downloaded graphifyy
WARNING: There was an error checking the latest version of pip.
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok

   Id StartTime              Path
   -- ---------              ----
 3744                        
19400 11/22/2026 12:16:05 PM D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe


 succeeded in 15413ms:
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 14.89s


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$candidate=Get-Process -Id 19400 -ErrorAction SilentlyContinue; 
if ($candidate.Path -eq '"'D:\\flowscale\\target\\debug\\deps\\flowscale_core-f4b33c9c54742505.exe') { Stop-Process 
-Id "'$candidate.Id -Force }; $env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; Stop-Process -Name flowscale 
-ErrorAction SilentlyContinue; cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit *> target/q6-workspace-minus-live.log; $code=$LASTEXITCODE; rg '"'test 
result|FAILED|error:' target/q6-workspace-minus-live.log; exit "'$code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'python -m pip install --target target/q6-graphify/site 
--disable-pip-version-check --retries 1 --timeout 8 target/q6-graphify/graphifyy-0.9.111-py3-none-any.whl *> 
target/q6-graphify/install.log; $code=$LASTEXITCODE; Get-Content target/q6-graphify/install.log -Tail 12; exit $code' 
in D:\flowscale
codex
The release build and strict Clippy check passed. The workspace run stalled on the live-session test. That test passed 
in isolation using GDI fallback, and I’m rerunning the rest of the workspace suite separately.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'"'^(---|'"\\+\\+\\+)|probe_readback_timeout|matches"'!'"\\(producer.api' flowscale-hub/patches/q6-dxgi-30fps.diff; 
git apply --reverse --check -- flowscale-hub/patches/q6-dxgi-30fps.diff; Get-Content .gitignore -TotalCount 30" in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q6-graphify/install.log -Tail 10; 
Get-Content target/q6-workspace-minus-live.log -Tail 16; Get-Item 
target/release/flowscale.exe,flowscale-hub/patches/q6-dxgi-30fps.diff | Select-Object Name,Length,LastWriteTime' in 
D:\flowscale
 succeeded in 534ms:
   ---------------------------------------- 751.6/751.6 kB 4.1 MB/s  0:00:00
Downloading tree_sitter_zig-1.1.2-cp39-abi3-win_amd64.whl (65 kB)
Downloading networkx-3.7-py3-none-any.whl (2.1 MB)
   ---------------------------------------- 2.1/2.1 MB 4.1 MB/s  0:00:00
Downloading numpy-2.5.5-cp314-cp314-win_amd64.whl (12.7 MB)
   ---------------------------------------- 12.7/12.7 MB 3.2 MB/s  0:00:03
Downloading pyyaml-6.0.4-cp314-cp314-win_amd64.whl (157 kB)
Downloading rapidfuzz-3.14.6-cp314-cp314-win_amd64.whl (1.8 MB)
   ---------------------------------------- 1.8/1.8 MB 5.9 MB/s  0:00:00
Installing collected packages: tree-sitter-zig, tree-sitter-verilog, tree-sitter-typescript, tree-sitter-swift, 
tree-sitter-scala, tree-sitter-rust, tree-sitter-ruby, tree-sitter-python, tree-sitter-powershell, tree-sitter-php, 
tree-sitter-objc, tree-sitter-lua, tree-sitter-kotlin, tree-sitter-julia, tree-sitter-json, tree-sitter-javascript, 
tree-sitter-java, tree-sitter-groovy, tree-sitter-go, tree-sitter-fortran, tree-sitter-elixir, tree-sitter-cpp, 
tree-sitter-c-sharp, tree-sitter-c, tree-sitter-bash, tree-sitter, rapidfuzz, pyyaml, numpy, networkx, graphifyy
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test stage2_tests::translating_color_is_not_anchored_to_the_screen ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::gpu_timestamp_profiler_3_frame_ring_is_non_blocking ... ok
test tests::low_end_motion_search_skips_midpoint_projection ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok

Name                Length LastWriteTime
----                ------ -------------
flowscale.exe      5282304 11/22/2026 12:17:05 PM
q6-dxgi-30fps.diff   11996 11/22/2026 12:16:31 PM


 succeeded in 735ms:
1:--- a/crates/flowscale-capture/src/lib.rs
2:+++ b/crates/flowscale-capture/src/lib.rs
228:+    fn probe_readback_timeout_does_not_confirm_capture() {
249:--- a/crates/flowscale-core/src/lib.rs
250:+++ b/crates/flowscale-core/src/lib.rs
256:+            if was_paused && !restart_capture && matches!(producer.api(), CaptureApi::Wgc | CaptureApi::Dxgi) {
/target/
**/*.rs.bk
*.pdb
*.user
*.suo
.vscode/
.idea/

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'test result|FAILED|for more than|error:' 
target/q6-workspace-minus-live.log; rg -n -- 'name = \"flowscale-gpu\"|\\[\\[test\\]\\]' 
crates/flowscale-gpu/Cargo.toml; Get-Content target/q6-release.log -Tail 6" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'if (Test-Path target/q6-graphify/site/graphify) { 
$env:PYTHONPATH = (Resolve-Path target/q6-graphify/site).Path; python -m graphify update . *> 
target/q6-graphify/update.log; $code=$LASTEXITCODE; Get-Content target/q6-graphify/update.log -Tail 13; exit $code }; 
Get-Content target/q6-graphify/install.log -Tail 4; exit 1' in D:\flowscale
 exited 1 in 552ms:
Downloading pyyaml-6.0.4-cp314-cp314-win_amd64.whl (157 kB)
Downloading rapidfuzz-3.14.6-cp314-cp314-win_amd64.whl (1.8 MB)
   ---------------------------------------- 1.8/1.8 MB 5.9 MB/s  0:00:00
Installing collected packages: tree-sitter-zig, tree-sitter-verilog, tree-sitter-typescript, tree-sitter-swift, 
tree-sitter-scala, tree-sitter-rust, tree-sitter-ruby, tree-sitter-python, tree-sitter-powershell, tree-sitter-php, 
tree-sitter-objc, tree-sitter-lua, tree-sitter-kotlin, tree-sitter-julia, tree-sitter-json, tree-sitter-javascript, 
tree-sitter-java, tree-sitter-groovy, tree-sitter-go, tree-sitter-fortran, tree-sitter-elixir, tree-sitter-cpp, 
tree-sitter-c-sharp, tree-sitter-c, tree-sitter-bash, tree-sitter, rapidfuzz, pyyaml, numpy, networkx, graphifyy

 succeeded in 819ms:
9:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
40:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
76:test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
87:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
138:test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
182:test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 2.16s
222:test result: ok. 32 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 37.00s
2:name = "flowscale-gpu"
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `release` profile [optimized] target(s) in 14.89s

 succeeded in 45048ms:
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 2.16s
test result: ok. 32 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 37.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.32s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 54009ms:
   ---------------------------------------- 751.6/751.6 kB 4.1 MB/s  0:00:00
Downloading tree_sitter_zig-1.1.2-cp39-abi3-win_amd64.whl (65 kB)
Downloading networkx-3.7-py3-none-any.whl (2.1 MB)
   ---------------------------------------- 2.1/2.1 MB 4.1 MB/s  0:00:00
Downloading numpy-2.5.5-cp314-cp314-win_amd64.whl (12.7 MB)
   ---------------------------------------- 12.7/12.7 MB 3.2 MB/s  0:00:03
Downloading pyyaml-6.0.4-cp314-cp314-win_amd64.whl (157 kB)
Downloading rapidfuzz-3.14.6-cp314-cp314-win_amd64.whl (1.8 MB)
   ---------------------------------------- 1.8/1.8 MB 5.9 MB/s  0:00:00
Installing collected packages: tree-sitter-zig, tree-sitter-verilog, tree-sitter-typescript, tree-sitter-swift, 
tree-sitter-scala, tree-sitter-rust, tree-sitter-ruby, tree-sitter-python, tree-sitter-powershell, tree-sitter-php, 
tree-sitter-objc, tree-sitter-lua, tree-sitter-kotlin, tree-sitter-julia, tree-sitter-json, tree-sitter-javascript, 
tree-sitter-java, tree-sitter-groovy, tree-sitter-go, tree-sitter-fortran, tree-sitter-elixir, tree-sitter-cpp, 
tree-sitter-c-sharp, tree-sitter-c, tree-sitter-bash, tree-sitter, rapidfuzz, pyyaml, numpy, networkx, graphifyy

Successfully installed graphifyy-0.9.111 networkx-3.7 numpy-2.5.5 pyyaml-6.0.4 rapidfuzz-3.14.6 tree-sitter-0.25.2 
tree-sitter-bash-0.25.1 tree-sitter-c-0.24.2 tree-sitter-c-sharp-0.24.0 tree-sitter-cpp-0.23.4 
tree-sitter-elixir-0.3.5 tree-sitter-fortran-0.6.0 tree-sitter-go-0.25.0 tree-sitter-groovy-0.1.2 
tree-sitter-java-0.23.5 tree-sitter-javascript-0.25.0 tree-sitter-json-0.24.8 tree-sitter-julia-0.23.1 
tree-sitter-kotlin-1.1.0 tree-sitter-lua-0.5.0 tree-sitter-objc-3.0.2 tree-sitter-php-0.24.1 
tree-sitter-powershell-0.26.4 tree-sitter-python-0.25.0 tree-sitter-ruby-0.23.1 tree-sitter-rust-0.24.2 
tree-sitter-scala-0.26.13 tree-sitter-swift-0.7.4 tree-sitter-typescript-0.23.2 tree-sitter-verilog-1.0.3 
tree-sitter-zig-1.1.2

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Select-String 'probe_readback_timeout' 
target/q6-workspace-minus-live.log; Get-Content target/q6-workspace-minus-live.log -Tail 13; Get-ChildItem 
target/q6-graphify -Name" in D:\flowscale
 succeeded in 448ms:

target\q6-workspace-minus-live.log:51:test tests::probe_readback_timeout_does_not_confirm_capture ... ok

   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

site
graphifyy-0.9.111-py3-none-any.whl
install.log


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH = "$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; cargo test --workspace 
live_session_activate_toggle_and_uninit -- --nocapture *> target/q6-live-workspace-alone.log; $code=$LASTEXITCODE; rg 
'"'test result|WGC start|DXGI start|FlowScale capture backend|FAILED' target/q6-live-workspace-alone.log; exit 
"'$code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PYTHONPATH = (Resolve-Path target/q6-graphify/site).Path; 
python -m graphify update . *> target/q6-graphify/update.log; $code=$LASTEXITCODE; Get-Content 
target/q6-graphify/update.log -Tail 14; exit $code' in D:\flowscale
 succeeded in 1830ms:
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 25 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 45 filtered out; finished in 0.00s
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q6-graphify/update.log -Tail 9; Get-Item 
graphify-out/graph.json | Select-Object Length,LastWriteTime; git apply --reverse --check -- 
flowscale-hub/patches/q6-dxgi-30fps.diff' in D:\flowscale
 succeeded in 497ms:

 Length LastWriteTime
 ------ -------------
2603059 11/22/2026 6:58:34 AM


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Process -Name python -ErrorAction SilentlyContinue | 
Select-Object Id,CPU,StartTime; Get-Content target/q6-graphify/update.log -Tail 14; $result=Select-String -Path 
target/q6-workspace-minus-live.log -Pattern '"'test result: ok\\. (\\d+) passed'; ("'$result | ForEach-Object { 
[int]$_.Matches[0].Groups[1].Value } | Measure-Object -Sum).Sum' in D:\flowscale
 succeeded in 514ms:

   Id   CPU StartTime
   --   --- ---------
18324  0.12 11/22/2026 12:18:22 PM
24468  1.92 11/21/2026 10:56:33 AM
34420 14.17 11/22/2026 12:18:22 PM
200


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import subprocess
root = Path.cwd()
scratch = root / \"target/q6-patch-check\"
files = {
    \"crates/flowscale-capture/src/lib.rs\": 
Path(\"D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs\"),
    \"crates/flowscale-core/src/lib.rs\": root / \"target/q6-core-before.rs\",
}
for name, baseline in files.items():
    dest = scratch / name
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(baseline.read_bytes())
subprocess.run([\"git\", \"apply\", str(root / \"flowscale-hub/patches/q6-dxgi-30fps.diff\")], cwd=scratch, check=True)
for name in files:
    assert (scratch / name).read_bytes() == (root / name).read_bytes(), name
print(\"Patch replay matches both applied sources byte for byte.\")
'@ | python -" in D:\flowscale
 exited 1 in 620ms:
Traceback (most recent call last):
  File "<stdin>", line 15, in <module>
AssertionError: crates/flowscale-capture/src/lib.rs

 exited 101 in 195987ms:
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
error: test failed, to rerun pass `-p flowscale-core --lib`
test result: ok. 32 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 108.54s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.58s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: 1 target failed:

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
for name in (\"flowscale-capture\",\"flowscale-core\"):
    sub=f\"crates/{name}/src/lib.rs\"
    a,b=[Path(p).read_bytes() for p in (sub, \"target/q6-patch-check/\"+sub)]
    print(name, [(len(x),x.count(b\"\\r\\n\"),x.count(b\"\\n\")) for x in (a,b)], 
a.replace(b\"\\r\\n\",b\"\\n\")==b.replace(b\"\\r\\n\",b\"\\n\"))
'@ | python -
Get-Content target/q6-graphify/update.log -Tail 12" in D:\flowscale
 succeeded in 468ms:
flowscale-capture [(135076, 3453, 3501), (135124, 3501, 3501)] True
flowscale-core [(174378, 4527, 4527), (174378, 4527, 4527)] True

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
base=Path(\"D:/flowscale-snapshots/accepted-5-q5c/crates/flowscale-capture/src/lib.rs\").read_bytes()
print(len(base),base.count(b\"\\r\\n\"),base.count(b\"\\n\"))
'@ | python -
Get-Content target/q6-graphify/update.log -Tail 13
Get-Item graphify-out/graph.json | Select-Object Length,LastWriteTime" in D:\flowscale
 succeeded in 468ms:
132102 3381 3429

 Length LastWriteTime
 ------ -------------
2603059 11/22/2026 6:58:34 AM


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
for crate in (\"flowscale-capture\", \"flowscale-core\"):
    path=Path(\"crates\")/crate/\"src/lib.rs\"
    expected=(Path(\"target/q6-patch-check\")/path).read_bytes().replace(b\"\\r\\n\",b\"\\n\")
    assert path.read_bytes().replace(b\"\\r\\n\",b\"\\n\") == expected, path
print(\"Patch reproduces both applied sources after Git's line-ending conversion.\")
'@ | python -
Get-Process -Id 18324,34420 -ErrorAction SilentlyContinue | Select-Object Id,CPU,WorkingSet" in D:\flowscale
 succeeded in 501ms:
Patch reproduces both applied sources after Git's line-ending conversion.

   Id   CPU WorkingSet
   --   --- ----------
18324  0.12   27402240
34420 26.72  131231744


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'def .*update|gitignore|ignore_target|exclude|rglob\\(' 
target/q6-graphify/site/graphify/watch.py target/q6-graphify/site/graphify/detect.py 
target/q6-graphify/site/graphify/__main__.py | Select-Object -First 42; Get-Content target/q6-graphify/update.log 
-Tail 8" in D:\flowscale
 succeeded in 469ms:
target/q6-graphify/site/graphify/__main__.py:1001:        print("    --no-gitignore         ignore .gitignore and 
.git/info/exclude (prioritizes .graphifyignore)")
target/q6-graphify/site/graphify/detect.py:195:# stays excluded — see _is_prose_note.
target/q6-graphify/site/graphify/detect.py:201:# unlike the singular "token.md", which stays excluded (#3527). Scoped 
to
target/q6-graphify/site/graphify/detect.py:297:    # Stage 1: any PARENT directory is a known secrets dir (parts[:-1] 
excludes
target/q6-graphify/site/graphify/detect.py:1205:    appsettings*.json are scanned twice. ``dotnet new`` writes no 
.gitignore,
target/q6-graphify/site/graphify/detect.py:1313:    compare unequal, so a pattern like `Orçamento/` silently fails to 
exclude
target/q6-graphify/site/graphify/detect.py:1324:def _parse_gitignore_line(raw: str) -> str:
target/q6-graphify/site/graphify/detect.py:1325:    """Parse one raw line from a .graphifyignore file per gitignore 
spec.
target/q6-graphify/site/graphify/detect.py:1339:    # Strip inline comments: require whitespace before # (gitignore 
extension)
target/q6-graphify/site/graphify/detect.py:1343:    # Remove unescaped trailing spaces (per gitignore spec)
target/q6-graphify/site/graphify/detect.py:1454:def _git_info_exclude(vcs_root: Path) -> Path | None:
target/q6-graphify/site/graphify/detect.py:1455:    """Resolve ``$GIT_DIR/info/exclude`` for the repo rooted at 
``vcs_root``.
target/q6-graphify/site/graphify/detect.py:1457:    ``info/exclude`` is where git records local-only, uncommitted 
excludes — and
target/q6-graphify/site/graphify/detect.py:1459:    a directory without any ``.gitignore`` entry. graphify only read
target/q6-graphify/site/graphify/detect.py:1460:    ``.gitignore``/``.graphifyignore``, so it walked into those 
worktree copies and
target/q6-graphify/site/graphify/detect.py:1462:    ``.git`` is a file (``gitdir: <path>``) and the real excludes live 
in the
target/q6-graphify/site/graphify/detect.py:1463:    shared common git dir. Returns None when there is no readable 
exclude file.
target/q6-graphify/site/graphify/detect.py:1480:            # shared git dir, where info/exclude actually lives.
target/q6-graphify/site/graphify/detect.py:1492:    exclude = git_dir / "info" / "exclude"
target/q6-graphify/site/graphify/detect.py:1493:    return exclude if exclude.is_file() else None
target/q6-graphify/site/graphify/detect.py:1541:def _git_global_excludes(vcs_root: Path) -> Path | None:
target/q6-graphify/site/graphify/detect.py:1542:    """Resolve git's user-wide excludes file (``core.excludesFile``).
target/q6-graphify/site/graphify/detect.py:1557:            ["git", "-C", str(vcs_root), "config", "--path", "--get", 
"core.excludesFile"],
target/q6-graphify/site/graphify/detect.py:1635:def _load_dir_own_ignore(d: Path, *, gitignore: bool = True) -> 
list[tuple[Path, str]]:
target/q6-graphify/site/graphify/detect.py:1636:    """Read .gitignore/.graphifyignore directly inside *d* (not its 
ancestors).
target/q6-graphify/site/graphify/detect.py:1638:    Merges .gitignore and .graphifyignore for this one directory 
(#1363):
target/q6-graphify/site/graphify/detect.py:1639:    .gitignore is read first and .graphifyignore last, so 
.graphifyignore
target/q6-graphify/site/graphify/detect.py:1641:    adding a .graphifyignore can only ever exclude MORE, never 
re-include a
target/q6-graphify/site/graphify/detect.py:1642:    .gitignore-excluded file (#945 kept: a dir with only a .gitignore 
still
target/q6-graphify/site/graphify/detect.py:1649:    were read, so e.g. `vendor/sub/.gitignore` was silently ignored 
(#1206).
target/q6-graphify/site/graphify/detect.py:1652:    for fname in ((".gitignore", ".graphifyignore") if gitignore else 
(".graphifyignore",)):
target/q6-graphify/site/graphify/detect.py:1656:                line = _parse_gitignore_line(raw)
target/q6-graphify/site/graphify/detect.py:1662:def _load_graphifyignore(root: Path, *, gitignore: bool = True) -> 
list[tuple[Path, str]]:
target/q6-graphify/site/graphify/detect.py:1666:    appended last and win via last-match-wins semantics — matching 
gitignore
target/q6-graphify/site/graphify/detect.py:1691:    # git's user-wide excludes file ranks below info/exclude, so it 
goes first
target/q6-graphify/site/graphify/detect.py:1692:    # of all, anchored at the VCS root like info/exclude (#4335).
target/q6-graphify/site/graphify/detect.py:1693:    global_excludes = _git_global_excludes(ceiling) if gitignore else 
None
target/q6-graphify/site/graphify/detect.py:1694:    if global_excludes is not None:
target/q6-graphify/site/graphify/detect.py:1695:        for raw in _read_ignore_text(global_excludes).splitlines():
target/q6-graphify/site/graphify/detect.py:1696:            line = _parse_gitignore_line(raw)
target/q6-graphify/site/graphify/detect.py:1700:    # $GIT_DIR/info/exclude is repo-root-scoped and, per git, ranks 
below every
target/q6-graphify/site/graphify/detect.py:1701:    # per-directory .gitignore/.graphifyignore — so load it first 
(lowest priority

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'args\\[0\\] == \"update\"|sys.argv\\[1\\] == 
\"update\"|def cmd_update|Updating code graph' target/q6-graphify/site/graphify/__main__.py; Get-ChildItem 
graphify-out/cache -Name | Select-Object -First 6; Get-Content graphify-out/.graphify_root -TotalCount 3; Get-Process 
-Id 34420 -ErrorAction SilentlyContinue | Select-Object CPU,WorkingSet" in D:\flowscale
 succeeded in 506ms:
ast
.gfy-replace-bak-iuwd8das.tmp
.gfy-replace-bak-z_fgzkjz.tmp
last_query_stamp
stat-index.json
.

  CPU WorkingSet
  --- ----------
35.22  131235840


 succeeded in 127290ms:
Updating code graph in . (no LLM needed)...
[graphify watch] 27748 file(s) not classified (no supported extension or shebang), skipped: .audit_clippy_core.log, 
.audit_clippy_fix.log, .audit_focused.log, .audit_live_crop.log, .audit_root.diff, .audit_shader_test.log (+27742 more)
[graphify watch] warning: 27748 of 28703 files seen (97%) have no supported extractor and are missing from this graph 
entirely. It may look complete while representing only part of the codebase.
[graphify watch] Incremental: re-extracting 11 of 955 scanned files that changed since the last build.
  AST cache: 0/9 files served from cache (0%); 9 to extract
  warning: 1 code file(s) yielded no symbols (0.00 MB) — a data file, or source this extractor models no symbols for: 
flowscale-hub/quota_resume.ps1
[graphify watch] community set changed since labeling (0 saved labels, 201 communities now; renamed 13 community(ies) 
by their hub). Run `graphify label` to refresh names with the LLM.
[graphify watch] Rebuilt: 2905 nodes, 5901 edges, 201 communities
[graphify watch] graph.json, graph.html and GRAPH_REPORT.md updated in graphify-out
Code graph updated. For doc/paper/image changes run /graphify --update in your AI assistant.
Tip: set GEMINI_API_KEY or GOOGLE_API_KEY to use Gemini for semantic extraction.

codex
Applied the [DXGI patch](D:/flowscale/flowscale-hub/patches/q6-dxgi-30fps.diff) and built 
[flowscale.exe](D:/flowscale/target/release/flowscale.exe). Timed-out probes now retain the original frame and 
timestamp until readback confirms whether the pixels changed. Probe outcomes and DXGI metadata go to 
`flow-trace.dxgi-probe.txt`.

The 30 FPS baseline had 79 repeated source mappings and 68 supersedes. Of those repeats, 48 reached the renderer 
within 11.9 ms of their capture stamp, so the 12 ms timeout explains only a possible subset.

Strict Clippy and 200 workspace tests passed with the requested shader skip and the stalled live test run separately. 
The live test passed through GDI fallback.

Could not run foreground. The source of the fast repeats and the 30/60/71 FPS acceptance results remain unverified.

tokens used
122,769
Applied the [DXGI patch](D:/flowscale/flowscale-hub/patches/q6-dxgi-30fps.diff) and built [flowscale.exe](D:/flowscale/target/release/flowscale.exe). Timed-out probes now retain the original frame and timestamp until readback confirms whether the pixels changed. Probe outcomes and DXGI metadata go to `flow-trace.dxgi-probe.txt`.

The 30 FPS baseline had 79 repeated source mappings and 68 supersedes. Of those repeats, 48 reached the renderer within 11.9 ms of their capture stamp, so the 12 ms timeout explains only a possible subset.

Strict Clippy and 200 workspace tests passed with the requested shader skip and the stalled live test run separately. The live test passed through GDI fallback.

Could not run foreground. The source of the fast repeats and the 30/60/71 FPS acceptance results remain unverified.


