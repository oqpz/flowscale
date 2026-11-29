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
session id: 01a22369-c18a-7823-bbb3-565f8ed1ce04
--------
user
PATCH task (h31, Codex). Write ONLY D:\flowscale\flowscale-hub\patches\h31-hud-fringe.patch (unified diff vs 
D:\flowscale-ab\exp51 ??? that tree = main + your h30 patch with one change: the HUD-tap still test is now RELATIVE, 
`HudTapStill = 0.25f` times the tap's contrast, because Roblox buttons are ~93% opaque and shift 28,25,25 -> 36,33,33 
when the backdrop changes from floor to sky) and a <=40-line note 
D:\flowscale\flowscale-hub\research\h31-codex-hud-fringe.md. No other edits; no cargo/fxc/GPU programs.

Bug (do-no-harm HUD, pre-existing in main). Same F8 burst D:\flowscale-dumps\20261128-194202 (camera pitch, sky 
entering), pair 2->3, flow ~(+40,+90) px. The BOTTOM 4-8 px fringe of each translucent dark top-left button (rows 
48..69, x 20..335) is replaced by sky in the midpoint ("bitten" bottoms). Per-pixel probe at those pixels (luma 
0..255): endpoints prev 26 / curr 34 (button), prevTap 212, currTap 212, warped 212, output 212, staticMask 0, 
insideOutline 0, layerFront 0, mvPx ~(+20..+44, >=64). I.e. flow cells straddling the button edge carry the background 
vector, both taps land on flat sky and agree (diff ~0), so no existing pin fires: line ~932 rule needs diff > 
staticDiff + 0.04, StaticOutline/outline mask miss translucent edges (staticDiff ~0.03).
Metric: in rows 0..160, x 0..380 of each midpoint: px whose output luma is outside [min(prev,curr)-40, 
max(prev,curr)+40]. exp51 now: pair0 0, pair1 233, pair2 737 (all 737 are these fringe pixels).

Design + patch the cheapest discriminator that restores such fringe pixels to the in-place value (unwarped / 
hudTarget) without eroding the edges of genuinely moving objects over a still background (static camera, fast object: 
its edge pixels also have agreeing endpoints = background). Candidate evidence: (a) one of the 4 bilinear flow cells 
around the pixel has ~zero motion while the pixel's own endpoints agree (staticDiff small) and are far (> ~0.3) from 
the agreeing warp colour; (b) a 3x3 zero-motion patch error vs warp patch error at the pixel; (c) the zero-motion 
layer is screen-fixed structure: the pixel's endpoint colour continues into a neighbour that is identical in both 
frames. Note the same geometry is fg_orbit's avatar edge (screen-fixed avatar, moving world) ??? say whether this 
helps there. Named constants, cheap ([branch], <= 4 extra loads), fxc /WX /O3 clean.
Test: extend `fast_camera_pitch_does_not_copy_static_hud_icons` (crates/flowscale-gpu/src/lib.rs) or add one: make the 
icons translucent (icon = 0.93*24 + 0.07*backdrop) and assert icon fringe pixels (within 6 px inside the icon edge) 
stay within 12 luma of the in-place value. In the note: expected effect on fg_orbit (avatar), fg_quality (hud_panel, 
cs2), fg_menu (cursor), fg_spikes, and the static-camera fast-object edge case.


warning: `[features].multi_agent` is deprecated. It still controls the V1 fallback. `[agents].enabled = false` 
disables subagent tools even when the model selects a subagent version, unless `[features].multi_agent_v2` is enabled.
warning: `[features].multi_agent` is deprecated. It still controls the V1 fallback. `[agents].enabled = false` 
disables subagent tools even when the model selects a subagent version, unless `[features].multi_agent_v2` is enabled.
hook: SessionStart
hook: SessionStart
hook: SessionStart Failed
hook: SessionStart Failed
hook: UserPromptSubmit
hook: UserPromptSubmit Failed
codex
I’ll inspect exp51 and the existing HUD tests, then write only the h31 patch and a short note. I’ll use Graphify, 
systematic debugging, and Ponytail to keep the review focused.
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem D:/flowscale-ab -Name; Get-ChildItem 
.claude/skills -Name; Get-ChildItem graphify-out -Name; Get-ChildItem flowscale-hub/patches -Name | Select-Object 
-Last 12' in D:\flowscale
 succeeded in 415ms:
bench-exp40
exp43
exp44
exp45
exp46
exp47
exp48
exp49
exp50
exp51
fgbench-bench-exp43
fgbench-bench-exp44
fgbench-bench-exp45
fgbench-bench-exp46
fgbench-bench-exp47
fgbench-bench-exp49
fgbench-bench-exp50
fgbench-bench-flowscale
fgbench-bench-src-c18
fgbench-tree-exp43
fgbench-tree-exp44
fgbench-tree-exp45
fgbench-tree-exp46
fgbench-tree-exp47
fgbench-tree-exp49
fgbench-tree-exp50
fgbench-tree-flowscale
fgbench-tree-src-c18
gt
replay-194202
replay-194202-dbg
replay-194202-dbg2
replay-194202-h30
replay-194202-h30b
skip194
skip194-h30
skip194-h30b
skip194-main
src-c18
ab_c17.ps1
ab_run.ps1
bisect-results.txt
bisect.ps1
frame_interp.h30.hlsl
frame_interp.h30b.hlsl
orbit-first.txt
agent-browser
flowscale-abi-ipc
flowscale-engine-gpu
flowscale-ui-web
rust-review
systematic-debugging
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
s1-focused-2.log
s1-focused.log
s1-graphify.log
s1-live-final.log
s1-live.log
s1-local-driver.log
s1-local-r2-driver.log
s1-periodic-diagnostic.log
s1-release-test-build.log
s1-task.md
s1-workspace-final.log
s1-workspace.log

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 135; Get-Content D:/flowscale/.agents/skills/systematic-debugging/SKILL.md -TotalCount 125; Get-Content 
C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md -TotalCount 85' in D:\flowscale
 succeeded in 412ms:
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
# Write interpreter path for all subsequent steps (persists across invocations)
mkdir -p graphify-out
"$PYTHON" -c "import sys; open('graphify-out/.graphify_python', 'w', encoding='utf-8').write(sys.executable)"
# Save scan root so `graphify update` (no args) knows where to look next time.
# The scan path is passed through a quoted heredoc, never substituted into the
# command line itself: a bare `cd <path>` (or an unquoted heredoc, which
# still expands $()/backticks in its body) would let a malicious path execute
# as shell code the moment this line runs.
"$PYTHON" -c "import os, sys; out_path = os.path.abspath('graphify-out/.graphify_root'); 
os.chdir(sys.stdin.readline().rstrip('\n')); open(out_path, 'w', encoding='utf-8').write(os.getcwd())" 
<<'GRAPHIFY_ROOT_EOF'
INPUT_PATH
GRAPHIFY_ROOT_EOF
```

If the import succeeds, print nothing and move straight to Step 2.

**In every subsequent bash block, replace `python3` with `$(cat graphify-out/.graphify_python)` to use the correct 
interpreter.**

### Step 2 - Detect files

```bash
$(cat graphify-out/.graphify_python) -c "
import json
from graphify.detect import detect
from pathlib import Path
from graphify.paths import out_path
from graphify.watch import _read_build_excludes, _read_build_gitignore
INPUT_PATH = Path('graphify-out/.graphify_root').read_text(encoding=\"utf-8-sig\").strip()
result = detect(Path(INPUT_PATH), extra_excludes=_read_build_excludes(out_path()), 
gitignore=_read_build_gitignore(out_path()))
# Write the sidecar from Python, not a shell redirect, so the same block renders
# on PowerShell hosts without console-encoding drift (#2528).
Path('graphify-out/.graphify_detect.json').write_text(json.dumps(result, ensure_ascii=False), encoding=\"utf-8\")
print(f'Detected {result[\"total_files\"]} files')
"
```

---
name: systematic-debugging
description: Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes
---

# Systematic Debugging

## Overview

**Core principle:** ALWAYS find root cause before attempting fixes. Symptom fixes are failure.

**Violating the letter of this process is violating the spirit of debugging.**

## The Iron Law

```
NO FIXES WITHOUT ROOT CAUSE INVESTIGATION FIRST
```

If you haven't completed Phase 1, you cannot propose fixes.

## When to Use

Use for ANY technical issue:
- Test failures
- Bugs in production
- Unexpected behavior
- Performance problems
- Build failures
- Integration issues

**Use this ESPECIALLY when:**
- Under time pressure (emergencies make guessing tempting)
- "Just one quick fix" seems obvious
- You've already tried multiple fixes
- Previous fix didn't work
- You don't fully understand the issue

**Don't skip when:**
- Issue seems simple (simple bugs have root causes too)
- You're in a hurry (rushing guarantees rework)
- Manager wants it fixed NOW (systematic is faster than thrashing)

## The Four Phases

You MUST complete each phase before proceeding to the next.

### Phase 1: Root Cause Investigation

**BEFORE attempting ANY fix:**

1. **Read Error Messages Carefully**
   - Don't skip past errors or warnings
   - They often contain the exact solution
   - Read stack traces completely
   - Note line numbers, file paths, error codes

2. **Reproduce Consistently**
   - Can you trigger it reliably?
   - What are the exact steps?
   - Does it happen every time?
   - If not reproducible → gather more data, don't guess

3. **Check Recent Changes**
   - What changed that could cause this?
   - Git diff, recent commits
   - New dependencies, config changes
   - Environmental differences

4. **Gather Evidence in Multi-Component Systems**

   **WHEN system has multiple components (CI → build → signing, API → service → database):**

   **BEFORE proposing fixes, add diagnostic instrumentation:**
   ```
   For EACH component boundary:
     - Log what data enters component
     - Log what data exits component
     - Verify environment/config propagation
     - Check state at each layer

   Run once to gather evidence showing WHERE it breaks
   THEN analyze evidence to identify failing component
   THEN investigate that specific component
   ```

   **Example (multi-layer system):**
   ```bash
   # Layer 1: Workflow
   echo "=== Secrets available in workflow: ==="
   echo "IDENTITY: $([ -n "${IDENTITY:-}" ] && echo SET || echo UNSET)"

   # Layer 2: Build script
   echo "=== Env vars in build script: ==="
   printenv IDENTITY >/dev/null 2>&1 && echo "IDENTITY in environment" || echo "IDENTITY not in environment"

   # Layer 3: Signing script
   echo "=== Keychain state: ==="
   security list-keychains
   security find-identity -v

   # Layer 4: Actual signing
   codesign --sign "$IDENTITY" --verbose=4 "$APP"
   ```

   **This reveals:** Which layer fails (secrets → workflow ✓, workflow → build ✗)

5. **Trace Data Flow**

   **WHEN error is deep in call stack:**

   See `root-cause-tracing.md` in this directory for the complete backward tracing technique.

   **Quick version:**
   - Where does bad value originate?
   - What called this with bad value?
   - Keep tracing up until you find the source
   - Fix at source, not at symptom

### Phase 2: Pattern Analysis

**Find the pattern before fixing:**

1. **Find Working Examples**
   - Locate similar working code in same codebase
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

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -m graphify query 'frame_interp HUD pin flow grid 
bilinear sampling and fast_camera_pitch_does_not_copy_static_hud_icons GPU test' --budget 550" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content .claude/skills/flowscale-engine-gpu/SKILL.md 
-TotalCount 115; Get-ChildItem D:/flowscale-dumps/20261128-194202 -Name; rg --files flowscale-hub | rg 
'h30|h31|fg_orbit|fg_quality|fg_spikes|fg_menu'" in D:\flowscale
 exited 1 in 263ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 588ms:
---
name: flowscale-engine-gpu
description: Invariants for FlowScale capture, session engine, D3D11 GPU pipeline, HLSL shaders and overlay output. 
Use when editing crates/flowscale-core, flowscale-capture, flowscale-gpu, flowscale-overlay, flowscale-vulkan or any 
.hlsl file.
paths:
  - "crates/flowscale-core/**"
  - "crates/flowscale-capture/**"
  - "crates/flowscale-gpu/**"
  - "crates/flowscale-overlay/**"
  - "crates/flowscale-vulkan/**"
  - "**/*.hlsl"
---

# FlowScale engine / GPU invariants

1. **No capture locks across Present or pacing sleeps.** Release DXGI Desktop Duplication frames (`ReleaseFrame`) and 
WGC frame/surface borrows before `Present`, before any pacing `sleep`/wait, and on every early-return/error path.
2. **HLSL <-> Rust layout in one change.** Any change to a cbuffer field, register slot (`b#`/`t#`/`u#`/`s#`), or 
texture/UAV format updates the matching Rust `#[repr(C)]` struct, binding code and format constants in the same 
change. Respect 16-byte cbuffer packing; add/adjust size asserts.
3. **Read full diagnostics.** Decode every HRESULT (e.g. `DXGI_ERROR_ACCESS_LOST`, `DXGI_ERROR_WAIT_TIMEOUT`, 
`E_INVALIDARG`) and read complete rustc and `fxc` output before editing. Shaders must compile with `fxc /WX /O3`.
4. **Device-lost / access-lost are normal paths.** Recreate duplication/device state; never `unwrap()` on D3D/DXGI 
calls in the frame loop.
5. **Validate:** stop `flowscale.exe`, then `cargo check|clippy -D warnings|test -p <crate> --all-targets`. GPU 
quality/perf changes: compare against bench refs in `flowscale-hub/STATE.md` via `flowscale-hub/loop.ps1`.
dump1_0_1920x939.bgra
dump1_1_1920x939.bgra
dump1_2_1920x939.bgra
dump1_3_1920x939.bgra
flowscale-hub\brief_h31_codex_hud_fringe_patch.txt
flowscale-hub\brief_h30_codex_hud_ghost_patch.txt
flowscale-hub\research\h30-codex-hud-ghost.md
flowscale-hub\bench\raw0\fg_quality.log
flowscale-hub\bench\raw-20261122-123755\fg_quality.log
flowscale-hub\patches\h30-hud-ghost.patch
flowscale-hub\bench\raw-20261122-051051\fg_quality.log
flowscale-hub\bench\raw-20261122-065533\fg_quality.log
flowscale-hub\fgbench\20261128-023247\fg_spikes.log
flowscale-hub\fgbench\20261128-023247\fg_quality.log
flowscale-hub\fgbench\20261128-023247\fg_orbit.log
flowscale-hub\fgbench\20261128-023247\fg_menu.log
flowscale-hub\fgbench\20261128-020315\fg_spikes.log
flowscale-hub\fgbench\20261128-020315\fg_quality.log
flowscale-hub\fgbench\20261128-020315\fg_orbit.log
flowscale-hub\fgbench\20261128-020315\fg_menu.log
flowscale-hub\fgbench\20261128-012618\fg_quality.log
flowscale-hub\fgbench\20261128-012618\fg_menu.log
flowscale-hub\fgbench\20261128-004205\fg_spikes.log
flowscale-hub\fgbench\20261128-004205\fg_quality.log
flowscale-hub\fgbench\20261128-004205\fg_orbit.log
flowscale-hub\fgbench\20261128-004205\fg_menu.log
flowscale-hub\fgbench\20261127-232654\fg_spikes.log
flowscale-hub\fgbench\20261127-232654\fg_quality.log
flowscale-hub\fgbench\20261127-232654\fg_orbit.log
flowscale-hub\fgbench\20261127-232654\fg_menu.log
flowscale-hub\fgbench\20261127-231923\fg_spikes.log
flowscale-hub\fgbench\20261127-231923\fg_quality.log
flowscale-hub\fgbench\20261127-231923\fg_orbit.log
flowscale-hub\fgbench\20261127-231923\fg_menu.log
flowscale-hub\fgbench\20261127-225919\fg_spikes.log
flowscale-hub\fgbench\20261127-225919\fg_quality.log
flowscale-hub\fgbench\20261127-225919\fg_orbit.log
flowscale-hub\fgbench\20261127-225919\fg_menu.log
flowscale-hub\fgbench\20261127-221343\fg_spikes.log
flowscale-hub\fgbench\20261127-221343\fg_quality.log
flowscale-hub\fgbench\20261127-221343\fg_orbit.log
flowscale-hub\fgbench\20261127-221343\fg_menu.log
flowscale-hub\fgbench\20261127-215007\fg_quality.log
flowscale-hub\fgbench\20261127-215007\fg_menu.log
flowscale-hub\fgbench\20261127-213404\fg_spikes.log
flowscale-hub\fgbench\20261127-213404\fg_quality.log
flowscale-hub\fgbench\20261127-213404\fg_orbit.log
flowscale-hub\fgbench\20261127-213404\fg_menu.log
flowscale-hub\fgbench\20261127-212008\fg_quality.log
flowscale-hub\fgbench\20261127-212008\fg_menu.log
flowscale-hub\fgbench\20261127-210630\fg_quality.log
flowscale-hub\fgbench\20261127-210630\fg_orbit.log
flowscale-hub\fgbench\20261127-204045\fg_quality.log
flowscale-hub\fgbench\20261127-204045\fg_menu.log
flowscale-hub\fgbench\20261127-200951\fg_quality.log
flowscale-hub\fgbench\20261127-200951\fg_menu.log
flowscale-hub\fgbench\20261127-192117\fg_spikes.log
flowscale-hub\fgbench\20261127-192117\fg_quality.log
flowscale-hub\fgbench\20261127-192117\fg_orbit.log
flowscale-hub\fgbench\20261127-192117\fg_menu.log
flowscale-hub\fgbench\20261127-190720\fg_quality.log
flowscale-hub\fgbench\20261127-190720\fg_menu.log
flowscale-hub\fgbench\20261127-185334\fg_quality.log
flowscale-hub\fgbench\20261127-185334\fg_menu.log
flowscale-hub\fgbench\20261127-183912\fg_quality.log
flowscale-hub\fgbench\20261127-183912\fg_menu.log
flowscale-hub\fgbench\20261127-182518\fg_quality.log
flowscale-hub\fgbench\20261127-182518\fg_menu.log
flowscale-hub\fgbench\20261127-180905\fg_spikes.log
flowscale-hub\fgbench\20261127-180905\fg_quality.log
flowscale-hub\fgbench\20261127-180905\fg_orbit.log
flowscale-hub\fgbench\20261127-180905\fg_menu.log
flowscale-hub\fgbench\20261127-173230\fg_quality.log
flowscale-hub\fgbench\20261127-173230\fg_orbit.log
flowscale-hub\fgbench\20261127-173230\fg_menu.log
flowscale-hub\fgbench\20261127-171625\fg_quality.log
flowscale-hub\fgbench\20261127-171625\fg_menu.log
flowscale-hub\fgbench\20261127-170457\fg_quality.log
flowscale-hub\fgbench\20261127-170457\fg_menu.log
flowscale-hub\fgbench\20261127-165303\fg_quality.log
flowscale-hub\fgbench\20261127-165303\fg_menu.log
flowscale-hub\fgbench\20261127-163916\fg_menu.log
flowscale-hub\fgbench\20261127-095935\fg_spikes.log
flowscale-hub\fgbench\20261127-095935\fg_quality.log
flowscale-hub\fgbench\20261127-095935\fg_orbit.log
flowscale-hub\fgbench\20261127-095935\fg_menu.log
flowscale-hub\fgbench\20261127-093609\fg_spikes.log
flowscale-hub\fgbench\20261127-093609\fg_quality.log
flowscale-hub\fgbench\20261127-093609\fg_orbit.log
flowscale-hub\fgbench\20261127-093609\fg_menu.log
flowscale-hub\fgbench\20261127-092809\fg_menu.log
flowscale-hub\fgbench\20261127-092157\fg_menu.log
flowscale-hub\fgbench\20261127-091355\fg_spikes.log
flowscale-hub\fgbench\20261127-091355\fg_quality.log
flowscale-hub\fgbench\20261127-091355\fg_orbit.log
flowscale-hub\fgbench\20261127-091355\fg_menu.log
flowscale-hub\fgbench\20261127-085231\fg_spikes.log
flowscale-hub\fgbench\20261127-085231\fg_quality.log
flowscale-hub\fgbench\20261127-085231\fg_orbit.log
flowscale-hub\fgbench\20261127-085231\fg_menu.log
flowscale-hub\fgbench\20261127-080225\fg_quality.log
flowscale-hub\fgbench\20261127-080225\fg_orbit.log
flowscale-hub\fgbench\20261127-075418\fg_quality.log
flowscale-hub\fgbench\20261127-075418\fg_orbit.log
flowscale-hub\fgbench\20261127-074014\fg_orbit.log
flowscale-hub\fgbench\20261127-074009\fg_orbit.log
flowscale-hub\fgbench\20261126-232937\fg_orbit.log
flowscale-hub\fgbench\20261126-231442\fg_orbit.log
flowscale-hub\fgbench\20261126-230629\fg_orbit.log
flowscale-hub\fgbench\20261126-224935\fg_spikes.log
flowscale-hub\fgbench\20261126-224935\fg_quality.log
flowscale-hub\fgbench\20261126-224935\fg_orbit.log
flowscale-hub\fgbench\20261126-224935\fg_menu.log
flowscale-hub\fgbench\20261126-180604\fg_menu.log
flowscale-hub\fgbench\20261126-175738\fg_spikes.log
flowscale-hub\fgbench\20261126-175738\fg_quality.log
flowscale-hub\fgbench\20261126-175738\fg_orbit.log
flowscale-hub\fgbench\20261126-175738\fg_menu.log
flowscale-hub\fgbench\20261126-020649\fg_spikes.log
flowscale-hub\fgbench\20261126-020649\fg_quality.log
flowscale-hub\fgbench\20261126-020649\fg_orbit.log
flowscale-hub\fgbench\20261126-020649\fg_menu.log
flowscale-hub\fgbench\20261126-014037\fg_spikes.log
flowscale-hub\fgbench\20261126-014037\fg_quality.log
flowscale-hub\fgbench\20261126-014037\fg_orbit.log
flowscale-hub\fgbench\20261126-014037\fg_menu.log
flowscale-hub\fgbench\20261126-010727\fg_spikes.log
flowscale-hub\fgbench\20261126-005221\fg_spikes.log
flowscale-hub\fgbench\20261126-005221\fg_quality.log
flowscale-hub\fgbench\20261126-005221\fg_orbit.log
flowscale-hub\fgbench\20261126-005221\fg_menu.log
flowscale-hub\fgbench\20261126-003554\fg_spikes.log
flowscale-hub\fgbench\20261126-003554\fg_quality.log
flowscale-hub\fgbench\20261126-003554\fg_orbit.log
flowscale-hub\fgbench\20261126-003554\fg_menu.log
flowscale-hub\fgbench\20261126-002423\fg_spikes.log
flowscale-hub\fgbench\20261126-001059\fg_spikes.log
flowscale-hub\fgbench\20261126-001059\fg_orbit.log
flowscale-hub\fgbench\20261125-235744\fg_spikes.log
flowscale-hub\fgbench\20261125-235744\fg_orbit.log
flowscale-hub\fgbench\20261125-234157\fg_spikes.log
flowscale-hub\fgbench\20261125-234157\fg_quality.log
flowscale-hub\fgbench\20261125-234157\fg_orbit.log
flowscale-hub\fgbench\20261125-234157\fg_menu.log
flowscale-hub\fgbench\20261124-223010\fg_orbit.log
flowscale-hub\fgbench\20261124-222956\fg_spikes.log
flowscale-hub\fgbench\20261124-222956\fg_quality.log
flowscale-hub\fgbench\20261124-222956\fg_orbit.log
flowscale-hub\fgbench\20261124-222956\fg_menu.log
flowscale-hub\fgbench\20261124-193916\fg_spikes.log
flowscale-hub\fgbench\20261124-193916\fg_quality.log
flowscale-hub\fgbench\20261124-193916\fg_orbit.log
flowscale-hub\fgbench\20261124-193916\fg_menu.log
flowscale-hub\fgbench\20261124-191418\fg_spikes.log
flowscale-hub\fgbench\20261124-191418\fg_quality.log
flowscale-hub\fgbench\20261124-191418\fg_orbit.log
flowscale-hub\fgbench\20261124-191418\fg_menu.log
flowscale-hub\fgbench\20261124-191414\fg_spikes.log
flowscale-hub\fgbench\20261124-191414\fg_quality.log
flowscale-hub\fgbench\20261124-191414\fg_orbit.log
flowscale-hub\fgbench\20261124-191414\fg_menu.log
flowscale-hub\fgbench\20261124-190403\fg_spikes.log
flowscale-hub\fgbench\20261124-190403\fg_quality.log
flowscale-hub\fgbench\20261124-190403\fg_orbit.log
flowscale-hub\fgbench\20261124-190403\fg_menu.log
flowscale-hub\fgbench\20261124-185557\fg_menu.log
flowscale-hub\fgbench\20261124-184834\fg_menu.log
flowscale-hub\fgbench\20261124-184048\fg_menu.log
flowscale-hub\fgbench\20261124-183012\fg_spikes.log
flowscale-hub\fgbench\20261124-183012\fg_quality.log
flowscale-hub\fgbench\20261124-183012\fg_orbit.log
flowscale-hub\fgbench\20261124-183012\fg_menu.log
flowscale-hub\fgbench\20261124-181637\fg_spikes.log
flowscale-hub\fgbench\20261124-181637\fg_quality.log
flowscale-hub\fgbench\20261124-181637\fg_orbit.log
flowscale-hub\fgbench\20261124-181637\fg_menu.log
flowscale-hub\fgbench\20261124-180809\fg_spikes.log
flowscale-hub\fgbench\20261124-180809\fg_quality.log
flowscale-hub\fgbench\20261124-180809\fg_orbit.log
flowscale-hub\fgbench\20261124-180809\fg_menu.log
flowscale-hub\fgbench\20261124-175522\fg_spikes.log
flowscale-hub\fgbench\20261124-175522\fg_quality.log
flowscale-hub\fgbench\20261124-175522\fg_orbit.log
flowscale-hub\fgbench\20261124-175522\fg_menu.log
flowscale-hub\fgbench\20261124-175354\fg_spikes.log
flowscale-hub\fgbench\20261124-175354\fg_quality.log
flowscale-hub\fgbench\20261124-175354\fg_orbit.log
flowscale-hub\fgbench\20261124-175354\fg_menu.log
flowscale-hub\fgbench\20261124-173537\fg_orbit.log
flowscale-hub\fgbench\20261124-173537\fg_menu.log
flowscale-hub\fgbench\20261124-172549\fg_menu.log
flowscale-hub\fgbench\20261124-172544\fg_spikes.log
flowscale-hub\fgbench\20261124-172544\fg_quality.log
flowscale-hub\fgbench\20261124-172544\fg_orbit.log
flowscale-hub\fgbench\20261124-172544\fg_menu.log
flowscale-hub\fgbench\20261124-171218\fg_orbit.log
flowscale-hub\fgbench\20261124-165009\fg_orbit.log
flowscale-hub\fgbench\20261124-165009\fg_menu.log
flowscale-hub\fgbench\20261124-164053\fg_orbit.log
flowscale-hub\fgbench\20261124-164053\fg_menu.log
flowscale-hub\fgbench\20261124-163311\fg_orbit.log
flowscale-hub\fgbench\20261124-163311\fg_menu.log
flowscale-hub\fgbench\20261122-191913\fg_orbit.log
flowscale-hub\fgbench\20261124-161836\fg_menu.log
flowscale-hub\fgbench\20261122-190637\fg_spikes.log
flowscale-hub\fgbench\20261122-190637\fg_quality.log
flowscale-hub\fgbench\20261122-190637\fg_orbit.log
flowscale-hub\fgbench\20261122-181417\fg_spikes.log
flowscale-hub\fgbench\20261122-181417\fg_quality.log
flowscale-hub\fgbench\20261122-181417\fg_orbit.log
flowscale-hub\fgbench\20261122-180200\fg_spikes.log
flowscale-hub\fgbench\20261122-180200\fg_quality.log
flowscale-hub\fgbench\20261122-180200\fg_orbit.log
flowscale-hub\fgbench\20261124-160924\fg_menu.log
flowscale-hub\fgbench\20261122-170754\fg_spikes.log
flowscale-hub\fgbench\20261122-170754\fg_quality.log
flowscale-hub\fgbench\20261122-170754\fg_orbit.log
flowscale-hub\fgbench\20261124-155719\fg_spikes.log
flowscale-hub\fgbench\20261124-155719\fg_quality.log
flowscale-hub\fgbench\20261124-155719\fg_orbit.log
flowscale-hub\fgbench\20261124-155719\fg_menu.log
flowscale-hub\fgbench\20261122-170020\fg_spikes.log
flowscale-hub\fgbench\20261122-170020\fg_quality.log
flowscale-hub\fgbench\20261122-170020\fg_orbit.log
flowscale-hub\fgbench\20261124-154654\fg_spikes.log
flowscale-hub\fgbench\20261124-154654\fg_quality.log
flowscale-hub\fgbench\20261124-154654\fg_orbit.log
flowscale-hub\fgbench\20261124-154654\fg_menu.log
flowscale-hub\fgbench\20261122-165028\fg_spikes.log
flowscale-hub\fgbench\20261122-165028\fg_quality.log
flowscale-hub\fgbench\20261122-165028\fg_orbit.log
flowscale-hub\fgbench\20261124-153610\fg_spikes.log
flowscale-hub\fgbench\20261124-153610\fg_quality.log
flowscale-hub\fgbench\20261124-153610\fg_orbit.log
flowscale-hub\fgbench\20261124-153610\fg_menu.log
flowscale-hub\fgbench\20261122-164339\fg_orbit.log
flowscale-hub\fgbench\20261124-152745\fg_menu.log
flowscale-hub\fgbench\20261122-163808\fg_orbit.log
flowscale-hub\fgbench\20261122-163325\fg_spikes.log
flowscale-hub\fgbench\20261122-163325\fg_quality.log
flowscale-hub\fgbench\20261122-163325\fg_orbit.log
flowscale-hub\fgbench\20261123-224044\fg_spikes.log
flowscale-hub\fgbench\20261123-224044\fg_quality.log
flowscale-hub\fgbench\20261123-224044\fg_orbit.log
flowscale-hub\fgbench\20261123-224044\fg_menu.log
flowscale-hub\fgbench\20261122-162610\fg_spikes.log
flowscale-hub\fgbench\20261122-162610\fg_quality.log
flowscale-hub\fgbench\20261122-162610\fg_orbit.log
flowscale-hub\fgbench\20261123-214235\fg_spikes.log
flowscale-hub\fgbench\20261123-214235\fg_quality.log
flowscale-hub\fgbench\20261123-214235\fg_orbit.log
flowscale-hub\fgbench\20261123-214235\fg_menu.log
flowscale-hub\fgbench\20261122-161933\fg_spikes.log
flowscale-hub\fgbench\20261122-161933\fg_quality.log
flowscale-hub\fgbench\20261122-161933\fg_orbit.log
flowscale-hub\fgbench\20261123-183301\fg_menu.log
flowscale-hub\fgbench\20261122-155830\fg_spikes.log
flowscale-hub\fgbench\20261122-155830\fg_quality.log
flowscale-hub\fgbench\20261122-155830\fg_orbit.log
flowscale-hub\fgbench\20261123-162935\fg_spikes.log
flowscale-hub\fgbench\20261123-162935\fg_quality.log
flowscale-hub\fgbench\20261123-162935\fg_orbit.log
flowscale-hub\fgbench\20261122-155245\fg_spikes.log
flowscale-hub\fgbench\20261122-155245\fg_quality.log
flowscale-hub\fgbench\20261122-155245\fg_orbit.log
flowscale-hub\fgbench\20261123-162345\fg_orbit.log
flowscale-hub\fgbench\20261122-154443\fg_spikes.log
flowscale-hub\fgbench\20261122-154443\fg_quality.log
flowscale-hub\fgbench\20261122-154443\fg_orbit.log
flowscale-hub\fgbench\20261123-091959\fg_orbit.log
flowscale-hub\fgbench\20261122-154035\fg_spikes.log
flowscale-hub\fgbench\20261122-154035\fg_quality.log
flowscale-hub\fgbench\20261122-154035\fg_orbit.log
flowscale-hub\fgbench\20261123-091952\fg_orbit.log
flowscale-hub\fgbench\20261122-153657\fg_spikes.log
flowscale-hub\fgbench\20261122-153657\fg_quality.log
flowscale-hub\fgbench\20261122-153657\fg_orbit.log
flowscale-hub\fgbench\20261123-090123\fg_orbit.log
flowscale-hub\fgbench\20261123-090117\fg_orbit.log
flowscale-hub\fgbench\20261122-153307\fg_spikes.log
flowscale-hub\fgbench\20261122-153307\fg_quality.log
flowscale-hub\fgbench\20261122-153307\fg_orbit.log
flowscale-hub\fgbench\20261123-082932\fg_spikes.log
flowscale-hub\fgbench\20261123-082932\fg_quality.log
flowscale-hub\fgbench\20261123-082932\fg_orbit.log
flowscale-hub\fgbench\20261122-152923\fg_spikes.log
flowscale-hub\fgbench\20261122-152923\fg_orbit.log
flowscale-hub\fgbench\20261123-082338\fg_orbit.log
flowscale-hub\fgbench\20261122-152548\fg_orbit.log
flowscale-hub\fgbench\20261123-081416\fg_orbit.log
flowscale-hub\fgbench\20261122-151808\fg_spikes.log
flowscale-hub\fgbench\20261122-151808\fg_orbit.log
flowscale-hub\fgbench\20261122-150939\fg_spikes.log
flowscale-hub\fgbench\20261122-150939\fg_orbit.log
flowscale-hub\fgbench\20261123-080511\fg_orbit.log
flowscale-hub\fgbench\20261122-150414\fg_spikes.log
flowscale-hub\fgbench\20261122-150414\fg_orbit.log
flowscale-hub\fgbench\20261123-075134\fg_spikes.log
flowscale-hub\fgbench\20261123-075134\fg_quality.log
flowscale-hub\fgbench\20261123-075134\fg_orbit.log
flowscale-hub\fgbench\20261122-144917\fg_spikes.log
flowscale-hub\fgbench\20261122-144917\fg_orbit.log
flowscale-hub\fgbench\20261123-074446\fg_orbit.log
flowscale-hub\fgbench\20261122-144033\fg_orbit.log
flowscale-hub\fgbench\20261123-073558\fg_orbit.log
flowscale-hub\fgbench\20261122-143042\fg_spikes.log
flowscale-hub\fgbench\20261122-143042\fg_orbit.log
flowscale-hub\fgbench\20261123-073054\fg_orbit.log
flowscale-hub\fgbench\20261123-072121\fg_orbit.log
flowscale-hub\fgbench\20261123-071523\fg_orbit.log
flowscale-hub\fgbench\20261122-140347\fg_spikes.log
flowscale-hub\fgbench\20261122-140347\fg_quality.log
flowscale-hub\fgbench\20261122-140347\fg_orbit.log
flowscale-hub\fgbench\20261123-071519\fg_orbit.log
flowscale-hub\fgbench\20261122-140210\fg_spikes.log
flowscale-hub\fgbench\20261122-140210\fg_quality.log
flowscale-hub\fgbench\20261122-140210\fg_orbit.log
flowscale-hub\fgbench\20261123-070828\fg_orbit.log
flowscale-hub\fgbench\20261122-135501\fg_spikes.log
flowscale-hub\fgbench\20261122-135501\fg_quality.log
flowscale-hub\fgbench\20261122-135501\fg_orbit.log
flowscale-hub\fgbench\20261123-065332\fg_orbit.log
flowscale-hub\fgbench\20261122-235718\fg_spikes.log
flowscale-hub\fgbench\20261122-235718\fg_quality.log
flowscale-hub\fgbench\20261122-235718\fg_orbit.log
flowscale-hub\fgbench\20261122-200233\fg_spikes.log
flowscale-hub\fgbench\20261122-200233\fg_quality.log
flowscale-hub\fgbench\20261122-200233\fg_orbit.log
flowscale-hub\fgbench\20261122-195615\fg_spikes.log
flowscale-hub\fgbench\20261122-195615\fg_quality.log
flowscale-hub\fgbench\20261122-195615\fg_orbit.log
flowscale-hub\fgbench\20261122-235145\fg_orbit.log
flowscale-hub\fgbench\20261122-194013\fg_quality.log
flowscale-hub\fgbench\20261122-194013\fg_orbit.log
flowscale-hub\fgbench\20261122-233322\fg_spikes.log
flowscale-hub\fgbench\20261122-233322\fg_quality.log
flowscale-hub\fgbench\20261122-233322\fg_orbit.log
flowscale-hub\fgbench\20261122-193346\fg_spikes.log
flowscale-hub\fgbench\20261122-193346\fg_orbit.log
flowscale-hub\fgbench\20261122-192433\fg_orbit.log
flowscale-hub\bench\raw-20261122-042909\fg_quality.log
flowscale-hub\bench\raw-20261121-194103\fg_quality.log
flowscale-hub\bench\raw-20261121-210807\fg_quality.log
flowscale-hub\bench\raw-20261121-191738\fg_quality.log
flowscale-hub\bench\raw-20261121-193019\fg_quality.log
flowscale-hub\bench\raw-20261122-035156\fg_quality.log
flowscale-hub\bench\raw-20261122-025737\fg_quality.log
flowscale-hub\bench\raw-20261122-055756\fg_quality.log
flowscale-hub\bench\raw-20261121-204400\fg_quality.log
flowscale-hub\bench\raw-20261122-014916\fg_quality.log

codex
I’ll also use the FlowScale engine/GPU guide to check that the patch leaves shader bindings and layouts unchanged.
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Command graphify -All -ErrorAction SilentlyContinue | 
Select-Object -ExpandProperty Source; py -0p; Get-Content flowscale-hub/research/h30-codex-hud-ghost.md; Get-Content 
flowscale-hub/brief_h31_codex_hud_fringe_patch.txt' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'HudTap|staticMask|insideOutline|layerFront|staticDiff|Flo
wGrid|Bilinear|fast_camera_pitch_does_not_copy_static_hud_icons' 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl 
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs; Get-ChildItem D:/flowscale-ab/replay-194202-h30b -Name; 
Get-ChildItem D:/flowscale-ab/replay-194202-dbg2 -Name" in D:\flowscale
 succeeded in 425ms:
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs:2033:            ScalingType::Off | ScalingType::SharpBilinear 
=> &self.cs_bilinear_sharp,
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs:2721:            ScalingType::SharpBilinear,
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs:4294:    fn fast_camera_pitch_does_not_copy_static_hud_icons() {
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:432:    bool layerFront = false; // the pixel 
follows the moving layer: not static UI
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:567:        layerFront = bodyLock || (movingErr < 
0.04f && all(bestMv == moving) && dot(bestMv, bestMv) >= 1.0f);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:607:    [branch] if (UiThreshold > 0.0f && 
!layerFront && layer.x > 1.0f && layer.x < 1.25f)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:647:    float staticDiff = length(linearPrev.rgb 
- linearCurr.rgb);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:649:    float staticMask = 0.0f;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:651:    if (UiThreshold > 0.0f && staticDiff < 
uiGate)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:667:        float staticSteady = (staticDiff < 
0.004f) ? 1.0f : saturate(1.0f - staticDiff / max(contrast * 0.35f, 0.005f));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:671:        float opaqueMask = (1.0f - 
saturate(staticDiff / max(diffThresh, 1e-4f))) * staticSteady
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:678:            * (1.0f - smoothstep(transLo, 
transUpper, staticDiff))
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:679:            * smoothstep(0.01f, 0.06f, diff - 
staticDiff);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:681:        staticMask = max(opaqueMask, 
transHud);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:684:        if (projectedSize.x > 0 && staticDiff 
< 0.002f
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:686:            staticMask = 1.0f;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:696:    [branch] if (UiThreshold > 0.0f && mvLen2 
> 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:697:        && diff > staticDiff && staticDiff < 
0.3f)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:714:            * smoothstep(0.0f, 0.03f, diff - 
staticDiff)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:715:            * (1.0f - smoothstep(0.12f, 0.3f, 
staticDiff));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:716:        staticMask = max(staticMask, pinned);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:728:    float warpRelief = 0.75f * staticDiff * 
(1.0f - smoothstep(0.03f, 0.12f, chromaMismatch));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:747:        && staticDiff < diff * 0.8f && 
prevValid * currValid > 0.0f)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:763:    float insideOutline = 0.0f;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:765:    [branch] if (UiThreshold > 0.0f && 
!scrollActive && staticDiff > 0.02f
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:769:            insideOutline = StaticOutline(uv, 
invFrame, incoherentField, -mvPx * Alpha, mvPx * (1.0f - Alpha));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:813:    if (uncovered < 0.05f && prevValid * 
currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f && archWeight > 0.10f && dot(mvPx, mvPx) > 
0.25f)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:832:                * (1.0f - smoothstep(0.0f, 
0.25f, staticMask));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:887:    [branch] if (UiThreshold > 0.0f && 
!coherentWarp && !layerFront)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:899:            float centerStill = 1.0f - 
smoothstep(0.002f, 0.012f, staticDiff);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:927:        staticMask = max(staticMask, 
colorAnchor);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:932:    if (projectedSize.x > 0 && staticDiff < 
0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:933:        staticMask = max(staticMask, 1.0f - 
smoothstep(0.008f, 0.05f, staticDiff));
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:937:        float stable = 1.0f - 
smoothstep(0.16f, 0.50f, staticDiff);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:939:        staticMask = max(staticMask, 0.75f * 
stable * unreliable);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:945:        && staticDiff > 0.002f && 
length(baseWarped.rgb - unwarped.rgb) > 0.15f
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:948:        staticMask = 1.0f;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:949:    float4 resolved = lerp(warped, hudTarget, 
layerFront ? 0.0f : staticMask);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:952:        && !(layer.x >= 1.85f && staticDiff < 
0.002f))
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:986:            if (movement <= 0.10f || 
(staticDiff <= 0.08f && StructureError(uv, uv, invFrame).y >= 0.06f)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:1007:            && bestError == 0.11f && 
staticDiff > 0.12f
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:1038:    OutputFrame[tid.xy] = lerp(resolved, 
unwarped, layerFront ? 0.0f : insideOutline);
dump1_0_flow_480x234.f32le
dump1_0_mid_1920x939.bgra
dump1_1_flow_480x234.f32le
dump1_1_mid_1920x939.bgra
dump1_2_flow_480x234.f32le
dump1_2_mid_1920x939.bgra
dump1_0_flow_480x234.f32le
dump1_0_mid_1920x939.bgra
dump1_1_flow_480x234.f32le
dump1_1_mid_1920x939.bgra
dump1_2_flow_480x234.f32le
dump1_2_mid_1920x939.bgra

 succeeded in 464ms:
C:\Users\garvana\.local\bin\graphify.cmd
 -V:3.14 *        C:\Python314\python.exe
 -V:3.12          C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe
# h30: HUD warp-tap veto

- Real F8 replay, 1920x939, radius 5: supplied main counts are 0 / 4,302 / 786.
  CPU readback of the existing files with fractional Rec.709 luma gave 0 / 4,300 / 786.
  Pair 1 has 3,914 outliers in rows 0–20; an off-screen Prev tap leaves Curr carrying the HUD.
  Pair 2 can mix a stationary Prev tap with a valid Curr tap; the soft blend is not a veto.
- On UI-enabled, non-scroll-owned pixels with motion >=12 px, check only valid taps.
  A tap must match its opposite-frame sample at that screen coordinate within 0.004 RGB
  and differ by >0.22 RGB from both unwarped endpoints and the other tap, if valid.
  Use the clear tap when available; otherwise crossfade in place. The hard result skips
  soft layer separation and endpoint repair; destination HUD pinning and verified
  moving-foreground recovery stay in place. No coherentWarp dependency or ABI change.
- The 960x540 GPU fixture checks both source geometries in estimated flow, all icon pixels
  against their fixed value, and <1% of the supplied combined main count (at most 50
  outliers). This is an absolute budget from the real replay, not a measured synthetic
  baseline. Background values span <40 luma so motion of the texture alone isn't an outlier.
- Expected benchmark effects (not measured):
  - fg_quality: hud_panel's translucent blend and static pins remain; exact, high-contrast
    fixed taps can stop bleeding into adjacent scenery. CS2 slight-motion text is below
    the motion gate; fast opaque text can benefit, but blended edges may not qualify.
  - fg_orbit: agreeing sky/floor taps pass unchanged; disocclusions with a coincidentally
    stationary, strongly mismatched tap remain a regression risk.
  - fg_menu: verified scrolling layers and in-place hover handling stay on their paths.
    Moving cursor taps usually change at the source and coherent matching taps pass.
  - fg_spikes: large motion alone is insufficient; check one-sided frame edges and
    fast disocclusions specifically for excess in-place crossfade.
- Equal destination pixels do not veto an object crossing them: the comparison is at
  the source, not the destination, and independently verified moving foreground can still
  win. A repeated or quantized source color can still look fixed; requiring contrast
  against both endpoints and any valid peer makes this narrower, not impossible.
- No cargo, fxc, replay rerun, or GPU execution. Compile cleanliness and the fixture's
  pre/post counts still need verification.
PATCH task (h31, Codex). Write ONLY D:\flowscale\flowscale-hub\patches\h31-hud-fringe.patch (unified diff vs 
D:\flowscale-ab\exp51 — that tree = main + your h30 patch with one change: the HUD-tap still test is now RELATIVE, 
`HudTapStill = 0.25f` times the tap's contrast, because Roblox buttons are ~93% opaque and shift 28,25,25 -> 36,33,33 
when the backdrop changes from floor to sky) and a <=40-line note 
D:\flowscale\flowscale-hub\research\h31-codex-hud-fringe.md. No other edits; no cargo/fxc/GPU programs.

Bug (do-no-harm HUD, pre-existing in main). Same F8 burst D:\flowscale-dumps\20261128-194202 (camera pitch, sky 
entering), pair 2->3, flow ~(+40,+90) px. The BOTTOM 4-8 px fringe of each translucent dark top-left button (rows 
48..69, x 20..335) is replaced by sky in the midpoint ("bitten" bottoms). Per-pixel probe at those pixels (luma 
0..255): endpoints prev 26 / curr 34 (button), prevTap 212, currTap 212, warped 212, output 212, staticMask 0, 
insideOutline 0, layerFront 0, mvPx ~(+20..+44, >=64). I.e. flow cells straddling the button edge carry the background 
vector, both taps land on flat sky and agree (diff ~0), so no existing pin fires: line ~932 rule needs diff > 
staticDiff + 0.04, StaticOutline/outline mask miss translucent edges (staticDiff ~0.03).
Metric: in rows 0..160, x 0..380 of each midpoint: px whose output luma is outside [min(prev,curr)-40, 
max(prev,curr)+40]. exp51 now: pair0 0, pair1 233, pair2 737 (all 737 are these fringe pixels).

Design + patch the cheapest discriminator that restores such fringe pixels to the in-place value (unwarped / 
hudTarget) without eroding the edges of genuinely moving objects over a still background (static camera, fast object: 
its edge pixels also have agreeing endpoints = background). Candidate evidence: (a) one of the 4 bilinear flow cells 
around the pixel has ~zero motion while the pixel's own endpoints agree (staticDiff small) and are far (> ~0.3) from 
the agreeing warp colour; (b) a 3x3 zero-motion patch error vs warp patch error at the pixel; (c) the zero-motion 
layer is screen-fixed structure: the pixel's endpoint colour continues into a neighbour that is identical in both 
frames. Note the same geometry is fg_orbit's avatar edge (screen-fixed avatar, moving world) — say whether this helps 
there. Named constants, cheap ([branch], <= 4 extra loads), fxc /WX /O3 clean.
Test: extend `fast_camera_pitch_does_not_copy_static_hud_icons` (crates/flowscale-gpu/src/lib.rs) or add one: make the 
icons translucent (icon = 0.93*24 + 0.07*backdrop) and assert icon fringe pixels (within 6 px inside the icon edge) 
stay within 12 luma of the in-place value. In the note: expected effect on fg_orbit (avatar), fg_quality (hud_panel, 
cs2), fg_menu (cursor), fg_spikes, and the static-camera fast-object edge case.

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs'; 
"'$s=Get-Content $p; $s[4282..4465]; rg -n '"'frame_interp.hlsl|fast_object' 
D:/flowscale-ab/exp51/crates/flowscale-gpu -g '*.rs'; Get-ChildItem D:/flowscale-ab/exp51 -Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "graphify query 'frame_interp HUD pin and bilinear flow sampling 
GPU tests' --budget 550" in D:\flowscale
 exited 1 in 346ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 563ms:
                }
            }
            ctx.context.Unmap(&staging, 0);
        }
        let band_psnr = 10.0 * (255.0f64.powi(2) / (band_se / band_n as f64).max(1e-6)).log10();
        eprintln!("hover toggle band vs in-place crossfade {band_psnr:.2} dB");
        // Before: 19.3 dB (scrambled backdrop and torn 2 px row borders); now 35.4 dB.
        assert!(band_psnr >= 33.0, "toggled rows were warped (scrambled): {band_psnr:.2} dB vs in-place crossfade");
    }

    #[test]
    fn fast_camera_pitch_does_not_copy_static_hud_icons() {
        let ctx = D3d11Context::new(0).expect("hardware GPU required");
        const W: u32 = 960;
        const H: u32 = 540;
        const ICON: u32 = 24;
        const MAIN_GHOST_PX: usize = 4_302 + 786; // Reported main F8 replay, pairs 1 and 2.
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, W, H, 100).unwrap();
        let is_icon = |x: i32, y: i32| {
            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= 12 * 12)
        };
        let frame = |shift: i32| -> Vec<u32> {
            (0..W * H)
                .map(|i| {
                    let (x, y) = ((i % W) as i32, (i / W) as i32);
                    let world_y = y - shift;
                    let mut hash = (x as u32 / 8).wrapping_mul(374_761_393)
                        ^ (world_y.div_euclid(8) as u32).wrapping_mul(668_265_263);
                    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
                    let noise = (hash ^ (hash >> 16)) & 255;
                    // The sky/floor edge moves from y=14 to y=74 across the icon row.
                    // Background span is <40 luma so ordinary texture motion cannot count as a ghost.
                    let gray = if is_icon(x, y) {
                        ICON
                    } else if world_y < 14 {
                        173 + noise % 12
                    } else {
                        186 + noise % 27
                    };
                    0xff00_0000 | (gray * 0x0001_0101)
                })
                .collect()
        };
        let upload = |pixels: &[u32]| {
            let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
            unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), W * 4, 0) };
            srv
        };

        let (prev_pixels, curr_pixels) = (frame(0), frame(60));
        let (prev, curr) = (upload(&prev_pixels), upload(&curr_pixels));
        pipeline.dispatch_motion_est(&ctx, &prev, &curr, W, H, 5).unwrap();
        let (interp, _, uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, W, H, 0.5, 0.5).unwrap();
        let midpoint: Vec<[u8; 4]> = super::stage2_tests::read(&ctx, &interp);
        let flow: Vec<[f32; 2]> = super::stage2_tests::read(&ctx, &pipeline.motion_tex);

        let (mut ghost_px, mut unpinned_px) = (0usize, 0usize);
        let (mut one_sided, mut two_sided) = (false, false);
        for y in 0..100u32 {
            for x in 0..216u32 {
                let i = (y * W + x) as usize;
                let (p, q) = (i32::from(prev_pixels[i] as u8), i32::from(curr_pixels[i] as u8));
                let mid = i32::from(midpoint[i][0]); // Grayscale BGRA: B is luma.
                ghost_px += usize::from(mid < p.min(q) - 40 || mid > p.max(q) + 40);
                let [dx, dy] = flow[(y / 4 * pipeline.flow_width + x / 4) as usize];
                let (x, y) = (x as i32, y as i32);
                if is_icon(x, y) {
                    unpinned_px += usize::from(mid.abs_diff(ICON as i32) > 1);
                } else if (48.0..=72.0).contains(&dy) {
                    // Check that the estimator actually generated motion that can hit the icons.
                    let (sx, sy) = ((dx * 0.5).round() as i32, (dy * 0.5).round() as i32);
                    one_sided |= y < sy && is_icon(x + sx, y + sy);
                    two_sided |= y >= sy && is_icon(x - sx, y - sy);
                }
            }
        }
        assert!(one_sided && two_sided, "fixture missed a warp path: one-sided={one_sided}, two-sided={two_sided}");
        assert!(ghost_px * 100 < MAIN_GHOST_PX, "HUD band has {ghost_px} ghost pixels");
        assert_eq!(unpinned_px, 0, "HUD pixels moved or changed colour");
    }

    #[test]
    fn hover_highlight_row_jump_on_near_flat_menu_is_still_not_scroll() {
        let Ok(ctx) = D3d11Context::new(0) else {
            return;
        };
        const W: u32 = 512;
        const H: u32 = 384;
        const ROW: u32 = 24;
        const TOP: u32 = 4 * ROW;
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, W, H, 100).unwrap();
        let frame = |hot: u32| -> Vec<u32> {
            (0..W * H)
                .map(|i| {
                    let (x, y) = (i % W, i / W);
                    let mut luma = 96 + ((x ^ (y * 3)) & 3);
                    if (TOP..TOP + 6 * ROW).contains(&y) && (40..472).contains(&x) {
                        let (row, ry) = ((y - TOP) / ROW, (y - TOP) % ROW);
                        let tint = if row == hot { 60 } else { 20 };
                        luma = (35 * luma + 65 * tint + 50) / 100;
                        // Static glyphs have a different start and span in each row.
                        let left = 64 + 11 * row;
                        if (left..396 - 17 * row).contains(&x) && (6..18).contains(&ry) {
                            let (gx, gy) = ((x - left) % 14, ry - 6);
                            if gx < 8 && (gx < 2 || matches!(gy, 0 | 1 | 5 | 6) || (gx >= 6 && gy >= 6)) {
                                luma = 225;
                            }
                        }
                    }
                    0xff00_0000 | (luma * 0x0001_0101)
                })
                .collect()
        };
        let upload = |pixels: &[u32]| {
            let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
            unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), W * 4, 0) };
            srv
        };
        let (prev_pixels, curr_pixels) = (frame(2), frame(3));
        let (older, prev, curr) = (upload(&prev_pixels), upload(&prev_pixels), upload(&curr_pixels));
        pipeline.dispatch_motion_est(&ctx, &older, &prev, W, H, 8).unwrap();
        pipeline.dispatch_motion_est(&ctx, &prev, &curr, W, H, 8).unwrap();

        let model: ID3D11Texture2D =
            unsafe { pipeline.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
        let layers: Vec<[f32; 4]> = super::stage2_tests::read(&ctx, &model);
        let layer = layers[1];
        // Before C22b: layer.x ~1.48 (flat unchanged strata ignored) and a +24 px scroll fit.
        assert!(layer[0] > 1.0 && layer[0] < 1.25, "expected a mostly still menu: {layer:?}");
        assert_eq!(layer[3], 0.0, "hover tint was classified as scroll: {layer:?}");

        let (interp, _, uav) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, W, H, 0.5, 0.5).unwrap();
        let midpoint: Vec<[u8; 4]> = super::stage2_tests::read(&ctx, &interp);
        let (mut se, mut count) = (0.0, 0);
        for y in TOP + 2 * ROW..TOP + 4 * ROW {
            for x in 40..472 {
                let i = (y * W + x) as usize;
                let fade = (f64::from(prev_pixels[i] as u8) + f64::from(curr_pixels[i] as u8)) / 2.0;
                se += (f64::from(midpoint[i][0]) - fade).powi(2);
                count += 1;
            }
        }
        let psnr = 10.0 * (255.0f64.powi(2) / (se / f64::from(count)).max(1e-6)).log10();
        eprintln!("near-flat hover band vs in-place crossfade {psnr:.2} dB");
        // Before C22b 14.9 dB (scroll fit, ghost glyphs, the bar half-slid in the flat gaps).
        assert!(psnr >= 33.0, "toggled band vs in-place crossfade: {psnr:.2} dB");
    }

    #[test]
    #[ignore = "known issue: a flat interior gets zero vectors (aperture), 21.1 dB vs crossfade 18.8; see STATE C22"]
    fn flat_icon_moving_on_still_screen_keeps_its_motion() {
        use windows::Win32::Graphics::Direct3D11::{
            D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_USAGE_STAGING,
        };

        let Ok(ctx) = D3d11Context::new(0) else {
            return;
        };
        const W: u32 = 1024;
        const H: u32 = 576;
        const STEP: u32 = 12;
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, W, H, 100).unwrap();
        let hash = |x: u32, y: u32| -> f32 {
            let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
            h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
            ((h ^ (h >> 16)) & 0xFF) as f32 / 255.0
        };
        // Still textured screen (a paused game); a flat 24 px icon slides right.
        let backdrop = |x: u32, y: u32| 50.0 + 110.0 * hash(x / 32, y / 32 + 1000) + 40.0 * hash(x, y);
        let frame = |icon_x: u32| -> Vec<u8> {
            (0..W * H)
                .map(|i| {
                    let (x, y) = (i % W, i / W);
                    let v = if (icon_x..icon_x + 24).contains(&x) && (300..324).contains(&y) { 230.0 } else { 
backdrop(x, y) };
                    v.round() as u8
                })
                .collect()
        };
        let upload = |luma: &[u8]| {
            let px: Vec<u32> = luma.iter().map(|&v| 0xff00_0000 | (u32::from(v) * 0x0001_0101)).collect();
            let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
            unsafe { ctx.context.UpdateSubresource(&tex, 0, None, px.as_ptr().cast(), W * 4, 0) };
D:/flowscale-ab/exp51/crates/flowscale-gpu\build.rs:23:    "frame_interp.hlsl",
.agents
.codex
apps
assets
crates
dist
docs
fg-ab-quality-bench
target
.gitignore
AGENTS.md
Cargo.lock
Cargo.toml
CLAUDE.md
CONTRIBUTING.md
dxgi_bench_rows.txt
LICENSE
README.md
skills-lock.json

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; rg -n 
'Load\\(|projectedSize|mvLen2|hudTarget|hardHud|TapStill|FlowTex|flow00|flow11' "'$p; $s=Get-Content $p; $s[301..431]; 
$s[905..962]; $s[1018..1039]' in D:\flowscale
 succeeded in 446ms:
27:    float4 p = PrevFrame.Load(int3(tid.xy, 0));
28:    float4 c = CurrFrame.Load(int3(tid.xy, 0));
62:    return length(MotionVectors.Load(int3(cell,0)) - candidate);
225:    float2 motion = MotionVectors.Load(int3(cell, 0));
230:    float residual = length(p - q) + 0.10f * (1.0f - OcclusionMask.Load(int3(cell, 0)));
243:            float2 difference = motion - MotionVectors.Load(int3(dest, 0));
268:        OutputFrame[tid.xy] = Alpha <= 0.0f ? PrevFrame.Load(int3(tid.xy, 0)) : CurrFrame.Load(int3(tid.xy, 0));
285:    float2 mvNearest = MotionVectors.Load(int3(nearestFlow, 0));
286:    float occNearest = saturate(OcclusionMask.Load(int3(nearestFlow, 0)));
288:    float2 mv00 = MotionVectors.Load(int3(p00, 0));
289:    float2 mv10 = MotionVectors.Load(int3(p10, 0));
290:    float2 mv01 = MotionVectors.Load(int3(p01, 0));
291:    float2 mv11 = MotionVectors.Load(int3(p11, 0));
293:    float occ00 = saturate(OcclusionMask.Load(int3(p00, 0)));
294:    float occ10 = saturate(OcclusionMask.Load(int3(p10, 0)));
295:    float occ01 = saturate(OcclusionMask.Load(int3(p01, 0)));
296:    float occ11 = saturate(OcclusionMask.Load(int3(p11, 0)));
324:    float2 mvAdv = MotionVectors.Load(int3(advFlow, 0));
346:            occConf = max(occConf, saturate(OcclusionMask.Load(int3(advFlow, 0))));
357:            float2 candidate = MotionVectors.Load(int3(nc,0));
371:                occConf = saturate(OcclusionMask.Load(int3(nc,0)));
378:    uint2 projectedSize;
379:    ProjectedFlow.GetDimensions(projectedSize.x, projectedSize.y);
381:    [branch] if (projectedSize.x > 0 && diff > 0.025f && (diff > 0.12f || supportError > 2.0f
391:            uint packed = ProjectedFlow.Load(int3(cell, 0));
394:            float2 candidate = MotionVectors.Load(int3(at, 0));
419:                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
425:    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
426:    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));
433:    float4 layer = GlobalModel.Load(int3(1, 0, 0));
455:                float2 cv = MotionVectors.Load(int3(clamp(cell, int2(0, 0), maxFlow), 0));
496:            cells[k] = all(cell >= 0) && all(cell <= maxFlow) ? MotionVectors.Load(int3(cell, 0))
627:            bool flatTintFrame = GlobalModel.Load(int3(4, 0, 0)).w > 0.5f;
684:        if (projectedSize.x > 0 && staticDiff < 0.002f
692:    float mvLen2 = dot(mvPx, mvPx);
694:    bool coherentWarp = diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f
696:    [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
707:                float3 a = PrevFrame.Load(int3(q, 0)).rgb;
708:                float3 b = CurrFrame.Load(int3(q, 0)).rgb;
737:    float4 hudTarget = unwarped;
768:        [branch] if (UseOutlineMask == 0u || OutlineMask.Load(int3(int2(tid.xy / 16u), 0)) != 0u)
779:        float2 sourceMotion = MotionVectors.Load(int3(cell, 0));
838:    [branch] if (projectedSize.x > 0 && diff > 0.08f && mvLen2 >= 144.0f && prevValid * currValid > 0.0f)
842:        float2 prevMotion = MotionVectors.Load(int3(prevCell, 0));
844:        uint packed = ProjectedFlow.Load(int3(currCell + int2(0, flowSize.y), 0));
847:            currMotion = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
872:            else if (prevLen2 >= 100.0f && prevLen2 < mvLen2 && along > 0.0f && along * along > 0.9f * prevLen2 * 
mvLen2)
891:        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
932:    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
935:    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))
949:    float4 resolved = lerp(warped, hudTarget, layerFront ? 0.0f : staticMask);
951:    [branch] if (projectedSize.y == 3u * flowSize.y && !scrollActive
954:        uint projectedForeground = ProjectedFlow.Load(int3(nearestFlow + int2(0, 2u * flowSize.y), 0));
956:            || (max(mvLen2, dot(mvNearest, mvNearest)) >= 576.0f
968:                uint packed = i == 2u ? projectedForeground : ProjectedFlow.Load(int3(cell, 0));
971:                foreground = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
1024:                    uint packed = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
1027:                    float2 travel = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));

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

    // Two-layer pixels: thin foreground (scrolling menu text, arrows) over a still background shares a
    // flow cell with the majority layer, and the blend fallback doubles it. The frame-wide translation
    // fitted on changed pixels (global_motion.hlsl scroll model) is the moving layer's exact vector.
    int layerTap = -1;       // one-sided still pixel: 0 Prev, 1 Curr
    bool layerFront = false; // the pixel follows the moving layer: not static UI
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
    // A brief loss of dense-flow support should not pull a screen-fixed overlay to an endpoint.
    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))
    {
        float stable = 1.0f - smoothstep(0.16f, 0.50f, staticDiff);
        float unreliable = max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff);
        staticMask = max(staticMask, 0.75f * stable * unreliable);
    }
    // A bright fixed HUD border can be sampled by both agreeing warp taps and carried into a translucent
    // interior; the chroma-gated layer separation rejects white/grey. Pin pixels whose warped colour is
    // near-white, differs from the unwarped pixel, and whose warp endpoints are unchanged across frames.
    if (UiThreshold > 0.0f && diff < 0.012f && min(baseWarped.r, min(baseWarped.g, baseWarped.b)) > 0.9f
        && staticDiff > 0.002f && length(baseWarped.rgb - unwarped.rgb) > 0.15f
        && length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < 0.002f
        && length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < 0.002f)
        staticMask = 1.0f;
    float4 resolved = lerp(warped, hudTarget, layerFront ? 0.0f : staticMask);
    // The local background can agree in both frames even when a different layer passes over it at the midpoint.
    [branch] if (projectedSize.y == 3u * flowSize.y && !scrollActive
        && !(layer.x >= 1.85f && staticDiff < 0.002f))
    {
        uint projectedForeground = ProjectedFlow.Load(int3(nearestFlow + int2(0, 2u * flowSize.y), 0));
        bool fastForeground = projectedForeground != 0xffffffffu
            || (max(mvLen2, dot(mvNearest, mvNearest)) >= 576.0f
                && (diff > 0.03f || supportError > 2.0f || length(resolved.rgb - baseWarped.rgb) > 0.035f));
        float bestError = 0.11f;
        [loop] for (uint i = 0u; fastForeground && i < 8u; ++i)
        {
            float2 foreground = i == 0u ? mvPx : mvNearest;
            if (i >= 2u)
            {
                bool arrived = false;
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                [loop] for (uint i = 0u; arrivalStroke && !arrived && i < 5u; ++i)
                {
                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
                    uint packed = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
                    if (packed == 0xffffffffu)
                        continue;
                    float2 travel = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
                    if (dot(travel, travel) >= 576.0f)
                        arrived = MovingEndpointMatches(uv - travel * invFrame, uv, invFrame);
                }
                if (arrived && !departed && phase > 0.12f)
                    resolved = linearPrev;
                else if (departed && !arrived && phase < 0.88f)
                    resolved = linearCurr;
            }
        }
    }
    OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);
}

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem D:/flowscale-ab/replay-194202-h30b | Format-Table 
Name,Length; Get-Content C:/Users/garvana/.local/bin/graphify.cmd; rg -n 'fg_orbit|fg_quality|fg_menu|fg_spikes' 
flowscale-hub/STATE.md -m 12" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; "'$s=Get-Content $p; $s[256..301]; 
$s[430..448]; $s[640..695]; $s[733..774]; $s[798..841]; rg -n '"'HudTap|tapStill|GlobalModel' "'$p; rg -n 
'"'Model\\[|still|coverage' D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/global_motion.hlsl" in D:\flowscale
 succeeded in 478ms:

Name                        Length
----                        ------
dump1_0_flow_480x234.f32le  898560
dump1_0_mid_1920x939.bgra  7211520
dump1_1_flow_480x234.f32le  898560
dump1_1_mid_1920x939.bgra  7211520
dump1_2_flow_480x234.f32le  898560
dump1_2_mid_1920x939.bgra  7211520

@echo off
"C:\Python314\python.exe" -m graphify %*
4:- **Verify & Bench:** `flowscale-hub/verify.ps1`; full gate `flowscale-hub/loop.ps1` (`-Baseline` / `-Quick`) vs 
`bench/baseline.json`; `fg_quality.exe`, `fg_session_sim --attach simflick`, `flowscale.exe --bench`.
10:- **C22b 2026-11-28 (in main; bench `20261128-020315` vs C22 `20261127-231923`):** (1) Stillness share + scroll 
gate (Gemini h25 design, Codex h27 patch, `global_motion.hlsl`): flat unchanged strata count as still weighted by 
pStill^2 of the textured evidence; a scroll fit needs displaced texture (2-of-4 +-4 px taps) and a textured-only cost 
win (texCost/texStill in Votes texel 8 bits 7-14 / texel 10). (2) Ghost glyphs: C22 `bringsObject` also requires the 
object to have left its source. (3) Slide vs toggle (Gemini h28): `global_motion` flags a pure-tint frame in Model 
texel 4 .w (no scroll, 1.5-25% changed, < 16 displaced-texture samples and < 15% of the change); on it, a flat pixel 
whose coherent warp only moves flat colour or lands on unmoved structure takes the in-place crossfade. fg_menu hover 
body +0.55..+0.82 (b100 31.50 -> 32.05), vgrad +2.4..+3.5 (b100 37.0 -> 39.6); orbit/quality/spikes/ship/real 
unchanged; REFREG only menu_wheel.b100.cursor -0.11 and menu.b100.cursor_clean -0.11 (89 dB). Tests 
`hover_highlight_row_jump_on_near_flat_menu_is_still_not_scroll` (near-flat band 14.9 -> 41.2 dB, layer.x/scroll 
asserted). (4) Codex h24: FPS/cursor overlay reuses the swapchain-cached back-buffer UAV (needed a compile fix by 
Claude). **Open:** flat object moving on a still screen is crossfaded (aperture: flat interior cells tie at zero; 
Codex h26 design: radius-8 flat-patch SAD25 rescue before the coherence medoid return — implemented as h29, 
**rejected** (icon 21.1 -> 20.4, avatar -0.21..+0.38): the +12 px seed likely never reaches the tied interior cells at 
the 8 px guide; test `flat_icon_moving_on_still_screen_keeps_its_motion` #[ignore], 21.1 vs crossfade 18.8); pacing 
pacing sim PASS on C22b 2026-11-28 (Dxgi + Wgc, all 9 phases ok; steady 120.0, hitches 110.4/111.0, swing min 
107.2/107.0; must run with the desktop idle, fake game needs foreground).
11:- **C22 2026-11-27 (in main; Claude + Codex gpt-6.2-sol medium + Gemini neon-4-high, log `usage_log.md` h11-h19):** 
(1) Menu hover-switch tearing (Gemini clip 153004): the toggled highlight rows over flat/noisy backdrop tiles had no 
shape for the C18 tint path (`still.y > 0.025` failed) and chance colour matches kept garbage warps (scrambled band, 
speckles, torn 2 px bar borders). Fix (`frame_interp.hlsl` tint block): C18 rule kept verbatim for shaped pixels; new 
`flatToggle` for weak-shape pixels via `InPlaceStructureError` (worst tap dropped from shape error and from both 
frames' shape: tolerates the toggled border) when tint < 0.45 (pointer bodies keep the warp), the warp is doubtful 
(diff/support/grid/shape) and does not bring a distinct object (diff < 0.025 and warped colour > 0.5 from in-place). 
fg_menu hover b100 body 29.48 -> 31.50, vgrad 34.4 -> 37.0, cursor 15.53 -> 15.69, ghost 11.1 -> 10.1%; 0 REFREG vs 
C21 `20261127-095935`; vs ref `20261124-222956` only the C21 8 (contrast + C19 avatar/halo). Test 
`hover_highlight_row_jump_on_still_menu_crossfades_in_place` (19.3 -> 35.4 dB). Dead ends: in-place default for all 
tint-consistent pixels (cursor -1.2), trimmed rule for shaped pixels (cursor -2.7), coherence-gated object guard 
(cursor edge lost). Open: `layer.x` stillness share ignores flat unchanged strata (flat pause screens / 1-row jumps 
fit as scroll: Gemini h13 #5); flat icon moving on a still screen is crossfaded (pre-existing). (2) Pacing (Gemini h15 
audit, Codex h16 verify): DXGI `finish_probe` (up to 12 ms readback wait) now runs after `ReleaseFrame` (capture); 
DXGI recovery tries immediately before backoff (Codex h16-7 patch); pacer: a late output is shown when ready and 
re-anchors the grid (`deadline = max(last + T, earliest)`, phase = deadline; Codex h17 removed the late-interpolant 
phase push, but its grid-floor/spacing-pin variant caused 0.75T catch-up bursts — found by Gemini h21, fixed by 
Claude; tests `multi_slot_late_output_reanchors_without_catch_up_burst`); core admits frame-latency before committing 
timeline state, waiting <= 1 interval while the source is useful, explicit slot consume on timeout (Codex h20 patch + 
CPU tests). `fg_session_sim` (`research/c22-sim2.log`): Dxgi PASS, Wgc PASS, steady min 120.0 / 119.8 (first run after 
an NVIDIA DXCache wipe stalled DXGI startup 3 s: cold shader cache, not code). Gemini #2 (1 ms sleep = 15.6 ms) false 
on Rust 1.96. Not yet done: VSync headroom (#3), per-frame FPS-overlay UAV (#6), GPU priority A/B (#4). (3) C21 cost 
cut (in main): Codex h22 conservative 16x16 tile mask (`outline_classify.hlsl` + `outline_reach.hlsl`, R32_UINT, 
interp `t6`, `UseOutlineMask` at b0 byte 20) skips `StaticOutline` only where no enclosure is possible; bit-identical 
to C21 on all 810 fgbench metrics. Interp (ORBIT_TIME, 2 rounds): fast -0.16..-0.27 ms (b100 1.30 -> 1.03), medium 
-0.03..-0.05, slow +0.05 (mask passes with nothing to skip). (4) Uninitialized GPU reads (Codex h23, in main): 
`global_motion` model texture and `motion_tex` were created without initial data and read on a fresh pipeline's first 
pair (camera-model tie-break, PreviousMotion), so output depended on GPU allocation history (seen as 8 perf25 deltas 
that vanished when extra textures were allocated); both are now zeroed at creation. 0 REFREG vs `20261127-221343`. 
Bench `20261127-231923`. **Dead end:** Codex h19 plane edge-validation + alias crossfade (Gemini h18 design): no dump4 
gain (new4 18.98 vs 19.38) and 54 REFREG (spikes perf25 -0.96, menu cursor, avatar, ship).
12:- **C21 2026-11-27 (in main; pre-change interp `D:\flowscale-snapshots\c20-pre-hud\frame_interp.hlsl`):** HUD 
REFREG (fg_orbit translucent buttons: 3 px static white outline, interior = ground*0.45+12). Cause: inside the box no 
source holds the dimmed midpoint; block matches there are incoherent or alias, and a warp that leaves the box (or the 
fast-foreground projected candidate) brings undimmed ground. Interior vectors were identical C18 vs main; main's 
correct ground vectors below the boxes (dy -47/-82 vs C18 +26) pulled more in. Crossfade beat both by 3-5 dB. Fix 
(`frame_interp.hlsl`): `StaticEdge`/`StaticOutline` (stationary edge within 48 px in all 4 axis directions, 2 px 
steps); pixels with moving content (staticDiff>0.02), no scroll layer, and an incoherent field or a >8 px warp whose 
leg reaches a stationary edge take the crossfade as the final colour. fgbench `20261127-095935` vs ref 
`20261124-222956`: 0 HUD REFREG; orbit HUD +0.5..+1.7 (flick b100 26.36 -> 27.86, slow.b50 53.39 -> 55.99); 
fg_menu/fg_quality 0 REFREG; left: contrast (expected) + C19 avatar/halo. Test 
`translucent_outlined_hud_box_over_fast_pan_falls_back_to_crossfade` (box 25.71 -> 27.78, crossfade 27.71). Cost 
(ORBIT_TIME): interp fast b100 0.64 -> 1.08 ms, medium 0.49 -> 0.64, low25 +0.1..0.25; a flow-resolution static-edge 
mask would make it O(1). **Dead ends:** crossfade on any static-edge-crossing warp (fg_quality crosshair -1.1); 
outline fallback while the scroll layer is active (fg_menu body/vgrad -0.13..-0.32; leg check alone did not fix it); 4 
px steps (miss 3 px outline at one phase).
13:- **C20 2026-11-26 (in main; pre-change snapshot `D:\flowscale-snapshots\c19-pre-hist`):** Baseplate flick tearing. 
Cause: at a flick's peak (f=9, `ORBIT_FLICK_RAMP=4`, 120-280 px/f, shear h1=-0.41) every plane start lands on a stud 
alias (best 0.035 vs exact map 0.0137, basin ~+-10% of the motion), so the field aliased (112 px median error). Fix 
(`global_motion.hlsl`): `plane_history` fits the last pair's field with a 4-point closed-form RANSAC (4096 hyps, one 
cell per quadrant) + 2 LS rounds (row `HIST_LAST`); `plane_history_scan` (128 groups) rescales it, turn part 
(h0,h1,h3,h6) or whole map, s = +-0.3..10, 6 sparse GN steps each; the best 3 refine as rows 27-29 (`PLANE_STARTS` 30, 
candidates 3x159). `motion_est.hlsl`: C17 s*v_prev override skipped while the plane is active. fg_orbit flick RAMP4 
f=9 b100 outer 25.77 -> 30.80 (crossfade 26.37); RAMP2 f=9 unchanged (first step from rest: no history). Bench vs 
main-pre `20261126-175738`: orbit_flick all +2.3..+2.7, orbit_fast +1.0, orbit +0.7. Test 
`accelerating_orbit_flick_follows_rescaled_history_plane_on_gpu` (3 px: 9.5% -> 81%). Cost (ORBIT_TIME, this GPU): 
motion +0.5..0.9 ms at b100/b50/b25/perf25 (4.6-5.5 -> 5.2-6.4 ms), low25 unchanged; trimming the scan (64 scales, 
cost on its sparse points) is the next step. **Open REFREG vs `20261124-222956`:** HUD region (translucent boxes at 
the frame corner; plane vectors warp the box border into the interior) orbit_flick hud -0.29..-0.42, 
orbit_medium.perf25.hud -0.57, orbit_slow.b50.hud -0.76 (C19); avatar/halo -0.13..-0.15 (C19). b25/perf25 f=9 not 
fixed: their 8->9 plane locks on a stud alias (h2 -50 px, cost 0.017 vs exact 0.0096). **Dead ends:** start-cost 
ranking of scaled maps (true scale is a narrow dip in a noise floor), plane on frame-leaving blocks without SAD (HUD 
-1.0), zeroSad>0.1 gate (53 REFREG). Tools: `D:\flowscale-ab\bench-exp40` (ORBIT_MODEL/ORBIT_SAMPLES/coarse dump).
14:- **C19 2026-11-26 (in main, not snapshotted):** (1) gap guard `should_skip_fg_for_gap` (core). (2) History-free 
plane (homography) camera model in `global_motion.hlsl` (`plane_pyramid8/16`, `plane_fit` 9 pyramid starts + 
`plane_fit_near` 18 coarse-field starts, 128 lanes; Model texels 2-4), active only when it beats standing still (0.8x) 
and its own implied pan (0.75x) with >=2 px flow variation; tie-break toward last model. `motion_est.hlsl` plane seed 
overrides only distinct aliases (>2 px apart, SAD <= min(2x+0.1, +0.25), zero not 2x better). Test 
`orbiting_stud_floor_follows_plane_model_on_gpu` (83% vs 21%). Bench vs ref `20261124-222956`: orbit b100 
31.92->34.79, orbit_slow 38.55->42.24; open REFREG avatar/halo -0.13..-0.39, `orbit_medium.perf25.hud` -0.96, 
`orbit_slow.b50.hud` -0.76 (cause not found), contrast -0.01..-0.025 (expected). (3) Scroll: sparse whole-list fits 
accepted (>=40% changed, >=25% textured, cost <0.3/0.5 still); vertical fine seed +-8 px. Real fast scroll (88-102 
px/f) fixed; fg_menu 0 REFREG. Gemini 27/60 -> 33/60 on plane build. Dumps: `D:\flowscale-dumps\` (F8 via 
`flowscale-hub/dump-launch.ps1`), offline GT tools `D:\flowscale-ab\gt`. **Dead ends:** zoomed-out stud moire (render 
does not move as one surface) — one-sided fallback and freeze both measured no gain/worse 
(`D:\flowscale-ab\ab-onesided`). **Next:** Gemini review of scroll fix; distant-player smear (needs F8 dump); fast 
flicks need floor-geometry search.
15:- **C18 2026-11-24 (in main):** Roblox menu fix: separate scroll model in `global_motion.hlsl` (scroll_* entries, 
Model texel 1; camera texel 0 = C17), `frame_interp.hlsl` two-layer resolve + body lock + still-frame tint crossfade. 
fg_menu perf100 scroll 17-21 -> 24-28 dB, hover 29.2->29.4, 0 REFREG vs ref 20261123-162935; test 
`stage2_scrolling_menu_text_lands_on_the_midpoint`. Snapshot pre-c18 (C17). Report OVERNIGHT_REPORT_2.md C18. 
**Next:** user records 120 fps menu scroll + hover on C18 exe (Gemini review), F9 real-menu dumps -> replay; open: 
scroll>=200px, low25 scroll, pacing trace.

 succeeded in 510ms:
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

    int layerTap = -1;       // one-sided still pixel: 0 Prev, 1 Curr
    bool layerFront = false; // the pixel follows the moving layer: not static UI
    float4 layer = GlobalModel.Load(int3(1, 0, 0));
    float2 layerMv = layer.yz;
    // Only for a pure translation that moves a minority of the frame (the still majority is the
    // background: a menu over a paused scene); a HUD over a pan or turn keeps the existing path.
    // The integer part of w distinguishes tight, loose, and tight sparse matches.
    // A list scrolls vertically: a mostly horizontal fit is the cursor or a pan, not a scroll.
    uint stillCells = 0u;
    bool scrollActive = UiThreshold > 0.0f && layer.w > 0.5f && frac(layer.w) < 0.85f
        && dot(layerMv, layerMv) >= 4.0f && abs(layerMv.x) <= 0.5f * abs(layerMv.y);
    bool sparseScroll = layer.w >= 3.0f;
    float2 v = layerMv * invFrame;
    [branch] if (scrollActive)
    {
        // A still layer must exist nearby. On periodic texture a pan whose step is a multiple of the
        // period looks still pixel by pixel (stud floors), but its flow cells move and the pan explains
        // its pixels as well. Witnesses: still flow cells (exact zeros are rare at small search radii),
        // or pixels that standing still explains and the scroll does not (blind to small scrolls over
                return;
            }
        }
    }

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
    // Moving scenery seen through a screen-fixed translucent box: the dimmed copy exists only inside the
    // box, so a warp that leaves it brings undimmed scenery, and block matches inside it are incoherent
    // (the outline is in every block) or alias the interior. Neither endpoint holds the midpoint, so the
    // final colour is the crossfade. A coherent warp that stays inside (a list scrolling in its panel)
    // and slow content (< 8 px) keep the warp.
    float insideOutline = 0.0f;
    bool incoherentField = gridVariation > 16.0f || supportError > 2.0f;
    [branch] if (UiThreshold > 0.0f && !scrollActive && staticDiff > 0.02f
        && (incoherentField || dot(mvPx, mvPx) > 64.0f))
    {
        [branch] if (UseOutlineMask == 0u || OutlineMask.Load(int3(int2(tid.xy / 16u), 0)) != 0u)
            insideOutline = StaticOutline(uv, invFrame, incoherentField, -mvPx * Alpha, mvPx * (1.0f - Alpha));
    }

    // Resolve uncertain visibility without snapping between screen positions.
    float uncovered = smoothstep(2.0f, 3.0f, supportError);
    // Flow disagreement alone is not visibility evidence: on flat layers (aperture ambiguity) neighbouring
    // vectors disagree while both warped colours still agree, and snapping to one endpoint doubles edges.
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
16:Texture2D<float4> GlobalModel : register(t5); // global_motion.hlsl; texel 1 = scroll layer (0, tx, ty, w); zero 
when unused
433:    float4 layer = GlobalModel.Load(int3(1, 0, 0));
627:            bool flatTintFrame = GlobalModel.Load(int3(4, 0, 0)).w > 0.5f;
23:// textured still cost (high bits) and displaced sample count (low bits).
28:// (2, 0), (3, 0): plane model h0..h7; (4, 0): (active, cost, standing-still cost, 0).
58:groupshared uint StillCount; // unchanged samples with texture (flat ones are no evidence of standing still)
73:// unchanged samples are not scored: the fit follows the moving layer, not a still majority (a scrolling
74:// menu over a still scene).
268:    // After the model grid: standing still and (camera) the plain history, scored on the same samples.
282:        // Flat unchanged strata support stillness only when the textured evidence agrees.
551:    // Without a last map they fit standing still and are not used.
658:    float still[8];
662:        still[i] = 0.0f;
670:    float stillCost = scan ? 0.0f : PlaneCost(still, lane, k, centre);
677:        PlaneCandidates[uint2(2, row)] = float4(cost, stillCost, panCost, 0.0f);
880:    // Plane model: the best start, active when it clearly beats standing still. On an evenly studded floor a
891:    bool lastActive = Model[uint2(4, 0)].x > 0.5f;
892:    float4 lastA = Model[uint2(2, 0)];
893:    float4 lastB = Model[uint2(3, 0)];
937:    Model[uint2(2, 0)] = planeA;
938:    Model[uint2(3, 0)] = planeB;
939:    Model[uint2(4, 0)] = float4(planeActive ? 1.0f : 0.0f, planeCost.x, planeCost.y, 0.0f);
943:    Model[uint2(0, 0)] = 0.0f;
948:        // A changing turn must beat standing still and the plain history predictor.
952:        Model[uint2(0, 0)] = float4(s, t, active ? 1.0f : 0.0f);
954:    // Scroll layer: tight = exact (scroll 0.1-0.2 of standing still). A fast scroll fits loosely (rows
955:    // entering under the chrome and samples landing on it are outliers) but is still the layer's vector.
959:    float still = float(Votes[uint2(2, 1)] >> 15);
965:    bool tight = cost < 0.3f * still;
967:    // A dark settings list scrolled 90-100 px/frame has about 30% textured changed samples and still fits
968:    // a translation clearly (0.1-0.4 of standing still), over most of the frame (75% changed); a hover
974:        || (wholeList && textured >= SAMPLES / 4u && cost < (tight ? 0.3f : 0.5f) * still);
976:    // x: 1 + changed share (with flat still strata weighted by textured evidence); 0 = not measured.
978:    float scrollWeight = cost >= 0.8f * still || !content || !texFit ? 0.0f
980:    Model[uint2(1, 0)] = float4(1.0f + changedShare, t, scrollWeight);
981:    // Pure-tint frame (a hover highlight over a still menu): no scroll, a row or two changed (1.5-25% of
985:    Model[uint2(4, 0)] = float4(planeActive ? 1.0f : 0.0f, planeCost.x, planeCost.y, pureTint ? 1.0f : 0.0f);

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from math import floor,hypot,dist
from collections import Counter
from struct import unpack
d=Path('D:/flowscale-dumps/20261128-194202')
r=Path('D:/flowscale-ab/replay-194202-h30b')
w,h,fw,fh=1920,939,480,234
def px(b,x,y): i=(y*w+x)*4; return b[i:i+3]
def l(c): return sum(a*b for a,b in zip(c,(.0722,.7152,.2126)))
for k in range(3):
 p,q=[(d/f'dump1_{i}_{w}x{h}.bgra').read_bytes() for i in (k,k+1)]
 m=(r/f'dump1_{k}_mid_{w}x{h}.bgra').read_bytes()
 f=unpack('<'+str(fw*fh*2)+'f',(r/f'dump1_{k}_flow_{fw}x{fh}.f32le').read_bytes())
 def v(x,y):
  i=(max(0,min(fh-1,y))*fw+max(0,min(fw-1,x)))*2
  return f[i],f[i+1]
 out=0; coverage=Counter(); rows=Counter(); dd=Counter()
 for y in range(161):
  for x in range(381):
   a,b,c=[px(z,x,y) for z in (p,q,m)]
   al,bl,cl=map(l,(a,b,c))
   if min(al,bl)-40<=cl<=max(al,bl)+40: continue
   out+=1; rows[y]+=1; dd[round(dist(a,b)/4)*4]+=1
   i,j=(floor((x+.5)*fw/w-.5),floor((y+.5)*fh/h-.5))
   for radius in range(4):
    for lim in (1,2,4,8):
     if any(hypot(*v(i+u,j+t))<=lim for u in range(-radius,2+radius) for t in range(-radius,2+radius)):
      coverage[radius,lim]+=1
   vi,vj=round((x+.5)*fw/w-.5),round((y+.5)*fh/h-.5)
   for label,offs in [('ax1',[(-1,0),(1,0),(0,-1),(0,1)]),('ax2',[(-2,0),(2,0),(0,-2),(0,2)]),('up1',[(0,-1)]),('up2',[
(0,-2)]),('up3',[(0,-3)]),('up4',[(0,-4)]),('up5',[(0,-5)])]:
    if any(hypot(*v(vi+u,vj+t))<=2 for u,t in offs): coverage[label]+=1
 print(k,out, sorted(rows.items()), 'static RGB steps',dd, 'flow',dict(coverage))
 for limit in (2,5,8,16,24,32):
  print(limit, round(sum(dist(px(p,x,y),px(q,x,y))>limit for y in range(4,h,16) for x in 
range(4,w,16))/(len(range(4,h,16))*len(range(4,w,16))),2),end='; ')
 print()
'@ | python -" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; "'$s=Get-Content $p; $s[833..900]; 
$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/global_motion.hlsl'; "'$s=Get-Content $p; $s[263..294]; 
$s[954..986]; rg -n '"'HudTapStill|HUD tap|tapStill' D:/flowscale-ab/exp51/crates/flowscale-gpu" in D:\flowscale
 exited 1 in 452ms:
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
            else if (prevLen2 >= 100.0f && prevLen2 < mvLen2 && along > 0.0f && along * along > 0.9f * prevLen2 * 
mvLen2)
            {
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

    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront)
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

void Fine(uint3 tid, uint lane, bool scroll)
{
    LoadSamples(lane, false, scroll);
    // After the model grid: standing still and (camera) the plain history, scored on the same samples.
    uint h = tid.x / SPLIT;
    uint count = scroll ? SCROLL_FINE : FINE_COUNT;
    float s;
    float2 t;
    FineHypothesis(h, scroll, s, t);
    if (h >= count)
    {
        s = h == count ? 0.0f : 1.0f;
        t = float2(0.0f, 0.0f);
    }
    bool live = h < count + (scroll ? 1u : 2u);
    if (scroll && tid.x == 0u)
    {
        // Flat unchanged strata support stillness only when the textured evidence agrees.
        float pStill = float(StillCount) / float(max(1u, ChangedTextured + StillCount));
        float effStill = float(StillCount) + pStill * pStill * float(SAMPLES - ChangedCount - StillCount);
        uint changedShare = (uint)(float(ChangedCount * SAMPLES) / max(1.0f, float(ChangedCount) + effStill) + 0.5f);
        InterlockedMin(Votes[uint2(4, 1)], changedShare);
        InterlockedMin(Votes[uint2(5, 1)], ChangedTextured * SAMPLES / max(1u, ChangedCount));
    }
    float texCost;
    float cost = Cost(s, t, false, lane, live, scroll, texCost);
    uint slot = h < count ? 1u : h - count + 2u;
    if (live && lane % SPLIT == 0u)
    {
        uint index = h < count ? h : 0u;
        if (scroll && h < count) // 98 hypotheses fit in bits 0..6.
    // entering under the chrome and samples landing on it are outliers) but is still the layer's vector.
    uint best = Votes[uint2(1, 1)];
    FineHypothesis(best & 127u, true, s, t);
    float cost = float(best >> 15);
    float still = float(Votes[uint2(2, 1)] >> 15);
    float texCost = float((best >> 7) & 255u) / 255.0f;
    uint texVote = Votes[uint2(3, 1)];
    float texStill = float(texVote >> 15) / COST_SCALE;
    uint texCount = texVote & 32767u;
    // Scrolling content is textured where it changed; a highlight toggling between rows changes flat tint.
    bool tight = cost < 0.3f * still;
    // Large translucent panels leave many changed samples on smooth row fill even when the text aligns.
    // A dark settings list scrolled 90-100 px/frame has about 30% textured changed samples and still fits
    // a translation clearly (0.1-0.4 of standing still), over most of the frame (75% changed); a hover
    // highlight moving between rows also fits one, but changes only a row or two.
    uint textured = Votes[uint2(5, 1)];
    bool sparse = textured < SAMPLES / 2u;
    bool wholeList = Votes[uint2(4, 1)] >= SAMPLES * 2u / 5u;
    bool content = !sparse || (tight && textured >= SAMPLES * 3u / 8u)
        || (wholeList && textured >= SAMPLES / 4u && cost < (tight ? 0.3f : 0.5f) * still);
    bool texFit = texCount >= 24u && texStill > 0.02f && texCost < (tight ? 0.5f : 0.65f) * texStill;
    // x: 1 + changed share (with flat still strata weighted by textured evidence); 0 = not measured.
    float changedShare = min(0.98f, float(Votes[uint2(4, 1)]) / float(SAMPLES));
    float scrollWeight = cost >= 0.8f * still || !content || !texFit ? 0.0f
        : (tight ? (sparse ? 3.0f : 1.0f) : 2.0f) + changedShare;
    Model[uint2(1, 0)] = float4(1.0f + changedShare, t, scrollWeight);
    // Pure-tint frame (a hover highlight over a still menu): no scroll, a row or two changed (1.5-25% of
    // the strata) and almost none of the change is displaced texture. Model texel 4 .w (unused before).
    bool pureTint = scrollWeight == 0.0f && Votes[uint2(4, 1)] >= 8u && Votes[uint2(4, 1)] < SAMPLES / 4u
        && texCount < 16u && textured < SAMPLES * 3u / 20u;
    Model[uint2(4, 0)] = float4(planeActive ? 1.0f : 0.0f, planeCost.x, planeCost.y, pureTint ? 1.0f : 0.0f);
}


 succeeded in 1109ms:
0 0 [] static RGB steps Counter() flow {}
2 0.7; 5 0.59; 8 0.51; 16 0.38; 24 0.31; 32 0.26; 
1 233 [(0, 7), (3, 1), (4, 4), (5, 10), (8, 1), (9, 1), (10, 8), (11, 1), (15, 4), (17, 1), (18, 1), (19, 3), (20, 3), 
(21, 14), (22, 10), (23, 15), (24, 6), (25, 8), (26, 8), (27, 7), (28, 7), (29, 9), (30, 3), (31, 30), (32, 1), (33, 
3), (34, 1), (35, 2), (36, 2), (37, 1), (38, 1), (39, 4), (40, 1), (41, 2), (42, 16), (43, 3), (44, 6), (45, 1), (46, 
3), (47, 1), (49, 22), (50, 1)] static RGB steps Counter({16: 118, 188: 44, 0: 28, 12: 26, 4: 11, 156: 2, 8: 2, 92: 1, 
20: 1}) flow {(3, 4): 208, (3, 8): 209, (2, 8): 190, (3, 1): 193, (3, 2): 193, (2, 4): 189, (2, 1): 174, (2, 2): 174, 
'ax2': 135, (1, 4): 141, (1, 8): 142, (1, 1): 127, (1, 2): 127, 'ax1': 114, (0, 4): 107, (0, 8): 108, (0, 1): 101, (0, 
2): 101, 'up1': 43, 'up2': 57, 'up3': 44, 'up4': 28}
2 0.71; 5 0.6; 8 0.54; 16 0.41; 24 0.33; 32 0.29; 
2 737 [(48, 6), (49, 15), (50, 19), (51, 36), (52, 67), (53, 41), (54, 61), (55, 56), (56, 42), (57, 42), (58, 52), 
(59, 45), (60, 36), (61, 30), (62, 49), (63, 41), (64, 29), (65, 21), (66, 18), (67, 15), (68, 11), (69, 5)] static 
RGB steps Counter({12: 572, 16: 39, 64: 19, 184: 15, 92: 13, 48: 10, 128: 10, 28: 9, 144: 8, 116: 8, 44: 7, 104: 4, 
140: 4, 132: 3, 4: 3, 8: 3, 100: 3, 60: 3, 24: 2, 188: 1, 56: 1}) flow {(0, 1): 530, (0, 2): 626, (0, 4): 674, (0, 8): 
713, (1, 1): 733, (1, 2): 733, (1, 4): 737, (1, 8): 737, (2, 1): 737, (2, 2): 737, (2, 4): 737, (2, 8): 737, (3, 1): 
737, (3, 2): 737, (3, 4): 737, (3, 8): 737, 'ax1': 662, 'ax2': 718, 'up1': 601, 'up2': 652, 'up3': 685, 'up4': 680, 
'up5': 682}
2 0.76; 5 0.65; 8 0.58; 16 0.42; 24 0.35; 32 0.3; 

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/global_motion.hlsl'; rg -n 
'ChangedCount|StillCount|SamplePos|LoadSamples|Luma' "'$p; $s=Get-Content $p; $s[76..152]; Get-Content 
flowscale-hub/patches/h30-hud-ghost.patch -TotalCount 92; Get-ChildItem D:/flowscale-ab -Filter '"'frame_interp*' | 
Select-Object Name,Length" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'dispatch_frame_interp_ex|dispatch_motion_est\\(' 
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs -m 17; rg -n 'HudTapStill|hudTapStill|TapStill|HUD taps' 
D:/flowscale-ab/frame_interp.h30b.hlsl; py -3.12 -m graphify query 'frame_interp HUD interpolation' --budget 500" in 
D:\flowscale
 exited 1 in 360ms:
1391:        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
1392:        pipeline.dispatch_frame_interp_ex(ctx, &prev, &curr, &interp_uav, w, h, 0.5, 0.2)?;
2100:    pub fn dispatch_motion_est(
2448:        self.dispatch_frame_interp_ex(ctx, prev_srv, curr_srv, out_uav, w, h, alpha, 0.0)
2452:    pub fn dispatch_frame_interp_ex(
2744:            .dispatch_motion_est(&ctx, &in_srv, &in_srv, 64, 64, 8)
2747:            .dispatch_frame_interp_ex(&ctx, &in_srv, &in_srv, &out_uav, 64, 64, 0.5, 0.5)
2803:            pipeline.dispatch_motion_est(&ctx, &prev, curr, SIDE, SIDE, 8).unwrap();
2864:                .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, SIDE, 0.5, threshold)
2896:            pipeline.dispatch_frame_interp_ex(&ctx, &object_prev, &object_curr, &interp_uav, SIDE, SIDE, alpha, 
0.0).unwrap();
2918:        pipeline.dispatch_frame_interp_ex(&ctx, &edge_frame, &edge_frame, &interp_uav, SIDE, SIDE, 0.5, 
0.0).unwrap();
3205:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, LOW_END_SEARCH_RADIUS).unwrap();
3207:        pipeline.dispatch_motion_est(&ctx, &frame, &frame, 128, 128, 8).unwrap();
3238:            pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], SIDE, SIDE, 8).unwrap();
3337:            .dispatch_motion_est(&ctx, &prev, &curr, W, H, 
search_radius_for_fg_size(FrameGenerationSize::Performance))
3451:            pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], W, H, radius_px).unwrap();
3565:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
search_radius_for_fg_size(FrameGenerationSize::Balanced))
888:    const float HudTapStill = 0.25f; // Opposite-frame change at the tap, relative to its contrast (translucent 
HUD shows the backdrop).
899:            blockPrev = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < HudTapStill * 
prevContrast;
901:            blockCurr = length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < HudTapStill * 
currContrast;
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
query "frame_interp HUD interpolation" --budget 500': Access is denied.



 succeeded in 515ms:
18:Texture2D<float2> LumaPair : register(t3); // quarter-res (prev, curr) luma: cache-friendly coarse search
32:Texture2D<float2> PlaneLuma8 : register(t4);
33:Texture2D<float2> PlaneLuma16 : register(t5);
53:groupshared float4 SamplePosMv[SAMPLES]; // scroll reuses z for the displaced-texture flag
56:groupshared uint ChangedCount;
58:groupshared uint StillCount; // unchanged samples with texture (flat ones are no evidence of standing still)
60:float Luma(float3 rgb)
75:void LoadSamples(uint lane, bool luma, bool scroll)
81:            ChangedCount = 0u;
83:            StillCount = 0u;
103:            float2 pair = scroll ? LumaPair.SampleLevel(LinearClamp, (float2(at) + 0.5f) / float2(FrameSize), 0) : 
float2(0.0f, 0.0f);
114:        SamplePrev[i] = !moved ? UNCHANGED : luma ? (scroll ? here.x : LumaPair.SampleLevel(LinearClamp, uv, 0).x)
115:            : Luma(PrevFrame.Load(int3(p, 0)).rgb);
120:                InterlockedAdd(ChangedCount, 1u);
126:                float2 right = LumaPair.SampleLevel(LinearClamp, uv + dx, 0) - here;
127:                float2 down = LumaPair.SampleLevel(LinearClamp, uv + dy, 0) - here;
130:                    float2 left = LumaPair.SampleLevel(LinearClamp, uv - dx, 0) - here;
131:                    float2 up = LumaPair.SampleLevel(LinearClamp, uv - dy, 0) - here;
141:                    InterlockedAdd(StillCount, 1u);
144:        SamplePosMv[i] = float4(float2(p), scroll ? float2(float(movingTex), 0.0f) : 
PreviousMotion.Load(int3(cell, 0)));
165:        float4 pm = SamplePosMv[i];
172:        float curr = luma ? LumaPair.SampleLevel(LinearClamp, uv, 0).y : Luma(CurrFrame.SampleLevel(LinearClamp, 
uv, 0).rgb);
208:    return count >= (scroll ? max(32u, ChangedCount / 4u) : SAMPLES / 4u) ? sum / float(count) : 1.0f;
249:    LoadSamples(lane, true, scroll);
267:    LoadSamples(lane, false, scroll);
283:        float pStill = float(StillCount) / float(max(1u, ChangedTextured + StillCount));
284:        float effStill = float(StillCount) + pStill * pStill * float(SAMPLES - ChangedCount - StillCount);
285:        uint changedShare = (uint)(float(ChangedCount * SAMPLES) / max(1.0f, float(ChangedCount) + effStill) + 
0.5f);
287:        InterlockedMin(Votes[uint2(5, 1)], ChangedTextured * SAMPLES / max(1u, ChangedCount));
336:        LumaPair.GetDimensions(size.x, size.y);
337:        value = LumaPair.SampleLevel(LinearClamp, fullPos / (4.0f * float2(size)), 0);
341:        PlaneLuma8.GetDimensions(size.x, size.y);
342:        value = PlaneLuma8.SampleLevel(LinearClamp, fullPos / (8.0f * float2(size)), 0);
346:        PlaneLuma16.GetDimensions(size.x, size.y);
347:        value = PlaneLuma16.SampleLevel(LinearClamp, fullPos / (16.0f * float2(size)), 0);
356:        LumaPair.GetDimensions(size.x, size.y);
358:        PlaneLuma8.GetDimensions(size.x, size.y);
360:        PlaneLuma16.GetDimensions(size.x, size.y);
370:    LumaPair.GetDimensions(fine.x, fine.y);
372:        PlaneOut8[tid.xy] = LumaPair.SampleLevel(LinearClamp, (float2(tid.xy) * 2.0f + 1.0f) / float2(fine), 0);
380:    PlaneLuma8.GetDimensions(fine.x, fine.y);
382:        PlaneOut16[tid.xy] = PlaneLuma8.SampleLevel(LinearClamp, (float2(tid.xy) * 2.0f + 1.0f) / float2(fine), 0);
    if (scroll)
    {
        if (lane == 0u)
        {
            ChangedCount = 0u;
            ChangedTextured = 0u;
            StillCount = 0u;
        }
        GroupMemoryBarrierWithGroupSync();
    }
    uint2 history;
    PreviousMotion.GetDimensions(history.x, history.y);
    for (uint i = lane; i < SAMPLES; i += 256u)
    {
        uint2 p = uint2(0, 0);
        float change = -1.0f;
        float2 here = float2(0.0f, 0.0f);
        [unroll] for (uint k = 0; k < (scroll ? 4u : 1u); ++k)
        {
            // Jittered strata (fixed hash) so a regular sample grid cannot lock onto a texture period.
            uint h = (scroll ? i * 4u + k : i) * 747796405u + 2891336453u;
            h ^= h >> 16;
            h *= 2246822519u;
            h ^= h >> 13;
            float2 jitter = float2(h & 1023u, (h >> 10) & 1023u) / 1024.0f;
            uint2 at = min(uint2((float2(i % SAMPLE_W, i / SAMPLE_W) + jitter) * float2(FrameSize) / float2(SAMPLE_W, 
SAMPLE_H)), FrameSize - 1u);
            float2 pair = scroll ? LumaPair.SampleLevel(LinearClamp, (float2(at) + 0.5f) / float2(FrameSize), 0) : 
float2(0.0f, 0.0f);
            if (abs(pair.x - pair.y) > change)
            {
                change = abs(pair.x - pair.y);
                p = at;
                here = pair;
            }
        }
        uint2 cell = min(p * history / FrameSize, history - 1u);
        bool moved = !scroll || change > 0.02f;
        float2 uv = (float2(p) + 0.5f) / float2(FrameSize);
        SamplePrev[i] = !moved ? UNCHANGED : luma ? (scroll ? here.x : LumaPair.SampleLevel(LinearClamp, uv, 0).x)
            : Luma(PrevFrame.Load(int3(p, 0)).rgb);
        uint movingTex = 0u;
        if (scroll)
        {
            if (moved)
                InterlockedAdd(ChangedCount, 1u);
            if (!luma)
            {
                float2 step = 4.0f / float2(FrameSize);
                float2 dx = float2(step.x, 0.0f);
                float2 dy = float2(0.0f, step.y);
                float2 right = LumaPair.SampleLevel(LinearClamp, uv + dx, 0) - here;
                float2 down = LumaPair.SampleLevel(LinearClamp, uv + dy, 0) - here;
                if (moved)
                {
                    float2 left = LumaPair.SampleLevel(LinearClamp, uv - dx, 0) - here;
                    float2 up = LumaPair.SampleLevel(LinearClamp, uv - dy, 0) - here;
                    // Two taps must change contrast: a single crossing of a tint edge is not enough.
                    uint taps = DisplacedTap(right) + DisplacedTap(down) + DisplacedTap(left) + DisplacedTap(up);
                    if (taps >= 2u)
                    {
                        movingTex = 1u;
                        InterlockedAdd(ChangedTextured, 1u);
                    }
                }
                else if (abs(right.x) + abs(down.x) > 0.03f)
                    InterlockedAdd(StillCount, 1u);
            }
        }
        SamplePosMv[i] = float4(float2(p), scroll ? float2(float(movingTex), 0.0f) : PreviousMotion.Load(int3(cell, 
0)));
    }
    GroupMemoryBarrierWithGroupSync();
}

// Each hypothesis is split across SPLIT lanes (strided samples) and summed in groupshared memory,
// so the long sample loop does not serialise one thread per hypothesis.
#define SPLIT 8u
groupshared float PartSum[256];
groupshared uint PartCount[256];
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -884,7 +884,33 @@
         }
     }
 
-    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront)
+    const float HudTapMotion2 = 144.0f; // Fast warps can cross a whole HUD edge or gap.
+    const float HudTapStill = 0.004f; // Opposite-frame RGB tolerance at the same screen coordinate.
+    const float HudTapContrast = 0.22f; // Require strong separation from both local endpoints and any peer tap.
+    bool hudTapBlocked = false;
+    [branch] if (UiThreshold > 0.0f && !layerFront && mvLen2 >= HudTapMotion2
+        && (prevValid * currValid == 0.0f || diff > HudTapContrast))
+    {
+        bool blockPrev = false;
+        bool blockCurr = false;
+        [branch] if (prevValid > 0.0f
+            && length(prevSample.rgb - linearPrev.rgb) > HudTapContrast
+            && length(prevSample.rgb - linearCurr.rgb) > HudTapContrast)
+            blockPrev = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < HudTapStill;
+        [branch] if (currValid > 0.0f
+            && length(currSample.rgb - linearPrev.rgb) > HudTapContrast
+            && length(currSample.rgb - linearCurr.rgb) > HudTapContrast)
+            blockCurr = length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < HudTapStill;
+
+        hudTapBlocked = blockPrev || blockCurr;
+        if (hudTapBlocked)
+            warped = prevValid > 0.0f && !blockPrev ? prevSample
+                : currValid > 0.0f && !blockCurr ? currSample
+                : unwarped;
+    }
+
+    // The soft layer blend can mix a rejected source back in.
+    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront && !hudTapBlocked)
     {
         // Estimate the common screen-space layer from paired samples at each warp tap.
         // Transport only the endpoint's deviation from that layer across a stationary edge.
@@ -1003,7 +1029,7 @@
         }
         // A layer verified at only one endpoint can leak into the unwarped fallback after it leaves or arrives.
         // The mostly-still tint path already handles hover and pointer transitions.
-        [branch] if (RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
+        [branch] if (!hudTapBlocked && RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
             && bestError == 0.11f && staticDiff > 0.12f
             && (diff > 0.035f || length(resolved.rgb - baseWarped.rgb) > 0.035f))
         {
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -4291,6 +4291,78 @@
     }
 
     #[test]
+    fn fast_camera_pitch_does_not_copy_static_hud_icons() {
+        let ctx = D3d11Context::new(0).expect("hardware GPU required");
+        const W: u32 = 960;
+        const H: u32 = 540;
+        const ICON: u32 = 24;
+        const MAIN_GHOST_PX: usize = 4_302 + 786; // Reported main F8 replay, pairs 1 and 2.
+        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, W, H, 100).unwrap();
+        let is_icon = |x: i32, y: i32| {
+            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= 12 * 12)
+        };
+        let frame = |shift: i32| -> Vec<u32> {
+            (0..W * H)
+                .map(|i| {
+                    let (x, y) = ((i % W) as i32, (i / W) as i32);
+                    let world_y = y - shift;
+                    let mut hash = (x as u32 / 8).wrapping_mul(374_761_393)
+                        ^ (world_y.div_euclid(8) as u32).wrapping_mul(668_265_263);
+                    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
+                    let noise = (hash ^ (hash >> 16)) & 255;
+                    // The sky/floor edge moves from y=14 to y=74 across the icon row.
+                    // Background span is <40 luma so ordinary texture motion cannot count as a ghost.
+                    let gray = if is_icon(x, y) {
+                        ICON
+                    } else if world_y < 14 {
+                        173 + noise % 12
+                    } else {
+                        186 + noise % 27
+                    };
+                    0xff00_0000 | (gray * 0x0001_0101)
+                })
+                .collect()
+        };
+        let upload = |pixels: &[u32]| {
+            let (tex, srv, _) = ctx.create_rw_texture(W, H, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
+            unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), W * 4, 0) };
+            srv
+        };
+

Name                   Length
----                   ------
frame_interp.h30.hlsl   60104
frame_interp.h30b.hlsl  60178


exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from math import floor,hypot,dist
from collections import Counter
from itertools import combinations
from struct import unpack
d=Path('D:/flowscale-dumps/20261128-194202')
r=Path('D:/flowscale-ab/replay-194202-h30b')
w,h,fw,fh=1920,939,480,234
def px(b,x,y): i=(y*w+x)*4; return b[i:i+3]
def l(c): return sum(a*b for a,b in zip(c,(.0722,.7152,.2126)))
for k in (1,2):
 p,q=[(d/f'dump1_{i}_{w}x{h}.bgra').read_bytes() for i in (k,k+1)]
 m=(r/f'dump1_{k}_mid_{w}x{h}.bgra').read_bytes()
 f=unpack('<'+str(fw*fh*2)+'f',(r/f'dump1_{k}_flow_{fw}x{fh}.f32le').read_bytes())
 def v(x,y):
  i=(max(0,min(fh-1,y))*fw+max(0,min(fw-1,x)))*2
  return f[i],f[i+1]
 out=0; base=Counter(); extra=Counter(); masks={}
 offsets=[(x,y) for y in range(-2,3) for x in range(-2,3) if x or y]
 for y in range(161):
  for x in range(381):
   a,b,c=[px(z,x,y) for z in (p,q,m)]
   al,bl,cl=map(l,(a,b,c))
   if min(al,bl)-40<=cl<=max(al,bl)+40: continue
   out+=1
   dv=dist(a,b)/255
   ct=min(dist(a,c),dist(b,c))/255
   if ct<=.30 or not (.004<=dv<=min(.08,ct*.20)): continue
   i,j=(floor((x+.5)*fw/w-.5),floor((y+.5)*fh/h-.5))
   vi,vj=(round((x+.5)*fw/w-.5),round((y+.5)*fh/h-.5))
   base['candidate']+=1
   for t in (2,4,8):
    if any(hypot(*v(i+u,j+l))<=t for u,l in [(0,0),(1,0),(0,1),(1,1)]):
     base[t]+=1
    else:
     key=tuple(offset for offset in offsets if hypot(*v(vi+offset[0],vj+offset[1]))<=t)
     masks.setdefault(t,Counter())[key]+=1
 for t, counts in masks.items():
  def score(inds): return sum(n for s,n in counts.items() if any(i in s for i in inds))
  axis=((-2,0),(2,0),(0,-2),(0,2))
  best=max((score(xs),xs) for xs in combinations(offsets,4))
  print(k,out, t,base, 'axis gain',score(axis),'best gain/offsets',best)
'@ | python -" in D:\flowscale
 succeeded in 1363ms:
1 233 2 Counter({'candidate': 149, 4: 78, 8: 78, 2: 77}) axis gain 33 best gain/offsets (45, ((2, 1), (-2, 2), (1, 2), 
(2, 2)))
1 233 4 Counter({'candidate': 149, 4: 78, 8: 78, 2: 77}) axis gain 34 best gain/offsets (46, ((2, -2), (-2, -1), (-2, 
2), (2, 2)))
1 233 8 Counter({'candidate': 149, 4: 78, 8: 78, 2: 77}) axis gain 34 best gain/offsets (46, ((2, -2), (-2, -1), (-2, 
2), (2, 2)))
2 737 2 Counter({'candidate': 617, 8: 613, 4: 591, 2: 567}) axis gain 50 best gain/offsets (50, ((2, -1), (-2, 0), (2, 
1), (2, 2)))
2 737 4 Counter({'candidate': 617, 8: 613, 4: 591, 2: 567}) axis gain 26 best gain/offsets (26, ((2, -1), (-2, 0), (2, 
1), (2, 2)))
2 737 8 Counter({'candidate': 617, 8: 613, 4: 591, 2: 567}) axis gain 4 best gain/offsets (4, ((2, 1), (-2, 2), (1, 
2), (2, 2)))

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; "'$s=Get-Content $p; $s[949..1039]; 
$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs'; "'$s=Get-Content $p; $s[2451..2521]; rg -n 
'"'scroll_fine|scroll.*dispatch|global_motion' "'$p | Select-Object -First 22; git diff --no-index --stat 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl D:/flowscale-ab/frame_interp.h30b.hlsl' in 
D:\flowscale
 exited 1 in 582ms:
    // The local background can agree in both frames even when a different layer passes over it at the midpoint.
    [branch] if (projectedSize.y == 3u * flowSize.y && !scrollActive
        && !(layer.x >= 1.85f && staticDiff < 0.002f))
    {
        uint projectedForeground = ProjectedFlow.Load(int3(nearestFlow + int2(0, 2u * flowSize.y), 0));
        bool fastForeground = projectedForeground != 0xffffffffu
            || (max(mvLen2, dot(mvNearest, mvNearest)) >= 576.0f
                && (diff > 0.03f || supportError > 2.0f || length(resolved.rgb - baseWarped.rgb) > 0.035f));
        float bestError = 0.11f;
        [loop] for (uint i = 0u; fastForeground && i < 8u; ++i)
        {
            float2 foreground = i == 0u ? mvPx : mvNearest;
            if (i >= 2u)
            {
                if (i >= 4u && bestError < 0.03f)
                    break;
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                int2 cell = clamp(nearestFlow + offsets[max(i, 3u) - 3u], int2(0, 0), maxFlow);
                uint packed = i == 2u ? projectedForeground : ProjectedFlow.Load(int3(cell, 0));
                if (packed == 0xffffffffu)
                    continue;
                foreground = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
            }
            if (dot(foreground, foreground) < 576.0f)
                continue;
            float2 step = foreground * invFrame;
            float2 p = uv - step * Alpha;
            float2 q = uv + step * (1.0f - Alpha);
            float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
            float score = length(ps.rgb - qs.rgb);
            float4 candidate = lerp(ps, qs, Alpha);
            if (score >= bestError || length(candidate.rgb - resolved.rgb) < 0.075f)
                continue;
            float movement = min(length(ps.rgb - CurrFrame.SampleLevel(LinearClamp, p, 0).rgb),
                                 length(qs.rgb - PrevFrame.SampleLevel(LinearClamp, q, 0).rgb));
            if (movement <= 0.10f || (staticDiff <= 0.08f && StructureError(uv, uv, invFrame).y >= 0.06f)
                || PairError(p, q, invFrame) >= 0.11f)
                continue;
            // Flat clothing can match by color when the source cell confirms its trajectory.
            bool solidMatch = score < 0.01f && length(Chroma(candidate.rgb - resolved.rgb)) > 0.12f
                && SourceFlowError(uv, foreground, invFrame, flowSize) < 2.0f;
            if (!solidMatch)
            {
                float2 shape = StructureError(p, q, invFrame);
                float2 localDifference = foreground - mvPx;
                if (shape.y < 0.07f || shape.x > 0.02f + 0.3f * shape.y
                    || (dot(localDifference, localDifference) > 16.0f
                        && shape.y < 1.4f * StructureError(uvPrev, uvCurr, invFrame).y))
                    continue;
            }
            resolved = candidate;
            bestError = score;
        }
        // A layer verified at only one endpoint can leak into the unwarped fallback after it leaves or arrives.
        // The mostly-still tint path already handles hover and pointer transitions.
        [branch] if (RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
            && bestError == 0.11f && staticDiff > 0.12f
            && (diff > 0.035f || length(resolved.rgb - baseWarped.rgb) > 0.035f))
        {
            float3 delta = linearCurr.rgb - linearPrev.rgb;
            float3 color = resolved.rgb - linearPrev.rgb;
            float phase = saturate(dot(color, delta) / dot(delta, delta));
            if (length(color - phase * delta) < 0.10f)
            {
                bool departureStroke = BrightStrokeOverFlatBackground(linearPrev.rgb, linearCurr.rgb, CurrFrame, uv, 
invFrame);
                bool arrivalStroke = BrightStrokeOverFlatBackground(linearCurr.rgb, linearPrev.rgb, PrevFrame, uv, 
invFrame);
                bool departed = departureStroke && dot(mvNearest, mvNearest) >= 576.0f
                    && MovingEndpointMatches(uv, uv + mvNearest * invFrame, invFrame);
                bool arrived = false;
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                [loop] for (uint i = 0u; arrivalStroke && !arrived && i < 5u; ++i)
                {
                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
                    uint packed = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
                    if (packed == 0xffffffffu)
                        continue;
                    float2 travel = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
                    if (dot(travel, travel) >= 576.0f)
                        arrived = MovingEndpointMatches(uv - travel * invFrame, uv, invFrame);
                }
                if (arrived && !departed && phase > 0.12f)
                    resolved = linearPrev;
                else if (departed && !arrived && phase < 0.88f)
                    resolved = linearCurr;
            }
        }
    }
    OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);
}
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
        let radius = self.motion_radius.load(Ordering::Relaxed);
        let alpha = alpha.clamp(0.0, 1.0);
        let use_outline_mask = ui_threshold > 0.0
            && 0.0 < alpha && alpha < 1.0
            // The classifier's luma bound assumes at most 4096 texels on either axis.
            && (1..=4096).contains(&w)
            && (1..=4096).contains(&h)
            && [w, h] == self.outline_frame_size
            && outline_input_matches(prev_srv, [w, h])
            && outline_input_matches(curr_srv, [w, h]);
        let params = InterpParams {
            frame_size: [w, h],
            alpha,
            ui_threshold: ui_threshold.max(0.0),
            recover_endpoint: u32::from(radius == search_radius_for_fg_size(FrameGenerationSize::Performance)),
            use_outline_mask: u32::from(use_outline_mask),
            pad: [0; 2],
        };
        ctx.update_constant_buffer(&self.interp_cb, &params)?;
        let projected_flow = self.projected_flow.as_ref()
            .filter(|_| 0.0 < params.alpha && params.alpha < 1.0 && radius >= 5);
        if let Some((_, _, cb)) = projected_flow {
            ctx.update_constant_buffer(cb, &InterpParams { ui_threshold: -1.0, use_outline_mask: 0, ..params })?;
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
            ctx.context
                .CSSetConstantBuffers(0, Some(&[Some(self.interp_cb.clone())]));
            if use_outline_mask {
                let tiles_x = w.div_ceil(16);
                let tiles_y = h.div_ceil(16);
                ctx.context.CSSetShader(&self.cs_outline_classify, None);
                ctx.context.CSSetShaderResources(0, Some(&[Some(prev_srv.clone()), Some(curr_srv.clone())]));
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&Some(self.outline_flags_uav.clone())), None);
                self.dispatch_fg(ctx, tiles_x, tiles_y);
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);

                ctx.context.CSSetShader(&self.cs_outline_reach, None);
                ctx.context.CSSetShaderResources(0, Some(&[Some(self.outline_flags_srv.clone()), None]));
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&Some(self.outline_mask_uav.clone())), None);
                self.dispatch_fg(ctx, tiles_x.div_ceil(8), tiles_y.div_ceil(8));
                ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
                ctx.context.CSSetShaderResources(0, Some(&[None]));
            }
            ctx.context.CSSetShader(&self.cs_frame_interp, None);
            ctx.context.CSSetShaderResources(
                0,
                Some(&[
                    Some(prev_srv.clone()),
                    Some(curr_srv.clone()),
                    Some(self.motion_srv.clone()),
                    Some(self.occlusion_srv.clone()),
84:const GLOBAL_MOTION_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/global_motion_coarse.cso"));
85:const GLOBAL_MOTION_FINE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/global_motion_fine.cso"));
86:const GLOBAL_MOTION_RESOLVE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/global_motion_resolve.cso"));
87:const GLOBAL_MOTION_SCROLL_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_scroll_coarse.cso"));
88:const GLOBAL_MOTION_SCROLL_FINE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_scroll_fine.cso"));
89:const GLOBAL_MOTION_PLANE_PYRAMID8_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_plane_pyramid8.cso"));
90:const GLOBAL_MOTION_PLANE_PYRAMID16_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_plane_pyramid16.cso"));
91:const GLOBAL_MOTION_PLANE_FIT_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_plane_fit.cso"));
93:    include_bytes!(concat!(env!("OUT_DIR"), "/global_motion_plane_fit_near.cso"));
94:/// Starts of the plane-model fit (global_motion.hlsl `PLANE_STARTS`), one thread group each: the first
101:const GLOBAL_MOTION_PLANE_HISTORY_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/global_motion_plane_history.cso"));
103:    include_bytes!(concat!(env!("OUT_DIR"), "/global_motion_plane_history_scan.cso"));
1674:    global_motion: GlobalMotion,
1722:/// Frame-wide camera-turn model `v = s * v_prev + t` (global_motion.hlsl) for flicks past the local search.
1727:    scroll_fine: ID3D11ComputeShader,
1862:        let global_motion = GlobalMotion {
1879:            scroll_fine: ctx.create_compute_shader(GLOBAL_MOTION_SCROLL_FINE_DXBC)?,
1913:            global_motion,
2205:            unsafe { ctx.context.ClearUnorderedAccessViewFloat(&self.global_motion.model_uav, &[0.0; 4]) };
2209:            let gm = &self.global_motion;
2267:                ctx.context.CSSetShader(&gm.scroll_fine, None);
2296:                    use_pyramid.then(|| self.global_motion.model_srv.clone()),
 .../frame_interp.hlsl => frame_interp.h30b.hlsl}   | 28 ++++++++++++++++++++--
 1 file changed, 26 insertions(+), 2 deletions(-)

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs'; 
"'$s=Get-Content $p; $s[2750..2868]; $s[2185..2214]; rg -n '"'LumaPair\\[|RWTexture2D<float2>.*Luma|SAMPLE_[WH]' 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders -g '*.hlsl' | Select-Object -First 17; git diff --no-index -- 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl D:/flowscale-ab/frame_interp.h30b.hlsl" in 
D:\flowscale
 exited 1 in 562ms:
    #[test]
    fn motion_and_interpolation_recover_known_translation_on_gpu() {
        use windows::Win32::Graphics::Direct3D11::{
            D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_USAGE_STAGING,
        };

        let Ok(ctx) = D3d11Context::new(0) else {
            eprintln!("Motion readback requires a D3D11 adapter");
            return;
        };
        const SIDE: u32 = 141;
        let pipeline = ComputePipeline::new(&ctx, SIDE, SIDE).unwrap();
        let luminance = |x: i32, y: i32| ((x * 17 + y * 13 + x * y * 3) & 255) as u32;
        let upload = |shift_x: i32, shift_y: i32| {
            let pixels: Vec<u32> = (0..SIDE * SIDE)
                .map(|index| {
                    let x = (index % SIDE) as i32 - shift_x;
                    let y = (index / SIDE) as i32 - shift_y;
                    // A one-pixel HUD line in screen space, outside the translation samples.
                    let gray = if (18..=22).contains(&(index % SIDE)) {
                        if index % SIDE == 20 { 255 } else { 0 }
                    } else if (38..=42).contains(&(index % SIDE)) {
                        // The old warp lands on background while the new sample stays on the object.
                        if shift_x != 0 { 255 } else if index % SIDE == 40 { 128 } else { 0 }
                    } else {
                        luminance(x, y)
                    };
                    0xff00_0000 | (gray * 0x0001_0101)
                })
                .collect();
            let (texture, srv, _) = ctx
                .create_rw_texture(SIDE, SIDE, DXGI_FORMAT_B8G8R8A8_UNORM)
                .unwrap();
            unsafe {
                ctx.context.UpdateSubresource(&texture, 0, None, pixels.as_ptr().cast(), SIDE * 4, 0);
            }
            srv
        };
        let prev = upload(0, 0);
        let curr = upload(4, -2);
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { pipeline.motion_tex.GetDesc(&mut desc) };
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let sample = |pipeline: &ComputePipeline, curr: &ID3D11ShaderResourceView, x: u32, y: u32| {
            let mut staging_desc = desc;
            staging_desc.Width = pipeline.flow_width;
            staging_desc.Height = pipeline.flow_height;
            let mut staging = None;
            unsafe { ctx.device.CreateTexture2D(&staging_desc, None, Some(&mut staging)).unwrap() };
            let staging = staging.unwrap();
            pipeline.dispatch_motion_est(&ctx, &prev, curr, SIDE, SIDE, 8).unwrap();
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            unsafe {
                ctx.context.CopyResource(&staging, &pipeline.motion_tex);
                ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
                let row = mapped.pData.cast::<u8>().add(y as usize * mapped.RowPitch as usize);
                let vector = row.cast::<[f32; 2]>().add(x as usize).read_unaligned();
                ctx.context.Unmap(&staging, 0);
                vector
            }
        };
        let low_scale = ComputePipeline::new_with_flow_scale(&ctx, SIDE, SIDE, 25).unwrap();
        // The 25% grid exceeds the tile cache. The 100% grid has a partial thread group.
        for candidate in [&low_scale, &pipeline] {
            let [x, y] = sample(candidate, &curr, candidate.flow_width / 2, candidate.flow_height / 2);
            assert!((x - 4.0).abs() <= 0.5 && (y + 2.0).abs() <= 0.5, "measured ({x}, {y})");
        }
        let (interpolated, _, interp_uav) = ctx
            .create_rw_texture(SIDE, SIDE, DXGI_FORMAT_B8G8R8A8_UNORM)
            .unwrap();
        pipeline
            .dispatch_frame_interp(&ctx, &prev, &curr, &interp_uav, SIDE, SIDE, 0.5)
            .unwrap();
        let interp_desc = D3D11_TEXTURE2D_DESC {
            Width: SIDE,
            Height: SIDE,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ..desc
        };
        let mut interp_staging = None;
        unsafe { ctx.device.CreateTexture2D(&interp_desc, None, Some(&mut interp_staging)).unwrap() };
        let interp_staging = interp_staging.unwrap();
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        let (mut warped_error, mut unwarped_error) = (0, 0);
        unsafe {
            ctx.context.CopyResource(&interp_staging, &interpolated);
            ctx.context.Map(&interp_staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
            for y in 56..72 {
                let row = mapped.pData.cast::<u8>().add(y as usize * mapped.RowPitch as usize);
                for x in 56..72 {
                    let actual = u32::from(*row.add(x as usize * 4));
                    let expected = luminance(x - 2, y + 1);
                    let unwarped = (luminance(x, y) + luminance(x - 4, y + 2)) / 2;
                    warped_error += expected.abs_diff(actual);
                    unwarped_error += expected.abs_diff(unwarped);
                }
            }
            ctx.context.Unmap(&interp_staging, 0);
        }
        assert!(warped_error * 2 < unwarped_error, "midpoint error {warped_error}, crossfade error {unwarped_error}");
        let [x, y] = sample(&pipeline, &prev, pipeline.flow_width - 2, pipeline.flow_height - 2);
        assert!(x.abs() <= 0.5 && y.abs() <= 0.5, "stationary frame measured ({x}, {y})");
        // Model background motion crossing the static HUD edge.
        let motion = vec![[4.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
        unsafe {
            ctx.context.UpdateSubresource(
                &pipeline.motion_tex, 0, None, motion.as_ptr().cast(), pipeline.flow_width * 8, 0,
            );
        }
        for (threshold, expected) in [(0.0, 0), (0.2, 255)] {
            pipeline
                .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, SIDE, 0.5, threshold)
                .unwrap();
            let (hud_pixel, occlusion_pixel) = unsafe {
                ctx.context.CopyResource(&interp_staging, &interpolated);
                ctx.context.Map(&interp_staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
                let row = mapped.pData.cast::<u8>().add(64 * mapped.RowPitch as usize);
            }
        }

        // Pass 1 (pyramid fine) or Pass 2 (single-pass fine):
        // The raw field also serves as scratch for the smaller guide search.
        let use_global = use_pyramid && use_history;
        let fine_params = MotionParams {
            frame_size: [w, h],
            flow_size,
            search_radius: clamped_radius,
            block_radius: 2,
            pass_mode: (if use_pyramid { 1 } else { 2 })
                | (u32::from(use_history) << 2)
                | (u32::from(use_low_seed) << 3)
                | (u32::from(use_global) << 4)
                | (u32::from(use_pyramid) << 5),
            coarse_stride,
        };
        if !use_pyramid {
            unsafe { ctx.context.ClearUnorderedAccessViewFloat(&self.global_motion.model_uav, &[0.0; 4]) };
        }
        if use_pyramid {
            // Only the camera fit needs the last motion field. Scroll can be measured on the first pair.
            let gm = &self.global_motion;
            let history_srv = guide.map_or(&self.motion_srv, |guide| &guide.motion_srv);
            ctx.update_constant_buffer(&self.motion_cb, &fine_params)?;
            unsafe {
                ctx.context.ClearUnorderedAccessViewUint(&gm.votes_uav, &[u32::MAX; 4]);
                ctx.context.CSSetConstantBuffers(0, Some(&[Some(self.motion_cb.clone())]));
                ctx.context.CSSetShaderResources(
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\motion_luma.hlsl:13:RWTexture2D<float2> LumaPair : register(u0);
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\motion_luma.hlsl:32:    LumaPair[tid.xy] = float2(dot(p, weights), 
dot(c, weights)) * 0.25f;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\global_motion.hlsl:39:#define SAMPLE_W 32u
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\global_motion.hlsl:40:#define SAMPLE_H 16u
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\global_motion.hlsl:41:#define SAMPLES (SAMPLE_W * SAMPLE_H)
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders\global_motion.hlsl:102:            uint2 at = min(uint2((float2(i % 
SAMPLE_W, i / SAMPLE_W) + jitter) * float2(FrameSize) / float2(SAMPLE_W, SAMPLE_H)), FrameSize - 1u);
diff --git a/D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl 
b/D:/flowscale-ab/frame_interp.h30b.hlsl
index 477a963..4177918 100644
--- a/D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/D:/flowscale-ab/frame_interp.h30b.hlsl
@@ -884,7 +884,31 @@ void main(uint3 tid : SV_DispatchThreadID)
         }
     }
 
-    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront)
+    const float HudTapMotion2 = 144.0f; // Fast warps can cross a whole HUD edge or gap.
+    const float HudTapStill = 0.25f; // Opposite-frame change at the tap, relative to its contrast (translucent HUD 
shows the backdrop).
+    const float HudTapContrast = 0.22f; // Require strong separation from both local endpoints and any peer tap.
+    bool hudTapBlocked = false;
+    [branch] if (UiThreshold > 0.0f && !layerFront && mvLen2 >= HudTapMotion2
+        && (prevValid * currValid == 0.0f || diff > HudTapContrast))
+    {
+        bool blockPrev = false;
+        bool blockCurr = false;
+        float prevContrast = min(length(prevSample.rgb - linearPrev.rgb), length(prevSample.rgb - linearCurr.rgb));
+        float currContrast = min(length(currSample.rgb - linearPrev.rgb), length(currSample.rgb - linearCurr.rgb));
+        [branch] if (prevValid > 0.0f && prevContrast > HudTapContrast)
+            blockPrev = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < HudTapStill * 
prevContrast;
+        [branch] if (currValid > 0.0f && currContrast > HudTapContrast)
+            blockCurr = length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < HudTapStill * 
currContrast;
+
+        hudTapBlocked = blockPrev || blockCurr;
+        if (hudTapBlocked)
+            warped = prevValid > 0.0f && !blockPrev ? prevSample
+                : currValid > 0.0f && !blockCurr ? currSample
+                : unwarped;
+    }
+
+    // The soft layer blend can mix a rejected source back in.
+    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront && !hudTapBlocked)
     {
         // Estimate the common screen-space layer from paired samples at each warp tap.
         // Transport only the endpoint's deviation from that layer across a stationary edge.
@@ -1003,7 +1027,7 @@ void main(uint3 tid : SV_DispatchThreadID)
         }
         // A layer verified at only one endpoint can leak into the unwarped fallback after it leaves or arrives.
         // The mostly-still tint path already handles hover and pointer transitions.
-        [branch] if (RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
+        [branch] if (!hudTapBlocked && RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
             && bestError == 0.11f && staticDiff > 0.12f
             && (diff > 0.035f || length(resolved.rgb - baseWarped.rgb) > 0.035f))
         {

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs'; 
"'$s=Get-Content $p; $s[2107..2143]; $s[2517..2534]; rg -n '"'GlobalModel|global_motion' 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl; Get-Content 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/motion_luma.hlsl -TotalCount 37" in D:\flowscale
 succeeded in 471ms:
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
        self.motion_radius.store(clamped_radius, Ordering::Relaxed);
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
            // Global layer model (zeroed when the last motion pass did not fit one).
16:Texture2D<float4> GlobalModel : register(t5); // global_motion.hlsl; texel 1 = scroll layer (0, tx, ty, w); zero 
when unused
430:    // fitted on changed pixels (global_motion.hlsl scroll model) is the moving layer's exact vector.
433:    float4 layer = GlobalModel.Load(int3(1, 0, 0));
625:            // Pure-tint frame (global_motion, Model texel 4 .w): nothing textured moved, so a coherent warp of
627:            bool flatTintFrame = GlobalModel.Load(int3(4, 0, 0)).w > 0.5f;
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;
    uint CoarseStride;
};
Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
SamplerState LinearClamp : register(s0);
RWTexture2D<float2> LumaPair : register(u0);

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (any(tid.xy >= FlowSize)) return;
    float2 uv = (float2(tid.xy) * 4.0f + 1.0f) / float2(FrameSize);
    float2 d = 1.0f / float2(FrameSize);
    const float3 weights = float3(0.2126f, 0.7152f, 0.0722f);
    float3 p = 0, c = 0;
    [unroll] for (int y = 0; y < 4; y += 2)
    {
        [unroll] for (int x = 0; x < 4; x += 2)
        {
            float2 at = uv + float2(x, y) * d;
            p += PrevFrame.SampleLevel(LinearClamp, at, 0).rgb;
            c += CurrFrame.SampleLevel(LinearClamp, at, 0).rgb;
        }
    }
    LumaPair[tid.xy] = float2(dot(p, weights), dot(c, weights)) * 0.25f;
}

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from math import floor
d=Path('D:/flowscale-dumps/20261128-194202')
def check(w,h,pixel):
 fw,fh=w//4,h//4
 def quarter(k,x,y):
  x=max(0,min(x,fw-1)); y=max(0,min(y,fh-1))
  return sum(pixel(k,4*x+i,4*y+j) for i in range(4) for j in range(4))/16
 def sample(k,x,y):
  xf=(x+.5)*fw/w-.5; yf=(y+.5)*fh/h-.5
  i,j=floor(xf),floor(yf); u,v=xf-i,yf-j
  return sum(quarter(k,i+a,j+b)*wa*wb for a,wa in [(0,1-u),(1,u)] for b,wb in [(0,1-v),(1,v)])
 changed=still=texture=0
 for idx in range(512):
  def point(k):
   hh=( (idx*4+k)*747796405+2891336453)&0xffffffff
   hh "'^= hh>>16; hh=(hh*2246822519)&0xffffffff; hh ''^= hh>>13
   return int((idx%32+(hh&1023)/1024)*w/32),int((idx//32+(hh>>10&1023)/1024)*h/16)
  x,y=max((point(k) for k in range(4)),key=lambda p:abs(sample(0,*p)-sample(1,*p)))
  a,b=(sample(k,x,y) for k in (0,1))
  dx,dy=[(sample(0,x+i,y+j)-a,sample(1,x+i,y+j)-b) for i,j in [(4,0),(0,4)]]
  if abs(a-b)>5.1:
   changed+=1
   diffs=[dx,dy]+[(sample(0,x+i,y+j)-a,sample(1,x+i,y+j)-b) for i,j in [(-4,0),(0,-4)]]
   texture+=sum(abs(u-v)>3 for u,v in diffs)>=2
  else: still+=abs(dx[0])+abs(dy[0])>7.65
 eff=still+(still/max(1,still+texture))**2*(512-changed-still)
 print(changed,still,texture,round(changed/(changed+eff),3))
for k in range(3):
 w,h=1920,939
 p=[(d/f'"'dump1_{i}_{w}x{h}.bgra').read_bytes() for i in (k,k+1)]
 def replay(k,x,y):
  x=min(w-1,max(0,x)); y=min(h-1,max(0,y)); i=(y*w+x)*4
  return sum(v*s for v,s in zip(p[k][i:i+3],(.0722,.7152,.2126)))
 check(w,h,replay)
def fixture(k,x,y):
 x=min(959,max(0,x)); y=min(539,max(0,y)); wy=y-k*60
 hh=((x//8)*374761393 "'^ (wy//8)*668265263)&0xffffffff
 hh=((hh''^(hh>>13))*1274126177)&0xffffffff
 b=173+(hh&255)%12 if wy<14 else 186+(hh&255)%27
 return (93*24+7*b+50)//100 if any((x-c)**2+(y-36)**2<=144 for c in [34,82,130,178]) else b
check(960,540,fixture)
'"'@ | python -" in D:\flowscale
 succeeded in 3005ms:
400 20 390 0.952
398 17 358 0.959
425 14 350 0.968
499 4 429 0.992

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/global_motion.hlsl'; "'$s=Get-Content $p; $s[208..247]; 
$s[294..326]; rg -n '"'DisplacedTap' "'$p; 
$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; "'$s=Get-Content $p; $s[444..490]' in 
D:\flowscale
 succeeded in 446ms:
}

uint Pack(float cost, uint index)
{
    return (min((uint)(cost * COST_SCALE), 131071u) << 15) | index;
}

void CoarseHypothesis(uint i, bool scroll, out float s, out float2 t)
{
    if (scroll)
    {
        s = 0.0f;
        uint j = i - SCROLL_GRID;
        t = i < SCROLL_GRID ? (float2(i % COARSE_T, i / COARSE_T) - 6.0f) * 8.0f
            : float2(0.0f, ((j & 1u) != 0u ? 1.0f : -1.0f) * (56.0f + 8.0f * float(j >> 1)));
        return;
    }
    s = 0.30f * pow(16.0f / 0.30f, float(i / (COARSE_T * COARSE_T)) / float(COARSE_S - 1u)); // 5.8% steps
    uint r = i % (COARSE_T * COARSE_T);
    t = (float2(r % COARSE_T, r / COARSE_T) - 6.0f) * 4.0f;
}

void FineHypothesis(uint i, bool scroll, out float s, out float2 t)
{
    if (scroll && i >= 81u)
    {
        // Second seed: the best vertical-only scroll. Thin text vanishes at quarter resolution, so the
        // coarse winner can be a repeated-row alias while the true wheel step is the best vertical one.
        CoarseHypothesis(Votes[uint2(6, 1)] & 32767u, true, s, t);
        t.y += float(i - 81u) - 8.0f;
        return;
    }
    CoarseHypothesis(Votes[uint2(0, scroll ? 1u : 0u)] & 32767u, scroll, s, t);
    s *= 1.0f + 0.006f * (float(i / 81u) - 5.0f);
    uint r = i % 81u;
    t += float2(r % 9u, r / 9u) - 4.0f;
}

void Coarse(uint3 tid, uint lane, bool scroll)
{
        if (scroll && h < count) // 98 hypotheses fit in bits 0..6.
            index |= (uint)(saturate(texCost) * 255.0f + 0.5f) << 7;
        InterlockedMin(Votes[uint2(slot, scroll ? 1u : 0u)], Pack(cost, index));
        if (scroll && h == count)
            InterlockedMin(Votes[uint2(3, 1)], Pack(texCost, ChangedTextured));
    }
}

[numthreads(256, 1, 1)]
void coarse(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Coarse(tid, lane, false); }

[numthreads(256, 1, 1)]
void fine(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Fine(tid, lane, false); }

[numthreads(256, 1, 1)]
void scroll_coarse(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Coarse(tid, lane, true); }

[numthreads(256, 1, 1)]
void scroll_fine(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Fine(tid, lane, true); }

// Plane model: a homography q = H p fitted from scratch each pair (no motion history), coarse to fine on
// box-filtered luma (1/16 -> 1/8 -> 1/4) with robust Gauss-Newton. Periodic texture (stud floors) aliases
// block matching even at moderate speeds; one perspective map of the whole ground plane does not.
// Parameters are in normalised coordinates n = (p - centre) / (width / 2):
// X = (1 + h0) n.x + h1 n.y + h2, Y = h3 n.x + (1 + h4) n.y + h5, Z = h6 n.x + h7 n.y + 1.
#define PLANE_STARTS 30u    // 3x3 translations (+-24 px), the coarse field's near and wide vectors on a 3x3 grid, 3 
history starts
#define HIST_FIRST 27u     // PlaneCandidates rows of the history starts (plane_history)
#define HIST_LAST 30u      // row of the last pair's map (plane_history)
#define HIST_SCAN 31u      // rows of the scanned scales (plane_history_scan), one per lane of a group
#define PLANE_DELTA 0.06f   // Huber threshold (luma)
#define PLANE_THREADS 128u  // per start: 45 accumulators + the 8x8 solve need the register room of 128 lanes
groupshared float PlaneH[8];
groupshared float PlaneRed[9 * PLANE_THREADS];
65:uint DisplacedTap(float2 contrast)
133:                    uint taps = DisplacedTap(right) + DisplacedTap(down) + DisplacedTap(left) + DisplacedTap(up);
    {
        // A still layer must exist nearby. On periodic texture a pan whose step is a multiple of the
        // period looks still pixel by pixel (stud floors), but its flow cells move and the pan explains
        // its pixels as well. Witnesses: still flow cells (exact zeros are rare at small search radii),
        // or pixels that standing still explains and the scroll does not (blind to small scrolls over
        // smooth backdrops).
        [unroll] for (int ry = -1; ry <= 1; ++ry)
            [unroll] for (int rx = -1; rx <= 1; ++rx)
            {
                int2 cell = nearestFlow + int2(rx, ry) * 3; // off-grid cells are not clamped (one cell, one vote)
                float2 cv = MotionVectors.Load(int3(clamp(cell, int2(0, 0), maxFlow), 0));
                stillCells += all(cell >= 0) && all(cell <= maxFlow) && dot(cv, cv) < 1.0f ? 1u : 0u;
            }
        const float2 ring8[8] = { float2(12, 0), float2(-12, 0), float2(0, 12), float2(0, -12),
                                  float2(9, 9), float2(-9, 9), float2(9, -9), float2(-9, -9) };
        [unroll] for (int k = 0; k < 8; ++k)
        {
            float2 x = uv + ring8[k] * invFrame;
            float3 p0 = PrevFrame.SampleLevel(LinearClamp, x, 0).rgb;
            float3 c0 = CurrFrame.SampleLevel(LinearClamp, x, 0).rgb;
            float3 c1 = CurrFrame.SampleLevel(LinearClamp, x + v, 0).rgb;
            stillCells += length(p0 - c0) < 0.04f && length(p0 - c1) > 0.08f ? 1u : 0u;
        }
    }
    float2 scrollPrev = uv - v * Alpha;
    float2 scrollCurr = uv + v * (1.0f - Alpha);
    float layerErr = 1.0f;
    bool texturedMatch = false;
    [branch] if (stillCells >= 2u || (scrollActive && sparseScroll))
    {
        layerErr = PairError(scrollPrev, scrollCurr, invFrame);
        // A whole row can scroll with no still flow cells nearby. Require text structure as corroboration.
        if (stillCells < 2u && layerErr < 0.04f)
        {
            float2 shape = StructureError(scrollPrev, scrollCurr, invFrame);
            texturedMatch = shape.y > 0.045f && shape.x < 0.035f + 0.25f * shape.y;
        }
    }
    [branch] if (stillCells >= 2u || texturedMatch)
    {
        // Only two motions exist here: still and the layer. Any other cell vector is an alias (the
        // aperture of a vertical stroke under vertical scroll) and is not trusted.
        // Score the exact taps each vector will draw (a near-match vector's score is not its own).
        float stillErr = PairError(uv, uv, invFrame);
        // A third motion (a cursor) is the vector 3+ cells of the 3x3 neighbourhood share besides still
        // and the layer (aperture aliases of strokes scatter); it is used where the layer does not verify.
        float2 cells[9];

codex
The saved replay reproduces the 0 / 233 / 737 counts. Most pair-2 outliers have near-zero flow nearby. I also found 
that exp51’s on-disk shader lacks the relative h30 veto, so I’ll check that h31 applies to both the on-disk shader and 
the saved h30-relative shader.
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$p='"'D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl'; "'$s=Get-Content $p; $s[718..736]; rg -n 
'"'"'^'"\\s*static const|const int2 .*\\[4\\]' "'$p; Get-ChildItem 
flowscale-hub/patches/h31-hud-fringe.patch,flowscale-hub/research/h31-codex-hud-fringe.md -ErrorAction 
SilentlyContinue' in D:\flowscale
 exited 1 in 439ms:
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
353:        const int2 repairDirs[4] = { int2(-2,0), int2(2,0), int2(0,-2), int2(0,2) };

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from difflib import unified_diff
from pathlib import Path

base = Path(\"D:/flowscale-ab/exp51\")
patch_path = Path(\"flowscale-hub/patches/h31-hud-fringe.patch\")
note_path = Path(\"flowscale-hub/research/h31-codex-hud-fringe.md\")
shader = \"crates/flowscale-gpu/shaders/frame_interp.hlsl\"
tests = \"crates/flowscale-gpu/src/lib.rs\"

def replace_once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new, 1)

def edit_shader(text):
    text = replace_once(text,
        \"    // The local background can agree\",
        \"    bool foregroundRecovered = false;\\n    // The local background can agree\")
    text = replace_once(text,
        \"            resolved = candidate;\\n            bestError = score;\",
        \"            resolved = candidate;\\n            foregroundRecovered = true;\\n            bestError = 
score;\")
    return replace_once(text,
        \"    OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);\",
        \"\"\"    // Agreeing fast taps can both miss the fringe of a translucent screen-fixed layer.
    const float HudFringeChangedShare = 0.50f;
    const float HudFringeFastMotion2 = 144.0f;
    const float HudFringeStillMotion2 = 4.0f;
    const float HudFringeMaxTapDiff = 0.04f;
    const float HudFringeMinEndpointDiff = 0.004f;
    const float HudFringeMaxEndpointDiff = 0.08f;
    const float HudFringeMinContrast = 0.30f;
    const float HudFringeRelativeChange = 0.20f;
    // Exact endpoint agreement is also what a moving object sees over a still backdrop.
    [branch] if (UiThreshold > 0.0f && "'!scrollActive && !layerFront && !foregroundRecovered
        && layer.x >= 1.0f + HudFringeChangedShare && mvLen2 >= HudFringeFastMotion2
        && prevValid * currValid > 0.0f && diff < HudFringeMaxTapDiff
        && staticDiff > HudFringeMinEndpointDiff && staticDiff < HudFringeMaxEndpointDiff)
    {
        float contrast = min(length(resolved.rgb - linearPrev.rgb), length(resolved.rgb - linearCurr.rgb));
        [branch] if (contrast > HudFringeMinContrast && staticDiff < HudFringeRelativeChange * contrast)
        {
            bool stillNearby = min(min(dot(mv00, mv00), dot(mv10, mv10)),
                                   min(dot(mv01, mv01), dot(mv11, mv11))) <= HudFringeStillMotion2;
            [branch] if (!stillNearby)
            {
                // The immediate four cells can all straddle the edge.
                const int2 offsets[4] = { int2(-2, 0), int2(2, 0), int2(0, -2), int2(0, 2) };
                [unroll] for (int i = 0; i < 4; ++i)
                {
                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
                    float2 nearby = MotionVectors.Load(int3(cell, 0));
                    stillNearby = stillNearby || dot(nearby, nearby) <= HudFringeStillMotion2;
                }
            }
            if (stillNearby)
                resolved = hudTarget;
        }
    }
    OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);""")

def edit_tests(text):
    start = text.index("    fn fast_camera_pitch_does_not_copy_static_hud_icons()")
    end = text.index("    #[test]", start)
    case = text[start:end]
    case = replace_once(case, """        const ICON: u32 = 24;""",
        """        const ICON: u32 = 24;
        const ICON_RADIUS: i32 = 12;
        const FRINGE: i32 = 6;""")
    case = replace_once(case, """        let is_icon = |x: i32, y: i32| {
            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= 12 * 12)
        };""", """        let inside_icon = |x: i32, y: i32, radius: i32| {
            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= radius * radius)
        };
        let is_icon = |x, y| inside_icon(x, y, ICON_RADIUS);""")
    case = replace_once(case, """                    let world_y = y - shift;
                    let mut hash = (x as u32 / 8).wrapping_mul(374_761_393)""",
        """                    // Include horizontal motion so this translation is not a vertical scroll fit.
                    let world_x = x - 2 * shift / 3;
                    let world_y = y - shift;
                    let mut hash = (world_x.div_euclid(8) as u32).wrapping_mul(374_761_393)""")
    case = replace_once(case, """                    let gray = if is_icon(x, y) {
                        ICON
                    } else if world_y < 14 {
                        173 + noise % 12
                    } else {
                        186 + noise % 27
                    };""", """                    let backdrop = if world_y < 14 { 173 + noise % 9 } else { 191 + 
noise % 22 };
                    let gray = if is_icon(x, y) {
                        (93 * ICON + 7 * backdrop + 50) / 100
                    } else {
                        backdrop
                    };""")
    case = replace_once(case,
        "        let (mut ghost_px, mut unpinned_px) = (0usize, 0usize);",
        "        let (mut ghost_px, mut unpinned_px) = (0usize, 0usize);'"\\n        let mut max_fringe_error = 0;\")
    case = replace_once(case, \"\"\"                    unpinned_px += usize::from(mid.abs_diff(ICON as i32) > 
1);\"\"\",
        \"\"\"                    let in_place = (p + q + 1) / 2;
                    let error = mid.abs_diff(in_place);
                    if inside_icon(x, y, ICON_RADIUS - FRINGE) {
                        unpinned_px += usize::from(error > 2);
                    } else {
                        max_fringe_error = max_fringe_error.max(error);
                    }\"\"\")
    case = replace_once(case, \"\"\"        assert_eq"'!(unpinned_px, 0, "HUD pixels moved or changed colour");""",
        """        assert_eq!(unpinned_px, 0, "HUD interior moved or changed colour");
        assert!(max_fringe_error <= 12, "HUD fringe differs by up to {max_fringe_error} luma");""")
    return text[:start] + case + text[end:]

parts = []
for name, edit in [(shader, edit_shader), (tests, edit_tests)]:
    before = (base / name).read_text(encoding="utf-8")
    after = edit(before)
    parts.append(f"diff --git a/{name} b/{name}'"\\n\")
    parts.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True),
                              fromfile=f\"a/{name}\", tofile=f\"b/{name}\"))
note = \"\"\"# h31: Translucent HUD fringe

The saved h30-relative F8 replay reproduces 0 / 233 / 737 outliers in the requested
band. In pair 2, the agreeing sky taps bypass both the h30 tap veto and the
unreliable-warp pin; the destination RGB changes slightly because the HUD is translucent.

Pin to the in-place blend only after foreground recovery has had its normal chance.
Require a broadly changing frame, valid agreeing fast taps, small **nonzero** endpoint
change, and >0.30 RGB separation from both endpoints. Reuse the four bilinear flow
cells for a <=2 px still witness; only on a miss, check four cells two steps away.
This uses at most four added texture loads and leaves scrolling and accepted moving
foreground untouched. No patch-error scan, new resource, or layout change.

CPU check on the saved pair-2 pixels: 626/737 have a <=2 px witness in the original
four cells. Using saved output RGB as a proxy for resolved RGB, 617/737 pass the
static-change and contrast gates; the four fallback taps cover all 50 of those
that lack an immediate witness. These are candidate counts, not corrected replay
counts; they do not account for per-pixel tap validity, agreement, or ownership.

Expected, not measured:
- fg_orbit: can help a screen-fixed avatar fringe with small but nonzero endpoint
  changes and still support. Exactly opaque, unchanged avatar pixels are excluded.
- fg_quality: fast, high-contrast hud_panel fringes can benefit; slower CS2 text
  stays below the motion gate. Coherent scrolling content keeps its existing path.
- fg_menu: scroll-owned pixels are excluded. A cursor on the unchanged menu
  backdrop fails the nonzero-change gate; verified moving foreground still wins.
- fg_spikes: fast motion alone cannot pin. Check disocclusions for false positives
  where changed scenery happens to agree and the nearby flow is nearly still.
- Static camera, fast object: identical uncovered background fails the nonzero
  change gate even if both taps hit the object. The frame-share gate also screens
  sparse movement; noisy backgrounds and large moving objects are residual risks.

The GPU test now composites 93%-opaque icons and checks the inner 6 px fringe
against the midpoint crossfade (<=12 luma). The on-disk exp51 shader lacked h30;
the h31 hunks also apply to the saved relative-h30 shader without altering its veto.
No cargo, fxc, GPU replay, or benchmark run; compile and pre/post quality are unverified.
\"\"\"
assert len(note.splitlines()) <= 40
patch_path.write_text(\"\".join(parts), encoding=\"utf-8\", newline=\"\\n\")
note_path.write_text(note, encoding=\"utf-8\", newline=\"\\n\")
'@ | python -" in D:\flowscale
 succeeded in 453ms:
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git apply --check --verbose 
D:/flowscale/flowscale-hub/patches/h31-hud-fringe.patch' in D:\flowscale-ab\exp51
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git apply --stat flowscale-hub/patches/h31-hud-fringe.patch; 
(Get-Content flowscale-hub/research/h31-codex-hud-fringe.md).Count; Get-Content 
flowscale-hub/patches/h31-hud-fringe.patch -TotalCount 85' in D:\flowscale
 succeeded in 307ms:
Checking patch crates/flowscale-gpu/shaders/frame_interp.hlsl...
Hunk #1 succeeded at 971 (offset 24 lines).
Hunk #2 succeeded at 1024 (offset 24 lines).
Hunk #3 succeeded at 1061 (offset 24 lines).
Checking patch crates/flowscale-gpu/src/lib.rs...

 succeeded in 549ms:
 crates/flowscale-gpu/shaders/frame_interp.hlsl |   37 ++++++++++++++++++++++++
 crates/flowscale-gpu/src/lib.rs                |   32 ++++++++++++++-------
 2 files changed, 59 insertions(+), 10 deletions(-)
36
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -947,6 +947,7 @@
         && length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < 0.002f)
         staticMask = 1.0f;
     float4 resolved = lerp(warped, hudTarget, layerFront ? 0.0f : staticMask);
+    bool foregroundRecovered = false;
     // The local background can agree in both frames even when a different layer passes over it at the midpoint.
     [branch] if (projectedSize.y == 3u * flowSize.y && !scrollActive
         && !(layer.x >= 1.85f && staticDiff < 0.002f))
@@ -999,6 +1000,7 @@
                     continue;
             }
             resolved = candidate;
+            foregroundRecovered = true;
             bestError = score;
         }
         // A layer verified at only one endpoint can leak into the unwarped fallback after it leaves or arrives.
@@ -1035,5 +1037,40 @@
             }
         }
     }
+    // Agreeing fast taps can both miss the fringe of a translucent screen-fixed layer.
+    const float HudFringeChangedShare = 0.50f;
+    const float HudFringeFastMotion2 = 144.0f;
+    const float HudFringeStillMotion2 = 4.0f;
+    const float HudFringeMaxTapDiff = 0.04f;
+    const float HudFringeMinEndpointDiff = 0.004f;
+    const float HudFringeMaxEndpointDiff = 0.08f;
+    const float HudFringeMinContrast = 0.30f;
+    const float HudFringeRelativeChange = 0.20f;
+    // Exact endpoint agreement is also what a moving object sees over a still backdrop.
+    [branch] if (UiThreshold > 0.0f && !scrollActive && !layerFront && !foregroundRecovered
+        && layer.x >= 1.0f + HudFringeChangedShare && mvLen2 >= HudFringeFastMotion2
+        && prevValid * currValid > 0.0f && diff < HudFringeMaxTapDiff
+        && staticDiff > HudFringeMinEndpointDiff && staticDiff < HudFringeMaxEndpointDiff)
+    {
+        float contrast = min(length(resolved.rgb - linearPrev.rgb), length(resolved.rgb - linearCurr.rgb));
+        [branch] if (contrast > HudFringeMinContrast && staticDiff < HudFringeRelativeChange * contrast)
+        {
+            bool stillNearby = min(min(dot(mv00, mv00), dot(mv10, mv10)),
+                                   min(dot(mv01, mv01), dot(mv11, mv11))) <= HudFringeStillMotion2;
+            [branch] if (!stillNearby)
+            {
+                // The immediate four cells can all straddle the edge.
+                const int2 offsets[4] = { int2(-2, 0), int2(2, 0), int2(0, -2), int2(0, 2) };
+                [unroll] for (int i = 0; i < 4; ++i)
+                {
+                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
+                    float2 nearby = MotionVectors.Load(int3(cell, 0));
+                    stillNearby = stillNearby || dot(nearby, nearby) <= HudFringeStillMotion2;
+                }
+            }
+            if (stillNearby)
+                resolved = hudTarget;
+        }
+    }
     OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);
 }
diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
--- a/crates/flowscale-gpu/src/lib.rs
+++ b/crates/flowscale-gpu/src/lib.rs
@@ -4296,28 +4296,32 @@
         const W: u32 = 960;
         const H: u32 = 540;
         const ICON: u32 = 24;
+        const ICON_RADIUS: i32 = 12;
+        const FRINGE: i32 = 6;
         const MAIN_GHOST_PX: usize = 4_302 + 786; // Reported main F8 replay, pairs 1 and 2.
         let pipeline = ComputePipeline::new_with_flow_scale(&ctx, W, H, 100).unwrap();
-        let is_icon = |x: i32, y: i32| {
-            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= 12 * 12)
-        };
+        let inside_icon = |x: i32, y: i32, radius: i32| {
+            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= radius * radius)
+        };
+        let is_icon = |x, y| inside_icon(x, y, ICON_RADIUS);
         let frame = |shift: i32| -> Vec<u32> {
             (0..W * H)
                 .map(|i| {
                     let (x, y) = ((i % W) as i32, (i / W) as i32);
+                    // Include horizontal motion so this translation is not a vertical scroll fit.
+                    let world_x = x - 2 * shift / 3;
                     let world_y = y - shift;

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'HudTapStill|fast_camera_pitch_does_not_copy_static_hud_icons|float4 resolved = ' 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl 
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs; git diff --no-index --stat 
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl D:/flowscale-ab/frame_interp.h30b.hlsl" in 
D:\flowscale
 succeeded in 0ms:
D:/flowscale-ab/exp51/crates/flowscale-gpu/src/lib.rs:4294:    fn fast_camera_pitch_does_not_copy_static_hud_icons() {
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:888:    const float HudTapStill = 0.25f; // 
Opposite-frame change at the tap, relative to its contrast (translucent HUD shows the backdrop).
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:899:            blockPrev = length(prevSample.rgb 
- CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < HudTapStill * prevContrast;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:901:            blockCurr = length(currSample.rgb 
- PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < HudTapStill * currContrast;
D:/flowscale-ab/exp51/crates/flowscale-gpu/shaders/frame_interp.hlsl:973:    float4 resolved = lerp(warped, hudTarget, 
layerFront ? 0.0f : staticMask);

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'fn 
fast_camera_pitch|fg_orbit\\.exe|fg_(quality|menu|spikes)\\.exe' flowscale-hub/STATE.md -m 2" in D:\flowscale
 succeeded in 259ms:
4:- **Verify & Bench:** `flowscale-hub/verify.ps1`; full gate `flowscale-hub/loop.ps1` (`-Baseline` / `-Quick`) vs 
`bench/baseline.json`; `fg_quality.exe`, `fg_session_sim --attach simflick`, `flowscale.exe --bench`.

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import re

patch = Path('flowscale-hub/patches/h31-hud-fringe.patch')
note = Path('flowscale-hub/research/h31-codex-hud-fringe.md')
base = Path('D:/flowscale-ab/exp51')
parts = []
for section in patch.read_text(encoding='utf-8').split('diff --git ')[1:]:
    header, *body = section.splitlines(keepends=True)
    a, b = header.strip().split()
    source = (base/b[2:]).read_text(encoding='utf-8').splitlines(keepends=True)
    if b.endswith('.hlsl'):
        reference = Path('D:/flowscale-ab/frame_interp.h30b.hlsl').read_text(encoding='utf-8')
        assert ''.join(source) == reference and 'HudTapStill = 0.25f' in reference
    pending = source.copy()
    hunk = []
    def apply(lines, chunk):
        before = [line[1:] for line in chunk if line[0] in ' -']
        after = [line[1:] for line in chunk if line[0] in ' +']
        hits = [i for i, line in enumerate(lines) if line == before[0] and lines[i:i+len(before)] == before]
        assert len(hits) == 1, hits
        at = hits[0]
        lines[at:at+len(before)] = after
    for line in body[2:]:
        if line.startswith('@@'):
            if hunk:
                apply(pending, hunk)
            hunk = []
        else:
            hunk.append(line)
    apply(pending, hunk)
    parts.append('diff --git ' + header)
    parts.extend(unified_diff(source, pending, fromfile=a, tofile=b))
patch.write_text(''.join(parts), encoding='utf-8', newline='\\n')

content = note.read_text(encoding='utf-8')
before = '''against the midpoint crossfade (<=12 luma). The on-disk exp51 shader lacked h30;
the h31 hunks also apply to the saved relative-h30 shader without altering its veto.'''
after = '''against the midpoint crossfade (<=12 luma). The final on-disk exp51 shader matches
the saved relative-h30 shader. This patch leaves its tap veto unchanged.'''
assert content.count(before) == 1
content = content.replace(before,after)
assert len(content.splitlines()) == 36
note.write_text(content, encoding='utf-8', newline='\\n')
'@ | python -" in D:\flowscale
 succeeded in 450ms:
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
p = Path('flowscale-hub/patches/h31-hud-fringe.patch')
s = p.read_text(encoding='utf-8')
before = '+            [34, 82, 130, 178].iter().any(|&cx| (x - cx).pow(2) + (y - 36).pow(2) <= radius * radius)'
after = '+            [38, 86, 134, 182].iter().any(|&cx| (x - cx).pow(2) + (y - 48).pow(2) <= radius * radius)'
assert s.count(before) == 1
p.write_text(s.replace(before, after), encoding='utf-8', newline='\\n')
'@ | python -" in D:\flowscale
 succeeded in 457ms:
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git apply --check --verbose --whitespace=error-all 
D:/flowscale/flowscale-hub/patches/h31-hud-fringe.patch' in D:\flowscale-ab\exp51
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$n=(Get-Content 
flowscale-hub/research/h31-codex-hud-fringe.md).Count; if ($n -gt 40) { throw "Note too long: $n" }; "Note: $n lines"; 
git apply --stat flowscale-hub/patches/h31-hud-fringe.patch' in D:\flowscale
 succeeded in 282ms:
Checking patch crates/flowscale-gpu/shaders/frame_interp.hlsl...
Checking patch crates/flowscale-gpu/src/lib.rs...

 succeeded in 479ms:
Note: 36 lines
 crates/flowscale-gpu/shaders/frame_interp.hlsl |   37 ++++++++++++++++++++++++
 crates/flowscale-gpu/src/lib.rs                |   32 ++++++++++++++-------
 2 files changed, 59 insertions(+), 10 deletions(-)

codex
Wrote only the [h31 patch](D:/flowscale/flowscale-hub/patches/h31-hud-fringe.patch) and the [36-line research 
note](D:/flowscale/flowscale-hub/research/h31-codex-hud-fringe.md).

The patch uses up to four extra flow loads to identify translucent HUD fringes. It leaves identical-endpoint pixels 
and verified moving foreground alone. The extended test checks the inner 6 px of each icon against the in-place blend, 
with a 12-luma tolerance.

`git apply --check --whitespace=error-all` passed against exp51. No Cargo, FXC, or GPU programs ran; compile 
cleanliness and corrected replay counts remain unverified.
tokens used
98,522
Wrote only the [h31 patch](D:/flowscale/flowscale-hub/patches/h31-hud-fringe.patch) and the [36-line research note](D:/flowscale/flowscale-hub/research/h31-codex-hud-fringe.md).

The patch uses up to four extra flow loads to identify translucent HUD fringes. It leaves identical-endpoint pixels and verified moving foreground alone. The extended test checks the inner 6 px of each icon against the in-place blend, with a 12-luma tolerance.

`git apply --check --whitespace=error-all` passed against exp51. No Cargo, FXC, or GPU programs ran; compile cleanliness and corrected replay counts remain unverified.

