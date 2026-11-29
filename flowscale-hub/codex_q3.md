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
session id: 01a200d1-12cd-74f1-8be3-7dd5ffa29332
--------
user
Fix interpolation quality inside and around rigidly moving objects. Follow D:\flowscale\AGENTS.md (root cause, 
smallest complete diff, zero clippy warnings, fxc /WX, focused test). Work only in D:\flowscale\crates\flowscale-gpu. 
Stop flowscale.exe before cargo test/build. The current tree contains accepted q1b (midpoint projection) + q2 
(temporal predictors); snapshot D:\flowscale-snapshots\accepted-2-q2.

MEASURED (Claude, b50, fg_quality scene, speed 8 px/f => pillars move 16 px/f, 72 px wide):
- Tool: bench bin `fg_errmap <dir> <speed> [config] [frame]` (bench crate 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench) writes 
a/b/truth/out BGRA 1920x1080 + mv.f32 (flow field) + meta.txt (W H speed pillar-phase at f, f+0.5, f+1; a column x is 
pillar when (x+phase) mod 360 < 72). Existing dumps: D:\flowscale-ab\errmap\s8, s16.
- Error share by region at 8 px/f: pillar interior 36.6% (27.1 dB, while the background reaches 38.3 dB), pillar edge 
band 31% (22.3 dB), covered 10.8% (23.9), revealed 6.7% (26.0). At 16 px/f covered+revealed strips are 52.7% of the 
error (17.3-17.9 dB).
- Pillar interior vectors are correct: 96% within 0.5 px of (-16,0) at 8 px/f, 94% at 16 px/f (mv.f32).
- Inside the pillar interior (mid-frame pillar columns 8..64, rows 300..700): ideal one-sided warps reach 33.6 dB (A) 
/ 33.9 dB (B), their average 34.85 dB, but FlowScale's output is 26.6 dB; per pixel the output is closest to the 
A-only warp in 88.5% of pixels (never to the two-sided average). The error is spread periodically across the whole 
interior (peaks every ~12 px), not only at the dark 3 px pillar edges. So a stage AFTER motion estimation throws away 
~8 dB on a rigid translation: candidates are bilateral MV upsampling across 8x8 cells, the advection/repair/projection 
candidate switching, WarpBarrier, the 'uncovered' branch, visibility (prevValid/currValid) or the 'bad' blend toward 
nearestReal. Find which with measurements, not guesses.

TASK: fix the root cause(s) so rigid moving objects interpolate close to the ideal two-sided warp, then improve the 
covered/revealed strips (content visible only in one frame must come from that frame, warped with the occluded layer's 
motion). No bench special-casing.

ACCEPTANCE (report measured before/after):
1. fg_quality overall b50 scene >= 23.8 dB (now 22.83) and b100 >= 23.6 (now 22.60); per-speed b50 rows all improve. 
perf25/b25/low25 not below current (19.33 / 19.30 / 17.01).
2. No b50 region below current - 0.1: hud_box 99.00, hud_panel 22.98, crosshair 23.03, hud_slight 32.40.
3. fg_real (real CS2) not below current: b100 37.24, b50 37.13, b25 36.65, perf25 36.75, low25 35.01.
4. fg_breakdown worst-frame b50 not below 18.9.
5. `cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint` (run the live-capture test separately 
if the workspace run stalls) green; clippy -D warnings clean; no weakened or deleted assertions.
6. GPU `balanced_1080p_motion_interp_timing` median <= 1.76 ms (now 1.67); Low preset (FLOWSCALE_BENCH_PRESET=Low 
FLOWSCALE_BENCH_FLOW_SCALE=25) <= 0.70 ms.
If a criterion cannot be met, stop at the best version meeting 2-6 and report exact numbers. Never report unmeasured 
numbers.

OUTPUT: unified diff vs accepted-2-q2 to D:\flowscale\flowscale-hub\patches\q3-rigid.diff (leave applied) and <=15 
lines: root cause(s) with the measurement that proved each, before/after table, gpu, tests.


hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
I’ll use Graphify and Ponytail to trace the interpolation path, then measure where it diverges from the ideal warp 
before changing the shader.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
C:\\Users\\garvana\\.codex\\skills\\graphify\\SKILL.md -TotalCount 90; Get-Content 
C:\\Users\\garvana\\.codex\\plugins\\cache\\ponytail\\ponytail\\5.3.3\\skills\\ponytail\\SKILL.md -TotalCount 105" in 
D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'q2|Frame generation audit|stage2_dark_pill|1.80 ms' 
C:\\Users\\garvana\\.codex\\memories\\MEMORY.md; Get-Content AGENTS.md; Get-Content RTK.md" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "git status --short; Get-Item 
D:\\flowscale-snapshots\\accepted-2-q2,D:\\flowscale-ab\\errmap\\s8; Get-ChildItem 
C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench -Name" 
in D:\flowscale
 succeeded in 510ms:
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

 succeeded in 570ms:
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

 succeeded in 759ms:
fatal: not a git repository (or any of the parent directories): .git

    Directory: D:\flowscale-snapshots

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
d----          11/22/2026  3:11 AM                accepted-2-q2

    Directory: D:\flowscale-ab\errmap

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
d----          11/22/2026  3:12 AM                s8
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query 'frame interpolation motion 
estimator dispatch shader and balanced GPU timing'; rg -n 
'prevValid|currValid|nearestReal|WarpBarrier|uncovered|Upsample|void main|bad' 
crates/flowscale-gpu/shaders/frame_interp.hlsl; Get-ChildItem D:\\flowscale-ab -Name; Get-ChildItem 
D:\\flowscale-snapshots\\accepted-2-q2 -Name; Get-ChildItem crates/flowscale-gpu -Name" in D:\flowscale
 succeeded in 625ms:
C:\Python314\python.exe: No module named graphify
61:float2 WarpBarrier(float2 uv, float2 warp)
121:void main(uint3 tid : SV_DispatchThreadID)
368:    float prevValid = all(sourcePrev >= 0.5f * invFrame) && all(sourcePrev <= 1.0f - 0.5f * invFrame) ? 1.0f : 
0.0f;
369:    float currValid = all(sourceCurr >= 0.5f * invFrame) && all(sourceCurr <= 1.0f - 0.5f * invFrame) ? 1.0f : 
0.0f;
376:    float badPhoto = smoothstep(0.06f, 0.22f, warpResidual);
377:    float badFlow = (1.0f - occConf) * smoothstep(0.045f, 0.16f, warpResidual);
378:    float bad = max(badPhoto, badFlow);
384:    float4 nearestReal = lerp(linearPrev, linearCurr, smoothstep(0.0f, 1.0f, Alpha));
385:    float visibilityWeight = prevValid * (1.0f - Alpha) + currValid * Alpha;
387:        ? (prevSample * prevValid * (1.0f - Alpha) + currSample * currValid * Alpha) / visibilityWeight
388:        : nearestReal;
389:    float4 warped = lerp(baseWarped, nearestReal, bad * archWeight);
393:        && staticDiff < diff * 0.8f && prevValid * currValid > 0.0f)
395:        float2 prevBarrier = WarpBarrier(uv, uvPrev);
396:        float2 currBarrier = WarpBarrier(uv, uvCurr);
406:    float uncovered = smoothstep(2.0f, 3.0f, supportError);
407:    [branch] if (uncovered > 0.0f)
411:        float useWarp = currValid * smoothstep(0.25f, 1.0f, dot(sourceMotion, sourceMotion));
422:        warped = lerp(warped, lerp(linearCurr, currSample, useWarp), uncovered);
426:    [branch] if (diff > 0.12f && alternateScore < 0.05f && prevValid * currValid > 0.0f
444:    if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f 
&& archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
461:            float crispGain = 0.22f * subBlur * archWeight * (1.0f - bad)
472:        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
484:            if (diff <= 0.012f || uncovered > 0.0f)
495:            // One uncovered tap can supply background hidden by a stationary glyph in the other.
bench-base
bench-q1
errmap
fix
nofix
q1tree
real-diff
stab
bench-src
crates
shaders
src
tests
build.rs
Cargo.toml

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'; 
Get-Content "'$p | Select-Object -Skip 369 -First 170' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'crates/flowscale-gpu/shaders/frame_interp.hlsl'; 
Get-Content "'$p | Select-Object -Skip 115 -First 255' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-
de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench'; Get-Content \""'$b'"\\Cargo.toml\"; Get-ChildItem 
\""'$b'"\\src\\bin\" -Name; Get-ChildItem \""'$b'"\\target\\release\" -Filter '*.exe' -Name; Get-ChildItem 
D:\\flowscale-snapshots\\accepted-2-q2\\crates\\flowscale-gpu -Name; rg --files -g '*GRAPH_REPORT*' -g '*cargo*' -g 
'*fxc*' | Select-Object -First 20; Get-Content C:\\Users\\garvana\\.codex\\memories\\MEMORY.md -TotalCount 20" in 
D:\flowscale
 succeeded in 557ms:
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
            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.012f;
        if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 0.012f;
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

    if (UiThreshold > 0.0f)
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

 succeeded in 570ms:
        InterlockedMin(Projection[dest], packed);
    }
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

    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));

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

 succeeded in 865ms:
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
eval_pair.rs
fg_breakdown.rs
fg_errmap.rs
fg_quality.rs
fg_real.rs
fg_session_sim.rs
swapchain_probe.rs
eval_pair.exe
fg_breakdown.exe
fg_errmap.exe
fg_quality.exe
fg_real.exe
fg_session_sim.exe
flowscale-bench.exe
swapchain_probe.exe
shaders
src
tests
build.rs
Cargo.toml
target\release\.cargo-artifact-lock
target\q1-fxc-cache.exe
target\q1-fxc-cache.cs
target\release\.cargo-build-lock
target\release\.cargo-lock
target\q1-followup\release\.cargo-lock
target\q1-followup\release\.cargo-build-lock
target\q1-followup\release\.cargo-artifact-lock
fg-ab-quality-bench\target\release\.cargo-artifact-lock
target\q1-bench\release\.cargo-lock
target\q1-bench\release\.cargo-build-lock
target\q1-bench\release\.cargo-artifact-lock
fg-ab-quality-bench\target\release\.cargo-build-lock
fg-ab-quality-bench\target\release\.cargo-lock
graphify-out\GRAPH_REPORT.md
apps\flowscale-ui\node_modules\neo-async\cargo.js
target\debug\.cargo-build-lock
target\debug\.cargo-artifact-lock
target\debug\.cargo-lock
graphify-out\obsidian\find_fxc().md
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

### keywords

- stage2_dark_pill_midpoint, motion_est.hlsl, frame_interp.hlsl, oracle flow, 1.80 ms, 1.95 ms, WGC, 
empty_queue_wait_preserves_capture_failure_wake, Graphify, rtk

## User preferences

- For this “frame generation (FG) pipeline only” audit, the user asked to “Fix them at the root cause,” not stop 
early, add focused tests for non-trivial fixes, and give “a final list of what was skipped and what risk remains” -> 
inspect interrupted work, measure changes and explicitly report remaining gaps. [Task 1]
- The user required `.\flowscale-hub\decide.ps1` consultation before non-trivial algorithm, timing and sync choices, 
with measured numbers, CUDA disabled and no secret output; do not modify `%LOCALAPPDATA%\FlowScale\settings.json` when 
continuing this work. [Task 1]


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-
de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench\\src\\bin'; rg -n 'args|D:|dump|speed|phase' 
\""'$b'"\\fg_errmap.rs\" \""'$b'"\\fg_quality.rs\" \""'$b'"\\fg_real.rs\" \""'$b'"\\fg_breakdown.rs\" | Select-Object 
-Last 55; Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl -TotalCount 120" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'include_bytes|D3DCompile|FLOWSCALE_|fxc' 
crates/flowscale-gpu/build.rs; rg -n 'GRAPH|Interpolation|frame_interp' graphify-out/GRAPH_REPORT.md | Select-Object 
-First 8; Get-Command graphify,python,cargo,fxc -ErrorAction SilentlyContinue | Select-Object Name,Source; Get-Content 
flowscale-hub/graph.ps1 -TotalCount 100; Get-ChildItem D:\\flowscale-ab\\errmap\\s8 -Name; Get-ChildItem 
D:\\flowscale-ab\\real-diff -Name; Get-ChildItem fg-ab-quality-bench -Name" in D:\flowscale
 succeeded in 618ms:
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:2://! speeds 8/16/48 px/f x 8 frames + extra frames), worst frame, p10, and breakdowns = generated frames
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:59:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:72:    for speed in [8.0, 16.0, 32.0, 48.0] {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:77:            scene.render(f, speed, &mut a);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:78:            scene.render(f + 1.0, speed, &mut b);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:79:            scene.render(f + 0.5, speed, &mut truth);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:87:            scene.render(f - 1.0, speed, &mut previous);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_brea
kdown.rs:102:    println!("{:<8} {:>6} {:>7} {:>7} {:>11}   (scene PSNR per generated frame, 48 frames, speeds 
8/16/32/48)", "config", "worst", "p10", "median", "breakdowns");
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_real
.rs:1://! Real-game guard: skip-frame interpolation on F9 CS2 dumps (4 consecutive 1080p BGRA frames).
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_real
.rs:3://! Run: `cargo run --release --bin fg_real [dump_prefix ...]` (default D:\flowscale-wgc-20261118\dumps\dump3).
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_real
.rs:54:    let mut prefixes: Vec<String> = std::env::args().skip(1).collect();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_real
.rs:56:        prefixes.push(r"D:\flowscale-wgc-20261118\dumps\dump3".into());
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_real
.rs:72:            .map(|i| std::fs::read(format!("{prefix}_{i}_{W}x{H}.bgra")).expect("read dump frame"))
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:1://! Error-map dump for analysis: renders the fg_quality scene at `speed` px/f (frame `f`), runs `config`
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:2://! with a warm-up pair, writes truth/out/a/b BGRA (1280x720 raw) plus a pillar-phase mask to `dir`.
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:3://! Run: `cargo run --release --bin fg_errmap <dir> <speed> [config=b50] [f=10]`.
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:45:    let args: Vec<String> = std::env::args().collect();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:46:    let dir = std::path::PathBuf::from(&args[1]);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:47:    let speed: f64 = args[2].parse().unwrap();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:48:    let config = args.get(3).map_or("b50", String::as_str);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:49:    let f: f64 = args.get(4).map_or(10.0, |s| s.parse().unwrap());
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:56:    let render = |t: f64| { let mut v = vec![0u32; (W * H) as usize]; scene.render(t, speed, &mut v); v };
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:96:    // Pillar x-phase per frame (pillars span phase 0..72 of a 360 px period, moving 2*speed px/f).
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:97:    let phase = |t: f64| (2.0 * speed * t).round() as i64;
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_errm
ap.rs:98:    std::fs::write(dir.join("meta.txt"), format!("{W} {H} {speed} {} {} {}\n", phase(f), phase(f + 0.5), 
phase(f + 1.0))).unwrap();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:41:fn dump_bmp(path: &str, frames: &[&[u32]], r: Rect, pad: u32) {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:115:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:127:        // Background-only pan: expected vector (-speed, -speed/4) per frame on interior cells.
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:129:            for speed in [8.0f32, -8.0, 16.0, -16.0, 48.0] {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:133:                scene.render(9.0, f64::from(speed), &mut previous);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:134:                scene.render(10.0, f64::from(speed), &mut a);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:135:                scene.render(11.0, f64::from(speed), &mut b);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:142:                let (ex, ey) = (-speed, -speed / 4.0);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:155:                println!("{c:<6} speed {speed:>4}: expect ({ex},{ey}) mean ({:.2},{:.2}) within 0.5px 
{:.1}%", sx / n as f32, sy / n as f32, 100.0 * good as f32 / n as f32);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:170:    for speed in [8.0, 16.0, 48.0] {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:184:            scene.render(f - 1.0, speed, &mut previous);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:185:            scene.render(f, speed, &mut a);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:186:            scene.render(f + 1.0, speed, &mut b);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:187:            scene.render(f + 0.5, speed, &mut truth);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:201:                if s == 0 && std::env::var("DUMP").ok().as_deref() == Some(&format!("{c}:{speed}")) {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:202:                    dump_bmp("dump.bmp", &[&truth, &out, &blend], HUD_PANEL, 40);
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:208:            println!("{name:<10} {speed:>5} | {:>7.2} {:>7.2} {:>9.2} {:>9.2}", psnr(e[0]), psnr(e[1]), 
psnr(e[2]), psnr(e[3]));
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:209:            rows.push((name, speed, e));
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\bin\fg_qual
ity.rs:249:    // Overall per config (all speeds pooled).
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
    if (all(dest >= 0) && all(dest < int2(flowSize)))
    {
        // Twelve bits per coordinate cover a quarter-resolution D3D11 texture.
        // Putting the residual first resolves overlapping projections in one atomic.
        uint score = uint(254.0f * saturate(residual));
        uint packed = (score << 24) | (cell.y << 12) | cell.x;
        InterlockedMin(Projection[dest], packed);
    }
}

[numthreads(8, 8, 1)]

 succeeded in 2892ms:
23:fn find_fxc() -> PathBuf {
31:    let preferred = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe");
40:            .map(|e| e.path().join("x64").join("fxc.exe"))
49:    PathBuf::from("fxc.exe")
58:    let fxc = find_fxc();
71:            let output = Command::new(&fxc)
85:                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", fxc.display()));
89:                    "fxc failed for {}:\n{}\n{}",
61:- InterpolationMode
79:- 2. Motion & Frame Interpolation Shaders
337:### Community 46 - "InterpolationMode"
339:Nodes (14): endpoint_tolerance_preserves_phase_and_slow_capture_resets_it(), 
fixed_2x_plan_interval_preserves_real_frame_and_uniform_step_dt(), 
fixed_fractional_multiplier_uses_uniform_output_dt(), InterpolationMode, Adaptive, Fixed, InterpolationScheduler, 
invalid_fixed_multiplier_never_emits_nan_frames() (+6 more)
405:### Community 64 - "2. Motion & Frame Interpolation Shaders"
407:Nodes (10): 1. Upscale Shaders (`UpscaleParams` @ `b0`), 2. Motion & Frame Interpolation Shaders, 3. Overlay 
Composite Shader, 4. Findings / Potential Bugs, FlowScale HLSL Shader Map (`crates/flowscale-gpu/shaders/*.hlsl`), 
`frame_interp.hlsl` (`InterpParams` @ `b0`), `motion_est.hlsl` (`MotionParams` @ `b0`), `motion_luma.hlsl` 
(`MotionParams` @ `b0`) (+2 more)

Name         Source
----         ------
graphify.cmd C:\Users\garvana\.local\bin\graphify.cmd
python.exe   C:\Python314\python.exe
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
a.bgra
b.bgra
meta.txt
mv.f32
mvsize.txt
out.bgra
truth.bgra
new_1.bgra
old_1.bgra
tile768.png
worst.png
src
target
build.log
Cargo.lock
Cargo.toml
clippy.log


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "graphify query 'frame interpolation shader call and GPU timing' 
--budget 500; "'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction 
SilentlyContinue; $b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\
\flowscale-bench'; "'$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; New-Item -ItemType Directory -Force "'$q 
| Out-Null; Copy-Item -Path "$b'"\\Cargo.toml\",\""'$b'"\\Cargo.lock\",\""'$b'"\\src\" -Destination "'$q -Recurse 
-Force; $env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'; cargo build --offline --release --manifest-path 
\""'$q'"\\Cargo.toml\" --bins *> \""'$q'"\\build.log\"; Get-Content \""'$q'"\\build.log\" -Tail 15; if 
("'$LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; foreach ($tool in '"'fg_quality','fg_real','fg_breakdown') { & 
\""'$env:CARGO_TARGET_DIR'"\\release\\"'$tool.exe" *> "$q'"\\baseline-"'$tool.log"; Get-Content 
"$q'"\\baseline-"'$tool.log" -Tail 12 }' in D:\flowscale
 exited 101 in 1135ms:
C:\Python314\python.exe: No module named graphify
error: current package believes it's in a workspace when it's not:
current:   D:\flowscale\crates\flowscale-gpu\target\q3\Cargo.toml
workspace: D:\flowscale\Cargo.toml

this may be fixable by adding `crates\flowscale-gpu\target\q3` to the `workspace.members` array of the manifest 
located at: D:\flowscale\Cargo.toml
Alternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty 
`[workspace]` table to the package's manifest.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
Add-Content \""'$q'"\\Cargo.toml\" \""'`n[workspace]"; $env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'; 
cargo build --offline --release --manifest-path \""'$q'"\\Cargo.toml\" --bins *> \""'$q'"\\build.log\"; 
"'$result=$LASTEXITCODE; Get-Content "$q'"\\build.log\" -Tail 15; if ("'$result -ne 0) { exit $result }; foreach 
($tool in '"'fg_quality','fg_real','fg_breakdown') { & \""'$env:CARGO_TARGET_DIR'"\\release\\"'$tool.exe" *> 
"$q'"\\baseline-"'$tool.log"; Get-Content "$q'"\\baseline-"'$tool.log" -Tail 12 }' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/build.log" -Tail 15; rg -n '"'pillar|checker|readback|out.bgra' \""'$q/src/bin/fg_errmap.rs" "$q/src" | 
Select-Object -First 30; Get-ChildItem target -Filter '"'*fxc*' -Name; Get-FileHash crates/flowscale-gpu/shaders/frame_
interp.hlsl,D:\\flowscale-snapshots\\accepted-2-q2\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/build.rs | Select-Object -Skip 
50 -First 61; rg -n 'balanced_1080p|include_bytes.*interp|frame_interp\\.cso|stage2_dark' crates/flowscale-gpu; 
Get-Content C:\\Users\\garvana\\.local\\bin\\graphify.cmd; py -0p; Get-Content D:\\flowscale-ab\\errmap\\s8\\meta.txt; 
Get-Content D:\\flowscale-ab\\errmap\\s16\\meta.txt" in D:\flowscale
 succeeded in 671ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
crates/flowscale-gpu/target/q3/src/bin/fg_errmap.rs:2://! with a warm-up pair, writes truth/out/a/b BGRA (1280x720 
raw) plus a pillar-phase mask to `dir`.
crates/flowscale-gpu/target/q3/src/bin/fg_errmap.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
crates/flowscale-gpu/target/q3/src/bin/fg_errmap.rs:69:    let out = readback(&ctx, &out_tex);
crates/flowscale-gpu/target/q3/src/bin/fg_errmap.rs:96:    // Pillar x-phase per frame (pillars span phase 0..72 of a 
360 px period, moving 2*speed px/f).
crates/flowscale-gpu/target/q3/src\main.rs:203:                let checker = ((sx >> 4) ^ (sy >> 4)) & 1;
crates/flowscale-gpu/target/q3/src\main.rs:204:                let r = (((sx * 3 + sy * 2) & 255) as 
u32).saturating_add(if checker != 0 { 40 } else { 0 }).min(255);
crates/flowscale-gpu/target/q3/src\main.rs:205:                let g = (((sx * 2 + sy * 5) & 255) as 
u32).saturating_add(if checker == 0 { 30 } else { 0 }).min(255);
crates/flowscale-gpu/target/q3/src\main.rs:222:fn readback_bgra(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: u32, h: 
u32) -> Vec<u32> {
crates/flowscale-gpu/target/q3/src\main.rs:252:fn readback_motion(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: u32, 
h: u32) -> Vec<[f32; 2]> {
crates/flowscale-gpu/target/q3/src\main.rs:424:    let gt = readback_bgra(ctx, &t_gt, W, H);
crates/flowscale-gpu/target/q3/src\main.rs:425:    let prev_cpu = readback_bgra(ctx, &_t_prev, W, H);
crates/flowscale-gpu/target/q3/src\main.rs:426:    let curr_cpu = readback_bgra(ctx, &_t_curr, W, H);
crates/flowscale-gpu/target/q3/src\main.rs:452:        let mv = readback_motion(ctx, &pipe.motion_tex, 
pipe.flow_width, pipe.flow_height);
crates/flowscale-gpu/target/q3/src\main.rs:464:        let img = readback_bgra(ctx, &t_out, W, H);
crates/flowscale-gpu/target/q3/src\main.rs:1046:            let sample_px = readback_bgra(&pipe_ctx, &interp_t, 800, 
450);
crates/flowscale-gpu/target/q3/src\main.rs:1049:                let out_px = readback_bgra(&pipe_ctx, &bb, 1920, 1080);
crates/flowscale-gpu/target/q3/src\scene.rs:2://! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text 
box, translucent panel with
crates/flowscale-gpu/target/q3/src\scene.rs:67:        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) 
warm-tinted texture with dark
crates/flowscale-gpu/target/q3/src\bin\eval_pair.rs:13:        eprintln!("usage: eval_pair <prev.bgra> <curr.bgra> 
<out.bgra> [w] [h] [flow_pct]");
crates/flowscale-gpu/target/q3/src\bin\eval_pair.rs:66:    fs::write(&args[3], &out_bytes).expect("write out.bgra");
crates/flowscale-gpu/target/q3/src\bin\fg_breakdown.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
crates/flowscale-gpu/target/q3/src\bin\fg_breakdown.rs:98:                res[ci].push((scene_psnr(&readback(&ctx, 
&out_tex), &truth), cf));
crates/flowscale-gpu/target/q3/src\bin\fg_errmap.rs:2://! with a warm-up pair, writes truth/out/a/b BGRA (1280x720 
raw) plus a pillar-phase mask to `dir`.
crates/flowscale-gpu/target/q3/src\bin\fg_errmap.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
crates/flowscale-gpu/target/q3/src\bin\fg_errmap.rs:69:    let out = readback(&ctx, &out_tex);
crates/flowscale-gpu/target/q3/src\bin\fg_errmap.rs:96:    // Pillar x-phase per frame (pillars span phase 0..72 of a 
360 px period, moving 2*speed px/f).
crates/flowscale-gpu/target/q3/src\bin\fg_quality.rs:17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> 
Vec<u32> {
crates/flowscale-gpu/target/q3/src\bin\fg_quality.rs:64:fn readback_f2(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: 
u32, h: u32) -> Vec<[f32; 2]> {
crates/flowscale-gpu/target/q3/src\bin\fg_quality.rs:141:                let mv = readback_f2(&ctx, &pipe.motion_tex, 
fw, fh);
crates/flowscale-gpu/target/q3/src\bin\fg_quality.rs:200:                let out = readback(&ctx, &out_tex);
q1-fxc-cache
q1-fxc-cache.cs
q1-fxc-cache.exe

Algorithm       Hash                                                                   Path
---------       ----                                                                   ----
SHA256          369C741E7FF2C7C6CAE68B19500D72742F285A9AD3288660BBDED06ED8A6387D       D:\flowscale\crates\flowscale-g…
SHA256          369C741E7FF2C7C6CAE68B19500D72742F285A9AD3288660BBDED06ED8A6387D       D:\flowscale-snapshots\accepted…


 succeeded in 672ms:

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
crates/flowscale-gpu\src\stage2_tests.rs:160:fn stage2_dark_pill_midpoint() {
crates/flowscale-gpu\src\lib.rs:80:pub const FRAME_INTERP_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/frame_interp.cso"));
crates/flowscale-gpu\src\lib.rs:2999:    fn balanced_1080p_motion_interp_timing() {
@echo off
"C:\Python314\python.exe" -m graphify %*
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe
1920 1080 8 160 168 176
1920 1080 16 320 336 352

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'struct GpuPipeline|interp_cs|interpolation_shader|pub 
.*interp|CreateComputeShader' crates/flowscale-gpu/src/lib.rs; Get-Content 
crates/flowscale-gpu/target/q3/src/bin/fg_errmap.rs | Select-Object -Skip 44 -First 30; Get-Content 
crates/flowscale-gpu/target/q3/src/scene.rs | Select-Object -Skip 58 -First 35; Get-ChildItem Env: | Where-Object Name 
-match 'FXC|CARGO' | Select-Object Name ; py -3.12 -m graphify query 'frame interpolation timing' --budget 500" in 
D:\flowscale
 exited 1 in 723ms:
80:pub const FRAME_INTERP_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/frame_interp.cso"));
256:                .CreateComputeShader(dxbc, None, Some(&mut shader))
259:        shader.ok_or_else(|| GpuError::D3d11("CreateComputeShader returned None".into()))
952:                    .CreateComputeShader(OVERLAY_BLEND_DXBC, None, Some(&mut cs_blend))
956:                cs_blend.ok_or_else(|| GpuError::D3d11("CreateComputeShader returned None".into()))?;
1308:    pub interpolation_ms: f32,
1445:    pub interpolation_ms: Option<f32>,
2046:    pub fn dispatch_frame_interp(
2060:    pub fn dispatch_frame_interp_ex(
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
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
query "frame interpolation timing" --budget 500': Access is denied.



hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/lib.rs | Select-Object 
-Skip 2042 -First 125; Get-Content crates/flowscale-gpu/target/q3/build.log -Tail 18; rg -n 'pub struct 
ComputePipeline|cs_interp|interp_shader' crates/flowscale-gpu/src/lib.rs; Get-ChildItem -Path D:\\flowscale-ab 
-Recurse -Filter 'fg_*.exe' | Select-Object -ExpandProperty FullName -First 18" in D:\flowscale
 succeeded in 742ms:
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
            alpha: alpha.clamp(0.0, 1.0),
            ui_threshold: ui_threshold.max(0.0),
        };
        ctx.update_constant_buffer(&self.interp_cb, &params)?;
        let projected_flow = self.projected_flow.as_ref()
            .filter(|_| 0.0 < params.alpha && params.alpha < 1.0 && self.projection_motion.load(Ordering::Relaxed));
        if let Some((_, _, cb)) = projected_flow {
            ctx.update_constant_buffer(cb, &InterpParams { ui_threshold: -1.0, ..params })?;
        }

        {
            let mut ring = self.timer_ring.lock().unwrap();
            let active = ring.ensure_active(&ctx.context);
            let write_idx = ring.write_idx;
            let slot = &mut ring.slots[write_idx];
            if active { slot.interp_recorded = true;
            unsafe { ctx.context.End(&slot.interp_start) }; }
        }
        unsafe {
            ctx.context.CSSetShader(&self.cs_frame_interp, None);
            ctx.context
                .CSSetConstantBuffers(0, Some(&[Some(self.interp_cb.clone())]));
            ctx.context.CSSetShaderResources(
                0,
                Some(&[
                    Some(prev_srv.clone()),
                    Some(curr_srv.clone()),
                    Some(self.motion_srv.clone()),
                    Some(self.occlusion_srv.clone()),
                ]),
            );
            ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
            if let Some((srv, uav, cb)) = projected_flow {
                ctx.context.CSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
                ctx.context.ClearUnorderedAccessViewUint(uav, &[u32::MAX; 4]);
                ctx.context.CSSetUnorderedAccessViews(1, 1, Some(&Some(uav.clone())), None);
                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
                ctx.context.CSSetUnorderedAccessViews(1, 1, Some(&None), None);
                ctx.context.CSSetShaderResources(4, Some(&[Some(srv.clone())]));
                ctx.context.CSSetConstantBuffers(0, Some(&[Some(self.interp_cb.clone())]));
            }
            ctx.context
                .CSSetUnorderedAccessViews(0, 1, Some(&Some(out_uav.clone())), None);
            self.dispatch_fg(ctx, w.div_ceil(8), h.div_ceil(8));

            ctx.context
                .CSSetShaderResources(0, Some(&[None, None, None, None, None]));
            ctx.context
                .CSSetUnorderedAccessViews(0, 1, Some(&None), None);
        }
        {
            let ring = self.timer_ring.lock().unwrap();
            if ring.slots[ring.write_idx].active { unsafe { ctx.context.End(&ring.slots[ring.write_idx].interp_end) }; 
}
        }
        Ok(())
    }
}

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
            return Ok(adapter);
        }
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
1560:pub struct ComputePipeline {
D:\flowscale-ab\bench-base\target\release\fg_breakdown.exe
D:\flowscale-ab\bench-base\target\release\fg_quality.exe
D:\flowscale-ab\bench-base\target\release\fg_real.exe
D:\flowscale-ab\bench-base\target\release\deps\fg_breakdown.exe
D:\flowscale-ab\bench-base\target\release\deps\fg_quality.exe
D:\flowscale-ab\bench-base\target\release\deps\fg_real.exe
D:\flowscale-ab\bench-q1\target\release\fg_breakdown.exe
D:\flowscale-ab\bench-q1\target\release\fg_quality.exe
D:\flowscale-ab\bench-q1\target\release\fg_real.exe
D:\flowscale-ab\bench-q1\target\release\deps\fg_breakdown.exe
D:\flowscale-ab\bench-q1\target\release\deps\fg_quality.exe
D:\flowscale-ab\bench-q1\target\release\deps\fg_real.exe

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content target/q1-fxc-cache.cs -TotalCount 100; 
Get-ChildItem target/q1-fxc-cache -Name | Select-Object -First 14; Get-Process cargo,fxc -ErrorAction SilentlyContinue 
| Select-Object Name,Id,CPU; rg -n 'cs_frame_interp:|cs_frame_interp =' crates/flowscale-gpu/src/lib.rs; python -c 
'import numpy; print(numpy.__version__)'; Get-ChildItem D:\\flowscale\\crates\\flowscale-gpu -Filter AGENTS.md" in 
D:\flowscale
 succeeded in 855ms:

using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
class Fxc {
    const string Compiler = @"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe";
    static int Main(string[] args) {
        string shader = args[args.Length - 1];
        int output = Array.FindIndex(args, x => x == "/Fo") + 1;
        string cache = "";
        if (output > 0 && Path.GetFileName(shader) == "motion_est.hlsl") {
            string entry = args[Array.FindIndex(args, x => x == "/E") + 1];
            using (var sha = SHA256.Create())
                cache = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "q1-fxc-cache", entry + "-" + 
BitConverter.ToString(sha.ComputeHash(File.ReadAllBytes(shader))) + ".cso");
            if (File.Exists(cache)) { File.Copy(cache, args[output], true); return 0; }
        }
        var psi = new ProcessStartInfo(Compiler, String.Join(" ", args.Select(x => "\"" + x + "\"")));
        psi.UseShellExecute = false;
        using (var p = Process.Start(psi)) {
            p.WaitForExit();
            return p.ExitCode;
        }
    }
}

coarse-62-5D-00-74-30-5F-E6-EB-BC-CA-01-17-CC-D7-39-45-56-65-C2-E2-2B-D3-64-09-7F-33-00-6A-07-2D-AF-49.cso
main-62-5D-00-74-30-5F-E6-EB-BC-CA-01-17-CC-D7-39-45-56-65-C2-E2-2B-D3-64-09-7F-33-00-6A-07-2D-AF-49.cso

1574:    cs_frame_interp: ID3D11ComputeShader,
1695:            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
Traceback (most recent call last):
  File "<string>", line 1, in <module>
    import numpy; print(numpy.__version__)
    ^^^^^^^^^^^^
ModuleNotFoundError: No module named 'numpy'
Name     Id   CPU
----     --   ---
cargo 34320  0.23
fxc   15772 57.28


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-FileHash crates/flowscale-gpu/shaders/motion_est.hlsl; 
Get-ChildItem target -Directory | Select-Object -ExpandProperty Name; Get-ChildItem target -Recurse -Filter 
motion_est.cso | Select-Object -First 15 FullName,Length,LastWriteTime | Format-Table -AutoSize; Get-Item 'C:\\Program 
Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe' | Select-Object Name; rg -n 'b50|case|scene|texture' 
crates/flowscale-gpu/target/q3/src/bin/fg_quality.rs | Select-Object -Last 15; Get-Content 
crates/flowscale-gpu/target/q3/src/scene.rs -TotalCount 58" in D:\flowscale
 succeeded in 1020ms:

Algorithm       Hash                                                                   Path
---------       ----                                                                   ----
SHA256          D4DB44FEFE0EF5E53269E907B593C9BDF07DC3C8A068048AF0272753DB217433       D:\flowscale\crates\flowscale-g…
debug
q1-bench
q1-followup
q1-fxc-cache
q1-original
q2-bench
release
tmp


FullName                                                                                        Length LastWriteTime
--------                                                                                        ------ -------------
D:\flowscale\target\debug\build\flowscale-gpu-36a0335cb0aff257\out\motion_est.cso               279196 11/22/2026 2:48…
D:\flowscale\target\debug\build\flowscale-gpu-c05cb5d6397b0411\out\motion_est.cso               279196 11/22/2026 2:51…
D:\flowscale\target\debug\build\unlossless-gpu-158d21335c493ee7\out\motion_est.cso                2668 11/14/2026 11:3…
D:\flowscale\target\q1-bench\release\build\flowscale-gpu-b60bcd542fbef017\out\motion_est.cso    279196 11/22/2026 3:16…
D:\flowscale\target\q1-followup\release\build\flowscale-gpu-b60bcd542fbef017\out\motion_est.cso 254188 11/22/2026 1:38…
D:\flowscale\target\release\build\flowscale-gpu-143f73625ffbb7d5\out\motion_est.cso             279196 11/22/2026 2:50…
D:\flowscale\target\release\build\flowscale-gpu-b60bcd542fbef017\out\motion_est.cso             279196 11/22/2026 2:47…
D:\flowscale\target\release\build\unlossless-gpu-4e183c8b4bd5f117\out\motion_est.cso              2668 11/14/2026 11:3…


Name
----
fxc.exe
150:                    if scene.layers && !in_panel(x, y) { continue; }
162:            "b50" => (50, 8), "b25" => (25, 8), "perf25" => (25, 5), "low25" => (25, 4), _ => (100, 8),
166:    let regions: [(&str, Option<Rect>); 4] = [("scene", None), ("hud_box", Some(HUD_OPAQUE)), ("hud_panel", 
Some(HUD_PANEL)), ("crosshair", Some(CROSSHAIR))];
167:    println!("{:<10} {:>5} | {:>7} {:>7} {:>9} {:>9}   (PSNR dB vs true midpoint; 8 samples)", "config", "px/f", 
"scene", "hud_box", "hud_panel", "crosshair");
184:            scene.render(f - 1.0, speed, &mut previous);
185:            scene.render(f, speed, &mut a);
186:            scene.render(f + 1.0, speed, &mut b);
187:            scene.render(f + 0.5, speed, &mut truth);
196:                let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
226:        scene.render_hud_slight(f - 1.0, 3.0, &mut previous);
227:        scene.render_hud_slight(f, 3.0, &mut a);
228:        scene.render_hud_slight(f + 1.0, 3.0, &mut b);
229:        scene.render_hud_slight(f + 0.5, 3.0, &mut truth);
238:            let (out_tex, _, out_uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
250:    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");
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


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
Get-Content \""'$q'"\\build.log\" -Tail 20; Get-ChildItem D:\\flowscale\\target\\q2-bench -Name; Get-ChildItem \""'$q" 
-Filter '"'baseline*' -Name; Get-Process cargo,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; 
Get-ChildItem D:\\flowscale -Force -Directory | Where-Object Name -match 'venv|graph' | Select-Object Name; rg -n 
'match.*preset|FLOWSCALE_BENCH' crates/flowscale-gpu/src/lib.rs | Select-Object -Last 16" in D:\flowscale
 succeeded in 829ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 1m 24s
examples
src
Cargo.lock
Cargo.toml
baseline-fg_quality.log

Name
----
graphify-out
3001:        let (w, h) = match std::env::var("FLOWSCALE_BENCH_HEIGHT").as_deref() {
3006:        let flow_scale = std::env::var("FLOWSCALE_BENCH_FLOW_SCALE")
3009:        let (preset, radius) = match std::env::var("FLOWSCALE_BENCH_PRESET").as_deref() {


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$gpu='"'D:\\flowscale\\crates\\flowscale-gpu'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
Copy-Item "$gpu'"\\src\\lib.rs\" \""'$q'"\\lib.orig\"
"'$lib=[IO.File]::ReadAllText("$q'"\\lib.orig\")
"'$lib=$lib.Replace('"'ctx.create_compute_shader(FRAME_INTERP_DXBC)?','ctx.create_compute_shader(&std::env::var_os(\"Q3
_SHADER\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| FRAME_INTERP_DXBC.to_vec()))?')
[IO.File]::WriteAllText(\""'$gpu'"\\src\\lib.rs\","'$lib)
$err="$q'"\\src\\bin\\fg_errmap.rs\"
"'$s=[IO.File]::ReadAllText($err).Replace('"'0.5, 0.5).unwrap();','0.5, std::env::var(\"Q3_STAGE\").ok().and_then(|v| 
v.parse::<f32>().ok()).unwrap_or(0.0) + 0.5).unwrap();')
[IO.File]::WriteAllText("'$err,$s)
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'
cargo build --offline --release --manifest-path \""'$q'"\\Cargo.toml\" --bin fg_errmap --bin fg_quality --bin fg_real 
--bin fg_breakdown *> \""'$q'"\\override.log\"
"'$result=$LASTEXITCODE
Copy-Item "$q'"\\lib.orig\" \""'$gpu'"\\src\\lib.rs\" -Force
Get-Content \""'$q'"\\override.log\" -Tail 14
exit "'$result' in D:\flowscale
 exited 101 in 9619ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
error: failed to remove file `D:\flowscale\target\q1-bench\release\fg_breakdown.exe`

Caused by:
  Access is denied. (os error 5)
warning: build failed, waiting for other jobs to finish...

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$s=$s.Replace('"'float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);' + [Environment]::NewLine + '    // 
Edge-preserving','uint stage = (uint)UiThreshold;' + [Environment]::NewLine + '    float uiThreshold = 
frac(UiThreshold);' + [Environment]::NewLine + '    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);' + 
[Environment]::NewLine + '    // Edge-preserving')
"'$from=$s.IndexOf('"'uint stage =')
if("'$from -lt 0){ throw '"'stage anchor missing' }
"'$s=$s.Substring(0,$from)+$s.Substring($from).Replace('"'UiThreshold','uiThreshold').Replace('(uint)uiThreshold','(uin
t)UiThreshold').Replace('frac(uiThreshold)','frac(UiThreshold)')
"'$anchors=[ordered]@{
'"'// 1-step forward'='1|lerp(prevSample, currSample, Alpha)'
'// Resolve unsupported'='2|lerp(prevSample, currSample, Alpha)'
'float2 alternateMotion'='3|lerp(prevSample, currSample, Alpha)'
'float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));'='4|lerp(prevSample, currSample, Alpha)'
'// Prefer the warp'='5|warped'
'// Resolve uncertain'='6|warped'
'// A disagreeing endpoint'='7|warped'
'// Gated 4-tap'='8|warped'
'if (uiThreshold > 0.0f)'='9|warped'
'float3 prevChroma = Chroma(linearPrev.rgb);'='10|warped'
'// Nearly identical'='11|float4(staticMask, bad, uncovered, 1.0f)'
'OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);'='12|float4(saturate(abs(mvPx.x)/64.0f), 
saturate(abs(mvPx.y)/16.0f), saturate(supportError/16.0f), 1.0f)'
}
foreach("'$anchor in $anchors.Keys) {
  $value=$anchors[$anchor].Split('"'|')
  "'$match='"'    '+"'$anchor
  if ($anchor -eq '"'if (uiThreshold > 0.0f)') {"'$match+="`r`n    {"}
  $idx=$s.IndexOf($match)
  if($idx -lt 0){ throw "missing $anchor" }
  $s=$s.Insert($idx,"    if (stage == $($value[0])) { OutputFrame[tid.xy] = $($value[1]); return; }`r`n")
}
[IO.File]::WriteAllText("$q'"\\diagnostic.hlsl\","'$s)
& $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\diagnostic.cso\" \""'$q'"\\diagnostic.hlsl\"" in D:\flowscale
 succeeded in 1694ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\diagnostic.cso

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'
@'
from pathlib import Path
import math
import sys

def psnr(total, n):
    return 10 * math.log10(n * 3 * 255**2 / total) if total else 99.0

def report(root):
    root = Path(root)
    w, h, speed, a, m, b = map(int, (root/'meta.txt').read_text().split())
    solid = lambda x, phase: (x + phase) % 360 < 72
    masks = {}
    for x in range(50, w-50):
        A, M, B = (solid(x, p) for p in (a,m,b))
        if M:
            z = (x+m)%360
            k = 'inside' if 8 <= z < 64 else 'edge'
        else:
            k = 'covered' if B and not A else 'revealed' if A and not B else 'bg' if not A and not B else 'other'
        masks.setdefault(k, []).append(x * 4)
    truth = (root/'truth.bgra').read_bytes()
    prev = (root/'a.bgra').read_bytes()
    curr = (root/'b.bgra').read_bytes()
    outputs = [('out', (root/'out.bgra').read_bytes())]
    totals = {key: [0]*(len(outputs)+3) for key in masks}
    counts = dict.fromkeys(masks, 0)
    for y in range(300,700):
        for key, xs in masks.items():
            for off in xs:
                if 936*4 <= off <= 984*4: continue
                i = y*w*4 + off
                targets = truth[i:i+3]
                for n, (_, output) in enumerate(outputs):
                    totals[key][n] += sum((output[i+c]-t)**2 for c,t in enumerate(targets))
                if key == 'inside':
                    p = i + speed*4
                    q = i - speed*4
                    for c, t in enumerate(targets):
                        A, B = prev[p+c], curr[q+c]
                        totals[key][-3] += (A-t)**2
                        totals[key][-2] += (B-t)**2
                        totals[key][-1] += ((A+B)*.5-t)**2
                counts[key] += 1
    print(root.name, ' '.join(f'{k}={psnr(v[0],counts[k]):.2f}' for k,v in totals.items()),
          'oracle interior A/B/avg', '/'.join(f'{psnr(v,counts[\"inside\"]):.2f}' for v in totals['inside'][-3:]))

for root in sys.argv[1:]:
    report(root)
'@ | Set-Content \""'$q/metrics.py"
Get-Content "$q/override.log" -Tail 10
Get-ChildItem "$q" -Filter '"'*.cso' -Name
Get-Content \""'$q/baseline-fg_quality.log" -Tail 17
python "$q/metrics.py" D:/flowscale-ab/errmap/s8 D:/flowscale-ab/errmap/s16' in D:\flowscale
 succeeded in 3422ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
error: failed to remove file `D:\flowscale\target\q1-bench\release\fg_breakdown.exe`

Caused by:
  Access is denied. (os error 5)
warning: build failed, waiting for other jobs to finish...
diagnostic.cso
low25         48 |   14.05   70.68     20.06     14.42
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.13
b50            3 |       -       -         -         -      32.40
b25            3 |       -       -         -         -      32.10
perf25         3 |       -       -         -         -      32.32
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.60   99.00     22.85     21.12      33.13
b50        |   22.83   99.00     22.98     23.03      32.40
b25        |   19.30   99.00     22.49     19.17      32.10
perf25     |   19.33   99.00     22.51     19.34      32.32
low25      |   17.01   71.47     22.26     16.47      32.02
s8 bg=41.53 covered=24.88 edge=22.60 inside=26.78 revealed=25.93 oracle interior A/B/avg 99.00/99.00/99.00
s16 inside=25.36 edge=19.89 revealed=17.34 bg=35.79 covered=17.61 oracle interior A/B/avg 99.00/99.00/99.00

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
Get-ChildItem \""'$bench'"\\fg*.exe\" | Select-Object Name,LastWriteTime
"'$env:Q3_SHADER="$q'"\\diagnostic.cso\"
foreach ("'$stage in 0..12) { $env:Q3_STAGE="$stage"; & "$bench'"\\fg_errmap.exe\" \""'$q'"\\s8-stage"'$stage" 8 *> 
"$q'"\\diag.log\"; if ("'$LASTEXITCODE) { Get-Content "$q'"\\diag.log\"; exit "'$LASTEXITCODE } }
python "$q'"\\metrics.py\" "'$(foreach ($stage in 0..10) {"$q'"\\s8-stage"'$stage"})' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/stage2_tests.rs 
-TotalCount 260; rg -n '"'^fn |''^    fn '"' crates/flowscale-gpu/src/stage2_tests.rs" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-ChildItem \""'$q" 
-Filter '"'baseline*' | Select-Object Name,Length; Get-Content \""'$q/baseline-fg_real.log" -Tail 18; Get-Content 
"$q/baseline-fg_breakdown.log" -Tail 12; rg -n '"'"'^b50'"' \""'$q/baseline-fg_quality.log"; Get-FileHash 
crates/flowscale-gpu/src/lib.rs,D:'"\\flowscale-snapshots\\accepted-2-q2\\crates\\flowscale-gpu\\src\\lib.rs; 
Get-ChildItem flowscale-hub/patches -Name | Select-Object -First 15" in D:\flowscale
 succeeded in 642ms:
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
fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (384, 320);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 25).unwrap();
    let frames = [0.0, 40.0, 80.0].map(|dx| upload(&ctx, w, h, &image(w, h, dx, 0.0, 0.0)));
    for pair in frames.windows(2) {
        pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    }
    let count_correct = || {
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
fn hud_protection_does_not_pin_matching_world_intensities() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (512, 384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let prev = upload(&ctx, w, h, &image(w, h, 0.0, 0.0, 0.0));
    let curr = upload(&ctx, w, h, &image(w, h, 48.0, 48.0, 0.0));
    let truth = image(w, h, 24.0, 24.0, 0.0);
    let motion = vec![[48.0f32, 48.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
    let confidence = vec![1.0f32; motion.len()];
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex, 0, None, motion.as_ptr().cast(), pipeline.flow_width * 8, 0,
        );
        ctx.context.UpdateSubresource(
            &pipeline.occlusion_tex, 0, None, confidence.as_ptr().cast(), pipeline.flow_width * 4, 0,
        );
    }
    for threshold in [0.0, 0.5] {
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, threshold).unwrap();
        let actual: Vec<u32> = read(&ctx, &out);
        let mut bad = 0;
        for y in 80..300 {
            for x in 80..400 {
                let i = (y * w + x) as usize;
                bad += usize::from(((actual[i] & 255) as i32 - (truth[i] & 255) as i32).abs() > 8);
            }
        }
        eprintln!("HUD threshold {threshold}: {bad}/70400 incorrect world pixels");
        assert!(bad < 71, "HUD protection pinned moving world pixels: {bad}");
    }
}

#[test]
fn stage2_all_group_phases_have_no_coherent_motion_bands() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w,h) = (389,323);
    for pct in [25,50,75,100] { for radius in [8,5] {
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
    let mx = (80*pipeline.flow_width).div_ceil(w);
    let my = (80*pipeline.flow_height).div_ceil(h);
    for py in 0..8 { for px in 0..8 {
        let x_phase = (px * w) as f32 / pipeline.flow_width as f32;
        let y_phase = (py * h) as f32 / pipeline.flow_height as f32;
        let prev = upload(&ctx, w, h, &image(w, h, x_phase, y_phase, 0.0));
        let curr = upload(&ctx, w, h, &image(w, h, x_phase + 48.0, y_phase + 48.0, 0.0));
        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
        let vectors: Vec<[f32;2]> = read(&ctx,&pipeline.motion_tex);
        let (mut good,mut count) = (0,0);
        for fy in my..pipeline.flow_height-my {
            let mut run = 0;
            for fx in mx..pipeline.flow_width-mx {
                let mv = vectors[(fy*pipeline.flow_width+fx) as usize];
                let valid = (mv[0]-48.0).hypot(mv[1]-48.0) <= 1.0;
                good += usize::from(valid); count += 1;
                run = if valid { 0 } else { run+1 };
                assert!(run < 8, "coherent horizontal band at phase ({px},{py}), flow ({fx},{fy})");
            }
        }
        for fx in mx..pipeline.flow_width-mx {
            let mut run = 0;
5:fn upload(ctx: &D3d11Context, w: u32, h: u32, pixels: &[u32]) -> ID3D11ShaderResourceView {
34:fn scene(x: f32, y: f32) -> f32 {
40:fn image(w: u32, h: u32, dx: f32, dy: f32, opacity: f32) -> Vec<u32> {
54:fn stage2_translation_range_and_grid_phases() {
95:fn low_end_single_pass_matches_balanced_within_radius() {
132:fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
160:fn stage2_dark_pill_midpoint() {
200:fn hud_protection_does_not_pin_matching_world_intensities() {
234:fn stage2_all_group_phases_have_no_coherent_motion_bands() {
273:fn stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16() {
299:fn stage2_pending_timer_slots_are_never_overwritten() {
314:fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
365:fn moving_bar_leading_edge_follows_projected_flow() {
426:fn projected_color_match_does_not_override_a_consistent_local_warp() {
478:fn stage2_pan_preserves_separately_moving_world_edges() {
519:fn stage2_replay_recorded_pans() {
590:fn stage2_hud_text_slight_motion() {

 succeeded in 791ms:

5:b50            8 |   28.68   99.00     27.49     23.93
12:b50           16 |   25.74   99.00     23.99     22.95
19:b50           48 |   19.35   99.00     20.30     22.35
26:b50            3 |       -       -         -         -      32.40
35:b50        |   22.83   99.00     22.98     23.03      32.40
Name                      Length
----                      ------
baseline-fg_breakdown.log      0
baseline-fg_quality.log     2231
baseline-fg_real.log         192
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
                               1
                               1
iter1-mmcss.diff
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter4-budget-swap.diff
iter5-hud.diff
q1-midpoint-flow.diff
q2-temporal.diff


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/stage2_tests.rs | 
Select-Object -Skip 362 -First 115; Get-ChildItem crates/flowscale-gpu/target/q3 -Directory -Filter 's8*' -Name" in 
D:\flowscale
 succeeded in 599ms:

#[test]
fn moving_bar_leading_edge_follows_projected_flow() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
    let (width, height) = (320, 128);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let frame = |background_shift: i32, bar_left: u32| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| {
                let (x, y) = (i % width, i / width);
                if (bar_left..bar_left + 32).contains(&x) {
                    0xffe0_2010
                } else {
                    let gray = (scene((x as i32 - background_shift) as f32, y as f32) * 200.0) as u32;
                    0xff00_0000 | (gray * 0x0001_0101)
                }
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0, 80);
    let curr = frame(16, 144);
    // Supply exact previous-frame flow to isolate interpolation from block matching.
    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
        .map(|i| {
            let x = (i % pipeline.flow_width) * 8 + 4;
            [if (80..112).contains(&x) { 64.0 } else { 16.0 }, 0.0]
        })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex,
            0,
            None,
            flow.as_ptr().cast(),
            pipeline.flow_width * 8,
            0,
        );
    }

    for (alpha, expected_right) in [(0.5, 144u32), (0.75, 160)] {
        pipeline
            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, alpha, 0.0)
            .unwrap();
        let pixels: Vec<u32> = read(&ctx, &out);
        for y in 16..height - 16 {
            let right = (expected_right - 8..expected_right + 8)
                .rev()
                .find(|&x| {
                    let px = pixels[(y * width + x) as usize];
                    ((px >> 16) & 255) > (px & 255) + 170
                })
                .map(|x| x + 1);
            assert!(
                right.is_some_and(|x| x.abs_diff(expected_right) <= 1),
                "alpha {alpha}, row {y}: leading edge {right:?}, expected {expected_right}"
            );
        }
    }
}

#[test]
fn projected_color_match_does_not_override_a_consistent_local_warp() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (320, 128);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx
        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
        .unwrap();
    let frame = |flash_x| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| {
                if i % width == flash_x {
                    0xffc0_c0c0u32
                } else {
                    0xff5a_5a5au32
                }
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(151);
    let curr = frame(167);
    // The wrong trajectory matches two bright pixels and lands on the gray wall.
    // A stationary source-grid neighbor can repair the inconsistent local motion.
    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
        .map(|i| {
            let x = match i % pipeline.flow_width {
                17 => 64.0,
                18 => 16.0,
                19 => 40.0,
                _ => 0.0,
            };
            [x, 0.0]
        })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex,
            0,
            None,
            flow.as_ptr().cast(),
            pipeline.flow_width * 8,
            0,
        );
    }
    pipeline
        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.0)
        .unwrap();
    let pixels: Vec<u32> = read(&ctx, &out);
    assert_eq!(pixels[(64 * width + 159) as usize], 0xff5a_5a5a);
}

#[test]
s8-stage0
s8-stage1
s8-stage10
s8-stage11
s8-stage2
s8-stage3
s8-stage4
s8-stage5
s8-stage6
s8-stage7
s8-stage8
s8-stage9

 succeeded in 42205ms:

s8-stage0 bg=41.53 covered=24.88 edge=22.60 inside=26.78 revealed=25.93 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage1 bg=62.33 covered=16.34 edge=14.14 inside=64.36 revealed=24.97 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage2 bg=62.75 covered=20.03 edge=16.33 inside=64.37 revealed=28.43 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage3 bg=62.75 covered=25.89 edge=20.90 inside=64.37 revealed=28.41 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage4 bg=62.75 covered=27.18 edge=40.20 inside=64.37 revealed=28.43 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage5 bg=57.53 covered=26.07 edge=35.06 inside=64.37 revealed=26.01 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage6 bg=57.53 covered=26.07 edge=35.05 inside=64.37 revealed=25.95 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage7 bg=57.53 covered=25.14 edge=35.05 inside=64.37 revealed=25.92 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage8 bg=57.53 covered=25.10 edge=35.05 inside=64.37 revealed=25.94 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage9 bg=57.57 covered=25.13 edge=35.16 inside=64.99 revealed=25.94 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage10 bg=57.44 covered=25.14 edge=35.16 inside=40.28 revealed=25.94 oracle interior A/B/avg 99.00/99.00/99.00
Name               LastWriteTime
----               -------------
fg_breakdown.exe   11/22/2026 3:16:47 AM
fg_errmap.exe      11/22/2026 3:17:17 AM
fg_quality.exe     11/22/2026 3:17:17 AM
fg_real.exe        11/22/2026 3:17:17 AM
fg_session_sim.exe 11/22/2026 3:16:48 AM


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-ChildItem \""'$q" 
-Directory -Filter '"'s8*' | ForEach-Object { if(Test-Path \""'$($_.FullName)/out.bgra"){ $_.Name } }; Get-Content 
"$q/diag.log" -Tail 6; Get-Content "$q/baseline-fg_breakdown.log" -Tail 12; Get-Process fg_errmap,fg_breakdown,python 
-ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; rg -n '"'"'^[-+]{3}'"' 
flowscale-hub/patches/q2-temporal.diff | Select-Object -First 12" in D:\flowscale
 succeeded in 726ms:
s8-stage0
s8-stage1
s8-stage10
s8-stage11
s8-stage12
s8-stage2
s8-stage3
s8-stage4
s8-stage5
s8-stage6
s8-stage7
s8-stage8
s8-stage9

Name            Id    CPU
----            --    ---
fg_breakdown 28600 266.42
python       24468   1.86
2:--- a/crates/flowscale-gpu/src/lib.rs
3:+++ b/crates/flowscale-gpu/src/lib.rs
125:--- a/crates/flowscale-gpu/src/stage2_tests.rs
126:+++ b/crates/flowscale-gpu/src/stage2_tests.rs
163:--- a/crates/flowscale-gpu/shaders/motion_est.hlsl
164:+++ b/crates/flowscale-gpu/shaders/motion_est.hlsl
299:--- a/flowscale-bench/src/bin/fg_breakdown.rs
300:+++ b/flowscale-bench/src/bin/fg_breakdown.rs
311:--- a/flowscale-bench/src/bin/fg_quality.rs
312:+++ b/flowscale-bench/src/bin/fg_quality.rs
410:--- a/flowscale-bench/src/bin/fg_real.rs
411:+++ b/flowscale-bench/src/bin/fg_real.rs


codex
The shader readbacks locate the interior loss after motion selection. At 8 px/frame, the selected warp reaches 64.4 dB 
in the measured pillar crop. Stationary-layer separation drops it to 40.3 dB, and the final HUD blend drops it to 26.8 
dB. I’ll tighten those overrides and check the HUD and CS2 benchmarks.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$dst="$q'"\\interior.hlsl\"
"'$s=$s.Replace('"'warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);','warped.rgb = lerp(warped.rgb, 
separated, evidence * archWeight * smoothstep(0.012f, 0.06f, diff));')
"'$s=$s.Replace('"'StationaryChroma(prevChroma, currChroma) * changedHue;','StationaryChroma(prevChroma, currChroma) * 
changedHue * smoothstep(0.012f, 0.06f, diff);')
[IO.File]::WriteAllText("'$dst,$s)
& $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\interior.cso\" "'$dst
$env:Q3_SHADER="$q'"\\interior.cso\"
foreach ("'$speed in 8,16,48) { & "$bench'"\\fg_errmap.exe\" \""'$q'"\\i"'$speed" $speed }
& "$bench'"\\fg_real.exe\" *> \""'$q'"\\interior-real.log\"
Get-Content \""'$q'"\\interior-real.log\"
& \""'$bench'"\\fg_quality.exe\" *> \""'$q'"\\interior-quality.log\"
Get-Content \""'$q'"\\interior-quality.log\" -Tail 11" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/interior-real.log" -Tail 10 -ErrorAction SilentlyContinue; Get-Content "$q/baseline-fg_breakdown.log" -Tail 12; 
Get-ChildItem "$q" -Directory -Filter '"'i*' -Name; rg -n 'projection_motion|projected_flow' 
crates/flowscale-gpu/src/lib.rs | Select-Object -First 24; Get-Content \""'$q/src/bin/fg_breakdown.rs" | Select-Object 
-Skip 54 -First 20' in D:\flowscale
 succeeded in 680ms:
i16
i48
i8
1575:    projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
1577:    projection_motion: AtomicBool,
1653:        let projected_flow = if pct >= 25 {
1696:            projected_flow,
1697:            projection_motion: AtomicBool::new(true),
1900:        self.projection_motion.store(use_pyramid, Ordering::Relaxed);
2077:        let projected_flow = self.projected_flow.as_ref()
2078:            .filter(|_| 0.0 < params.alpha && params.alpha < 1.0 && 
self.projection_motion.load(Ordering::Relaxed));
2079:        if let Some((_, _, cb)) = projected_flow {
2105:            if let Some((srv, uav, cb)) = projected_flow {
2774:        assert!(pipeline.projection_motion.load(Ordering::Relaxed), "externally supplied flow keeps projection");
2776:        assert!(!pipeline.projection_motion.load(Ordering::Relaxed));
2778:        assert!(pipeline.projection_motion.load(Ordering::Relaxed));
    if s == 0.0 { 99.0 } else { 10.0 * (255.0f64 * 255.0 * n / s).log10() }
}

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

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
"'$exe='"'D:\\flowscale\\target\\q1-bench\\release\\fg_errmap.exe'
python \""'$q'"\\metrics.py\" \""'$q'"\\i8\" \""'$q'"\\i16\" \""'$q'"\\i48\"
"'$env:Q3_SHADER="$q'"\\diagnostic.cso\"
foreach ("'$speed in 16,48) {
  foreach ($stage in 0,1,2,3,4,5,9,10) { $env:Q3_STAGE="$stage"; & $exe "$q'"\\s"'$speed-stage$stage" $speed }
  python "$q'"\\metrics.py\" "'$(foreach ($stage in 0,1,2,3,4,5,9,10) {"$q'"\\s"'$speed-stage$stage"}) 
}' in D:\flowscale
 succeeded in 30823ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\interior.cso
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         36.80
b50          36.88
b25          36.21
perf25       36.38
low25        34.94
perf25         3 |       -       -         -         -      32.26
low25          3 |       -       -         -         -      32.00

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.70   99.00     16.79     21.13      33.10
b50        |   24.04   99.00     16.34     23.07      32.33
b25        |   19.65   99.00     15.83     19.12      31.96
perf25     |   19.68   99.00     15.84     19.29      32.26
low25      |   17.12   69.28     19.98     16.37      32.00

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-ChildItem \""'$q" 
-Filter '"'*real.log' | Select-Object Name,Length; Get-Content \""'$q/interior-real.log" -Tail 12; Get-Content 
"$q/baseline-fg_breakdown.log" -Tail 10; Get-Process fg_quality,fg_breakdown,fg_real -ErrorAction SilentlyContinue | 
Select-Object Name,Id,CPU; rg -n '"'fn .*live|#\\[ignore' crates/flowscale-capture/src -g '*.rs' | Select-Object -Last 
15" in D:\flowscale
 succeeded in 754ms:

Name                 Length
----                 ------
baseline-fg_real.log    192
interior-real.log       192
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         36.80
b50          36.88
b25          36.21
perf25       36.38
low25        34.94
fg_breakdown              1
crates/flowscale-capture/src\lib.rs:2382:    fn single_slot_queue_delivers_only_the_latest_unread_frame() {


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/src/bin/fg_real.rs" | Select-Object -Skip 54 -First 90; Get-Content "$q/interior-quality.log" -Tail 15; rg -n 
'"'pub const W|fxc|includes' crates/flowscale-gpu/build.rs; Get-Process fg_quality,fg_breakdown,fg_errmap -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU" in D:\flowscale
 exited 1 in 756ms:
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
    }
    println!("fg_real (skip-frame, PSNR dB vs real middle frame)");
    for (name, e) in acc {
        println!("{name:<10} {:>7.2}", psnr(e));
    }
}
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.10
b50            3 |       -       -         -         -      32.33
b25            3 |       -       -         -         -      31.96
perf25         3 |       -       -         -         -      32.26
low25          3 |       -       -         -         -      32.00

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.70   99.00     16.79     21.13      33.10
b50        |   24.04   99.00     16.34     23.07      32.33
b25        |   19.65   99.00     15.83     19.12      31.96
perf25     |   19.68   99.00     15.84     19.29      32.26
low25      |   17.12   69.28     19.98     16.37      32.00
23:fn find_fxc() -> PathBuf {
31:    let preferred = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe");
40:            .map(|e| e.path().join("x64").join("fxc.exe"))
49:    PathBuf::from("fxc.exe")
58:    let fxc = find_fxc();
71:            let output = Command::new(&fxc)
85:                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", fxc.display()));
89:                    "fxc failed for {}:\n{}\n{}",

Name            Id    CPU
----            --    ---
fg_breakdown 28600 487.59
fg_errmap    34880   1.53


 succeeded in 59621ms:
i8 bg=57.24 covered=25.07 edge=33.96 inside=52.37 revealed=25.93 oracle interior A/B/avg 99.00/99.00/99.00
i16 inside=39.01 edge=27.60 revealed=17.34 bg=56.42 covered=17.70 oracle interior A/B/avg 99.00/99.00/99.00
i48 covered=15.38 edge=26.34 inside=29.23 revealed=16.70 bg=51.21 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage0 inside=25.36 edge=19.89 revealed=17.34 bg=35.79 covered=17.61 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage1 inside=21.42 edge=12.73 revealed=17.44 bg=59.99 covered=17.93 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage2 inside=23.96 edge=13.65 revealed=19.95 bg=62.79 covered=19.52 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage3 inside=28.17 edge=19.27 revealed=19.97 bg=62.79 covered=19.39 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage4 inside=39.53 edge=28.84 revealed=19.97 bg=62.79 covered=19.93 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage5 inside=39.90 edge=28.69 revealed=18.11 bg=59.35 covered=19.37 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage9 inside=39.02 edge=27.62 revealed=17.17 bg=59.61 covered=17.69 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage10 inside=39.01 edge=27.62 revealed=17.17 bg=59.60 covered=17.69 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage0 covered=15.13 edge=21.32 inside=24.03 revealed=16.45 bg=25.71 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage1 covered=18.65 edge=12.07 inside=13.26 revealed=13.53 bg=46.62 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage2 covered=17.49 edge=12.14 inside=14.07 revealed=17.02 bg=48.66 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage3 covered=17.24 edge=12.29 inside=15.17 revealed=17.29 bg=48.88 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage4 covered=16.88 edge=29.98 inside=30.18 revealed=17.34 bg=49.76 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage5 covered=16.07 edge=30.49 inside=30.17 revealed=16.33 bg=48.63 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage9 covered=15.38 edge=26.67 inside=29.28 revealed=16.76 bg=49.15 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage10 covered=15.38 edge=26.67 inside=29.28 revealed=16.76 bg=51.19 oracle interior A/B/avg 99.00/99.00/99.00

 succeeded in 342796ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 1m 24s
b25            3 |       -       -         -         -      32.10
perf25         3 |       -       -         -         -      32.32
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.60   99.00     22.85     21.12      33.13
b50        |   22.83   99.00     22.98     23.03      32.40
b25        |   19.30   99.00     22.49     19.17      32.10
perf25     |   19.33   99.00     22.51     19.34      32.32
low25      |   17.01   71.47     22.26     16.47      32.02
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      18.85   19.09   24.23        0/48
b50       18.97   19.12   24.58        0/48
perf25    15.18   15.40   21.37        0/48
low25     13.80   14.03   18.43        0/48

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$gates=[ordered]@{
'"'exact'='(diff < 0.005f && mvLen2 > 64.0f && supportError < 1.0f)'
'strong'='(diff < 0.015f && mvLen2 > 100.0f && supportError < 1.0f && occConf > 0.7f && gridVariation < 4.0f)'
'texture'='(diff < 0.015f && mvLen2 > 64.0f && supportError < 1.0f && occConf > 0.6f && gridVariation < 4.0f)'
'chroma'='(diff < 0.015f && mvLen2 > 64.0f && supportError < 1.0f && occConf > 0.6f && gridVariation < 4.0f && 
staticDiff > 0.04f)'
}
foreach ("'$name in $gates.Keys) {
  $t=$s.Replace('"'float mvLen2 = dot(mvPx, mvPx);',\"float mvLen2 = dot(mvPx, mvPx);"'`r`n    bool intactWarp = 
$($gates[$name]);")
  if($name -eq '"'texture') {
    "'$t=$t.Replace('"'bool intactWarp =','bool intactWarp =')
    "'$code=@'"'
    if (intactWarp)
    {
        float2 along = 2.0f * mv * rsqrt(mvLen2);
        float3 p = PrevFrame.SampleLevel(LinearClamp, uvPrev + along, 0).rgb;
        float3 q = CurrFrame.SampleLevel(LinearClamp, uvCurr + along, 0).rgb;
        float3 pp = PrevFrame.SampleLevel(LinearClamp, uvPrev - along, 0).rgb;
        float3 qq = CurrFrame.SampleLevel(LinearClamp, uvCurr - along, 0).rgb;
        intactWarp = max(length(p-q), length(pp-qq)) < 0.015f
            && max(length(p-prevSample.rgb), length(pp-prevSample.rgb)) > 0.015f;
    }
'@
    "'$t=$t.Replace('"'    // Visibility is explicit',"'$code + "`r`n    // Visibility is explicit")
  }
  $t=$t.Replace('"'evidence * archWeight);','evidence * archWeight * (intactWarp ? 0.0f : 1.0f));')
  "'$t=$t.Replace('"'StationaryChroma(prevChroma, currChroma) * changedHue;','StationaryChroma(prevChroma, currChroma) 
* changedHue * (intactWarp ? 0.0f : 1.0f);')
  [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
  if ($LASTEXITCODE) { exit $LASTEXITCODE }
  $env:Q3_SHADER="$q'"\\"'$name.cso"
  & "$bench'"\\fg_real.exe\" *> \""'$q'"\\"'$name-real.log"
  & "$bench'"\\fg_quality.exe\" b50 *> \""'$q'"\\"'$name-quality.log"
  Get-Content "$q'"\\"'$name-real.log" -Tail 5
  Get-Content "$q'"\\"'$name-quality.log" -Tail 1
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'exact','strong','texture','chroma'){ Get-Content \""'$q/$n-real.log" -Tail 5 -ErrorAction SilentlyContinue; 
Get-Content "$q/$n-quality.log" -Tail 3 -ErrorAction SilentlyContinue }; Get-Content "$q/baseline-fg_breakdown.log" 
-Tail 8; Get-Process fg_breakdown,fg_quality,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU' in 
D:\flowscale
 exited 1 in 596ms:
b100         37.08
b50          37.07
b25          36.58
perf25       36.70
low25        35.01
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   24.02   99.00     20.26     23.14      32.39
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b100      18.85   19.09   24.23        0/48
b50       18.97   19.12   24.58        0/48
perf25    15.18   15.40   21.37        0/48
low25     13.80   14.03   18.43        0/48

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$a=$s.IndexOf('"'    // A disagreeing endpoint')
"'$b=$s.IndexOf('"'    // Gated 4-tap',"'$a)
$code=@'"'
    // A source that can be tracked with a different motion belongs to the occluder.
    [branch] if (projectedSize.x > 0 && diff > 0.055f && prevValid * currValid > 0.0f)
    {
        float2 cellScale = float2(flowSize);
        int2 atPrev = clamp(int2(round(uvPrev * cellScale - 0.5f)), int2(0,0), maxFlow);
        float2 prevMotion = MotionVectors.Load(int3(atPrev, 0));
        float2 prevShift = prevMotion * invFrame;
        float2 shiftDelta = prevMotion - mvPx;
        bool prevCovered = false;
        if (dot(shiftDelta, shiftDelta) > 9.0f)
        {
            float2 at = uvPrev + prevShift;
            if (all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame))
                prevCovered = length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - prevSample.rgb) < 0.012f;
        }

        bool currCovered = false;
        if (alternateScore < 0.15f && length(alternateMotion - mvPx) > 3.0f)
        {
            float2 at = uvCurr - alternateMotion * invFrame;
            if (SourceFlowError(at + Alpha * alternateMotion * invFrame, alternateMotion, invFrame, flowSize) < 2.0f)
                currCovered = length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - currSample.rgb) < 0.012f;
        }
        if (prevCovered "'!= currCovered)
            warped = prevCovered ? currSample : prevSample;
    }

'"'@
"'$s=$s.Substring(0,$a)+$code+$s.Substring($b)
[IO.File]::WriteAllText("$q'"\\occlusion.hlsl\","'$s)
& $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\occlusion.cso\" \""'$q'"\\occlusion.hlsl\"
"'$env:Q3_SHADER="$q'"\\occlusion.cso\"
foreach("'$speed in 8,16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\occ"'$speed" $speed }
python "$q'"\\metrics.py\" \""'$q'"\\occ8\" \""'$q'"\\occ16\" \""'$q'"\\occ48\"
& \""'$bench'"\\fg_real.exe\" *> \""'$q'"\\occlusion-real.log\"
Get-Content \""'$q'"\\occlusion-real.log\" -Tail 5" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 66010ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\exact.cso
b100         37.08
b50          37.07
b25          36.58
perf25       36.70
low25        35.01
b50        |   24.02   99.00     20.26     23.14      32.39
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\strong.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\texture.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.52   99.00     22.98     23.27      32.40
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\chroma.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.66   99.00     22.91     23.11      32.40

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'strong','texture','chroma'){ Write-Output "'$n; Get-Content "$q/$n-real.log" -Tail 5 -ErrorAction SilentlyContinue; 
Get-Content "$q/$n-quality.log" -Tail 1 -ErrorAction SilentlyContinue }; Get-Content crates/flowscale-gpu/src/lib.rs | 
Select-Object -Skip 2996 -First 112; Get-ChildItem target/release/deps -Filter '"'flowscale_gpu-*.exe' | Select-Object 
Name,LastWriteTime -Last 8" in D:\flowscale
 succeeded in 642ms:
strong
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
texture
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.52   99.00     22.98     23.27      32.40
chroma
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.66   99.00     22.91     23.11      32.40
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
                .dispatch_upscale(&ctx, ScalingType::Fsr, &interp_srv, &out_uav, 128, 128, 256, 256, 5)
                .unwrap();
            unsafe { ctx.context.Flush() };
            std::thread::sleep(std::time::Duration::from_millis(2));
        }

        let timings = pipeline
            .last_gpu_timings()
            .expect("expected resolved GPU timings after 8 flushed frames");
        assert!(timings.0.is_finite() && timings.0 >= 0.0);
        assert!(timings.1.is_finite() && timings.1 >= 0.0);
        assert!(timings.2.is_finite() && timings.2 >= 0.0);
        assert!(timings.0 + timings.1 + timings.2 > 0.0);
    }

    #[test]
    fn fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly() {
        use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
        use windows::Win32::Graphics::Direct3D11::{
            D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_USAGE_STAGING,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, WINDOW_EX_STYLE,
            WNDCLASSEXW, WS_POPUP,
        };

        unsafe extern "system" fn wndproc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }

        let Ok(ctx) = D3d11Context::new(0) else {
            return;
        };
        let cls_name = w!("FlowScaleGpuFpsCacheTest");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            lpszClassName: cls_name,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&wc) };
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                cls_name,
                w!("CacheTest"),
                WS_POPUP,
                0,
                0,
                160,

Name                               LastWriteTime
----                               -------------
flowscale_gpu-11e95defa930f5fe.exe 11/21/2026 11:48:02 AM
flowscale_gpu-d1d70165b1fb898c.exe 11/22/2026 2:50:25 AM
flowscale_gpu-f29630d37f47147b.exe 11/16/2026 7:22:58 AM


 succeeded in 23586ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\occlusion.cso
occ8 bg=41.53 covered=25.27 edge=22.60 inside=26.78 revealed=25.93 oracle interior A/B/avg 99.00/99.00/99.00
occ16 inside=25.36 edge=19.89 revealed=17.34 bg=35.79 covered=17.78 oracle interior A/B/avg 99.00/99.00/99.00
occ48 covered=15.28 edge=21.32 inside=24.03 revealed=16.45 bg=25.71 oracle interior A/B/avg 99.00/99.00/99.00
b100         37.23
b50          37.13
b25          36.64
perf25       36.74
low25        35.01

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'pub fn measure_fg_stages|fn measure_fg_stages' 
crates/flowscale-gpu/src/lib.rs; Get-ChildItem 'C:\\Users\\garvana\\.codex' -Filter '*graphify*' -Depth 3 -ErrorAction 
SilentlyContinue | Select-Object -First 12 FullName; Get-ChildItem 'C:\\Users\\garvana\\.local' -Filter '*graphify*' 
-Depth 4 -ErrorAction SilentlyContinue | Select-Object -First 10 FullName" in D:\flowscale
 succeeded in 783ms:
1317:pub fn measure_fg_stages(ctx: &D3d11Context, w: u32, h: u32, flow_scale_pct: i32, search_radius: i32, frames: 
usize)

FullName
--------
C:\Users\garvana\.codex\skills\graphify
C:\Users\garvana\.codex\skills\graphify\.graphify_version
C:\Users\garvana\.local\bin\graphify.cmd


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\diagnostic.hlsl\")
"'$s=$s.Replace('"'    if (stage == 12)',\"    if (stage == 13) { OutputFrame[tid.xy] = prevSample; return; }"'`r`n    
if (stage == 14) { OutputFrame[tid.xy] = currSample; return; }`r`n    if (stage == 12)")
[IO.File]::WriteAllText("$q'"\\taps.hlsl\","'$s)
& $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\taps.cso\" \""'$q'"\\taps.hlsl\"
"'$env:Q3_SHADER="$q'"\\taps.cso\"
foreach("'$speed in 8,16,48){ foreach($stage in 12..14){ $env:Q3_STAGE="$stage"; & "$bench'"\\fg_errmap.exe\" 
\""'$q'"\\s"'$speed-stage$stage" $speed } }
python "$q'"\\metrics.py\" "'$(foreach($speed in 8,16,48){ foreach($stage in 13..14){"$q'"\\s"'$speed-stage$stage"} 
})' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$gpu='"'D:\\flowscale\\crates\\flowscale-gpu'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
@'"'
use flowscale_gpu::{measure_fg_stages, D3d11Context};
fn main() {
    let ctx = D3d11Context::new(0).unwrap();
    let low = std::env::args().any(|s| s == \"low\");
    let (flow, radius) = if low { (25, 4) } else { (50, 8) };
    let t = measure_fg_stages(&ctx,1920,1080,flow,radius,36).unwrap();
    println"'!("flow {flow}: {:.3} ms ({:.3} + {:.3})", t.motion_ms + t.interpolation_ms, t.motion_ms, 
t.interpolation_ms);
}
'"'@ | Set-Content \""'$q'"\\src\\bin\\timing.rs\"
"'$lib=[IO.File]::ReadAllText("$q'"\\lib.orig\")
"'$lib=$lib.Replace('"'ctx.create_compute_shader(FRAME_INTERP_DXBC)?','ctx.create_compute_shader(&std::env::var_os(\"Q3
_SHADER\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| FRAME_INTERP_DXBC.to_vec()))?')
[IO.File]::WriteAllText(\""'$gpu'"\\src\\lib.rs\","'$lib)
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'
cargo build --offline --release --manifest-path \""'$q'"\\Cargo.toml\" --bin fg_breakdown --bin timing *> 
\""'$q'"\\override2.log\"
"'$result=$LASTEXITCODE
Copy-Item "$q'"\\lib.orig\" \""'$gpu'"\\src\\lib.rs\" -Force
Get-Content \""'$q'"\\override2.log\" -Tail 12
exit "'$result' in D:\flowscale
 succeeded in 8764ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 7.72s

 succeeded in 25636ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\taps.cso
s8-stage13 bg=59.98 covered=25.97 edge=38.54 inside=61.78 revealed=24.68 oracle interior A/B/avg 99.00/99.00/99.00
s8-stage14 bg=59.62 covered=24.57 edge=37.52 inside=61.25 revealed=25.98 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage13 inside=39.55 edge=28.69 revealed=19.32 bg=60.08 covered=19.20 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage14 inside=38.76 edge=27.88 revealed=17.17 bg=59.33 covered=18.17 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage13 covered=16.95 edge=30.43 inside=30.28 revealed=16.02 bg=46.55 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage14 covered=15.29 edge=29.14 inside=29.61 revealed=16.78 bg=47.01 oracle interior A/B/avg 99.00/99.00/99.00

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\strong.hlsl\")
foreach("'$n in 12,14,16) {
  $t=$s.Replace('"'mvLen2 > 100.0f',\"mvLen2 >= "'$($n*$n).0f")
  $t=$t.Replace('"'if (UiThreshold > 0.0f)' + \""'`r`n    {", '"'[branch] if (UiThreshold > 0.0f && "'!intactWarp)'"' 
+ \""'`r`n    {")
  $t=$t.Replace('"' * (intactWarp ? 0.0f : 1.0f)','')
  [IO.File]::WriteAllText(\""'$q'"\\r"'$n.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\r"'$n.cso" "$q'"\\r"'$n.hlsl"
  $env:Q3_SHADER="$q'"\\r"'$n.cso"
  & "$bench'"\\fg_real.exe\" *> \""'$q'"\\r"'$n-real.log"
  & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\r"'$n-quality.log"
  Get-Content "$q'"\\r"'$n-real.log" -Tail 5; Get-Content "$q'"\\r"'$n-quality.log" -Tail 2
}' in D:\flowscale
2026-11-22T01:23:52.195644Z ERROR codex_core::tools::router: error=write_stdin failed: Unknown process id 69413
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/src/lib.rs | Select-Object 
-Skip 1638 -First 37; Get-Content crates/flowscale-gpu/target/q3/override2.log -Tail 8; Get-Process 
fg_quality,fg_errmap,cargo -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; rg -n 'pub const LOW_END|const 
LOW_END' crates/flowscale-gpu/src/lib.rs" in D:\flowscale
 succeeded in 714ms:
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
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 7.72s
1302:pub const LOW_END_SEARCH_RADIUS: i32 = 4;

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$s=[IO.File]::ReadAllText("$q'"\\r12.hlsl\")
"'$code=@'"'
    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
    {
        uint2 size;
        Projection.GetDimensions(size.x, size.y);
        if (size.y > flowSize.y)
        {
            uint score = uint(254.0f * saturate(residual));
            uint packed = (score << 24) | (cell.y << 12) | cell.x;
            InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
        }
    }
'@
"'$s=$s.Replace('"'        InterlockedMin(Projection[dest], packed);' + \""'`r`n    }",'"'        
InterlockedMin(Projection[dest], packed);' + \""'`r`n    }`r`n" + $code)
$code=@'"'
    // Validate endpoint ownership with the motion on its own time slice.
    [branch] if (projectedSize.y > flowSize.y && diff > 0.08f && prevValid * currValid > 0.0f)
    {
        int2 aCell = clamp(int2(uvPrev * float2(flowSize)), int2(0, 0), maxFlow);
        int2 bCell = clamp(int2(uvCurr * float2(flowSize)), int2(0, 0), maxFlow);
        float2 aMotion = MotionVectors.Load(int3(aCell, 0));
        float2 aDelta = aMotion - mvPx;
        uint packed = ProjectedFlow.Load(int3(bCell + int2(0, flowSize.y), 0));
        float2 bMotion = mvPx;
        if (packed "'!= 0xffffffffu)
            bMotion = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
        float2 bDelta = bMotion - mvPx;
        bool aCovered = false;
        bool bCovered = false;
        if (dot(aDelta, aDelta) > 16.0f)
        {
            float2 at = uvPrev + aMotion * invFrame;
            aCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - prevSample.rgb) < 0.012f;
        }
        if (dot(bDelta, bDelta) > 16.0f)
        {
            float2 at = uvCurr - bMotion * invFrame;
            bCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - currSample.rgb) < 0.012f;
        }
        if (aCovered != bCovered)
            warped = aCovered ? currSample : prevSample;
    }

'"'@
"'$s=$s.Replace('"'    // Gated 4-tap',"'$code+"    // Gated 4-tap")
[IO.File]::WriteAllText("$q'"\\end.hlsl\","'$s)
& $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\end.cso\" \""'$q'"\\end.hlsl\"" in D:\flowscale
 succeeded in 1580ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\end.cso

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'r12','r14','r16'){ Write-Output "'$n; Get-Content "$q/$n-real.log" -Tail 5 -ErrorAction SilentlyContinue; rg -n 
'"'"'^b50|''^b100'"' \""'$q/$n-quality.log" 2>$null }; Get-FileHash crates/flowscale-gpu/src/lib.rs; Get-Process 
fg_quality,fxc,fg_real -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; Get-ChildItem 
C:'"\\Users\\garvana\\AppData\\Local\\pip\\Cache\\wheels -Recurse -Filter '*graphify*.whl' -ErrorAction 
SilentlyContinue | Select-Object -First 5 FullName" in D:\flowscale
 exited 1 in 851ms:
r12
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
4:b50            8 |   30.25   99.00     27.33     24.21
5:b100           8 |   28.75   99.00     27.23     21.83
8:b50           16 |   27.04   99.00     23.90     22.69
9:b100          16 |   26.44   99.00     23.71     20.70
12:b50           48 |   20.02   99.00     20.25     22.67
13:b100          48 |   19.91   99.00     20.10     21.18
16:b50            3 |       -       -         -         -      32.40
17:b100           3 |       -       -         -         -      33.13
22:b50        |   23.68   99.00     22.91     23.13      32.40
23:b100       |   23.37   99.00     22.75     21.21      33.13
r14
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
4:b50            8 |   30.25   99.00     27.33     24.21
5:b100           8 |   28.75   99.00     27.31     21.83
8:b50           16 |   27.04   99.00     23.90     22.69
9:b100          16 |   26.44   99.00     23.72     20.70
12:b50           48 |   20.02   99.00     20.25     22.67
13:b100          48 |   19.91   99.00     20.11     21.18
16:b50            3 |       -       -         -         -      32.40
17:b100           3 |       -       -         -         -      33.13
22:b50        |   23.68   99.00     22.91     23.13      32.40
23:b100       |   23.37   99.00     22.77     21.21      33.13
r16
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
4:b50            8 |   30.02   99.00     27.33     24.13
5:b100           8 |   28.73   99.00     27.32     21.83
8:b50           16 |   27.04   99.00     23.90     22.69
9:b100          16 |   26.44   99.00     23.74     20.70

Algorithm       Hash                                                                   Path
---------       ----                                                                   ----
SHA256          E00A78A23CD15F623CF1B32C1BB93F0C04D633BCA32B399826C0C996752E7B3C       D:\flowscale\crates\flowscale-g…

Name : fg_quality
Id   : 28640
CPU  : 8.515625



 succeeded in 54703ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\r12.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
b100       |   23.37   99.00     22.75     21.21      33.13
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\r14.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
b100       |   23.37   99.00     22.77     21.21      33.13
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\r16.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.66   99.00     22.91     23.11      32.40
b100       |   23.37   99.00     22.78     21.21      33.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$gpu='"'D:\\flowscale\\crates\\flowscale-gpu'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
$lib=[IO.File]::ReadAllText("$q'"\\lib.orig\")
"'$lib=$lib.Replace('"'ctx.create_compute_shader(FRAME_INTERP_DXBC)?','ctx.create_compute_shader(&std::env::var_os(\"Q3
_SHADER\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| FRAME_INTERP_DXBC.to_vec()))?')
"'$lib=$lib.Replace('"'ctx.create_rw_texture(flow_width, flow_height, 
DXGI_FORMAT_R32_UINT)?','ctx.create_rw_texture(flow_width, flow_height * if std::env::var_os(\"Q3_END\").is_some() {2} 
else {1}, DXGI_FORMAT_R32_UINT)?')
[IO.File]::WriteAllText(\""'$gpu'"\\src\\lib.rs\","'$lib)
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'
cargo build --offline --release --manifest-path \""'$q'"\\Cargo.toml\" --bin fg_errmap --bin fg_quality --bin fg_real 
--bin fg_breakdown --bin timing *> \""'$q'"\\override3.log\"
"'$result=$LASTEXITCODE
Copy-Item "$q'"\\lib.orig\" \""'$gpu'"\\src\\lib.rs\" -Force
Get-Content \""'$q'"\\override3.log\" -Tail 12
if ("'$result) {exit $result}
$bench="$env:CARGO_TARGET_DIR'"\\release\"
"'$env:Q3_SHADER="$q'"\\end.cso\"
"'$env:Q3_END='"'1'
foreach ("'$speed in 8,16,48) { & "$bench'"\\fg_errmap.exe\" \""'$q'"\\end"'$speed" $speed }
& "$bench'"\\fg_real.exe\" *> \""'$q'"\\end-real.log\"
& \""'$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\end-quality.log\"
Get-Content \""'$q'"\\end-real.log\" -Tail 5
Get-Content \""'$q'"\\end-quality.log\" -Tail 2" in D:\flowscale
codex
The first fix restored pillar detail but hurt the translucent HUD and CS2 replay. A stricter motion-agreement check 
brought the HUD back within tolerance. I’m now testing whether endpoint ownership can improve the strips while closing 
the remaining quality gaps.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\r12.hlsl\")
foreach ("'$n in 80,90,95) {
  $t=$s.Replace('"'occConf > 0.7f',\"occConf > 0."'$($n)f")
  [IO.File]::WriteAllText("$q'"\\c"'$n.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\c"'$n.cso" "$q'"\\c"'$n.hlsl"
}
while (!(Test-Path "$q'"\\end-real.log\")) { Start-Sleep -Seconds 2 }
foreach ("'$n in 80,90,95) {
  $env:Q3_SHADER="$q'"\\c"'$n.cso"
  & "$bench'"\\fg_real.exe\" *> \""'$q'"\\c"'$n-real.log"
  & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\c"'$n-quality.log"
  Get-Content "$q'"\\c"'$n-real.log" -Tail 5; Get-Content "$q'"\\c"'$n-quality.log" -Tail 2
}' in D:\flowscale
 succeeded in 33516ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 8.01s
b100         37.22
b50          37.12
b25          36.63
perf25       36.72
low25        35.01
b50        |   24.05   99.00     22.88     23.29      32.39
b100       |   23.69   99.00     22.74     21.40      33.07

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; 
"'$s=[IO.File]::ReadAllText("$q/metrics.py").Replace('"'solid(x, p) for p in (a,m,b)','solid(x + d, p) for p, d in 
zip((a,m,b),(speed//2,0,-speed//2))'); [IO.File]::WriteAllText(\""'$q/warped-metrics.py",$s); python 
"$q/warped-metrics.py" "$q/s8-stage0" "$q/s16-stage0" "$q/s48-stage0" "$q/occ8" "$q/occ16" "$q/occ48"' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/override3.log" -Tail 8; Get-Content "$q/end-real.log" -Tail 8 -ErrorAction SilentlyContinue; Get-Content 
"$q/end-quality.log" -Tail 5 -ErrorAction SilentlyContinue; Get-ChildItem "$q" -Filter '"'[cr]*real.log' | 
Select-Object Name,Length; rg -n 'intactWarp|endCell|Validate endpoint' \""'$q/end.hlsl"; Get-Process 
fg_quality,fg_real,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU' in D:\flowscale
 exited 1 in 741ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 8.01s
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.22
b50          37.12
b25          36.63
perf25       36.72
low25        35.01
overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   24.05   99.00     22.88     23.29      32.39
b100       |   23.69   99.00     22.74     21.40      33.07
118:    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
119:    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
127:            InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
354:    bool intactWarp = (diff < 0.015f && mvLen2 >= 144.0f && supportError < 1.0f && occConf > 0.7f && gridVariation 
< 4.0f);
455:    // Validate endpoint ownership with the motion on its own time slice.
510:    [branch] if (UiThreshold > 0.0f && !intactWarp)

Name          Id  CPU
----          --  ---
fg_quality 34412 9.80


 succeeded in 8738ms:
s8-stage0 bg=41.42 covered=22.00 edge=22.60 inside=26.78 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
s16-stage0 inside=25.36 edge=19.89 revealed=14.33 bg=35.70 covered=14.68 oracle interior A/B/avg 99.00/99.00/99.00
s48-stage0 covered=12.69 edge=21.32 inside=24.03 revealed=13.69 bg=25.56 oracle interior A/B/avg 99.00/99.00/99.00
occ8 bg=41.42 covered=22.41 edge=22.60 inside=26.78 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
occ16 inside=25.36 edge=19.89 revealed=14.33 bg=35.70 covered=14.85 oracle interior A/B/avg 99.00/99.00/99.00
occ48 covered=12.85 edge=21.32 inside=24.03 revealed=13.69 bg=25.56 oracle interior A/B/avg 99.00/99.00/99.00

 succeeded in 55249ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\c80.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\c90.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\c95.cso
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
b100       |   23.37   99.00     22.75     21.21      33.13
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.96     23.19      32.40
b100       |   23.37   99.00     22.80     21.22      33.13
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.67   99.00     22.97     23.19      32.40
b100       |   23.37   99.00     22.83     21.22      33.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\end.hlsl\")
"'$gates=[ordered]@{
'"'m1'=@('diff < 0.005f','&& mvLen2 >= 100.0f','64.0f','0.012f')
'm2'=@('diff < 0.008f','&& mvLen2 >= 144.0f','64.0f','0.012f')
'm3'=@('diff < 0.005f','&& mvLen2 >= 144.0f','100.0f','0.008f')
'm4'=@('diff < 0.004f','&& mvLen2 >= 256.0f','144.0f','0.008f')
}
foreach ("'$name in $gates.Keys) {
  $p=$gates[$name]
  $t=$s.Replace('"'diff < 0.015f',"'$p[0]).Replace('"'projectedSize.y > flowSize.y && diff > 0.08f','projectedSize.y > 
flowSize.y && diff > 0.08f '+"'$p[1])
  foreach($tag in '"'a','b'){
    "'$t=$t.Replace("dot(${tag}Delta, ${tag}Delta) > 16.0f","dot(${tag}Delta, ${tag}Delta) > "+$p[2])
  }
  $t=$t.Replace('"' - prevSample.rgb) < 0.012f;', ' - prevSample.rgb) < '+"'$p[3]+'"';').Replace(' - currSample.rgb) < 
0.012f;', ' - currSample.rgb) < '+"'$p[3]+'"';')
  [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach ("'$name in $gates.Keys) {
  $env:Q3_SHADER="$q'"\\"'$name.cso"
  & "$bench'"\\fg_real.exe\" *> \""'$q'"\\"'$name-real.log"
  Get-Content "$q'"\\"'$name-real.log" -Tail 5
  & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\"'$name-quality.log"
  Get-Content "$q'"\\"'$name-quality.log" -Tail 2
}' in D:\flowscale
apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\src\stage2_tests.rs
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index db10f49ab4e98b498fa4504b6652e657a6f9e789..6ad042ca26bf6b6c1ca74a68f4c63a2e73f33afa
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -197,6 +197,42 @@
 }
 
 #[test]
+fn translating_color_is_not_anchored_to_the_screen() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
+    let (width, height) = (192, 96);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let frame = |shift: u32| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| match (i % width).saturating_sub(shift) {
+                88..=91 => 0xff70_1004u32,
+                96..=99 => 0xff30_c030,
+                104..=107 => 0xffe0_3020,
+                _ => 0xff50_5050,
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(0);
+    let curr = frame(16);
+    let flow = vec![[16.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    for x in 104..108 {
+        assert_eq!(pixels[(48 * width + x) as usize], 0xff30_c030, "column {x}");
+    }
+}
+
+#[test]
 fn hud_protection_does_not_pin_matching_world_intensities() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (w, h) = (512, 384);

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline -p flowscale-gpu translating_color_is_not_anchored_to_the_screen -- --nocapture *> 
"$q'"\\focused-baseline.log\"
"'$result=$LASTEXITCODE
Get-Content "$q'"\\focused-baseline.log\" -Tail 26
exit "'$result' in D:\flowscale
 exited 101 in 7993ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.95s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test

thread 'stage2_tests::translating_color_is_not_anchored_to_the_screen' (11828) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:231:9:
assertion `left == right` failed: column 104
  left: 4289208338
 right: 4281385008
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::translating_color_is_not_anchored_to_the_screen ... FAILED

failures:

failures:
    stage2_tests::translating_color_is_not_anchored_to_the_screen

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 31 filtered out; finished in 1.75s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'c80','c90','c95','m1','m2','m3','m4'){ Write-Output "'$n; Get-Content "$q/$n-real.log" -Tail 5 -ErrorAction 
SilentlyContinue; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction SilentlyContinue }; Get-Content 
"$q/focused-baseline.log" -Tail 18; Get-Process fg_quality,fg_real,fxc,cargo -ErrorAction SilentlyContinue | 
Select-Object Name,Id,CPU' in D:\flowscale
 exited 1 in 632ms:
c80
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.91     23.13      32.40
b100       |   23.37   99.00     22.75     21.21      33.13
c90
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.68   99.00     22.96     23.19      32.40
b100       |   23.37   99.00     22.80     21.22      33.13
c95
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.67   99.00     22.97     23.19      32.40
b100       |   23.37   99.00     22.83     21.22      33.13
m1
b100         37.22
b50          37.13
b25          36.64
perf25       36.74
low25        35.01
b50        |   24.04   99.00     22.90     23.29      32.38
b100       |   23.68   99.00     22.75     21.41      33.10
m2
b100         37.23
b50          37.13
b25          36.64
perf25       36.74
low25        35.01
b50        |   24.04   99.00     22.90     23.29      32.40
b100       |   23.68   99.00     22.75     21.41      33.10
m3
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
m4

running 1 test

thread 'stage2_tests::translating_color_is_not_anchored_to_the_screen' (11828) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:231:9:
assertion `left == right` failed: column 104
  left: 4289208338
 right: 4281385008
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::translating_color_is_not_anchored_to_the_screen ... FAILED

failures:

failures:
    stage2_tests::translating_color_is_not_anchored_to_the_screen

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 31 filtered out; finished in 1.75s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

Name          Id  CPU
----          --  ---
fg_quality 20052 0.67


 succeeded in 71727ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\m1.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\m2.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\m3.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\m4.cso
b100         37.22
b50          37.13
b25          36.64
perf25       36.74
low25        35.01
b50        |   24.04   99.00     22.90     23.29      32.38
b100       |   23.68   99.00     22.75     21.41      33.10
b100         37.23
b50          37.13
b25          36.64
perf25       36.74
low25        35.01
b50        |   24.04   99.00     22.90     23.29      32.40
b100       |   23.68   99.00     22.75     21.41      33.10
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.90     23.28      32.40
b100       |   23.68   99.00     22.75     21.40      33.13
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.90     23.31      32.40
b100       |   23.68   99.00     22.75     21.34      33.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\m3.hlsl\")
foreach("'$name in '"'rgb','wide','neighbors','coloronly','medium') {
  "'$t=$s
  switch($name) {
  '"'rgb' {"'$t=$t.Replace('"'diff < 0.005f','diff < 0.003f').Replace('gridVariation < 4.0f','gridVariation < 1.0f') }
  'wide' {"'$t=$t.Replace('"'diff < 0.005f','diff < 0.004f').Replace('mvLen2 >= 144.0f','mvLen2 >= 
196.0f').Replace('gridVariation < 4.0f','gridVariation < 1.0f') }
  'medium' {"'$t=$t.Replace('"'diff < 0.005f','diff < 0.002f').Replace('mvLen2 >= 144.0f','mvLen2 >= 225.0f') }
  'neighbors' {
     "'$code=@'"'
    [branch] if (intactWarp)
    {
        float2 offset = 2.0f * mv * rsqrt(mvLen2);
        float3 p = PrevFrame.SampleLevel(LinearClamp, uvPrev + offset, 0).rgb;
        float3 q = CurrFrame.SampleLevel(LinearClamp, uvCurr + offset, 0).rgb;
        float3 r = PrevFrame.SampleLevel(LinearClamp, uvPrev - offset, 0).rgb;
        float3 s = CurrFrame.SampleLevel(LinearClamp, uvCurr - offset, 0).rgb;
        intactWarp = max(length(p - q), length(r - s)) < 0.008f
            && max(length(p - prevSample.rgb), length(r - prevSample.rgb)) > 0.012f;
    }

'@
     "'$t=$t.Replace('"'    // Visibility is explicit',"'$code+"    // Visibility is explicit").Replace('"'diff < 
0.005f','diff < 0.012f')
  }
  'coloronly' {
     "'$t=$t.Replace('"'[branch] if (UiThreshold > 0.0f && "'!intactWarp)'"','if (UiThreshold > 0.0f)')
     "'$t=$t.Replace('"'staticMask = max(staticMask, colorAnchor);','if ("'!intactWarp) staticMask = max(staticMask, 
colorAnchor);'"')
  }
  }
  [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$name in '"'rgb','wide','neighbors','coloronly','medium'){
  "'$env:Q3_SHADER="$q'"\\"'$name.cso"
  & "$bench'"\\fg_real.exe\" *> \""'$q'"\\"'$name-real.log"
  Get-Content "$q'"\\"'$name-real.log" -Tail 5
  & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\"'$name-quality.log"
  Get-Content "$q'"\\"'$name-quality.log" -Tail 2
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/m3-quality.log" -Tail 4; Get-Content "$q/m4-quality.log" -Tail 4; Get-Content "$q/m4-real.log" -Tail 5; rg -n 
'"'live.capture|live_capture' crates -g '*.rs' -g '"'!**/target/**'"' | Select-Object -First 24; Get-ChildItem -Path 
C:\\Users\\garvana\\AppData\\Local\\Programs -Directory -ErrorAction SilentlyContinue | Select-Object Name -First 12; 
Get-Process fg_quality,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU" in D:\flowscale
 exited 1 in 636ms:
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   23.98   99.00     22.90     23.28      32.40
b100       |   23.68   99.00     22.75     21.40      33.13
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   23.98   99.00     22.90     23.31      32.40
b100       |   23.68   99.00     22.75     21.34      33.13
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$gpu='"'D:\\flowscale\\crates\\flowscale-gpu'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
$lib=[IO.File]::ReadAllText("$q'"\\lib.orig\")
"'$lib=$lib.Replace('"'ctx.create_compute_shader(FRAME_INTERP_DXBC)?','ctx.create_compute_shader(&std::env::var_os(\"Q3
_SHADER\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| FRAME_INTERP_DXBC.to_vec()))?')
"'$lib=$lib.Replace('"'ctx.create_rw_texture(flow_width, flow_height, 
DXGI_FORMAT_R32_UINT)?','ctx.create_rw_texture(flow_width, flow_height * if std::env::var_os(\"Q3_END\").is_some() {2} 
else {1}, DXGI_FORMAT_R32_UINT)?')
[IO.File]::WriteAllText(\""'$gpu'"\\src\\lib.rs\","'$lib)
$s=[IO.File]::ReadAllText("$q'"\\src\\bin\\fg_real.rs\")
"'$s=$s.Replace('"'0.5, 0.5).unwrap();','0.5, std::env::var(\"Q3_STAGE\").ok().and_then(|v| 
v.parse::<f32>().ok()).unwrap_or(0.0) + 0.5).unwrap();')
"'$code=@'"'
                let out = readback(&ctx, &out_tex);
                if let Ok(dir) = std::env::var(\"Q3_DUMP\") {
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(format"'!("{dir}/{name}-{mid}.bgra"), &out).unwrap();
                }
                add(name, sse(&out, fm));
'"'@
"'$s=$s.Replace('"'                add(name, sse(&readback(&ctx, &out_tex), fm));',"'$code)
$s=$s.Replace('"'{:>7.2}', '{:>10.6}')
[IO.File]::WriteAllText(\""'$q'"\\src\\bin\\real_dump.rs\","'$s)
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target\\q1-bench'
cargo build --offline --release --manifest-path \""'$q'"\\Cargo.toml\" --bin real_dump *> \""'$q'"\\real-build.log\"
"'$result=$LASTEXITCODE
Copy-Item "$q'"\\lib.orig\" \""'$gpu'"\\src\\lib.rs\" -Force
Get-Content \""'$q'"\\real-build.log\" -Tail 12
exit "'$result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 9126ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 8.14s

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'rgb','wide','neighbors','coloronly','medium'){ Write-Output "'$n; Get-Content "$q/$n-real.log" -Tail 5 -ErrorAction 
SilentlyContinue; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction SilentlyContinue }; Get-Content 
"$q/real-build.log" -Tail 12; rg -n '"'fn test|"'^fn |fn .*(capture|desktop)'"' crates/flowscale-capture/tests 
crates/flowscale-core/tests | Select-Object -First 35" in D:\flowscale
 exited 1 in 648ms:
rgb
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.93     23.34      32.40
b100       |   23.67   99.00     22.79     21.40      33.13
wide
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.93     23.31      32.40
b100       |   23.67   99.00     22.80     21.35      33.13
neighbors
coloronly
medium
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (D:\flowscale\crates\flowscale-gpu\target\q3)
    Finished `release` profile [optimized] target(s) in 8.14s
rg: crates/flowscale-core/tests: The system cannot find the file specified. (os error 2)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
& \""'$bench'"\\real_dump.exe\" *> \""'$q'"\\real-exact-before.log\"
"'$env:Q3_SHADER="$q'"\\rgb.cso\"
"'$env:Q3_END='"'1'
& \""'$bench'"\\real_dump.exe\" *> \""'$q'"\\real-exact-rgb.log\"
Get-Content \""'$q'"\\real-exact-before.log\",\""'$q'"\\real-exact-rgb.log\" -Tail 5
foreach ("'$speed in 8,16,48) { & "$bench'"\\fg_errmap.exe\" \""'$q'"\\rgb"'$speed" $speed }
python "$q'"\\warped-metrics.py\" \""'$q'"\\rgb8\" \""'$q'"\\rgb16\" \""'$q'"\\rgb48\"
& \""'$bench'"\\fg_quality.exe\" *> \""'$q'"\\rgb-full-quality.log\"
Get-Content \""'$q'"\\rgb-full-quality.log\" -Tail 10
& \""'$bench'"\\fg_breakdown.exe\" b50 *> \""'$q'"\\rgb-breakdown.log\"
Get-Content \""'$q'"\\rgb-breakdown.log\" -Tail 3" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 89941ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\rgb.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\wide.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\neighbors.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\coloronly.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\medium.cso
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.93     23.34      32.40
b100       |   23.67   99.00     22.79     21.40      33.13
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.93     23.31      32.40
b100       |   23.67   99.00     22.80     21.35      33.13
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.84   99.00     22.98     23.39      32.40
b100       |   23.57   99.00     22.85     21.40      33.13
b100         37.24
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.98     23.40      32.40
b100       |   23.68   99.00     22.85     21.41      33.13
b100         37.23
b50          37.13
b25          36.65
perf25       36.75
low25        35.01
b50        |   23.98   99.00     22.90     23.34      32.40
b100       |   23.68   99.00     22.77     21.35      33.13

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; git diff --no-index -- 
crates/flowscale-gpu/shaders/frame_interp.hlsl \""'$q/rgb.hlsl"; Get-Content "$q/real-exact-before.log" -Tail 5 
-ErrorAction SilentlyContinue; Get-Content "$q/real-exact-rgb.log" -Tail 5 -ErrorAction SilentlyContinue; rg -n '"'fn 
.*capture|fn .*live' crates/flowscale-capture -g '*.rs' | Select-Object -Last 22" in D:\flowscale
 succeeded in 762ms:
warning: in the working copy of 'crates/flowscale-gpu/target/q3/rgb.hlsl', LF will be replaced by CRLF the next time 
Git touches it
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/target/q3/rgb.hlsl
index 51d355d..b0f70b7 100644
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/target/q3/rgb.hlsl
@@ -115,6 +115,18 @@ void ProjectFlow(uint2 cell, uint2 flowSize)
         uint packed = (score << 24) | (cell.y << 12) | cell.x;
         InterlockedMin(Projection[dest], packed);
     }
+    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
+    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
+    {
+        uint2 size;
+        Projection.GetDimensions(size.x, size.y);
+        if (size.y > flowSize.y)
+        {
+            uint score = uint(254.0f * saturate(residual));
+            uint packed = (score << 24) | (cell.y << 12) | cell.x;
+            InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
+        }
+    }
 }
 
 [numthreads(8, 8, 1)]
@@ -339,6 +351,7 @@ void main(uint3 tid : SV_DispatchThreadID)
     // moving scenery. Pin a pixel when its 3x3 neighbourhood holds stationary high-contrast
     // structure and the unwarped blend explains it better than the warp.
     float mvLen2 = dot(mvPx, mvPx);
+    bool intactWarp = (diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f && occConf > 0.7f && gridVariation < 
1.0f);
     [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
         && diff > staticDiff && staticDiff < 0.3f)
     {
@@ -432,13 +445,42 @@ void main(uint3 tid : SV_DispatchThreadID)
         bool currCovered = false;
         bool prevCovered = false;
         if (SourceFlowError(uvCurr - (1.0f - Alpha) * alt, alternateMotion, invFrame, flowSize) < 2.0f)
-            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.012f;
+            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.008f;
         if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
-            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 0.012f;
+            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 0.008f;
         if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
             warped = currCovered ? prevSample : currSample;
     }
 
+    // Validate endpoint ownership with the motion on its own time slice.
+    [branch] if (projectedSize.y > flowSize.y && diff > 0.08f && mvLen2 >= 144.0f && prevValid * currValid > 0.0f)
+    {
+        int2 aCell = clamp(int2(uvPrev * float2(flowSize)), int2(0, 0), maxFlow);
+        int2 bCell = clamp(int2(uvCurr * float2(flowSize)), int2(0, 0), maxFlow);
+        float2 aMotion = MotionVectors.Load(int3(aCell, 0));
+        float2 aDelta = aMotion - mvPx;
+        uint packed = ProjectedFlow.Load(int3(bCell + int2(0, flowSize.y), 0));
+        float2 bMotion = mvPx;
+        if (packed != 0xffffffffu)
+            bMotion = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
+        float2 bDelta = bMotion - mvPx;
+        bool aCovered = false;
+        bool bCovered = false;
+        if (dot(aDelta, aDelta) > 100.0f)
+        {
+            float2 at = uvPrev + aMotion * invFrame;
+            aCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
+                && length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - prevSample.rgb) < 0.008f;
+        }
+        if (dot(bDelta, bDelta) > 100.0f)
+        {
+            float2 at = uvCurr - bMotion * invFrame;
+            bCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
+                && length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - currSample.rgb) < 0.008f;
+        }
+        if (aCovered != bCovered)
+            warped = aCovered ? currSample : prevSample;
+    }
     // Gated 4-tap clamped high-frequency restore on confident moving non-HUD pixels with fractional sampling blur.
     [branch]
     if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f && 
archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
@@ -465,7 +507,7 @@ void main(uint3 tid : SV_DispatchThreadID)
         }
     }
 
-    if (UiThreshold > 0.0f)
+    [branch] if (UiThreshold > 0.0f && !intactWarp)
     {
         // Estimate the common screen-space layer from paired samples at each warp tap.
         // Transport only the endpoint's deviation from that layer across a stationary edge.
crates/flowscale-capture\src\lib.rs:482:fn alloc_capture_copy_texture(
crates/flowscale-capture\src\lib.rs:1215:fn capture_copy_format(hdr: bool) -> DXGI_FORMAT {
crates/flowscale-capture\src\lib.rs:1293:fn wgc_capture_box(
crates/flowscale-capture\src\lib.rs:2319:    fn capture_region_rejects_extreme_offsets_without_overflow() {
crates/flowscale-capture\src\lib.rs:2372:    fn empty_queue_wait_preserves_capture_failure_wake() {
crates/flowscale-capture\src\lib.rs:2382:    fn single_slot_queue_delivers_only_the_latest_unread_frame() {
crates/flowscale-capture\src\lib.rs:2404:    fn capture_region_validates_offsets() {
crates/flowscale-capture\src\lib.rs:2744:    fn gdi_capture_and_wgc_resize_close_smoke() {
crates/flowscale-capture\src\lib.rs:3114:    fn capture_backend_non_blocking_peek_and_readiness_defaults() {

apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\src\stage2_tests.rs
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index db10f49ab4e98b498fa4504b6652e657a6f9e789..f8be014964dc210c7066eb1f59e103b8e58d45be
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -197,6 +197,42 @@
 }
 
 #[test]
+fn translating_color_is_not_anchored_to_the_screen() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
+    let (width, height) = (192, 96);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let frame = |shift: u32| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| match (i % width).saturating_sub(shift) {
+                88..=91 => 0xff70_1004u32,
+                96..=99 => 0xff30_c030,
+                104..=107 => 0xffe0_3020,
+                _ => 0xff50_5050,
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(0);
+    let curr = frame(16);
+    let flow = vec![[16.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    for x in 104..108 {
+        assert_eq!(pixels[(48 * width + x) as usize], 0xff30_c030, "column {x}");
+    }
+}
+
+#[test]
 fn hud_protection_does_not_pin_matching_world_intensities() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (w, h) = (512, 384);
@@ -423,6 +459,51 @@
 }
 
 #[test]
+fn current_occluder_leaves_previous_background_visible() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required for occlusion quality gate");
+    let (width, height) = (320, 96);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let background = |x: u32| 0xff00_0000 | ((40 + x % 128) * 0x0001_0101);
+    let frame = |shift: u32, bar_left: u32| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| {
+                let x = i % width;
+                if (bar_left..bar_left + 48).contains(&x) {
+                    0xffe0_2010u32
+                } else {
+                    background(x.saturating_sub(shift))
+                }
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(0, 80);
+    let curr = frame(16, 144);
+    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
+        .map(|i| {
+            let x = (i % pipeline.flow_width) * 8 + 4;
+            [if (80..128).contains(&x) { 64.0 } else { 16.0 }, 0.0]
+        })
+        .collect();
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp(&ctx, &prev, &curr, &uav, width, height, 0.5)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    // The bar ends at x=160 at the midpoint, but occludes the current background taps here.
+    for x in 168..180 {
+        assert_eq!(pixels[(48 * width + x) as usize], background(x - 8), "column {x}");
+    }
+}
+
+#[test]
 fn projected_color_match_does_not_override_a_consistent_local_warp() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (width, height) = (320, 128);

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline -p flowscale-gpu current_occluder_leaves_previous_background_visible -- --nocapture *> 
"$q'"\\covered-baseline.log\"
"'$result=$LASTEXITCODE
Get-Content "$q'"\\covered-baseline.log\" -Tail 24
exit "'$result' in D:\flowscale
 exited 101 in 5501ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.45s
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-f600b3ec843fcb04.exe)

running 1 test

thread 'stage2_tests::current_occluder_leaves_previous_background_visible' (19580) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:502:9:
assertion `left == right` failed: column 168
  left: 4288165936
 right: 4282927176
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::current_occluder_leaves_previous_background_visible ... FAILED

failures:

failures:
    stage2_tests::current_occluder_leaves_previous_background_visible

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.66s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'real-exact-before','real-exact-rgb','rgb-full-quality','rgb-breakdown','covered-baseline'){ Write-Output "'$n; 
Get-Content "$q/$n.log" -Tail 10 -ErrorAction SilentlyContinue }; Get-Process 
fg_breakdown,fg_quality,fg_real,real_dump,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; Get-FileHash 
crates/flowscale-gpu/src/lib.rs,D:'"\\flowscale-snapshots\\accepted-2-q2\\crates\\flowscale-gpu\\src\\lib.rs | 
Select-Object Hash" in D:\flowscale
 succeeded in 660ms:
real-exact-before
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat      30.981213
crossfade   33.632365
b100        37.236164
b50         37.130539
b25         36.649193
perf25      36.749126
low25       35.010624
real-exact-rgb
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat      30.981213
crossfade   33.632365
b100        37.236311
b50         37.129514
b25         36.647268
perf25      36.746118
low25       35.010624
rgb-full-quality
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.12      32.11
perf25     |   19.54   99.00     22.35     19.22      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
rgb-breakdown
covered-baseline
test stage2_tests::current_occluder_leaves_previous_background_visible ... FAILED

failures:

failures:
    stage2_tests::current_occluder_leaves_previous_background_visible

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.66s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

Name            Id   CPU
----            --   ---
fg_breakdown 27900 54.52
                        
                        


hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 99530ms:
b100        37.236164
b50         37.130539
b25         36.649193
perf25      36.749126
low25       35.010624
b100        37.236311
b50         37.129514
b25         36.647268
perf25      36.746118
low25       35.010624
rgb8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
rgb16 inside=33.84 edge=22.72 revealed=14.33 bg=47.76 covered=15.17 oracle interior A/B/avg 99.00/99.00/99.00
rgb48 covered=13.38 edge=22.41 inside=24.82 revealed=13.70 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.12      32.11
perf25     |   19.54   99.00     22.35     19.22      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       19.86   20.02   25.75        0/48

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\rgb.hlsl\")
"'$start=$s.IndexOf('"'    if (all(dest >= 0)')
"'$stop=$s.IndexOf("`r`n}",$start)
$projection=@'"'
    // Both projections rank competing sources by photometric residual.
    uint score = uint(254.0f * saturate(residual));
    uint packed = (score << 24) | (cell.y << 12) | cell.x;
    if (all(dest >= 0) && all(dest < int2(flowSize)))
        InterlockedMin(Projection[dest], packed);
    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
        InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
'@
"'$s=$s.Substring(0,$start)+$projection.TrimEnd()+$s.Substring($stop)
$s=$s.Replace('"'projectedSize.y > flowSize.y && diff > 0.08f','projectedSize.x > 0 && diff > 0.08f')
"'$s=$s.Replace('"'        bool currCovered = false;','        bool currCovered = false;').Replace('                
currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.008f;', '            
    currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.012f;')
"'$s=$s.Replace('"' - currSample.rgb) < 0.008f;'+\""'`r`n"+'"'        if (SourceFlowError(uvPrev',' - currSample.rgb) 
< 0.012f;'+\""'`r`n"+'"'        if (SourceFlowError(uvPrev')
"'$s=$s.Replace('"' - prevSample.rgb) < 0.008f;'+\""'`r`n"+'"'        if (currCovered "'!= prevCovered'"',' - 
prevSample.rgb) < 0.012f;'+\""'`r`n"+'"'        if (currCovered "'!= prevCovered'"')
"'$a=$s.IndexOf('"'    // Validate endpoint ownership')
"'$b=$s.IndexOf('"'    // Gated 4-tap',"'$a)
$code=$s.Substring($a,$b-$a)
$s=$s.Remove($a,$b-$a)
$c=$s.IndexOf('"'    [branch] if (UiThreshold > 0.0f && "'!intactWarp)'"')
"'$s=$s.Insert($c,$code.TrimEnd()+"`r`n`r`n")
foreach ($name in '"'candidate','own','matched') {
  "'$t=$s
  if($name -eq '"'own') {"'$t=$t.Replace('"'diff > 0.08f && mvLen2 >= 144.0f','diff > 0.08f && mvLen2 >= 256.0f')}
  if("'$name -eq '"'matched') {
     "'$t=$t.Replace('"'if (aCovered "'!= bCovered)'"','if ((aCovered && "'!bCovered) || (bCovered && dot(aDelta, 
aDelta) < 4.0f))'"')
  }
  [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$name in '"'candidate','own','matched'){
  "'$env:Q3_SHADER="$q'"\\"'$name.cso"
  & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
  Get-Content "$q'"\\precise-"'$name.log" -Tail 5
  & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\"'$name-quality.log"
  Get-Content "$q'"\\"'$name-quality.log" -Tail 2
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'candidate','own','matched'){ Write-Output "'$n; Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction 
SilentlyContinue; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction SilentlyContinue }; Get-Content 
"$q/rgb-breakdown.log" -Tail 5; Get-Process fg_breakdown,fg_quality,real_dump -ErrorAction SilentlyContinue | 
Select-Object Name,Id,CPU; rg -n '"'"'^thread_id:'"' C:\\Users\\garvana\\.codex\\memories\\rollout_summaries\\2026-11-1
6T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md | Select-Object -First 1" in D:\flowscale
 succeeded in 725ms:
candidate
b100        37.236388
b50         37.129390
b25         36.645602
perf25      36.744558
low25       35.010624
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
own
matched
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       19.86   20.02   25.75        0/48

Name          Id  CPU
----          --  ---
fg_quality 30080 7.05
1:thread_id: 01a1e511-fea5-7460-b2b0-401496e33d3f


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\candidate.hlsl\")
"'$s=$s.Replace('"' - currSample.rgb) < 0.012f;'+\""'`r`n"+'"'        if (SourceFlowError(uvPrev',' - currSample.rgb) 
< 0.008f;'+\""'`r`n"+'"'        if (SourceFlowError(uvPrev')
"'$s=$s.Replace('"' - prevSample.rgb) < 0.012f;'+\""'`r`n"+'"'        if (currCovered "'!= prevCovered'"',' - 
prevSample.rgb) < 0.008f;'+\""'`r`n"+'"'        if (currCovered "'!= prevCovered'"')
"'$gate='"'    float motionSeparation = max(100.0f, pow(0.85f * max(FrameSize.x / (float)flowSize.x, FrameSize.y / 
(float)flowSize.y), 2.0f));'
"'$s=$s.Replace('"'    // Validate endpoint ownership',\""'$gate`r`n    // Validate endpoint 
ownership").Replace('"'dot(aDelta, aDelta) > 100.0f','dot(aDelta, aDelta) > motionSeparation').Replace('dot(bDelta, 
bDelta) > 100.0f','dot(bDelta, bDelta) > motionSeparation')
foreach("'$name in '"'coarse','confirm','alt') {
 "'$t=$s
 if($name -eq '"'confirm') {"'$t=$t.Replace('"'diff > 0.08f && mvLen2 >= 144.0f','diff > 0.08f && occConf > 0.5f && 
mvLen2 >= 144.0f') }
 if("'$name -eq '"'alt') {"'$t=$t.Replace('"'diff > 0.08f && mvLen2 >= 144.0f','diff > 0.10f && mvLen2 >= 256.0f') }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach ("'$name in '"'coarse','confirm','alt') {
 "'$env:Q3_SHADER="$q'"\\"'$name.cso"
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
 & "$bench'"\\fg_quality.exe\" *> \""'$q'"\\"'$name-full-quality.log"
 Get-Content "$q'"\\"'$name-full-quality.log" -Tail 5
}' in D:\flowscale
 succeeded in 52740ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\candidate.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\own.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\matched.cso
b100        37.236388
b50         37.129390
b25         36.645602
perf25      36.744558
low25       35.010624
b50        |   23.98   99.00     22.93     23.34      32.40
b100       |   23.67   99.00     22.79     21.40      33.13
b100        37.236082
b50         37.130024
b25         36.645312
perf25      36.747717
low25       35.010624
b50        |   23.98   99.00     22.93     23.34      32.40
b100       |   23.67   99.00     22.79     21.34      33.13
b100        37.236015
b50         37.129627
b25         36.645386
perf25      36.747727
low25       35.010624
b50        |   23.68   99.00     22.93     23.25      32.40
b100       |   23.36   99.00     22.78     21.26      33.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$shader='"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText("$q'"\\rgb.hlsl\")
"'$t=[IO.File]::ReadAllText("$q'"\\candidate.hlsl\")
"'$a=$s.IndexOf('"'    if (all(dest >= 0)')
"'$b=$s.IndexOf("`r`n}",$a)
$c=$t.IndexOf('"'    // Both projections')
"'$d=$t.IndexOf("`r`n}",$c)
$s=$s.Substring(0,$a)+$t.Substring($c,$d-$c)+$s.Substring($b)
$s=$s.Replace('"'projectedSize.y > flowSize.y && diff > 0.08f','projectedSize.x > 0 && diff > 0.08f')
"'$s=$s.Replace('"'    bool intactWarp = (diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f && occConf > 0.7f 
&& gridVariation < 1.0f);','    // A nearly exact match with coherent source flow is stronger evidence than a shared 
hue.' + \""'`r`n" + '"'    bool coherentWarp = diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f' + \""'`r`n" + 
'"'        && occConf > 0.7f && gridVariation < 1.0f;')
"'$s=$s.Replace('"'"'!intactWarp'"','"'!coherentWarp'"').Replace('    // Validate endpoint ownership with the motion 
on its own time slice.','    // A tap explained by another trajectory belongs to the occluder. Use the other tap.')
"'$s=$s.Replace('"'    }'+\""'`r`n"+'"'    // Gated 4-tap','    }'+\""'`r`n`r`n"+'"'    // Gated 4-tap')
[IO.File]::WriteAllText("'$shader,$s)
Get-FileHash $shader
' in D:\flowscale
 succeeded in 755ms:

Algorithm       Hash                                                                   Path
---------       ----                                                                   ----
SHA256          DEE33BCAFA64F5E1E143AEAA17BE6DD3AD043530CBDD34332B9BC17B2475AA58       D:\flowscale\crates\flowscale-g…


apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\src\lib.rs
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
index eb598b8a087ae76d422b4ee87fb072953ccef78c..438edb82460da9b67fa0d8c3677aa1b30f3b1111
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -1651,7 +1651,9 @@
         let (occlusion_tex, occlusion_srv, occlusion_uav) =
             ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_FLOAT)?;
         let projected_flow = if pct >= 25 {
-            let (_, srv, uav) = ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_UINT)?;
+            // The two halves hold the midpoint and current-frame projections.
+            let (_, srv, uav) =
+                ctx.create_rw_texture(flow_width, 2 * flow_height, DXGI_FORMAT_R32_UINT)?;
             Some((srv, uav, ctx.create_constant_buffer::<InterpParams>()?))
         } else {
             None
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index db10f49ab4e98b498fa4504b6652e657a6f9e789..f8be014964dc210c7066eb1f59e103b8e58d45be
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -197,6 +197,42 @@
 }
 
 #[test]
+fn translating_color_is_not_anchored_to_the_screen() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
+    let (width, height) = (192, 96);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let frame = |shift: u32| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| match (i % width).saturating_sub(shift) {
+                88..=91 => 0xff70_1004u32,
+                96..=99 => 0xff30_c030,
+                104..=107 => 0xffe0_3020,
+                _ => 0xff50_5050,
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(0);
+    let curr = frame(16);
+    let flow = vec![[16.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    for x in 104..108 {
+        assert_eq!(pixels[(48 * width + x) as usize], 0xff30_c030, "column {x}");
+    }
+}
+
+#[test]
 fn hud_protection_does_not_pin_matching_world_intensities() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (w, h) = (512, 384);
@@ -423,6 +459,51 @@
 }
 
 #[test]
+fn current_occluder_leaves_previous_background_visible() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required for occlusion quality gate");
+    let (width, height) = (320, 96);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let background = |x: u32| 0xff00_0000 | ((40 + x % 128) * 0x0001_0101);
+    let frame = |shift: u32, bar_left: u32| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| {
+                let x = i % width;
+                if (bar_left..bar_left + 48).contains(&x) {
+                    0xffe0_2010u32
+                } else {
+                    background(x.saturating_sub(shift))
+                }
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(0, 80);
+    let curr = frame(16, 144);
+    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
+        .map(|i| {
+            let x = (i % pipeline.flow_width) * 8 + 4;
+            [if (80..128).contains(&x) { 64.0 } else { 16.0 }, 0.0]
+        })
+        .collect();
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp(&ctx, &prev, &curr, &uav, width, height, 0.5)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    // The bar ends at x=160 at the midpoint, but occludes the current background taps here.
+    for x in 168..180 {
+        assert_eq!(pixels[(48 * width + x) as usize], background(x - 8), "column {x}");
+    }
+}
+
+#[test]
 fn projected_color_match_does_not_override_a_consistent_local_warp() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (width, height) = (320, 128);

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint *> "$q'"\\workspace-test.log\"
"'$result=$LASTEXITCODE
Get-Content "$q'"\\workspace-test.log\" -Tail 33
exit "'$result' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'own','matched','coarse','confirm','alt'){ Write-Output "'$n; Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction 
SilentlyContinue; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction SilentlyContinue; Get-Content 
"$q/$n-full-quality.log" -Tail 5 -ErrorAction SilentlyContinue }; Get-Content "$q/workspace-test.log" -Tail 10; 
Get-Process fg_quality,fg_breakdown,real_dump,fxc,cargo -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU' in 
D:\flowscale
 exited 1 in 648ms:
own
b100        37.236082
b50         37.130024
b25         36.645312
perf25      36.747717
low25       35.010624
b50        |   23.98   99.00     22.93     23.34      32.40
b100       |   23.67   99.00     22.79     21.34      33.13
matched
b100        37.236015
b50         37.129627
b25         36.645386
perf25      36.747727
low25       35.010624
b50        |   23.68   99.00     22.93     23.25      32.40
b100       |   23.36   99.00     22.78     21.26      33.13
coarse
b100        37.236406
b50         37.129484
b25         36.647415
perf25      36.749446
low25       35.010624
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.12      32.10
perf25     |   19.54   99.00     22.35     19.22      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
confirm
b100        37.236406
b50         37.129484
b25         36.647415
perf25      36.749446
low25       35.010624
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.14      32.10
perf25     |   19.54   99.00     22.35     19.24      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
alt
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name         Id   CPU
----         --   ---
cargo     17544  0.25
fxc       24536 12.58
real_dump  2444 32.73


 succeeded in 66114ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\coarse.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\confirm.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\alt.cso
b100        37.236406
b50         37.129484
b25         36.647415
perf25      36.749446
low25       35.010624
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.12      32.10
perf25     |   19.54   99.00     22.35     19.22      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
b100        37.236406
b50         37.129484
b25         36.647415
perf25      36.749446
low25       35.010624
b100       |   23.67   99.00     22.79     21.40      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.51   99.00     22.34     19.14      32.10
perf25     |   19.54   99.00     22.35     19.24      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
b100        37.236075
b50         37.130204
b25         36.646970
perf25      36.749174
low25       35.010624
b100       |   23.67   99.00     22.79     21.34      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.52   99.00     22.34     19.12      32.10
perf25     |   19.54   99.00     22.35     19.25      32.32
low25      |   17.09   71.47     22.19     16.44      32.02

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
& "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\applied.cso\" 
'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
python \""'$q'"\\warped-metrics.py\" \""'$q'"\\rgb8\" \""'$q'"\\rgb16\" \""'$q'"\\rgb48\"
Get-Content \""'$q'"\\rgb-breakdown.log\" -Tail 3" in D:\flowscale
 succeeded in 5442ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\applied.cso
rgb8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
rgb16 inside=33.84 edge=22.72 revealed=14.33 bg=47.76 covered=15.17 oracle interior A/B/avg 99.00/99.00/99.00
rgb48 covered=13.38 edge=22.41 inside=24.82 revealed=13.70 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       19.86   20.02   25.75        0/48

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
crates/flowscale-gpu/src/lib.rs | Select-Object -Skip 1313 -First 105; Get-Content \""'$q/alt-full-quality.log" -Tail 
6 -ErrorAction SilentlyContinue; Get-Content "$q/workspace-test.log" -Tail 8; Get-Process fg_quality,fxc -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU; Get-ChildItem "$q" -Filter '"'applied.cso' | Select-Object Name,Length" 
in D:\flowscale
 succeeded in 640ms:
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
}

#[repr(C)]
#[derive(Clone, Copy)]
struct UpscaleParams {
    input_size: [u32; 2],
    output_size: [u32; 2],
    dst_rect: [u32; 4],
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
    disjoint: ID3D11Query,
    motion_start: ID3D11Query,
    motion_end: ID3D11Query,
    interp_start: ID3D11Query,
    interp_end: ID3D11Query,
    upscale_start: ID3D11Query,
    upscale_end: ID3D11Query,
    active: bool,
    pending: bool,
    generation: u64,
    motion_recorded: bool,
    interp_recorded: bool,
    upscale_recorded: bool,
}

impl GpuTimerSlot {
    fn new(device: &ID3D11Device) -> Result<Self, GpuError> {
        let make_query = |query_type| -> Result<ID3D11Query, GpuError> {
            let desc = D3D11_QUERY_DESC {
                Query: query_type,
                MiscFlags: 0,
            };
            let mut q = None;
            unsafe {
                device
                    .CreateQuery(&desc, Some(&mut q))
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   23.67   99.00     22.79     21.34      33.13
b50        |   23.98   99.00     22.93     23.34      32.40
b25        |   19.52   99.00     22.34     19.12      32.10
perf25     |   19.54   99.00     22.35     19.25      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name           Id   CPU
----           --   ---
fxc         24536 47.22
applied.cso            


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
& \""'$bench'"\\timing.exe\"
& \""'$bench'"\\timing.exe\" low
"'$env:Q3_SHADER="$q'"\\applied.cso\"
"'$env:Q3_END='"'1'
& \""'$bench'"\\timing.exe\"
& \""'$bench'"\\timing.exe\" low
& \""'$bench'"\\timing.exe\"
& \""'$bench'"\\timing.exe\" low" in D:\flowscale
 succeeded in 11854ms:
flow 50: 1.673 ms (1.200 + 0.473)
flow 25: 0.666 ms (0.361 + 0.304)
flow 50: 1.706 ms (1.202 + 0.504)
flow 25: 0.675 ms (0.362 + 0.312)
flow 50: 1.705 ms (1.202 + 0.503)
flow 25: 0.675 ms (0.362 + 0.312)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/workspace-test.log" -Tail 32; Get-Content "$q/precise-alt.log" -Tail 5; Get-Process 
cargo,fxc,flowscale_gpu,flowscale_capture -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; Get-Item 
"$q/applied.cso" | Select-Object Length; Get-Content "$q/rgb-full-quality.log" | Select-String '"'"'^b50'"' " in 
D:\flowscale
 succeeded in 624ms:
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
test tests::pre_resume_wgc_frames_are_rejected_even_when_popped_after_resume ... ok
test tests::present_deadline_absorbs_jitter_without_catching_up_after_a_stall ... ok
test tests::schedule_dt_never_slows_fixed_pacing_and_presented_fps_is_uniform ... ok
test tests::profile_processing_choice_survives_global_config_updates ... ok
test tests::stage2_cursor_clip_restores_only_its_own_applied_rectangle ... ok
test tests::stage2_fresh_capture_never_unpaces_an_old_real_output ... ok
test tests::stage2_pipeline_invalidation_discards_incompatible_history_on_empty_polls ... ok
test tests::stage2_worker_unwind_publishes_failure_and_finishes ... ok
test tests::step_scheduling_never_drops_real_frame_and_skips_fg_on_multi_frame_gap ... ok
test tests::thread_priority_guard_constructs_and_drops ... ok
test tests::telemetry_json_roundtrip_and_game_profile_application ... ok
test tests::vrr_and_vsync_cpu_pacer_and_post_present_deadline_update ... ok
test tests::pmv2_scope_restores_a_dpi_unaware_host_thread ... ok
test tests::c_abi_init_uninit_and_queries ... ok
test tests::multi_display_clamping_and_enumeration_helpers ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
b100        37.236075
b50         37.130204
b25         36.646970
perf25      36.749174
low25       35.010624

Name     Id  CPU
----     --  ---
cargo 17544 0.41
                
                
                
                
                
                


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$old='"'        if (aCovered "'!= bCovered)'"'+\""'`r`n"+'"'            warped = aCovered ? currSample : prevSample;'
"'$both=@'"'
        if (aCovered "'!= bCovered)
            warped = aCovered ? currSample : prevSample;
        else if (aCovered && length(aMotion - bMotion) < 2.0f)
        {
            float2 aShift = aMotion * invFrame;
            float2 p = uv - Alpha * aShift;
            float2 q = uv + (1.0f - Alpha) * aShift;
            if (SourceFlowError(uv, aMotion, invFrame, flowSize) < 2.0f)
                warped = PrevFrame.SampleLevel(LinearClamp, p, 0);
            else
                warped = CurrFrame.SampleLevel(LinearClamp, q, 0);
        }
'"'@
"'$infer=@'"'
        if (aCovered "'!= bCovered)
            warped = aCovered ? currSample : prevSample;
        if (aCovered)
        {
            float2 q = uv + (1.0f - Alpha) * aMotion * invFrame;
            int2 cell = clamp(int2(q * float2(flowSize)), int2(0, 0), maxFlow);
            uint owner = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
            if (owner != 0xffffffffu)
            {
                float2 motion = MotionVectors.Load(int3(owner & 0xfffu, (owner >> 12) & 0xfffu, 0));
                if (length(motion - aMotion) < 2.0f)
                    warped = CurrFrame.SampleLevel(LinearClamp, q, 0);
            }
        }
'"'@
"'$env:Q3_END='"'1'
foreach("'$name in '"'both','infer'){
 "'$t=$s.Replace($old,(Get-Variable $name -ValueOnly).TrimEnd())
 if($t -eq $s){ throw '"'source anchor not found' }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
 $env:Q3_SHADER="$q'"\\"'$name.cso"
 foreach($speed in 8,16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\"'$name$speed" $speed }
 python "$q'"\\warped-metrics.py\" \""'$q'"\\"'${name}8" "$q'"\\"'${name}16" "$q'"\\"'${name}48"
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
}' in D:\flowscale
 exited 1 in 617ms:
Exception: 
Line |
  40 |   if($t -eq $s){ throw 'source anchor not found' }
     |                  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | source anchor not found

codex
The candidate improved every b50 speed row and raised the worst frame from 18.97 to 19.86 dB. Isolated timing is 
within budget at about 1.71 ms Balanced and 0.68 ms Low. Covered strips improved at 16 and 48 px/frame, while revealed 
strips barely moved. I’m checking one final reveal-path change alongside the workspace tests.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; rg -n 'running 
.*test|has been running|FAILED|test result|stage2_tests::' \""'$q/workspace-test.log" | Select-Object -Last 38; 
Get-Process cargo,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; Get-CimInstance Win32_Process -Filter 
'"'ParentProcessId = 17544' | Select-Object Name,ProcessId; Get-Content \""'$q/precise-alt.log" -Tail 5' in 
D:\flowscale
 succeeded in 840ms:
9:running 3 tests
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
18:running 25 tests
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
49:running 28 tests
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
83:running 5 tests
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
94:running 44 tests
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
144:running 38 tests
182:test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

Name     Id  CPU
----     --  ---
cargo 17544 0.41
Get-CimInstance: 
Line |
   2 |  … ame,Id,CPU; Get-CimInstance Win32_Process -Filter 'ParentProcessId =  …
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 
b100        37.236075
b50         37.130204
b25         36.646970
perf25      36.749174
low25       35.010624


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/workspace-test.log" | Select-Object -Skip 139 -First 6; Get-Process flowscale* -ErrorAction SilentlyContinue | 
Select-Object Name,Id,CPU,Path; Get-Process fg_errmap,real_dump -ErrorAction SilentlyContinue | Select-Object 
Name,Id,CPU' in D:\flowscale
 exited 1 in 588ms:
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)

running 38 tests
test tests::budget_interval_ignores_burst_shrunk_pacing ... ok

Name                               Id CPU  Path
----                               -- ---  ----
flowscale_core-f4b33c9c54742505  8840      
flowscale_core-f4b33c9c54742505 10936 3.55 D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$hung=Get-Process -Id 10936 -ErrorAction SilentlyContinue
if ($hung -and $hung.Path -eq '"'D:\\flowscale\\target\\debug\\deps\\flowscale_core-f4b33c9c54742505.exe') { 
Stop-Process -Id "'$hung.Id }
$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
Get-Content \""'$q'"\\workspace-test.log\" -Tail 8
" in D:\flowscale
 succeeded in 496ms:
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$old='"'        if \\(aCovered "'!= bCovered'"\\)\\r?\\n            warped = aCovered \\? currSample : prevSample;'
"'$both=@'"'
        if (aCovered "'!= bCovered)
            warped = aCovered ? currSample : prevSample;
        else if (aCovered && length(aMotion - bMotion) < 2.0f)
        {
            float2 aShift = aMotion * invFrame;
            float2 p = uv - Alpha * aShift;
            float2 q = uv + (1.0f - Alpha) * aShift;
            if (SourceFlowError(uv, aMotion, invFrame, flowSize) < 2.0f)
                warped = PrevFrame.SampleLevel(LinearClamp, p, 0);
            else
                warped = CurrFrame.SampleLevel(LinearClamp, q, 0);
        }
'"'@
"'$infer=@'"'
        if (aCovered "'!= bCovered)
            warped = aCovered ? currSample : prevSample;
        if (aCovered)
        {
            float2 q = uv + (1.0f - Alpha) * aMotion * invFrame;
            int2 cell = clamp(int2(q * float2(flowSize)), int2(0, 0), maxFlow);
            uint owner = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
            if (owner != 0xffffffffu)
            {
                float2 motion = MotionVectors.Load(int3(owner & 0xfffu, (owner >> 12) & 0xfffu, 0));
                if (length(motion - aMotion) < 2.0f)
                    warped = CurrFrame.SampleLevel(LinearClamp, q, 0);
            }
        }
'"'@
"'$env:Q3_END='"'1'
foreach("'$name in '"'both','infer'){
 "'$t=$s -replace $old,(Get-Variable $name -ValueOnly).TrimEnd()
 if($t -eq $s){ throw '"'source anchor not found' }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
 $env:Q3_SHADER="$q'"\\"'$name.cso"
 foreach($speed in 8,16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\"'$name$speed" $speed }
 python "$q'"\\warped-metrics.py\" \""'$q'"\\"'${name}8" "$q'"\\"'${name}16" "$q'"\\"'${name}48"
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 exited 101 in 237427ms:
   Doc-tests flowscale_config

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_core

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

error: 2 targets failed:
    `-p flowscale-core --lib`
    `-p flowscale-gpu --lib`

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; rg -n 'Running 
unittests|running .*test|has been running|FAILED|test result|translating_color|current_occluder' 
\""'$q/workspace-test.log" | Select-Object -Last 24; Get-Process cargo,flowscale_core*,flowscale_gpu* -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU,Path' in D:\flowscale
 exited 1 in 613ms:
209:test stage2_tests::current_occluder_leaves_previous_background_visible ... ok
236:test result: FAILED. 29 passed; 1 failed; 2 ignored; 0 measured; 1 filtered out; finished in 29.86s
241:running 3 tests
246:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.14s
248:     Running unittests src\lib.rs (target\debug\deps\flowscale_overlay-5ec0e2537c3f4fa9.exe)
250:running 17 tests
269:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
271:     Running unittests src\lib.rs (target\debug\deps\flowscale_vulkan-65ff903cd9a66512.exe)
273:running 3 tests
278:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
282:running 0 tests
284:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
288:running 0 tests
290:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
294:running 0 tests
296:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
300:running 0 tests
302:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
306:running 0 tests
308:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
312:running 0 tests
314:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
318:running 0 tests
320:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/workspace-test.log" | Select-Object -Skip 193 -First 47; rg -n '"'live_session_activate_toggle_and_uninit' 
crates/flowscale-core/src/lib.rs" in D:\flowscale
 succeeded in 633ms:
test tests::compiled_dxbc_shaders_have_valid_header ... ok
test tests::emulate_igpu_env_parsing ... ok
test stage2_tests::stage2_pending_timer_slots_are_never_overwritten ... ok
test tests::fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly ... ok
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... FAILED
test stage2_tests::stage2_hud_text_slight_motion ... ok
test stage2_tests::stage2_pan_preserves_separately_moving_world_edges ... ok
test stage2_tests::stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16 ... ok
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok
test stage2_tests::translating_color_is_not_anchored_to_the_screen ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test stage2_tests::current_occluder_leaves_previous_background_visible ... ok
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::gpu_timestamp_profiler_3_frame_ring_is_non_blocking ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test tests::low_end_motion_search_skips_midpoint_projection ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test stage2_tests::stage2_all_group_phases_have_no_coherent_motion_bands ... ok
test stage2_tests::stage2_translation_range_and_grid_phases ... ok

failures:

---- stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep stdout ----

thread 'stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep' (5400) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:379:13:
newly revealed thin detail at phase 0.5: 40
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep

test result: FAILED. 29 passed; 1 failed; 2 ignored; 0 measured; 1 filtered out; finished in 29.86s

error: test failed, to rerun pass `-p flowscale-gpu --lib`
     Running tests\shader_audit.rs (target\debug\deps\shader_audit-218ce6a61a0017dc.exe)

3609:    fn live_session_activate_toggle_and_uninit() {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-gpu/src/stage2_tests.rs | 
Select-Object -Skip 345 -First 54; Get-Content crates/flowscale-core/src/lib.rs | Select-Object -Skip 3606 -First 63; 
Get-Content crates/flowscale-gpu/target/q3/precise-both.log -Tail 5 -ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 612ms:
    ring.finish_frame_and_poll(&ctx.context);
}

#[test]
fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let side=192;
    let pipeline=ComputePipeline::new_with_flow_scale(&ctx,side,side,50).unwrap();
    let frame=|left: u32| -> Vec<u32> { (0..side*side).map(|i| {
        let (x,y)=(i%side,i/side);
        let gray=if (left..left+64).contains(&x) && (64..128).contains(&y) {
            160+((x-left)*13+(y-64)*7)%64
        } else if x==54 || x==122 { 255 } else { 24+((x*11)^(y*17))%64 };
        0xff00_0000 | (gray * 0x0001_0101)
    }).collect() };
    let prev=upload(&ctx,side,side,&frame(48));
    let curr=upload(&ctx,side,side,&frame(64));
    let (out,_,uav)=ctx.create_rw_texture(side,side,DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    pipeline.dispatch_motion_est(&ctx,&prev,&curr,side,side,8).unwrap();
    for alpha in [0.25,0.49,0.50,0.51,0.75] {
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,side,side,alpha,0.5).unwrap();
        let actual: Vec<u32>=read(&ctx,&out);
        let left=48.0+16.0*alpha;
        let mut holes = Vec::new();
        for y in 76..116 { for x in (left.ceil() as u32+6)..(left.floor() as u32+58) {
            let value = actual[(y * side + x) as usize] & 255;
            if value < 130 {
                holes.push((x, y, value));
            }
        }}
        assert!(holes.is_empty(), "foreground holes at phase {alpha}: {holes:?}");
        if alpha>=0.49 {
            let revealed=actual[(90*side+54) as usize]&255;
            assert!(revealed>=223,"newly revealed thin detail at phase {alpha}: {revealed}");
        }
    }
    let cut_prev=upload(&ctx,side,side,&vec![0xff20_2020;(side*side) as usize]);
    let cut_curr=upload(&ctx,side,side,&vec![0xffe0_e0e0;(side*side) as usize]);
    pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
    for (alpha, expected) in [(0.0, 0xff20_2020), (1.0, 0xffe0_e0e0)] {
        pipeline.dispatch_frame_interp_ex(&ctx, &cut_prev, &cut_curr, &uav, side, side, alpha, 0.5).unwrap();
        assert!(read::<u32>(&ctx, &out).iter().all(|&pixel| pixel == expected));
    }
    let mut samples=Vec::new();
    for alpha in [0.25,0.49,0.50,0.51,0.75] {
        pipeline.dispatch_frame_interp_ex(&ctx,&cut_prev,&cut_curr,&uav,side,side,alpha,0.5).unwrap();
        samples.push(read::<u32>(&ctx,&out)[(90*side+90) as usize]&255);
    }
    assert!(samples.windows(2).all(|w|w[0]<=w[1]));
    assert!(samples[3]-samples[1]<=8,"scene-cut fallback jumps at alpha 0.5: {samples:?}");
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
b100        37.236311
b50         37.129523
b25         36.647268
perf25      36.746085
low25       35.010624

 succeeded in 44381ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\both.cso
both8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
both16 inside=33.89 edge=22.72 revealed=14.33 bg=47.76 covered=15.18 oracle interior A/B/avg 99.00/99.00/99.00
both48 covered=13.38 edge=22.41 inside=24.82 revealed=13.70 bg=39.11 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.236311
b50         37.129523
b25         36.647268
perf25      36.746085
low25       35.010624
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\infer.cso
infer8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
infer16 inside=33.84 edge=22.72 revealed=14.33 bg=47.76 covered=15.17 oracle interior A/B/avg 99.00/99.00/99.00
infer48 covered=13.38 edge=22.41 inside=24.82 revealed=13.70 bg=39.10 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.236360
b50         37.129447
b25         36.647316
perf25      36.746104
low25       35.010624

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
& 'D:\\flowscale\\target\\debug\\deps\\flowscale_core-f4b33c9c54742505.exe' --exact 
tests::live_session_activate_toggle_and_uninit --test-threads=1 *> \""'$q'"\\live-isolated.log\"
"'$result=$LASTEXITCODE
Get-Content "$q'"\\live-isolated.log\" -Tail 20
exit "'$result' in D:\flowscale
 succeeded in 1428ms:

running 1 test
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.81s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$gpu='"'D:\\flowscale\\crates\\flowscale-gpu'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
Copy-Item "$gpu'"\\src\\lib.rs\" \""'$q'"\\lib.applied\"
"'$lib=[IO.File]::ReadAllText("$q'"\\lib.applied\")
"'$lib=$lib.Replace('"'ctx.create_compute_shader(FRAME_INTERP_DXBC)?','ctx.create_compute_shader(&std::env::var_os(\"Q3
_SHADER\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| FRAME_INTERP_DXBC.to_vec()))?')
[IO.File]::WriteAllText(\""'$gpu'"\\src\\lib.rs\","'$lib)
$artifact = cargo test --offline -p flowscale-gpu --lib --no-run --message-format json 2> "$q'"\\override-tests.log\"
"'$result=$LASTEXITCODE
Copy-Item "$q'"\\lib.applied\" \""'$gpu'"\\src\\lib.rs\" -Force
if ("'$result) {Get-Content "$q'"\\override-tests.log\" -Tail 20; exit "'$result}
$target=$artifact | ForEach-Object { ConvertFrom-Json $_ } | Where-Object { $_.executable -and $_.profile.test -and 
$_.target.name -eq '"'flowscale_gpu' } | Select-Object -Last 1 -ExpandProperty executable
Copy-Item "'$target "$q'"\\fixture-tests.exe\" -Force
Get-Item \""'$q'"\\fixture-tests.exe\" | Select-Object Length" in D:\flowscale
 succeeded in 3382ms:

 Length
 ------
2463744


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$old='"'        if \\(aCovered "'!= bCovered'"\\)\\r?\\n            warped = aCovered \\? currSample : prevSample;'
"'$guard=@'"'
        if (bCovered && "'!aCovered)
            warped = prevSample;
        else if (aCovered && !bCovered && uncovered < 0.05f)
            warped = currSample;
'"'@
"'$remap=@'"'
        if (bCovered && "'!aCovered)
            warped = prevSample;
        else if (aCovered && !bCovered)
        {
            float2 tap = uv + (1.0f - Alpha) * aMotion * invFrame;
            warped = uncovered > 0.0f && all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame)
                ? CurrFrame.SampleLevel(LinearClamp, tap, 0) : currSample;
        }
'"'@
"'$remap2=$remap.Replace('"'uncovered > 0.0f && ','')
"'$names='"'guard','remap','remap2'
foreach("'$name in $names) {
 $t=$s -replace $old,(Get-Variable $name -ValueOnly).TrimEnd()
 if($t -eq $s){ throw '"'source anchor not found' }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$name in $names){
  $env:Q3_SHADER="$q'"\\"'$name.cso"
  & "$q'"\\fixture-tests.exe\" --exact stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep *> 
\""'$q'"\\"'$name-test.log"
  Get-Content "$q'"\\"'$name-test.log" -Tail 12
  foreach($speed in 16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\"'$name$speed" $speed }
  python "$q'"\\warped-metrics.py\" \""'$q'"\\"'${name}16" "$q'"\\"'${name}48"
  & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
  Get-Content "$q'"\\precise-"'$name.log" -Tail 5
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/live-isolated.log" -Tail 8; Get-Content "$q/override-tests.log" -Tail 10; foreach($n in 
'"'guard','remap','remap2'){Get-Content \""'$q/$n-test.log" -Tail 7 -ErrorAction SilentlyContinue}; Get-Process 
flowscale_core*,cargo,fixture-tests,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU,Path' in D:\flowscale
 exited 1 in 554ms:

running 1 test
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.81s

   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.10s

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.70s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'guard','remap','remap2'){ Write-Output "'$n; Get-Content "$q/$n-test.log" -Tail 8 -ErrorAction SilentlyContinue; 
Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction SilentlyContinue }; Get-Content "$q/live-isolated.log" -Tail 5' 
in D:\flowscale
 succeeded in 564ms:
guard

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.70s

b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
remap

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.46s

remap2
running 1 test
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.81s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'remap','remap2'){ Write-Output "'$n; Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction SilentlyContinue; 
Get-Content "$q/$n-test.log" -Tail 7 -ErrorAction SilentlyContinue }; python -c "from pathlib import Path; paths=[Path(
'"'crates/flowscale-gpu/shaders/frame_interp.hlsl'),Path(r'D:\\flowscale-snapshots\\accepted-2-q2\\crates\\flowscale-gp
u\\shaders\\frame_interp.hlsl')]; print([(p.read_bytes().count(bytes((13,10))), p.read_bytes().count(bytes((10,)))) 
for p in paths])\"" in D:\flowscale
 succeeded in 665ms:
remap
b100        37.222737
b50         37.127536
b25         36.647672
perf25      36.722134
low25       35.010624

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.46s

remap2

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.48s

[(512, 548), (516, 516)]

 succeeded in 62890ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\guard.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\remap.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\remap2.cso

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.70s

guard16 inside=33.84 edge=22.72 revealed=14.33 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
guard48 covered=13.38 edge=22.41 inside=24.82 revealed=13.69 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.46s

remap16 inside=33.97 edge=22.72 revealed=17.04 bg=47.76 covered=15.19 oracle interior A/B/avg 99.00/99.00/99.00
remap48 covered=13.02 edge=22.41 inside=24.82 revealed=16.81 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.222737
b50         37.127536
b25         36.647672
perf25      36.722134
low25       35.010624

running 1 test
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.48s

remap216 inside=33.97 edge=22.72 revealed=17.04 bg=47.76 covered=15.19 oracle interior A/B/avg 99.00/99.00/99.00
remap248 covered=13.01 edge=22.41 inside=24.82 revealed=16.82 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.222846
b50         37.127609
b25         36.647824
perf25      36.721664
low25       35.010624

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText("$q'"\\remap.hlsl\")
"'$old='"'        else if \\(aCovered && "'!bCovered'"\\)\\r?\\n        \\{.*?\\r?\\n        \\}'
"'$code=@'"'
        else if (aCovered && "'!bCovered)
        {
            float prevLen2 = dot(aMotion, aMotion);
            float along = dot(mvPx, aMotion);
            if (uncovered < 0.05f)
                warped = currSample;
            else if (prevLen2 >= MIN_SPEED && prevLen2 < mvLen2 && along > 0.0f && along * along > 0.9f * prevLen2 * 
mvLen2)
            {
                float2 tap = uv + (1.0f - Alpha) * aMotion * invFrame;
                if (all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame))
                    warped = CurrFrame.SampleLevel(LinearClamp, tap, 0);
            }
        }
'"'@
"'$matcher=[regex]::new($old,[Text.RegularExpressions.RegexOptions]::Singleline)
foreach($n in 10,12,16,20) {
 $name="par$n"
 $t=$matcher.Replace($s,$code.TrimEnd().Replace('"'MIN_SPEED',\""'$($n*$n).0f"))
 if($t -eq $s){ throw '"'source anchor not found' }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$n in 10,12,16,20){
 $name="par$n"
 $env:Q3_SHADER="$q'"\\"'$name.cso"
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
 foreach($speed in 16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\"'$name-s$speed" $speed }
 python "$q'"\\warped-metrics.py\" \""'$q'"\\"'$name-s16" "$q'"\\"'$name-s48"
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
10,12,16,20){ Write-Output $n; Get-Content "$q/precise-par$n.log" -Tail 5 -ErrorAction SilentlyContinue }; Get-Process 
fg_errmap,real_dump,fxc -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU; Get-Content "$q/precise-remap2.log" 
-Tail 5 -ErrorAction SilentlyContinue; rg -n '"'"'^edition|''^name'"' Cargo.toml crates/flowscale-gpu/Cargo.toml" in 
D:\flowscale
 succeeded in 702ms:
10
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
12
16
20

crates/flowscale-gpu/Cargo.toml:2:name = "flowscale-gpu"
crates/flowscale-gpu/Cargo.toml:4:edition.workspace = true
Cargo.toml:17:edition = "2021"
Name         Id  CPU
----         --  ---
fg_errmap 19764 3.78
b100        37.222846
b50         37.127609
b25         36.647824
perf25      36.721664
low25       35.010624


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$shader='"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText("$q'"\\par10.hlsl\")
"'$a=$s.IndexOf('"'    // A tap explained by another trajectory')
"'$b=$s.IndexOf('"'    // Gated 4-tap',"'$a)
$block=$s.Substring($a,$b-$a).TrimEnd()
$block=$block.Replace('"'aCell','prevCell').Replace('bCell','currCell').Replace('aMotion','prevMotion').Replace('bMotio
n','currMotion').Replace('aDelta','prevDelta').Replace('bDelta','currDelta').Replace('aCovered','prevCovered').Replace(
'bCovered','currCovered')
"'$block=$block.Replace('"'            else if (prevLen2 >= 100.0f','            // Parallel, slower motion can carry 
the layer revealed behind the unsupported warp.'+\""'`r`n"+'"'            else if (prevLen2 >= 100.0f')
"'$s=$s.Remove($a,$b-$a)
$c=$s.IndexOf('"'    [branch] if (UiThreshold > 0.0f && "'!coherentWarp)'"')
"'$s=$s.Insert($c,$block+"`r`n`r`n")
[IO.File]::WriteAllText($shader,($s -replace '"'\\r?\\n',\""'`r`n"))
rg -n '"'Both projections|coherentWarp|se revealed|warp\\.|prevLen2|currCovered' "'$shader | Select-Object -Last 18
' in D:\flowscale
 succeeded in 639ms:
18:// CPU Vulkan trades boundary-repair searches for a bounded bilinear warp.
110:    // Both projections rank competing sources by photometric residual.
340:    // structure and the unwarped blend explains it better than the warp.
343:    bool coherentWarp = diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f
435:        bool currCovered = false;
438:            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.008f;
441:        if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
442:            warped = currCovered ? prevSample : currSample;
484:        bool currCovered = false;
494:            currCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
497:        if (currCovered && !prevCovered)
499:        else if (prevCovered && !currCovered)
501:            float prevLen2 = dot(prevMotion, prevMotion);
505:            // Parallel, slower motion can carry the layer revealed behind the unsupported warp.
506:            else if (prevLen2 >= 100.0f && prevLen2 < mvLen2 && along > 0.0f && along * along > 0.9f * prevLen2 * 
mvLen2)
515:    [branch] if (UiThreshold > 0.0f && !coherentWarp)
559:    // Nearly identical direct samples are better evidence than an unreliable warp.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$env:RUST_TEST_THREADS='"'1'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint *> \""'$q'"\\final-workspace.log\"
\"workspace exit "'$LASTEXITCODE"
Get-Content "$q'"\\final-workspace.log\" -Tail 10
cargo clippy --offline --workspace --all-targets -- -D warnings *> \""'$q'"\\final-clippy.log\"
\"clippy exit "'$LASTEXITCODE"
Get-Content "$q'"\\final-clippy.log\" -Tail 12
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --offline --workspace --release *> \""'$q'"\\final-release.log\"
\"release exit "'$LASTEXITCODE"
Get-Content "$q'"\\final-release.log\" -Tail 12
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
\""'$q'"\\final-balanced.log\"
\"Balanced exit "'$LASTEXITCODE"
Get-Content "$q'"\\final-balanced.log\" -Tail 14
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
"'$env:FLOWSCALE_BENCH_PRESET='"'Low'
"'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25'
cargo test --offline -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
\""'$q'"\\final-low.log\"
\"Low exit "'$LASTEXITCODE"
Get-Content "$q'"\\final-low.log\" -Tail 14
" in D:\flowscale
 succeeded in 81213ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\par10.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\par12.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\par16.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\par20.cso
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
par10-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
par10-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
par12-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
par12-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
par16-s16 inside=33.84 edge=22.72 revealed=33.16 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
par16-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
b100        37.235803
b50         37.129923
b25         36.646675
perf25      36.745522
low25       35.010624
par20-s16 inside=33.84 edge=22.72 revealed=14.33 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
par20-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
& "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\final.cso\" 
'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
if ("'$LASTEXITCODE) { exit $LASTEXITCODE }
$env:Q3_END='"'1'
"'$env:Q3_SHADER="$q'"\\final.cso\"
& \""'$bench'"\\real_dump.exe\" *> \""'$q'"\\final-real-precise.log\"
Get-Content \""'$q'"\\final-real-precise.log\" -Tail 5
foreach("'$speed in 8,16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\final-s"'$speed" $speed }
python "$q'"\\warped-metrics.py\" \""'$q'"\\final-s8\" \""'$q'"\\final-s16\" \""'$q'"\\final-s48\" | Tee-Object 
\""'$q'"\\final-strips.log\"
& \""'$bench'"\\fg_quality.exe\" *> \""'$q'"\\final-quality.log\"
Get-Content \""'$q'"\\final-quality.log\" -Tail 10
& \""'$bench'"\\fg_breakdown.exe\" b50 *> \""'$q'"\\final-breakdown.log\"
Get-Content \""'$q'"\\final-breakdown.log\" -Tail 4
" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'
@'
from difflib import unified_diff
from pathlib import Path

root = Path(r\"D:\\flowscale\")
baseline = Path(r\"D:\\flowscale-snapshots\\accepted-2-q2\")
crate = Path(\"crates/flowscale-gpu\")
chunks = []
for previous in sorted((baseline / crate).rglob(\"*\")):
    if not previous.is_file():
        continue
    relative = previous.relative_to(baseline)
    active = root / relative
    if previous.read_bytes() == active.read_bytes():
        continue
    path = relative.as_posix()
    delta = \"\".join(unified_diff(
        previous.read_text(encoding=\"utf-8\").splitlines(keepends=True),
        active.read_text(encoding=\"utf-8\").splitlines(keepends=True),
        fromfile=f\"a/{path}\", tofile=f\"b/{path}\",
    ))
    if delta:
        chunks.append(f\"diff --git a/{path} b/{path}\\n{delta}\")
        print(path)
patch = root / \"flowscale-hub/patches/q3-rigid.diff\"
patch.write_bytes(\"\".join(chunks).encode(\"utf-8\"))
'@ | Set-Content \""'$q/patch.py"
python "$q/patch.py"
git apply --stat flowscale-hub/patches/q3-rigid.diff
git apply --check --reverse flowscale-hub/patches/q3-rigid.diff
' in D:\flowscale
 succeeded in 1207ms:
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
 crates/flowscale-gpu/shaders/frame_interp.hlsl |   65 +++++++++++++++++--
 crates/flowscale-gpu/src/lib.rs                |    4 +
 crates/flowscale-gpu/src/stage2_tests.rs       |   81 ++++++++++++++++++++++++
 3 files changed, 140 insertions(+), 10 deletions(-)

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m graphify update .; Get-Command uv,pipx -ErrorAction 
SilentlyContinue | Select-Object Name,Source; git -C D:\\flowscale-snapshots\\accepted-2-q2 apply --check 
D:\\flowscale\\flowscale-hub\\patches\\q3-rigid.diff" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'frame_interp.hlsl|ProjectedFlow|FRAME_INTERP_DXBC' 
crates/flowscale-vulkan crates/flowscale-gpu/src crates/flowscale-gpu/build.rs; 
"'$q='"'crates/flowscale-gpu/target/q3'; Get-Content \""'$q/final-workspace.log" -Tail 11; Get-Content 
"$q/final-real-precise.log" -Tail 5 -ErrorAction SilentlyContinue; Get-Content "$q/final-strips.log" -Tail 4 
-ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 630ms:
crates/flowscale-gpu/build.rs:18:    "frame_interp.hlsl",
crates/flowscale-gpu/src\lib.rs:80:pub const FRAME_INTERP_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/frame_interp.cso"));
crates/flowscale-gpu/src\lib.rs:1697:            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
crates/flowscale-gpu/src\lib.rs:2237:            ("frame_interp", FRAME_INTERP_DXBC),
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
final-s8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
final-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
final-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00

 succeeded in 2829ms:
C:\Python314\python.exe: No module named graphify

Name   Source
----   ------
uv.exe C:\Users\garvana\.local\bin\uv.exe


codex
The reveal-path change passed the thin-detail regression. At 16 px/frame, the revealed strip rose from 14.33 to 33.93 
dB and the covered strip rose from 14.68 to 15.16 dB. The patch applies cleanly against accepted-2-q2. The final 
workspace, Clippy, and release timing checks are still running.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/final-quality.log" -Tail 12 -ErrorAction SilentlyContinue; Get-Content "$q/final-breakdown.log" -Tail 6 
-ErrorAction SilentlyContinue; Get-Content "$q/final-workspace.log" -Tail 13; Get-Process cargo,fxc,fg_breakdown 
-ErrorAction SilentlyContinue | Select-Object Name,Id,CPU' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "uv tool list; uv cache dir; Get-ChildItem 
crates/flowscale-gpu/target/q3 -Filter 'final-*.log' | Select-Object Name,Length" in D:\flowscale
 succeeded in 665ms:
b25            3 |       -       -         -         -      32.11
perf25         3 |       -       -         -         -      32.32
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.51   99.00     22.79     21.46      33.13
b50        |   24.92   99.00     22.79     23.54      32.40
b25        |   19.53   99.00     22.34     19.05      32.11
perf25     |   19.55   99.00     22.35     19.15      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name            Id   CPU
----            --   ---
cargo         6192  0.30
fg_breakdown 20008 78.84
fxc           4176 83.55


 succeeded in 1052ms:
error: Failed to initialize cache at `C:\Users\garvana\AppData\Local\uv\cache`
  cause: failed to create directory `C:\Users\garvana\AppData\Local\uv\cache`: Cannot create a file when that file 
already exists. (os error 183)
C:\Users\garvana\AppData\Local\uv\cache

Name                   Length
----                   ------
final-breakdown.log         0
final-quality.log        2231
final-real-precise.log    213
final-strips.log          344
final-workspace.log       148


hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 102958ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\final.cso
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
final-s8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
final-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
final-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.51   99.00     22.79     21.46      33.13
b50        |   24.92   99.00     22.79     23.54      32.40
b25        |   19.53   99.00     22.34     19.05      32.11
perf25     |   19.55   99.00     22.35     19.15      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       20.80   20.95   26.33        0/48

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; rg -n '"'^b50'"' 
\""'$q/final-quality.log" "$q/baseline-fg_quality.log" "$q/rgb-full-quality.log"; Get-Content "$q/final-workspace.log" 
-Tail 9; Get-Content "$q/final-breakdown.log" -Tail 3 -ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 583ms:
crates/flowscale-gpu/target/q3/baseline-fg_quality.log:5:b50            8 |   28.68   99.00     27.49     23.93
crates/flowscale-gpu/target/q3/baseline-fg_quality.log:12:b50           16 |   25.74   99.00     23.99     22.95
crates/flowscale-gpu/target/q3/baseline-fg_quality.log:19:b50           48 |   19.35   99.00     20.30     22.35
crates/flowscale-gpu/target/q3/baseline-fg_quality.log:26:b50            3 |       -       -         -         -      
32.40
crates/flowscale-gpu/target/q3/baseline-fg_quality.log:35:b50        |   22.83   99.00     22.98     23.03      32.40
crates/flowscale-gpu/target/q3/rgb-full-quality.log:5:b50            8 |   30.25   99.00     27.39     24.32
crates/flowscale-gpu/target/q3/rgb-full-quality.log:12:b50           16 |   27.27   99.00     23.90     22.97
crates/flowscale-gpu/target/q3/rgb-full-quality.log:19:b50           48 |   20.37   99.00     20.27     22.87
crates/flowscale-gpu/target/q3/rgb-full-quality.log:26:b50            3 |       -       -         -         -      
32.40
crates/flowscale-gpu/target/q3/rgb-full-quality.log:35:b50        |   23.98   99.00     22.93     23.34      32.40
crates/flowscale-gpu/target/q3/final-quality.log:5:b50            8 |   30.24   99.00     27.39     24.32
crates/flowscale-gpu/target/q3/final-quality.log:12:b50           16 |   28.33   99.00     23.89     23.07
crates/flowscale-gpu/target/q3/final-quality.log:19:b50           48 |   21.40   99.00     20.06     23.32
crates/flowscale-gpu/target/q3/final-quality.log:26:b50            3 |       -       -         -         -      32.40
crates/flowscale-gpu/target/q3/final-quality.log:35:b50        |   24.92   99.00     22.79     23.54      32.40
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_crop_maps_partial_client_to_the_output ... ok
test tests::dxgi_paused_for_visible_pointer_resumes_only_once_the_cursor_is_hidden ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::dxgi_retry_due_only_after_backoff_and_only_when_dxgi_requested ... ok
test tests::failed_render_session_publishes_error_and_finishes ... ok
test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       20.80   20.95   26.33        0/48

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$variant=[ordered]@{
 '"'hudmask'='staticMask < 0.2f'
 'hudchroma'='StationaryChroma(Chroma(linearPrev.rgb), Chroma(linearCurr.rgb)) < 0.35f'
 'hudboth'='staticMask < 0.2f && StationaryChroma(Chroma(linearPrev.rgb), Chroma(linearCurr.rgb)) < 0.35f'
 'direct'='staticDiff > 0.18f'
}
foreach("'$name in $variant.Keys) {
 $t=$s.Replace('"'along * along > 0.9f * prevLen2 * mvLen2)','along * along > 0.9f * prevLen2 * mvLen2' + \""'`r`n" + 
"                && (UiThreshold <= 0.0f || ($($variant[$name]))))")
 [IO.File]::WriteAllText("$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$name in $variant.Keys){
 $env:Q3_SHADER="$q'"\\"'$name.cso"
 & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\"'$name-quality.log"
 Get-Content "$q'"\\"'$name-quality.log" -Tail 2
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/final-workspace.log" -Tail 10; Get-ChildItem "$q" -Filter '"'final-*.log' | Select-Object Name,Length; 
Get-Process cargo,fxc,flowscale_core* -ErrorAction SilentlyContinue | Select-Object Id,Name,CPU,Path; Get-ChildItem 
target/debug/build/flowscale-gpu-*/out/motion_est*.cso | Sort-Object LastWriteTime -Descending | Select-Object -First 
4 FullName,LastWriteTime,Length" in D:\flowscale
 succeeded in 697ms:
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

Name                            Length
----                            ------
final-breakdown.log                155
final-quality.log                 2231
final-real-precise.log             213
final-strips.log                   344
final-workspace.log              10892
cargo                                1
flowscale_core-f4b33c9c54742505      1
flowscale_core-f4b33c9c54742505      1
                                 21304
                                279196
                                 21304
                                279196


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'hudmask','hudchroma','hudboth','direct'){ Write-Output "'$n; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction 
SilentlyContinue; Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction SilentlyContinue }; Get-Process flowscale_core* 
-ErrorAction SilentlyContinue | ForEach-Object { "$($_.Id) $($_.Path)" }; Get-Process fg_quality,real_dump 
-ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name) $($_.Id)" }' in D:\flowscale
 exited 1 in 642ms:
hudmask
b50        |   24.92   99.00     22.79     23.54      32.40
b100       |   24.51   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
hudchroma
b50        |   24.91   99.00     22.79     23.54      32.40
b100       |   24.50   99.00     22.79     21.46      33.13
hudboth
direct
13776 D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe
36580 
real_dump 34444

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
"'$s=[IO.File]::ReadAllText('"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl')
"'$old='"'                if (all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame))'+\""'`r`n"+'"'        
            warped = CurrFrame.SampleLevel(LinearClamp, tap, 0);'
"'$code=@'"'
                if (all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame))
                {
                    float4 revealed = CurrFrame.SampleLevel(LinearClamp, tap, 0);
                    float3 previousAtTap = PrevFrame.SampleLevel(LinearClamp, tap, 0).rgb;
                    if (UiThreshold <= 0.0f || length(previousAtTap - revealed.rgb) > LIMIT)
                        warped = revealed;
                }
'@
foreach("'$n in 15,40,80) {
 $name="tap$n"
 $t=$s.Replace($old,$code.TrimEnd().Replace('"'LIMIT',\"0.0"'${n}f"))
 if($t -eq $s){ throw '"'source anchor not found' }
 [IO.File]::WriteAllText(\""'$q'"\\"'$name.hlsl",$t)
 & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\"'$name.cso" "$q'"\\"'$name.hlsl"
}
$env:Q3_END='"'1'
foreach("'$n in 15,40,80){
 $name="tap$n"
 $env:Q3_SHADER="$q'"\\"'$name.cso"
 & "$bench'"\\fg_quality.exe\" b50 b100 *> \""'$q'"\\"'$name-quality.log"
 Get-Content "$q'"\\"'$name-quality.log" -Tail 2
 & "$bench'"\\real_dump.exe\" *> \""'$q'"\\precise-"'$name.log"
 Get-Content "$q'"\\precise-"'$name.log" -Tail 5
}' in D:\flowscale
 succeeded in 70928ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\hudmask.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\hudchroma.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\hudboth.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\direct.cso
b50        |   24.92   99.00     22.79     23.54      32.40
b100       |   24.51   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
b50        |   24.91   99.00     22.79     23.54      32.40
b100       |   24.50   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
b50        |   24.91   99.00     22.79     23.54      32.40
b100       |   24.50   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
b50        |   24.87   99.00     22.82     23.54      32.40
b100       |   24.47   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$hung=Get-Process -Id 13776 -ErrorAction SilentlyContinue
if ($hung -and $hung.Path -eq '"'D:\\flowscale\\target\\debug\\deps\\flowscale_core-f4b33c9c54742505.exe') { 
Stop-Process -Id "'$hung.Id }
$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$cache="$q'"\\q1-fxc-cache\"
New-Item -ItemType Directory -Force "'$cache | Out-Null
Copy-Item D:'"\\flowscale\\target\\q1-fxc-cache.exe \""'$q'"\\fxc-cache.exe\" -Force
"'$hex=(Get-FileHash '"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\motion_est.hlsl').Hash -replace 
'(..)(?"'!$)'"','"'$1-'"'
"'$source=(Get-ChildItem D:'"\\flowscale\\target\\debug\\build\\flowscale-gpu-*\\out\\motion_est.cso | Sort-Object 
LastWriteTime -Descending | Select-Object -First 1).DirectoryName
Copy-Item \""'$source'"\\motion_est.cso\" \""'$cache'"\\main-"'$hex.cso" -Force
Copy-Item "$source'"\\motion_est_coarse.cso\" \""'$cache'"\\coarse-"'$hex.cso" -Force
Get-ChildItem $cache -Name
' in D:\flowscale
 succeeded in 652ms:
coarse-D4-DB-44-FE-FE-0E-F5-E5-32-69-E9-07-B5-93-C9-BD-F0-7D-C3-C8-A0-68-04-8A-F0-27-27-53-DB-21-74-33.cso
main-D4-DB-44-FE-FE-0E-F5-E5-32-69-E9-07-B5-93-C9-BD-F0-7D-C3-C8-A0-68-04-8A-F0-27-27-53-DB-21-74-33.cso

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; foreach("'$n in 
'"'hudboth','direct','tap15','tap40','tap80'){ Write-Output "'$n; Get-Content "$q/$n-quality.log" -Tail 2 -ErrorAction 
SilentlyContinue; Get-Content "$q/precise-$n.log" -Tail 5 -ErrorAction SilentlyContinue }; Get-ChildItem "$q" -Filter 
'"'final-*.log' | Select-Object Name,Length; Get-Process fg_quality,real_dump,fxc,cargo -ErrorAction SilentlyContinue 
| Select-Object Id,Name,CPU" in D:\flowscale
 exited 1 in 645ms:
hudboth
b50        |   24.91   99.00     22.79     23.54      32.40
b100       |   24.50   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
direct
b50        |   24.87   99.00     22.82     23.54      32.40
b100       |   24.47   99.00     22.79     21.46      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
tap15
b50        |   24.92   99.00     22.93     23.59      32.40
b100       |   24.51   99.00     22.79     21.48      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
tap40
b50        |   24.92   99.00     22.93     23.59      32.40
b100       |   24.51   99.00     22.79     21.48      33.13
tap80

Name                   Length
----                   ------
final-breakdown.log       155
final-quality.log        2231
final-real-precise.log    213
final-strips.log          344
final-workspace.log     10892
cargo                       1
real_dump                   1


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$shader='"'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText("$q'"\\tap15.hlsl\")
"'$s=$s.Replace('"'                    float3 previousAtTap =','                    // A screen-fixed glyph can be 
visible at the tap in both frames.'+\""'`r`n"+'"'                    float3 previousAtTap =')
[IO.File]::WriteAllText("'$shader,($s -replace '"'\\r?\\n',\""'`r`n"))
python "$q'"\\patch.py\"
git apply --check --reverse flowscale-hub/patches/q3-rigid.diff
git -C D:\\flowscale-snapshots\\accepted-2-q2 apply --check D:\\flowscale\\flowscale-hub\\patches\\q3-rigid.diff
Get-Process cargo,flowscale_core* -ErrorAction SilentlyContinue | ForEach-Object { \""'$($_.Id) $($_.Name) $($_.Path)" 
}
' in D:\flowscale
 succeeded in 1012ms:
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
6192 cargo C:\Users\garvana\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe

 succeeded in 58999ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\tap15.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\tap40.cso
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\tap80.cso
b50        |   24.92   99.00     22.93     23.59      32.40
b100       |   24.51   99.00     22.79     21.48      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
b50        |   24.92   99.00     22.93     23.59      32.40
b100       |   24.51   99.00     22.79     21.48      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
b50        |   24.92   99.00     22.93     23.59      32.40
b100       |   24.51   99.00     22.79     21.48      33.13
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624

codex
The broader benchmark caught a HUD regression in the new reveal warp. It could pick up a screen-fixed glyph at the 
relocated tap. Checking that tap in both frames restored the panel to 22.93 dB against the 22.98 dB baseline. The b50 
and b100 scene scores are 24.92 and 24.51 dB.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$fxc='"'C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\fxc.exe'
"'$bench='"'D:\\flowscale\\target\\q1-bench\\release'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
& "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$q'"\\verified.cso\" 
'D:\\flowscale\\crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
if ("'$LASTEXITCODE) { exit $LASTEXITCODE }
$env:Q3_END='"'1'
"'$env:Q3_SHADER="$q'"\\verified.cso\"
& \""'$bench'"\\real_dump.exe\" *> \""'$q'"\\verified-real.log\"
Get-Content \""'$q'"\\verified-real.log\" -Tail 6
foreach("'$speed in 8,16,48){ & "$bench'"\\fg_errmap.exe\" \""'$q'"\\verified-s"'$speed" $speed }
python "$q'"\\warped-metrics.py\" \""'$q'"\\verified-s8\" \""'$q'"\\verified-s16\" \""'$q'"\\verified-s48\" | 
Tee-Object \""'$q'"\\verified-strips.log\"
& \""'$bench'"\\fg_quality.exe\" *> \""'$q'"\\verified-quality.log\"
Get-Content \""'$q'"\\verified-quality.log\" -Tail 10
& \""'$bench'"\\fg_breakdown.exe\" b50 *> \""'$q'"\\verified-breakdown.log\"
Get-Content \""'$q'"\\verified-breakdown.log\" -Tail 3
" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$env:FXC_PATH="$q'"\\fxc-cache.exe\"
"'$env:RUST_TEST_THREADS='"'1'
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit *> \""'$q'"\\verified-workspace.log\"
\"workspace exit "'$LASTEXITCODE"
Select-String "$q'"\\verified-workspace.log\" -Pattern 'test result|FAILED' | Select-Object -Last 23
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline -p flowscale-core live_session_activate_toggle_and_uninit -- --nocapture --test-threads=1 *> 
\""'$q'"\\verified-live.log\"
\"live exit "'$LASTEXITCODE"
Get-Content "$q'"\\verified-live.log\" -Tail 12
cargo clippy --offline --workspace --all-targets -- -D warnings *> \""'$q'"\\verified-clippy.log\"
\"clippy exit "'$LASTEXITCODE"
Get-Content "$q'"\\verified-clippy.log\" -Tail 8
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo build --offline --workspace --release *> \""'$q'"\\verified-release.log\"
\"release exit "'$LASTEXITCODE"
Get-Content "$q'"\\verified-release.log\" -Tail 8" in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-ChildItem \""'$q" 
-Filter '"'*-*.log' | Where-Object Name -match 
'"'^(verified|final)-(workspace|clippy|release|balanced|low|live|quality|breakdown|real|strips)'"' | Format-Table 
Name,Length -AutoSize; Get-Process cargo,fxc,fg_breakdown,fg_quality,flowscale_core* -ErrorAction SilentlyContinue | 
ForEach-Object { \""'$($_.Name) $($_.Id) $($_.CPU)" }' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/verified-real.log" -Tail 5 -ErrorAction SilentlyContinue; Get-Content "$q/verified-strips.log" -Tail 4 
-ErrorAction SilentlyContinue; rg -n '"'"'^b50|''^b100|''^b25|''^perf25|''^low25'"' \""'$q/verified-quality.log" | 
Select-Object -Last 5; Get-ChildItem "$env:APPDATA'"\\uv\\tools\",\""'$env:LOCALAPPDATA'"\\uv\\tools\" -ErrorAction 
SilentlyContinue | Select-Object Name -First 15" in D:\flowscale
 exited 1 in 740ms:

Name                   Length
----                   ------
final-breakdown.log       155
final-clippy.log            0
final-quality.log        2231
final-real-precise.log    213
final-strips.log          344
final-workspace.log     19330
verified-breakdown.log      0
verified-quality.log     2231
verified-real.log         213
verified-strips.log       353
verified-workspace.log      0

cargo 8744 0.515625
cargo 21216 0.78125
cargo 27940 0.09375
fg_breakdown 33376 18.515625
fxc 5620 9.515625

 exited 1 in 738ms:
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
verified-s8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
verified-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
verified-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
34:b100       |   24.51   99.00     22.79     21.48      33.13
35:b50        |   24.92   99.00     22.93     23.59      32.40
36:b25        |   19.53   99.00     22.34     19.12      32.11
37:perf25     |   19.55   99.00     22.35     19.22      32.32
38:low25      |   17.09   71.47     22.19     16.44      32.02

 exited 1 in 364096ms:
workspace exit 101

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 2 targets failed:
    `-p flowscale-core --lib`
    `-p flowscale-core --doc`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; rg -n -C 3 
'FAILED|error:|panicked|has been running' \""'$q/final-workspace.log" | Select-Object -Last 58; Get-Content 
"$q/verified-workspace.log" -Tail 9 -ErrorAction SilentlyContinue; Get-Content "$q/verified-breakdown.log" -Tail 4 
-ErrorAction SilentlyContinue; Get-Process cargo,fxc,fg_breakdown -ErrorAction SilentlyContinue | Select-Object 
Name,Id,CPU' in D:\flowscale
 exited 1 in 744ms:
159-test tests::fg_work_estimate_keeps_motion_cost_across_real_outputs ... ok
160-test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
161-test tests::fixed_2x_pacer_preserves_real_frames_and_avoids_capture_wait_drift ... ok
162:error: test failed, to rerun pass `-p flowscale-core --lib`
163-
164-Caused by:
165-  process didn't exit successfully: `D:\flowscale\target\debug\deps\flowscale_core-f4b33c9c54742505.exe --skip 
stage2_dark_pill_midpoint` (exit code: 0xffffffff)
--
262-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
263-
264-   Doc-tests flowscale_core
265:error: extern location for flowscale_gpu does not exist: 
D:\flowscale\target\debug\deps\libflowscale_gpu-6412bdd85a32ea43.rlib
266-  --> crates\flowscale-core\src\lib.rs:26:5
267-   |
268-26 | use flowscale_gpu::{
269-   |     ^^^^^^^^^^^^^
270-
271:error: aborting due to 1 previous error
272-
273:error: doctest failed, to rerun pass `-p flowscale-core --doc`
274-
275-Caused by:
276-  process didn't exit successfully: 
`C:\Users\garvana\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\rustdoc.exe --edition=2021 --crate-type rlib 
--crate-type cdylib --color auto --crate-name flowscale_core --test crates\flowscale-core\src\lib.rs 
--test-run-directory D:\flowscale\crates\flowscale-core -C 
linker=D:\Deskpet1\msvc\VC\Tools\MSVC\14.51.36231\bin\Hostx64\x64\link.exe -L 
native=D:\flowscale\target\debug\build\webview2-com-sys-a4805ee4d561eb78\out\x64 --test-args --skip --test-args 
stage2_dark_pill_midpoint --extern flowscale_abi=D:\flowscale\target\debug\deps\libflowscale_abi-c43ad2e6cc37ed22.rlib 
--extern flowscale_capture=D:\flowscale\target\debug\deps\libflowscale_capture-eb8ddf258367f6e1.rlib --extern 
flowscale_config=D:\flowscale\target\debug\deps\libflowscale_config-0283704da0eb4af1.rlib --extern 
flowscale_core=D:\flowscale\target\debug\deps\libflowscale_core.rlib --extern 
flowscale_gpu=D:\flowscale\target\debug\deps\libflowscale_gpu-6412bdd85a32ea43.rlib --extern 
flowscale_overlay=D:\flowscale\target\debug\deps\libflowscale_overlay-6a60dbacbd0e8a0c.rlib --extern 
flowscale_vulkan=D:\flowscale\target\debug\deps\libflowscale_vulkan-c5e77eb292d55334.rlib --extern 
serde=D:\flowscale\target\debug\deps\libserde-56464c80cdda6c67.rlib --extern 
serde_json=D:\flowscale\target\debug\deps\libserde_json-814e42d2eacc2533.rlib --extern 
windows=D:\flowscale\target\debug\deps\libwindows-ff6d8349929ee77d.rlib -L dependency=D:\flowscale\target\debug\deps 
-C embed-bitcode=no --check-cfg cfg(docsrs,test) --check-cfg "cfg(feature, values())" --error-format human` (exit 
code: 1)
--
293-
294-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
295-
296:error: 2 targets failed:
297-    `-p flowscale-core --lib`
298-    `-p flowscale-core --doc`
     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-998d10db679b684f.exe)

running 32 tests
test stage2_tests::current_occluder_leaves_previous_background_visible ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test stage2_tests::low_end_temporal_history_tracks_pan_beyond_local_radius ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok

Name            Id    CPU
----            --    ---
cargo         8744   0.52
fg_breakdown 33376 100.92


hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 105259ms:
compilation object save succeeded; see D:\flowscale\crates\flowscale-gpu\target\q3\verified.cso
crossfade   33.632365
b100        37.235897
b50         37.129893
b25         36.646649
perf25      36.745446
low25       35.010624
verified-s8 bg=41.42 covered=21.86 edge=25.15 inside=46.03 revealed=22.86 oracle interior A/B/avg 99.00/99.00/99.00
verified-s16 inside=33.84 edge=22.72 revealed=33.93 bg=47.76 covered=15.16 oracle interior A/B/avg 99.00/99.00/99.00
verified-s48 covered=13.38 edge=22.41 inside=24.82 revealed=21.94 bg=39.07 oracle interior A/B/avg 99.00/99.00/99.00
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   24.51   99.00     22.79     21.48      33.13
b50        |   24.92   99.00     22.93     23.59      32.40
b25        |   19.53   99.00     22.34     19.12      32.11
perf25     |   19.55   99.00     22.35     19.22      32.32
low25      |   17.09   71.47     22.19     16.44      32.02
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       20.80   20.95   26.33        0/48

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; rg -n '"'^b50'"' 
\""'$q/verified-quality.log"; Get-Content "$q/verified-breakdown.log" -Tail 3; rg -n '"'FAILED|test result|Running 
unittests' \""'$q/verified-workspace.log" | Select-Object -Last 24; Get-ChildItem "$q" -Filter '"'verified-*.log' | 
Select-Object Name,Length" in D:\flowscale
 succeeded in 758ms:
5:b50            8 |   30.24   99.00     27.39     24.32
12:b50           16 |   28.33   99.00     23.91     23.17
19:b50           48 |   21.40   99.00     20.28     23.37
26:b50            3 |       -       -         -         -      32.40
35:b50        |   24.92   99.00     22.93     23.59      32.40
config    worst     p10  median  breakdowns   (scene PSNR per generated frame, 48 frames, speeds 8/16/32/48)
b50       20.80   20.95   26.33        0/48
7:     Running unittests src\lib.rs (target\debug\deps\flowscale_abi-13b93a76d751b8f4.exe)
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
16:     Running unittests src\main.rs (target\debug\deps\flowscale-1f40e76a3cf382f2.exe)
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
47:     Running unittests src\lib.rs (target\debug\deps\flowscale_capture-df3f39961de1e308.exe)
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s
81:     Running unittests src\main.rs (target\debug\deps\flowscale_cli-85d3bcd18706613d.exe)
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
92:     Running unittests src\lib.rs (target\debug\deps\flowscale_config-c715f085773cbe4c.exe)
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
142:     Running unittests src\lib.rs (target\debug\deps\flowscale_core-f4b33c9c54742505.exe)
183:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 5.88s
185:     Running unittests src\lib.rs (target\debug\deps\flowscale_gpu-998d10db679b684f.exe)

Name                   Length
----                   ------
verified-breakdown.log    155
verified-quality.log     2231
verified-real.log         213
verified-strips.log       353
verified-workspace.log  13674


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'; 
"'$generated=Get-ChildItem -LiteralPath $q -Directory | Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 
'"'meta.txt') }; "'$raw=$generated | ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -File | Where-Object Name 
-match '"'\\.(bgra|f32)"'$'"' }; '{0} generated capture files, {1:N2} GiB' -f "'$raw.Count,(($raw | Measure-Object 
Length -Sum).Sum/1GB); Get-PSDrive D | Select-Object Name,Free; Get-Content "$q/verified-workspace.log" -Tail 12' in 
D:\flowscale
 succeeded in 1815ms:
375 generated capture files, 2.34 GiB

Name         Free
----         ----
D    200258101248
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok

test result: ok. 30 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 86.82s

     Running tests\shader_audit.rs (target\debug\deps\shader_audit-218ce6a61a0017dc.exe)

running 3 tests


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'; Get-Content 
\""'$q/verified-workspace.log" -Tail 12; Get-Content "$q/verified-live.log" -Tail 12 -ErrorAction SilentlyContinue; 
Get-Content "$q/verified-clippy.log" -Tail 10 -ErrorAction SilentlyContinue; Get-Content "$q/verified-release.log" 
-Tail 12 -ErrorAction SilentlyContinue; Get-ChildItem "$q" -Filter '"'verified-*.log' | Select-Object Name,Length" in 
D:\flowscale
 succeeded in 670ms:
   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.18s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.81s

   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.56s
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)

Name                   Length
----                   ------
verified-breakdown.log    155
verified-clippy.log       359
verified-live.log         803
verified-quality.log     2231
verified-real.log         213
verified-release.log      221
verified-strips.log       353
verified-workspace.log  18548


 succeeded in 149160ms:
workspace exit 0

crates\flowscale-gpu\target\q3\verified-workspace.log:14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.06s
crates\flowscale-gpu\target\q3\verified-workspace.log:79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 1.48s
crates\flowscale-gpu\target\q3\verified-workspace.log:90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 
filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.05s
crates\flowscale-gpu\target\q3\verified-workspace.log:158:test 
tests::failed_render_session_publishes_error_and_finishes ... ok
crates\flowscale-gpu\target\q3\verified-workspace.log:183:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 
1 filtered out; finished in 5.88s
crates\flowscale-gpu\target\q3\verified-workspace.log:221:test result: ok. 30 passed; 0 failed; 2 ignored; 0 measured; 
1 filtered out; finished in 86.82s
crates\flowscale-gpu\target\q3\verified-workspace.log:230:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 3.14s
crates\flowscale-gpu\target\q3\verified-workspace.log:253:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.20s
crates\flowscale-gpu\target\q3\verified-workspace.log:262:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:268:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:274:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:280:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:286:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:292:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:298:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
crates\flowscale-gpu\target\q3\verified-workspace.log:304:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 
0 filtered out; finished in 0.00s
live exit 0
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.18s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.81s

clippy exit 0
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.56s
release exit 0
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 21.67s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"
$env:FXC_PATH="$q'"\\fxc-cache.exe\"
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
cargo test --offline -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
\""'$q'"\\verified-balanced.log\"
\"Balanced exit "'$LASTEXITCODE"
Get-Content "$q'"\\verified-balanced.log\" -Tail 15
Stop-Process -Name flowscale -ErrorAction SilentlyContinue
"'$env:FLOWSCALE_BENCH_PRESET='"'Low'
"'$env:FLOWSCALE_BENCH_FLOW_SCALE='"'25'
cargo test --offline -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture *> 
\""'$q'"\\verified-low.log\"
\"Low exit "'$LASTEXITCODE"
Get-Content "$q'"\\verified-low.log\" -Tail 15" in D:\flowscale
codex
The workspace suite and strict Clippy check passed. The live-session test stalled in the suite and passed in isolation 
using GDI fallback. The final release GPU timings are the last check.
 succeeded in 9028ms:
Balanced exit 0
    Finished `release` profile [optimized] target(s) in 3.76s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.703 ms (motion 1.199, 
interpolation 0.504, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.60s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

Low exit 0
    Finished `release` profile [optimized] target(s) in 0.13s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + interpolation median 0.671 ms (motion 0.359, interpolation 
0.311, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.71s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q=(Get-Item -LiteralPath 
'"'D:\\flowscale\\crates\\flowscale-gpu\\target\\q3').FullName
"'$trialDirs=Get-ChildItem -LiteralPath $q -Directory | Where-Object { $_.Name -notlike '"'verified-s*' -and 
"'!($_.Attributes -band [IO.FileAttributes]::ReparsePoint) -and (Test-Path -LiteralPath (Join-Path $_.FullName 
'"'meta.txt')) }
foreach ("'$dir in $trialDirs) {
    foreach ($name in '"'a.bgra','b.bgra','truth.bgra','out.bgra','mv.f32') {
        "'$p=[IO.Path]::GetFullPath((Join-Path $dir.FullName $name))
        if ($p.StartsWith("$q'"\\\",[StringComparison]::OrdinalIgnoreCase) -and (Test-Path -LiteralPath "'$p -PathType 
Leaf)) { Remove-Item -LiteralPath $p }
    }
}
Get-Content "$q'"\\verified-release.log\" -Tail 8
Get-Content \""'$q'"\\verified-balanced.log\" -Tail 10 -ErrorAction SilentlyContinue
Get-Content \""'$q'"\\verified-low.log\" -Tail 10 -ErrorAction SilentlyContinue
" in D:\flowscale
 succeeded in 1235ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
   Compiling flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `release` profile [optimized] target(s) in 21.67s
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.60s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 1.71s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$q='"'crates/flowscale-gpu/target/q3'
rg -n 'motion \\+ interpolation median' \""'$q/verified-balanced.log" "$q/verified-low.log"
rg -n '"'stage2_occlusion_revealed_details|translating_color|current_occluder|FAILED' \""'$q/verified-workspace.log"
Get-FileHash flowscale-hub/patches/q3-rigid.diff | Select-Object Hash
git apply --check --reverse flowscale-hub/patches/q3-rigid.diff
Get-Process -Name flowscale -ErrorAction SilentlyContinue | Select-Object Id
' in D:\flowscale
 exited 1 in 864ms:
crates/flowscale-gpu/target/q3/verified-low.log:5:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Low 25% motion + 
interpolation median 0.671 ms (motion 0.359, interpolation 0.311, upscale 0.042) (28 samples)
crates/flowscale-gpu/target/q3/verified-balanced.log:6:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + 
interpolation median 1.703 ms (motion 1.199, interpolation 0.504, upscale 0.042) (28 samples)
188:test stage2_tests::current_occluder_leaves_previous_background_visible ... ok
197:test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok
202:test stage2_tests::translating_color_is_not_anchored_to_the_screen ... ok

Hash
----
FEFB5EEA2F228D7D07EEB41492462BC319E5ADD99A46E66127D2C2FB84351F53


codex
Applied [q3-rigid.diff](D:/flowscale/flowscale-hub/patches/q3-rigid.diff) against accepted-2-q2 and left it applied.

Stationary-layer separation and HUD anchoring dropped the 8 px/f pillar interior from 64.37 → 40.28 → 26.78 dB. It now 
reaches 46.03 dB. Checking endpoint ownership and rewarping from the visible frame raised the 16 px/f covered and 
revealed strips from 14.68 / 14.33 to 15.16 / 33.93 dB.

| Metric | Measured before → after |
|---|---|
| Scene b50 / b100 | 22.83 → 24.92 / 22.60 → 24.51 dB |
| Scene perf25 / b25 / low25 | 19.33 → 19.55 / 19.30 → 19.53 / 17.01 → 17.09 dB |
| b50 scene at 8 / 16 / 48 px/f | 28.68 → 30.24 / 25.74 → 28.33 / 19.35 → 21.40 dB |
| b50 HUD box / panel / crosshair / slight | 99.00 → 99.00 / 22.98 → 22.93 / 23.03 → 23.59 / 32.40 → 32.40 dB |
| CS2 b100 / b50 / b25 / perf25 / low25 | 37.24 / 37.13 / 36.65 / 36.75 / 35.01 dB at report precision. Largest 
full-precision dip was 0.0037 dB. |
| Worst b50 frame | 18.97 → 20.80 dB |
| GPU Balanced / Low median | 1.673 → 1.703 / 0.666 → 0.671 ms |

Workspace tests passed with the requested skip and the stalled live test run separately on GDI fallback. Both new 
regressions, strict Clippy, `fxc /WX /O3`, and the release build passed. Graphify refresh was blocked by the missing 
Python module.


tokens used
241,945
Applied [q3-rigid.diff](D:/flowscale/flowscale-hub/patches/q3-rigid.diff) against accepted-2-q2 and left it applied.

Stationary-layer separation and HUD anchoring dropped the 8 px/f pillar interior from 64.37 → 40.28 → 26.78 dB. It now reaches 46.03 dB. Checking endpoint ownership and rewarping from the visible frame raised the 16 px/f covered and revealed strips from 14.68 / 14.33 to 15.16 / 33.93 dB.

| Metric | Measured before → after |
|---|---|
| Scene b50 / b100 | 22.83 → 24.92 / 22.60 → 24.51 dB |
| Scene perf25 / b25 / low25 | 19.33 → 19.55 / 19.30 → 19.53 / 17.01 → 17.09 dB |
| b50 scene at 8 / 16 / 48 px/f | 28.68 → 30.24 / 25.74 → 28.33 / 19.35 → 21.40 dB |
| b50 HUD box / panel / crosshair / slight | 99.00 → 99.00 / 22.98 → 22.93 / 23.03 → 23.59 / 32.40 → 32.40 dB |
| CS2 b100 / b50 / b25 / perf25 / low25 | 37.24 / 37.13 / 36.65 / 36.75 / 35.01 dB at report precision. Largest full-precision dip was 0.0037 dB. |
| Worst b50 frame | 18.97 → 20.80 dB |
| GPU Balanced / Low median | 1.673 → 1.703 / 0.666 → 0.671 ms |

Workspace tests passed with the requested skip and the stalled live test run separately on GDI fallback. Both new regressions, strict Clippy, `fxc /WX /O3`, and the release build passed. Graphify refresh was blocked by the missing Python module.



