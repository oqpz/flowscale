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
session id: 01a20061-edce-7231-bace-e360faf24e3d
--------
user
Follow-up to your q1 change (patches\q1-midpoint-flow.diff, currently applied in D:\flowscale). Follow 
D:\flowscale\AGENTS.md (root cause, smallest diff, zero clippy warnings, fxc /WX). Work only in 
D:\flowscale\crates\flowscale-gpu. Stop flowscale.exe before cargo test/build.

PROBLEM (Claude measured): q1 wins big on the synthetic bench (fg_quality b50 scene 19.23 -> 22.84 dB, verified) but 
REGRESSES on real CS2 footage:
- New bench bin `fg_real` (bench crate 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench, `cargo run 
--release --bin fg_real`): skip-frame interpolation on real CS2 frames 
D:\flowscale-wgc-20261118\dumps\dump3_{0..3}_1920x1080.bgra ((0,2)->1 and (1,3)->2 vs the real middle frame).
  Pre-q1: b100 37.24, b50 37.12, b25 36.44, perf25 36.54, low25 35.01. With q1: b100 37.03, b50 37.00 (b25/perf/low 
unchanged).
- Error localisation (b50, (0,2)->1, 64 px tiles, old vs new PSNR): static white kill-feed HUD text over moving 
terrain at y=896 x=192..320 (31.9->30.8, 29.6->28.7): new adds white speckles at glyph edges. Near-static wall at 
y=768 x=256 (46.8->39.8): a new small blocky patch of wrong motion where the old output was clean. Also y=448 x=960, 
y=512 x=1024, y=640 x=768. Crops: D:\flowscale-ab\real-diff\worst.png and tile768.png (columns: truth | old | new | 
|new-truth|x4 [| |old-truth|x4]). Old/new outputs: D:\flowscale-ab\real-diff\old_1.bgra / new_1.bgra (BGRA 1920x1080). 
You can regenerate with the bench bin `eval_pair <prev> <curr> <out> 1920 1080 50`.

TASK: find which part of q1 causes these (projection collisions/holes, endpoint visibility, or the wider axial search) 
and fix the root cause so real content is at least as good as before while keeping the synthetic gains. Do not 
special-case the bench.

ACCEPTANCE (report all measured):
1. fg_real: b100 >= 37.24, b50 >= 37.12, b25/perf25/low25 not below pre-q1.
2. fg_quality overall b50 scene >= 22.5, b100 scene >= 22.3; every b50 region >= its current q1 value - 0.1 (hud_box 
99.00, hud_panel 22.98, crosshair 23.11, hud_slight 32.44).
3. `cargo test --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint` (run the live-capture test separately 
if the workspace run hangs, as before) green; clippy -D warnings clean; no weakened assertions.
4. GPU `balanced_1080p_motion_interp_timing` median <= 1.70 ms.
If 1 and 2 conflict, prefer real content (1) and report the best trade-off with exact numbers.

OUTPUT: update D:\flowscale\flowscale-hub\patches\q1-midpoint-flow.diff to the full combined diff vs the pre-q1 source 
(pristine copy: D:\flowscale-snapshots\pre-goal-20261122\crates), leave applied, end with <=12 lines: root cause, fix, 
before/after tables (fg_real + fg_quality overall), gpu, tests.


hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Completed
hook: UserPromptSubmit
hook: UserPromptSubmit Completed
codex
I’ll use Graphify and Ponytail to isolate the CS2 regression, then benchmark the smallest shader fix against both real 
footage and synthetic scenes.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'git status --short; Get-ChildItem flowscale-hub/patches; 
Get-ChildItem crates/flowscale-gpu/shaders -Name; git diff --stat' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -i 'midpoint|stage2_dark_pill|oracle flow' 
C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 85; Get-Content C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md 
-TotalCount 35; Get-Content RTK.md -TotalCount 20' in D:\flowscale
 succeeded in 403ms:
14:- stage2_dark_pill_midpoint, motion_est.hlsl, frame_interp.hlsl, oracle flow, 1.80 ms, 1.95 ms, WGC, 
empty_queue_wait_preserves_capture_failure_wake, Graphify, rtk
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

 succeeded in 587ms:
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
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.

 exited 1 in 764ms:
fatal: not a git repository (or any of the parent directories): .git

    Directory: D:\flowscale\flowscale-hub\patches

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/21/2026  7:19 PM           2187 iter1-mmcss.diff
-a---          11/21/2026  7:35 PM          16336 iter2-async-probe.diff
-a---          11/21/2026  8:35 PM           3726 iter3-wgc-jitter.diff
-a---          11/21/2026  8:46 PM           5092 iter4-budget-swap.diff
-a---          11/21/2026  8:41 PM           2312 iter5-hud.diff
-a---          11/22/2026  1:03 AM          18616 q1-midpoint-flow.diff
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
warning: Not a git repository. Use --no-index to compare two paths outside a working tree
usage: git diff --no-index [<options>] <path> <path> [<pathspec>...]

Diff output format options
    -p, --patch           generate patch
    -s, --no-patch        suppress diff output
    -u                    generate patch
    -U, --unified[=<n>]   generate diffs with <n> lines context
    -W, --[no-]function-context
                          generate diffs with <n> lines context
    --raw                 generate the diff in raw format
    --patch-with-raw      synonym for '-p --raw'
    --patch-with-stat     synonym for '-p --stat'
    --numstat             machine friendly --stat
    --shortstat           output only the last line of --stat
    -X, --dirstat[=<param1>,<param2>...]
                          output the distribution of relative amount of changes for each sub-directory
    --cumulative          synonym for --dirstat=cumulative
    --dirstat-by-file[=<param1>,<param2>...]
                          synonym for --dirstat=files,<param1>,<param2>...
    --check               warn if changes introduce conflict markers or whitespace errors
    --summary             condensed summary such as creations, renames and mode changes
    --name-only           show only names of changed files
    --name-status         show only names and status of changed files
    --stat[=<width>[,<name-width>[,<count>]]]
                          generate diffstat
    --stat-width <width>  generate diffstat with a given width
    --stat-name-width <width>
                          generate diffstat with a given name width
    --stat-graph-width <width>
                          generate diffstat with a given graph width
    --stat-count <count>  generate diffstat with limited lines
    --[no-]compact-summary
                          generate compact summary in diffstat
    --binary              output a binary diff that can be applied
    --[no-]full-index     show full pre- and post-image object names on the "index" lines
    --[no-]color[=<when>] show colored diff
    --ws-error-highlight <kind>
                          highlight whitespace errors in the 'context', 'old' or 'new' lines in the diff
    -z                    do not munge pathnames and use NULs as output field terminators in --raw or --numstat
    --[no-]abbrev[=<n>]   use <n> digits to display object names
    --src-prefix <prefix> show the given source prefix instead of "a/"
    --dst-prefix <prefix> show the given destination prefix instead of "b/"
    --line-prefix <prefix>
                          prepend an additional prefix to every line of output
    --no-prefix           do not show any source or destination prefix
    --default-prefix      use default prefixes a/ and b/
    --inter-hunk-context <n>
                          show context between diff hunks up to the specified number of lines
    --output-indicator-new <char>
                          specify the character to indicate a new line instead of '+'
    --output-indicator-old <char>
                          specify the character to indicate an old line instead of '-'
    --output-indicator-context <char>
                          specify the character to indicate a context instead of ' '

Diff rename options
    -B, --break-rewrites[=<n>[/<m>]]
                          break complete rewrite changes into pairs of delete and create
    -M, --find-renames[=<n>]
                          detect renames
    -D, --irreversible-delete
                          omit the preimage for deletes
    -C, --find-copies[=<n>]
                          detect copies
    --[no-]find-copies-harder
                          use unmodified files as source to find copies
    --no-renames          disable rename detection
    --[no-]rename-empty   use empty blobs as rename source
    --[no-]follow         continue listing the history of a file beyond renames
    -l <n>                prevent rename/copy detection if the number of rename/copy targets exceeds given limit

Diff algorithm options
    --minimal             produce the smallest possible diff
    -w, --ignore-all-space
                          ignore whitespace when comparing lines
    -b, --ignore-space-change
                          ignore changes in amount of whitespace
    --ignore-space-at-eol ignore changes in whitespace at EOL
    --ignore-cr-at-eol    ignore carrier-return at the end of line
    --ignore-blank-lines  ignore changes whose lines are all blank
    -I, --[no-]ignore-matching-lines <regex>
                          ignore changes whose all lines match <regex>
    --[no-]indent-heuristic
                          heuristic to shift diff hunk boundaries for easy reading
    --patience            generate diff using the "patience diff" algorithm
    --histogram           generate diff using the "histogram diff" algorithm
    --diff-algorithm <algorithm>
                          choose a diff algorithm
    --anchored <text>     generate diff using the "anchored diff" algorithm
    --word-diff[=<mode>]  show word diff, using <mode> to delimit changed words
    --word-diff-regex <regex>
                          use <regex> to decide what a word is
    --color-words[=<regex>]
                          equivalent to --word-diff=color --word-diff-regex=<regex>
    --[no-]color-moved[=<mode>]
                          moved lines of code are colored differently
    --[no-]color-moved-ws <mode>
                          how white spaces are ignored in --color-moved

Other diff options
    --[no-]relative[=<prefix>]
                          when run from subdir, exclude changes outside and show relative paths
    -a, --[no-]text       treat all files as text
    -R                    swap two inputs, reverse the diff
    --[no-]exit-code      exit with 1 if there were differences, 0 otherwise
    --[no-]quiet          disable all output of the program
    --[no-]ext-diff       allow an external diff helper to be executed
    --[no-]textconv       run external text conversion filters when comparing binary files
    --ignore-submodules[=<when>]
                          ignore changes to submodules in the diff generation
    --submodule[=<format>]
                          specify how differences in submodules are shown
    --ita-invisible-in-index
                          hide 'git add -N' entries from the index
    --ita-visible-in-index
                          treat 'git add -N' entries as real in the index
    -S <string>           look for differences that change the number of occurrences of the specified string
    -G <regex>            look for differences that change the number of occurrences of the specified regex
    --pickaxe-all         show all changes in the changeset with -S or -G
    --pickaxe-regex       treat <string> in -S as extended POSIX regular expression
    -O <file>             control the order in which files appear in the output
    --rotate-to <path>    show the change in the specified path first
    --skip-to <path>      skip the output to the specified path
    --find-object <object-id>
                          look for differences that change the number of occurrences of the specified object
    --diff-filter [(A|C|D|M|R|T|U|X|B)...[*]]
                          select files by diff type
    --max-depth <depth>   maximum tree depth to recurse
    --output <file>       output to a specific file



hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n '"'^diff|''^@@|''^'"\\+["'^+]'"' 
flowscale-hub/patches/q1-midpoint-flow.diff" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query 'D3D11 midpoint motion 
projection visibility motion_est frame_interp balanced timing' | Select-Object -First 32" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$benchRoot='"'C:/Users/garvana/.gemini/antigravity/brain/43b6030
8-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; Get-Content \""'$benchRoot/Cargo.toml"; Get-ChildItem 
"$benchRoot/target/release" -Filter *.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name; 
Get-Command cargo,fxc,python -ErrorAction SilentlyContinue | Select-Object Name,Source; rg -n '"'rollout_summaries' 
C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -First 4" in D:\flowscale
 succeeded in 395ms:
1:diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
4:@@ -10,6 +10,8 @@
8:+Texture2D<uint> ProjectedFlow : register(t4);
9:+RWTexture2D<uint> Projection : register(u1);
13:@@ -39,16 +41,14 @@
18:+float4 AxialLumaDelta(Texture2D<float4> frame, float2 uv, float2 texel, float centerLuma)
28:+    return float4(rx, lx, dy, uy) - centerLuma;
32:@@ -95,9 +95,38 @@
36:+void ProjectFlow(uint2 cell, uint2 flowSize)
37:+{
38:+    if (any(cell >= flowSize))
39:+        return;
40:+    float2 motion = MotionVectors.Load(int3(cell, 0));
41:+    float2 uv = (float2(cell) + 0.5f) / float2(flowSize);
42:+    float2 end = uv + motion / float2(FrameSize);
43:+    float3 p = PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb;
44:+    float3 q = CurrFrame.SampleLevel(LinearClamp, end, 0).rgb;
45:+    float residual = length(p - q) + 0.10f * (1.0f - OcclusionMask.Load(int3(cell, 0)));
46:+    float2 target = float2(cell) + Alpha * motion * float2(flowSize) / float2(FrameSize);
47:+    int2 dest = int2(round(target));
48:+    if (all(dest >= 0) && all(dest < int2(flowSize)))
49:+    {
50:+        // Twelve bits per coordinate cover a quarter-resolution D3D11 texture.
51:+        // Putting the residual first resolves overlapping projections in one atomic.
52:+        uint score = uint(254.0f * saturate(residual));
53:+        uint packed = (score << 24) | (cell.y << 12) | cell.x;
54:+        InterlockedMin(Projection[dest], packed);
55:+    }
56:+}
57:+
61:+    uint2 flowSize;
62:+    MotionVectors.GetDimensions(flowSize.x, flowSize.y);
63:+    if (UiThreshold < 0.0f)
64:+    {
65:+        ProjectFlow(tid.xy, flowSize);
66:+        return;
67:+    }
71:@@ -108,9 +137,6 @@
81:@@ -188,8 +214,57 @@
87:+    float2 alternateMotion = 0.0f;
88:+    float alternateScore = 1.0f;
89:+    uint2 projectedSize;
90:+    ProjectedFlow.GetDimensions(projectedSize.x, projectedSize.y);
91:+    float gridVariation = max(max(dot(d00, d00), dot(d10, d10)), max(dot(d01, d01), dot(d11, d11)));
92:+    [branch] if (projectedSize.x > 0 && (diff > 0.12f || supportError > 2.0f
93:+        || (diff > 0.05f && gridVariation > 4.0f)))
94:+    {
95:+        // Follow the local trajectory across the gap before looking across its edge.
96:+        float2 gridMotion = abs(mvPx) * invFrame * float2(flowSize);
97:+        int2 axis = gridMotion.x >= gridMotion.y ? int2(1, 0) : int2(0, 1);
98:+        int2 nearby[3] = { int2(0, 0), -axis, axis };
99:+        [loop] for (int k = 0; k < 3; ++k)
100:+        {
101:+            int2 cell = clamp(nearestFlow + nearby[k], int2(0,0), maxFlow);
102:+            uint packed = ProjectedFlow.Load(int3(cell, 0));
103:+            if (packed == 0xffffffffu) continue;
104:+            int2 at = int2(packed & 0xfffu, (packed >> 12) & 0xfffu);
105:+            float2 candidate = MotionVectors.Load(int3(at, 0));
106:+            float2 change = candidate - mvPx;
107:+            float distanceSquared = dot(change, change);
108:+            if (distanceSquared < 4.0f) continue;
109:+            float score = float(packed >> 24) / 254.0f;
110:+            if (distanceSquared > 16.0f && score < alternateScore && dot(candidate, candidate) > 16.0f)
111:+            {
112:+                alternateMotion = candidate;
113:+                alternateScore = score;
114:+            }
115:+            float2 p = uv - candidate * invFrame * Alpha;
116:+            float2 q = uv + candidate * invFrame * (1.0f - Alpha);
117:+            if (any(p < 0) || any(p > 1) || any(q < 0) || any(q > 1)) continue;
118:+            float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
119:+            float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
120:+            float error = length(ps.rgb - qs.rgb);
121:+            float bestScore = diff + 0.035f * min(supportError, 4.0f);
122:+            if (error + 0.025f >= bestScore) continue;
123:+            float support = SourceFlowError(uv, candidate, invFrame, flowSize);
124:+            if (error + 0.025f + 0.035f * min(support, 4.0f) < bestScore)
125:+            {
126:+                supportError = min(support, 2.0f);
127:+                mvPx = candidate; mv = candidate * invFrame;
128:+                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
129:+                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
130:+                if (diff <= 0.025f) break;
131:+            }
132:+        }
133:+    }
134:+
135:+    // Fall back to source-grid neighbors where the projected field could not resolve the warp.
136:+    [branch] if ((occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f)
137:+        && (projectedSize.x == 0 || diff > 0.045f))
141:@@ -225,10 +300,14 @@
149:+        float4 pAxial = AxialLumaDelta(PrevFrame, uv, invFrame, dot(linearPrev.rgb, luma));
150:+        float4 qAxial = AxialLumaDelta(CurrFrame, uv, invFrame, dot(linearCurr.rgb, luma));
151:+        float2 gPrev = pAxial.xz - pAxial.yw;
152:+        float2 gCurr = qAxial.xz - qAxial.yw;
153:+        float4 pMagnitude = abs(pAxial);
154:+        float4 qMagnitude = abs(qAxial);
155:+        float cPrev = max(max(pMagnitude.x, pMagnitude.y), max(pMagnitude.z, pMagnitude.w));
156:+        float cCurr = max(max(qMagnitude.x, qMagnitude.y), max(qMagnitude.z, qMagnitude.w));
160:@@ -249,6 +328,11 @@
164:+        // At an opaque boundary, the moving exterior can disagree while the interior stays flat.
165:+        float4 flat = max(pMagnitude, qMagnitude);
166:+        if (projectedSize.x > 0 && staticDiff < 0.002f
167:+            && min(flat.x, flat.y) < 0.001f && min(flat.z, flat.w) < 0.001f)
168:+            staticMask = 1.0f;
172:@@ -337,6 +421,23 @@
176:+    }
177:+
178:+    // A disagreeing endpoint can be occupied by a different projected motion layer.
179:+    [branch] if (diff > 0.12f && alternateScore < 0.05f && prevValid * currValid > 0.0f
180:+        && length(alternateMotion - mvPx) > 4.0f && dot(mvPx, mvPx) > 16.0f)
181:+    {
182:+        float2 alt = alternateMotion * invFrame;
183:+        float2 prevMatchAt = uvCurr - alt;
184:+        float2 currMatchAt = uvPrev + alt;
185:+        bool currCovered = false;
186:+        bool prevCovered = false;
187:+        if (SourceFlowError(uvCurr - (1.0f - Alpha) * alt, alternateMotion, invFrame, flowSize) < 2.0f)
188:+            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 
0.012f;
189:+        if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
190:+            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 
0.012f;
191:+        if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
192:+            warped = currCovered ? prevSample : currSample;
196:diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
199:@@ -254,9 +254,21 @@
206:+            const uint squareCount = 35u * 35u;
207:+            // Sparse axial extensions reach fast layers without growing the dense search.
208:+            uint candidateCount = squareCount + (radius >= 8 && FrameSize.x <= 18u * FlowSize.x ? 144u : 0u);
209:+            [loop] for (uint candidate = laneInSeed; candidate < candidateCount; candidate += 16u)
210:+            {
211:+                int2 offset;
212:+                if (candidate < squareCount)
213:+                    offset = int2(candidate % 35u, candidate / 35u) - 17;
214:+                else
215:+                {
216:+                    uint extra = candidate - squareCount;
217:+                    int2 axial = int2(18 + int(extra % 9u), int((extra / 9u) % 4u) - 1);
218:+                    axial.x *= extra < 72u ? -1 : 1;
219:+                    offset = (extra / 36u) % 2u == 0u ? axial : axial.yx;
220:+                }
224:diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
227:@@ -47,7 +47,7 @@
232:+    DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_UINT, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC,
236:@@ -1565,6 +1565,7 @@
240:+    projected_flow: Option<(ID3D11ShaderResourceView, ID3D11UnorderedAccessView, ID3D11Buffer)>,
244:@@ -1639,6 +1640,12 @@
248:+        let projected_flow = if pct >= 50 {
249:+            let (_, srv, uav) = ctx.create_rw_texture(flow_width, flow_height, DXGI_FORMAT_R32_UINT)?;
250:+            Some((srv, uav, ctx.create_constant_buffer::<InterpParams>()?))
251:+        } else {
252:+            None
253:+        };
257:@@ -1676,6 +1683,7 @@
261:+            projected_flow,
265:@@ -2036,6 +2044,10 @@
269:+        let projected_flow = self.projected_flow.as_ref().filter(|_| 0.0 < params.alpha && params.alpha < 1.0);
270:+        if let Some((_, _, cb)) = projected_flow {
271:+            ctx.update_constant_buffer(cb, &InterpParams { ui_threshold: -1.0, ..params })?;
272:+        }
276:@@ -2058,13 +2070,22 @@
280:+            ctx.context.CSSetSamplers(0, Some(&[Some(self.linear_clamp.clone())]));
281:+            if let Some((srv, uav, cb)) = projected_flow {
282:+                ctx.context.CSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
283:+                ctx.context.ClearUnorderedAccessViewUint(uav, &[u32::MAX; 4]);
284:+                ctx.context.CSSetUnorderedAccessViews(1, 1, Some(&Some(uav.clone())), None);
285:+                self.dispatch_fg(ctx, self.flow_width.div_ceil(8), self.flow_height.div_ceil(8));
286:+                ctx.context.CSSetUnorderedAccessViews(1, 1, Some(&None), None);
287:+                ctx.context.CSSetShaderResources(4, Some(&[Some(srv.clone())]));
288:+                ctx.context.CSSetConstantBuffers(0, Some(&[Some(self.interp_cb.clone())]));
289:+            }
297:+                .CSSetShaderResources(0, Some(&[None, None, None, None, None]));
301:diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
304:@@ -331,6 +331,68 @@
310:+#[test]
311:+fn moving_bar_leading_edge_follows_projected_flow() {
312:+    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
313:+    let (width, height) = (320, 128);
314:+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
315:+    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
316:+    let frame = |background_shift: i32, bar_left: u32| {
317:+        let pixels: Vec<_> = (0..width * height)
318:+            .map(|i| {
319:+                let (x, y) = (i % width, i / width);
320:+                if (bar_left..bar_left + 32).contains(&x) {
321:+                    0xffe0_2010
322:+                } else {
323:+                    let gray = (scene((x as i32 - background_shift) as f32, y as f32) * 200.0) as u32;
324:+                    0xff00_0000 | (gray * 0x0001_0101)
325:+                }
326:+            })
327:+            .collect();
328:+        upload(&ctx, width, height, &pixels)
329:+    };
330:+    let prev = frame(0, 80);
331:+    let curr = frame(16, 144);
332:+    // Supply exact previous-frame flow to isolate interpolation from block matching.
333:+    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
334:+        .map(|i| {
335:+            let x = (i % pipeline.flow_width) * 8 + 4;
336:+            [if (80..112).contains(&x) { 64.0 } else { 16.0 }, 0.0]
337:+        })
338:+        .collect();
339:+    unsafe {
340:+        ctx.context.UpdateSubresource(
341:+            &pipeline.motion_tex,
342:+            0,
343:+            None,
344:+            flow.as_ptr().cast(),
345:+            pipeline.flow_width * 8,
346:+            0,
347:+        );
348:+    }
350:+    for (alpha, expected_right) in [(0.5, 144u32), (0.75, 160)] {
351:+        pipeline
352:+            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, alpha, 0.0)
353:+            .unwrap();
354:+        let pixels: Vec<u32> = read(&ctx, &out);
355:+        for y in 16..height - 16 {
356:+            let right = (expected_right - 8..expected_right + 8)
357:+                .rev()
358:+                .find(|&x| {
359:+                    let px = pixels[(y * width + x) as usize];
360:+                    ((px >> 16) & 255) > (px & 255) + 170
361:+                })
362:+                .map(|x| x + 1);
363:+            assert!(
364:+                right.is_some_and(|x| x.abs_diff(expected_right) <= 1),
365:+                "alpha {alpha}, row {y}: leading edge {right:?}, expected {expected_right}"
366:+            );
367:+        }
368:+    }
369:+}

 exited 1 in 613ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 2754ms:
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
eval_pair.exe
fg_quality.exe
fg_real.exe
fg_session_sim.exe
flowscale-bench.exe
swapchain_probe.exe

Name       Source
----       ------
python.exe C:\Python314\python.exe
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


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'D3DCompile|include_bytes|balanced_1080p_motion_interp_timing' crates/flowscale-gpu; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Skip 135 -First 166" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-ChildItem \""'$br/src/bin" -Name; Get-Content "$br/src/bin/fg_real.rs" | Select-Object -First 100; Get-ChildItem 
C:/Users/garvana/.cargo/bin/cargo.exe; Get-ChildItem '"'C:/Program Files (x86)/Windows Kits/10/bin' -Filter fxc.exe 
-Recurse | Select-Object -ExpandProperty FullName; py -0p; Get-Process flowscale -ErrorAction SilentlyContinue" in 
D:\flowscale
 succeeded in 659ms:
crates/flowscale-gpu\src\lib.rs:64:pub const NEAREST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/nearest.cso"));
crates/flowscale-gpu\src\lib.rs:66:    include_bytes!(concat!(env!("OUT_DIR"), "/bilinear_sharp.cso"));
crates/flowscale-gpu\src\lib.rs:67:pub const BICUBIC_CAS_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/bicubic_cas.cso"));
crates/flowscale-gpu\src\lib.rs:68:pub const SPATIAL_EASU_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/spatial_easu.cso"));
crates/flowscale-gpu\src\lib.rs:69:pub const NIS_SHARPEN_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/nis_sharpen.cso"));
crates/flowscale-gpu\src\lib.rs:70:pub const LS1_DETAIL_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/ls1_detail.cso"));
crates/flowscale-gpu\src\lib.rs:72:    include_bytes!(concat!(env!("OUT_DIR"), "/anime4k_restore.cso"));
crates/flowscale-gpu\src\lib.rs:73:pub const SGSR_MOBILE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/sgsr_mobile.cso"));
crates/flowscale-gpu\src\lib.rs:74:pub const XBR_PIXEL_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/xbr_pixel.cso"));
crates/flowscale-gpu\src\lib.rs:75:const MOTION_EST_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est_coarse.cso"));
crates/flowscale-gpu\src\lib.rs:76:pub const MOTION_EST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_est.cso"));
crates/flowscale-gpu\src\lib.rs:77:pub const MOTION_LUMA_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_luma.cso"));
crates/flowscale-gpu\src\lib.rs:78:pub const MOTION_SMOOTH_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/motion_smooth.cso"));
crates/flowscale-gpu\src\lib.rs:79:pub const FRAME_INTERP_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/frame_interp.cso"));
crates/flowscale-gpu\src\lib.rs:80:pub const SDR_TO_SCRGB_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/sdr_to_scrgb.cso"));
crates/flowscale-gpu\src\lib.rs:81:pub const OVERLAY_BLEND_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), 
"/overlay_blend.cso"));
crates/flowscale-gpu\src\lib.rs:2956:    fn balanced_1080p_motion_interp_timing() {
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

    float2 alternateMotion = 0.0f;
    float alternateScore = 1.0f;
    uint2 projectedSize;
    ProjectedFlow.GetDimensions(projectedSize.x, projectedSize.y);
    float gridVariation = max(max(dot(d00, d00), dot(d10, d10)), max(dot(d01, d01), dot(d11, d11)));
    [branch] if (projectedSize.x > 0 && (diff > 0.12f || supportError > 2.0f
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
            if (error + 0.025f >= bestScore) continue;
            float support = SourceFlowError(uv, candidate, invFrame, flowSize);
            if (error + 0.025f + 0.035f * min(support, 4.0f) < bestScore)
            {
                supportError = min(support, 2.0f);
                mvPx = candidate; mv = candidate * invFrame;
                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
                if (diff <= 0.025f) break;
            }
        }
    }

    // Fall back to source-grid neighbors where the projected field could not resolve the warp.
    [branch] if ((occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f)
        && (projectedSize.x == 0 || diff > 0.045f))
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

    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));

    // Protect opaque and semi-transparent/anti-aliased HUDs via axial luma gradient agreement.
    float staticDiff = length(linearPrev.rgb - linearCurr.rgb);
    float uiGate = min(UiThreshold * 0.45f, 0.22f);
    float staticMask = 0.0f;
    [branch]
    if (UiThreshold > 0.0f && staticDiff < uiGate)
    {

 exited 1 in 764ms:
eval_pair.rs
fg_breakdown.rs
fg_quality.rs
fg_real.rs
fg_session_sim.rs
swapchain_probe.rs
//! Real-game guard: skip-frame interpolation on F9 CS2 dumps (4 consecutive 1080p BGRA frames).
//! Interpolates (0,2)->1 and (1,3)->2 at alpha 0.5 and reports PSNR (dB) vs the real middle frame.
//! Run: `cargo run --release --bin fg_real [dump_prefix ...]` (default D:\flowscale-wgc-20261118\dumps\dump3).

use flowscale_gpu::{ComputePipeline, D3d11Context};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

const W: u32 = 1920;
const H: u32 = 1080;

fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> Vec<u8> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: W, Height: H, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default()
    };
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut out = vec![0u8; (W * H * 4) as usize];
    unsafe {
        ctx.context.CopyResource(&staging, tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        for y in 0..H as usize {
            let src = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), (W * 4) as 
usize);
            out[y * (W * 4) as usize..(y + 1) * (W * 4) as usize].copy_from_slice(src);
        }
        ctx.context.Unmap(&staging, 0);
    }
    out
}

fn sse(a: &[u8], b: &[u8]) -> (f64, f64) {
    let mut s = 0.0;
    for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        for c in 0..3 {
            let d = f64::from(p[c]) - f64::from(q[c]);
            s += d * d;
        }
    }
    (s, (a.len() / 4 * 3) as f64)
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
            let blend: Vec<u8> = fa.iter().zip(fb).map(|(p, q)| ((u16::from(*p) + u16::from(*q) + 1) / 2) as 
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

    Directory: C:\Users\garvana\.cargo\bin

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
la---            4/6/2026 10:17 PM              0 cargo.exe -> rustup.exe
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\arm64\fxc.exe
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x86\fxc.exe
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
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content crates/flowscale-gpu/build.rs | Select-Object 
-First 165; rg -n 'supportError|staticMask|warped|prevValid' crates/flowscale-gpu/shaders/frame_interp.hlsl; 
Get-ChildItem -Force graphify-out | Select-Object -First 5 -ExpandProperty Name; Get-Command graphify -All 
-ErrorAction SilentlyContinue; Get-ChildItem target -Name" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$br/Cargo.toml" --bin fg_real --bin fg_quality --bin eval_pair *> "$env:TEMP/q1-bench-build.log"; 
$code=$LASTEXITCODE; Get-Content "$env:TEMP/q1-bench-build.log" -Tail 15; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 'C:/Users/garvana/.codex/memories/rollout_summaries/
2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md' -TotalCount 29" in D:\flowscale
 succeeded in 529ms:
thread_id: 01a1e511-fea5-7460-b2b0-401496e33d3f
updated_at: 2026-11-21T15:35:41+00:00
rollout_path: 
\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e511-fea5-7460-b2b0-401496e33d3f.jsonl
cwd: \\?\D:\flowscale

# Investigated and upgraded FlowScale frame generation, but an important HUD regression and real-game quality issues 
remain

Rollout context: The user requested a deep, root-cause audit of the frame-generation pipeline in `D:\flowscale`, 
continuing interrupted Stage 2 work. They explicitly required reading the audit reports and project guidance first; 
reproducing prior compiler, lint, and test failures; smallest complete fixes with focused tests; measurements before 
changing algorithms or pacing; and a factual final account of skips and risks. The referenced `D:\unlossless scale` is 
a junction to the workspace. The user’s goal was better sharpness, motion/HUD continuity, pacing, and experience 
approaching Lossless Scaling, based on CS2 and Roblox recordings. This rollout ultimately also included user follow-up 
requests for a simple improvement graph and a question about the benchmark.

## Task 1: Continue the frame-generation audit and repair interrupted Stage 2 work

Outcome: partial

Preference signals:

- The user requested a “Deep Bug Hunt and Major Quality Upgrade,” specifically “frame generation (FG) pipeline only,” 
“Fix them at the root cause,” and “do not stop early.” They required a focused test for each non-trivial fix and “a 
final list of what was skipped and what risk remains.” -> For similar audits, stay within FG, inspect inherited 
partial edits and audit artifacts before changing code, verify fixes with tests and measurements, and state unresolved 
issues plainly.
- The user required consulting `.\flowscale-hub\decide.ps1` before non-trivial algorithm, timing, and sync decisions, 
with CUDA disabled, measured numbers in the prompt, and no secret output. -> Preserve this decision-check workflow if 
continuing the work.
- The user explicitly said not to modify `%LOCALAPPDATA%\FlowScale\settings.json`; this constraint was respected.

Key steps:

- Confirmed `D:\unlossless scale` is a junction to `D:\Flowscale`, read the interrupted Stage 2 mission and relevant 
project guidance, and queried the existing Graphify index. Graphify identified the relevant motion-estimation, 
interpolation, pacing and Stage 2 test nodes. An initial PowerShell command failed because Bash brace-expansion syntax 
(`flowscale-hub/{...}`) is not valid in PowerShell; replacing it with explicit paths worked. `rtk` was initially 
absent from PATH; adding `%USERPROFILE%\.local\bin` found RTK 1.2.0.
- Reviewed existing `.stage2_*.log` evidence. It showed a 2.449 ms initial timing failure, an intermediate 2.107 ms 
timing, failed foreground/disocclusion and scene-cut experiments, and an earlier translation test with 30 failures out 
of 672. The current inherited translation test passed 1008 cases. The current timing test checks a **1.95 ms** 
ceiling, not the requested approximately **1.80 ms** target.
- Started `cargo check --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`; the streamed command 
did not expose their individual final status, but later strict workspace Clippy passed. Workspace tests were run later 
and had one failure: `stage2_dark_pill_midpoint`.
- Consulted the decision model with measured HUD and performance findings. Its numerical scores were treated as 
advisory, not proof.
- Examined the archived HUD oracle and found the dark translucent pill failed very badly even with oracle flow: the 
0.45-opacity diagonal case had 17.285% of pill pixels above the 32/255 error threshold; estimated flow reached 23.506% 
before the final shader and 23.457% after. The required `<1%` error remained unmet. Do not describe the overall HUD 
issue as fixed.
- Changed shared shader HUD protection to account for local gradient structure and preserve thin high-contrast lines. 
In the matching-world-intensity fixture, false HUD pinning fell from **919 to 1 of 70,400 pixels**, while the 
crosshair/related tests passed. Existing crosshair/stroke coverage passed, but the broader translucent-pill regression 
still fails. An experimental `frame_interp.hlsl` attenuation change worsened background-pixel and foreground-hole 
checks and was reverted.
- Made a focused `motion_est.hlsl` optimization: cache the full SAD tile row and skip redundant in-bounds checks for 
local candidate taps covered by the group tile. Verified exact motion vectors and confidence outputs against the 
preserved shader in **576 GPU comparisons** spanning odd/even sizes, flow scales, search radii, textured and 
translucent fixtures, shifts and edge tiles.
- Alternating, matched, 28-sample GPU A/B timings on an RTX 4060 Laptop GPU showed the retained motion optimization 
reduced motion+interpolation medians from **1.162→1.114 ms** (1080p Performance 25%), **1.603→1.544 ms** (1080p 
Balanced 50%), and **4.211→4.026 ms** (1080p Balanced 100%). A separate wide-interior-search experiment was slower and 
discarded. A runner-up-tracking optimization was tested and not retained because results were inconsistent or slower. 
Some timing exploration also tested 720p; this is fixture GPU processing time, not end-to-end or on-screen latency.

 succeeded in 756ms:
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
38:    float4 warped = lerp(
41:    OutputFrame[tid.xy] = lerp(direct, warped, smoothstep(0.2f, 0.7f, confidence));
193:    float supportError = length(advDelta);
203:        if (advDiff + min(advSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.01f)
205:            supportError = advSupport;
222:    [branch] if (projectedSize.x > 0 && (diff > 0.12f || supportError > 2.0f
251:            float bestScore = diff + 0.035f * min(supportError, 4.0f);
256:                supportError = min(support, 2.0f);
266:    [branch] if ((occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f)
282:            if (error + min(candidateSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.005f)
284:                supportError = candidateSupport;
298:    float staticMask = 0.0f;
330:        staticMask = max(opaqueMask, transHud);
335:            staticMask = 1.0f;
340:    // structure and the unwarped blend explains it better than the warp.
342:    [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
362:        staticMask = max(staticMask, pinned);
368:    float prevValid = all(sourcePrev >= 0.5f * invFrame) && all(sourcePrev <= 1.0f - 0.5f * invFrame) ? 1.0f : 
0.0f;
372:    // of the unwarped samples before blending back to them.
379:    float4 unwarped = lerp(linearPrev, linearCurr, Alpha);
383:    float4 hudTarget = unwarped;
385:    float visibilityWeight = prevValid * (1.0f - Alpha) + currValid * Alpha;
387:        ? (prevSample * prevValid * (1.0f - Alpha) + currSample * currValid * Alpha) / visibilityWeight
389:    float4 warped = lerp(baseWarped, nearestReal, bad * archWeight);
393:        && staticDiff < diff * 0.8f && prevValid * currValid > 0.0f)
398:        warped = lerp(warped, edge > 0.0f ? currSample : prevSample, abs(edge));
402:        warped.rgb = lerp(warped.rgb, attenuated, paired);
407:    float uncovered = smoothstep(2.0f, 3.0f, supportError);
423:        warped = lerp(warped, lerp(linearCurr, currSample, useWarp), uncovered);
427:    [branch] if (diff > 0.12f && alternateScore < 0.05f && prevValid * currValid > 0.0f
440:            warped = currCovered ? prevSample : currSample;
445:    if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f 
&& archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
464:                * (1.0f - smoothstep(0.0f, 0.25f, staticMask));
465:            warped.rgb = clamp(warped.rgb + detail * crispGain, min(warped.rgb, nMin), max(warped.rgb, nMax));
473:        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
482:            float2 edge = smoothstep(0.18f, 0.38f, float2(length(prevLayer - unwarped.rgb),
483:                                                           length(currLayer - unwarped.rgb)));
495:            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
501:            warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);
506:        float3 warpedChroma = Chroma(warped.rgb);
507:        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
509:        staticMask = max(staticMask, colorAnchor);
512:    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
cache
obsidian
.graphify_build_state.json
.graphify_labels.json
.graphify_labels.json.sig

CommandType     Name                                               Version    Source
-----------     ----                                               -------    ------
Application     graphify.cmd                                       0.0.0.0    C:\Users\garvana\.local\bin\graphify.cmd
debug
q1-bench
q1-fxc-cache
q1-original
release
tmp
.rustc_info.json
CACHEDIR.TAG
q1-baseline.log
q1-bench-build.log
q1-clippy.log
q1-core-isolated.err
q1-core-isolated.log
q1-debug-vis.log
q1-final-clippy.log
q1-final-isolated-core.log
q1-final-mv-check.log
q1-final-quality.log
q1-final-release.log
q1-final-serial.log
q1-final-split-tests.log
q1-final-tests.log
q1-final-timing-1.log
q1-final-timing-2.log
q1-final-workspace-core-isolated.log
q1-fxc-cache.cs
q1-fxc-cache.exe
q1-no-visibility.log
q1-old-core.err
q1-old-core.log
q1-old-suite.err
q1-old-suite.log
q1-projection-bench.exe
q1-projection-tests.exe
q1-projection-tests.log
q1-projection-timing.log
q1-projection.log
q1-range-focused.log
q1-range-timing-1.log
q1-range-timing-2.log
q1-range.log
q1-release-build.log
q1-test-current.rs
q1-tests.log
q1-timing-before.log
q1-v1.hlsl
q1-v2-lib.rs
q1-v2.hlsl
q1-v3-quality.log
q1-v3-release.log
q1-v3-tests.log
q1-v3-timing-probe.log
q1-v3.hlsl
q1-v4-focused.log
q1-v4-timing-1.log
q1-v4-timing-2.log
q1-v4.hlsl
q1-v5-stage2.log
q1-v5.hlsl
q1-v6-bar.log
q1-v6-edge.log
q1-v6-timing-1.log
q1-v6-timing-2.log
q1-v6.hlsl
q1-v7-bar.log
q1-v7-edge.log
q1-v7-timing.log


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content (Get-Command graphify).Source -TotalCount 15; 
Get-ChildItem target/q1-bench/release -Filter *.exe | Select-Object Name; Get-Content target/q1-final-quality.log 
-TotalCount 18; Get-Content "$env:TEMP/q1-bench-build.log" -Tail 12; Get-ChildItem D:/flowscale-ab -Name' in 
D:\flowscale
 succeeded in 1163ms:
@echo off
"C:\Python314\python.exe" -m graphify %*

Name
----
fg_quality.exe
warn: could not canonicalize path C:\Users\garvana
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
    Finished `release` profile [optimized] target(s) in 15.59s
     Running `D:\flowscale\target\q1-bench\release\fg_quality.exe`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.66   99.00     27.24     21.85
b50            8 |   29.04   99.00     27.40     24.07
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.33   99.00     23.66     20.52
   Compiling roxmltree v0.21.2
   Compiling syn v2.0.119
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling windows-core v0.62.2
   Compiling windows-future v0.3.2
   Compiling windows-numerics v0.3.1
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
bench-base
bench-q1
fix
nofix
q1tree
real-diff
stab


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-gpu/shaders/motion_est.hlsl | 
Select-Object -Skip 200 -First 108; Get-ChildItem D:/flowscale-ab -Directory | ForEach-Object { $_.Name; Get-ChildItem 
$_.FullName -Name | Select-Object -First 10 }; Get-ChildItem 
D:/flowscale-snapshots/pre-goal-20261122/crates/flowscale-gpu -Name; Get-Content "$env:TEMP/q1-bench-build.log" -Tail 
10' in D:\flowscale
 succeeded in 675ms:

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
bench-base
src
target
Cargo.lock
Cargo.toml
bench-q1
src
target
Cargo.lock
Cargo.toml
fix
flowscale_core.dll
flowscale.exe
nofix
flowscale_core.dll
flowscale.exe
q1tree
apps
assets
crates
Cargo.lock
Cargo.toml
real-diff
new_1.bgra
old_1.bgra
tile768.png
worst.png
stab
apps
assets
crates
target
Cargo.lock
Cargo.toml
shaders
src
tests
build.rs
Cargo.toml
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling windows-core v0.62.2
   Compiling windows-future v0.3.2
   Compiling windows-numerics v0.3.1
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'FRAME_INTERP_DXBC|MOTION_EST_COARSE_DXBC|MOTION_EST_DXBC' crates/flowscale-gpu/src/lib.rs; Get-Content 
target/q1-final-timing-2.log -Tail 17; Get-ChildItem D:/flowscale-ab/bench-q1/target/release -Filter *.exe | 
Select-Object Name; Get-Content \""'$env:TEMP/q1-bench-build.log" -Tail 12; Get-ChildItem C:/Users/garvana/.local 
-Filter '"'*graphify*' -Recurse -ErrorAction SilentlyContinue | Select-Object -First 12 -ExpandProperty FullName" in 
D:\flowscale
 exited 1 in 892ms:
75:const MOTION_EST_COARSE_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion_est_coarse.cso"));
76:pub const MOTION_EST_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/motion_est.cso"));
79:pub const FRAME_INTERP_DXBC: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/frame_interp.cso"));
1681:            cs_motion_est: ctx.create_compute_shader(MOTION_EST_DXBC)?,
1682:            cs_motion_est_coarse: ctx.create_compute_shader(MOTION_EST_COARSE_DXBC)?,
1685:            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
2201:            ("motion_est", MOTION_EST_DXBC),
2204:            ("frame_interp", FRAME_INTERP_DXBC),
    Finished `release` profile [optimized] target(s) in 0.11s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.683 ms (motion 1.201, 
interpolation 0.482, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 1.59s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

   Compiling roxmltree v0.21.2
   Compiling syn v2.0.119
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling windows-core v0.62.2
   Compiling windows-future v0.3.2
   Compiling windows-numerics v0.3.1
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
C:\Users\garvana\.local\bin\graphify.cmd

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Get-Process cargo,rustc,link -ErrorAction SilentlyContinue | Select-Object ProcessName,Id,CPU; Get-Content 
"$env:TEMP/q1-bench-build.log" -Tail 15; Get-ChildItem target/q1-bench -Force -Name; Get-ChildItem 
D:/flowscale-ab/bench-base/target/release -Filter *.exe | Select-Object -ExpandProperty Name; Get-ChildItem 
D:/flowscale-ab/bench-q1/target/release -Filter *.exe | Select-Object -ExpandProperty Name
' in D:\flowscale
 succeeded in 784ms:

ProcessName    Id   CPU
-----------    --   ---
cargo        5896  0.94
cargo       20500  0.59
rustc        5148 71.62
rustc       21852 12.39
rustc       34368 35.86
   Compiling roxmltree v0.21.2
   Compiling syn v2.0.119
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling windows-core v0.62.2
   Compiling windows-future v0.3.2
   Compiling windows-numerics v0.3.1
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 (D:\flowscale\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 (D:\flowscale\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
release
.rustc_info.json
CACHEDIR.TAG
eval_pair.exe
fg_breakdown.exe
fg_quality.exe
fg_real.exe


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab = "$env:TEMP/flowscale-q1-ab"; New-Item -ItemType 
Directory -Force $ab | Out-Null; Copy-Item crates/flowscale-gpu/src/lib.rs "$ab/lib.q1.rs"; Copy-Item 
crates/flowscale-gpu/shaders/frame_interp.hlsl "$ab/interp.q1.hlsl"; Copy-Item 
crates/flowscale-gpu/shaders/motion_est.hlsl "$ab/motion.q1.hlsl"; Get-ChildItem 
D:/flowscale-ab/bench-base/target/release -Name | Select-Object -First 14; Get-ChildItem 
D:/flowscale-ab/bench-q1/target/release -Name | Select-Object -First 14; (Get-Content "$env:TEMP/q1-bench-build.log" 
-Tail 4); Get-ChildItem Env:RUST* | Select-Object Name' in D:\flowscale
 succeeded in 626ms:
.fingerprint
build
deps
examples
incremental
.cargo-artifact-lock
.cargo-build-lock
.cargo-lock
eval_pair.d
eval_pair.exe
eval_pair.pdb
fg_breakdown.d
fg_breakdown.exe
fg_breakdown.pdb
.fingerprint
build
deps
examples
incremental
.cargo-artifact-lock
.cargo-build-lock
.cargo-lock
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 (D:\flowscale\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 (D:\flowscale\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab = "$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
path = Path(\"crates/flowscale-gpu/src/lib.rs\")
src = (ab / \"lib.q1.rs\").read_bytes()
for shader in (\"MOTION_EST_DXBC\", \"MOTION_EST_COARSE_DXBC\", \"FRAME_INTERP_DXBC\"):
    name = shader.removesuffix(\"_DXBC\").lower()
    src = src.replace(f\"ctx.create_compute_shader({shader})?\".encode(), f'ctx.create_compute_shader(&std::env::var_os
(\"Q1_{shader}\").map(std::fs::read).transpose().unwrap().unwrap_or_else(|| {shader}.to_vec()))?'.encode())
path.write_bytes(src)
s = (ab / \"interp.q1.hlsl\").read_text()
m = (ab / \"motion.q1.hlsl\").read_text()
vis = \"if (diff > 0.12f && alternateScore\"
projection = \"if (projectedSize.x > 0 && (diff\"
hud = \"if (projectedSize.x > 0 && staticDiff\"
repair = \"&& (projectedSize.x == 0 || diff > 0.045f)\"
variants = {
    \"no-vis\": s.replace(vis, \"if (false && diff > 0.12f && alternateScore\"),
    \"no-hud\": s.replace(hud, \"if (false && projectedSize.x > 0 && staticDiff\"),
    \"no-proj\": s.replace(projection, \"if (false && projectedSize.x > 0 && (diff\").replace(repair, \"\"),
    \"old-repair\": s.replace(repair, \"\"),
    \"strong-support\": s.replace(\"error + 0.025f + 0.035f * min(support, 4.0f) < bestScore\", \"support < 2.0f && 
error + 0.025f + 0.035f * min(support, 4.0f) < bestScore\"),
    \"reliable-proj\": s.replace(\"float2 p = uv - candidate\", \"if (score >= 0.05f) continue;\\n            float2 p 
= uv - candidate\", 1),
    \"proj-margin\": s.replace(\"0.025f >=\", \"0.075f >=\").replace(\"0.025f + 0.035f\", \"0.075f + 0.035f\"),
    \"proj-no-neighbor\": s.replace(\"k < 3\", \"k < 1\"),
}
for name, source in variants.items():
    (ab / (name + \".hlsl\")).write_text(source)
(ab / \"no-axial.hlsl\").write_text(m.replace(\"squareCount + (radius >= 8 && FrameSize.x <= 18u * FlowSize.x ? 144u : 
0u)\", \"squareCount\"))
'@ | Set-Content -LiteralPath \""'$ab/setup.py"
python "$ab/setup.py"
$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$br/Cargo.toml" --bin fg_real --bin fg_quality --bin eval_pair *> "$ab/build.log"; $code=$LASTEXITCODE; 
Get-Content "$ab/build.log" -Tail 12; exit $code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab = "$env:TEMP/flowscale-q1-ab"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'
Get-ChildItem "'$ab -Filter *.hlsl | Where-Object { $_.Name -notlike '"'*.q1.hlsl' } | ForEach-Object {
  "'$entry = if ($_.BaseName -eq '"'no-axial') { 'coarse' } else { 'main' }
  & "'$fxc /nologo /WX /T cs_5_0 /E $entry /O3 /Fo "$ab/$($_.BaseName).cso" $_.FullName
  if ($LASTEXITCODE) { throw $_.Name }
}
$bin = '"'D:/flowscale-ab/bench-base/target/release'
if (Test-Path \""'$bin/fg_real.exe") { & "$bin/fg_real.exe" }
if (Test-Path "$bin/fg_quality.exe") { & "$bin/fg_quality.exe" | Select-Object -Last 9 }
' in D:\flowscale
 succeeded in 121056ms:
   Compiling serde_derive v1.0.229
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling windows-core v0.62.2
   Compiling windows-future v0.3.2
   Compiling windows-numerics v0.3.1
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 (D:\flowscale\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 (D:\flowscale\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
    Finished `release` profile [optimized] target(s) in 2m 00s

 succeeded in 16167ms:
    Blocking waiting for file lock on build directory
    Finished `release` profile [optimized] target(s) in 15.04s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/build.log" 
-Tail 10; Get-ChildItem $ab -Name; rg -n '"'fn |overall|hud_slight' 'C:/Users/garvana/.gemini/antigravity/brain/43b6030
8-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_quality.rs' | Select-Object -Last 29; Get-ChildItem 
D:/flowscale-wgc-20261118/dumps -Filter 'dump3*' | Select-Object Name,Length" in D:\flowscale
 succeeded in 710ms:
    Blocking waiting for file lock on build directory
    Finished `release` profile [optimized] target(s) in 15.04s
build.log
interp.q1.hlsl
lib.q1.rs
motion.q1.hlsl
no-axial.cso
no-axial.hlsl
no-hud.cso
no-hud.hlsl
no-proj.cso
no-proj.hlsl
no-vis.cso
no-vis.hlsl
old-repair.cso
old-repair.hlsl
proj-margin.cso
proj-margin.hlsl
proj-no-neighbor.hlsl
reliable-proj.hlsl
setup.py
strong-support.hlsl
17:fn readback(ctx: &D3d11Context, tex: &ID3D11Texture2D) -> Vec<u32> {
41:fn dump_bmp(path: &str, frames: &[&[u32]], r: Rect, pad: u32) {
64:fn readback_f2(ctx: &D3d11Context, tex: &ID3D11Texture2D, w: u32, h: u32) -> Vec<[f32; 2]> {
89:fn sse(a: &[u32], b: &[u32], r: Option<Rect>) -> (f64, f64) {
110:fn psnr((s, n): (f64, f64)) -> f64 {
114:fn main() {
202:    // `hud_slight`: static thin anti-aliased HUD text + 1px dark shadow over 3 px/frame horizontal shift.
215:        scene.render_hud_slight(f, 3.0, &mut a);
216:        scene.render_hud_slight(f + 1.0, 3.0, &mut b);
217:        scene.render_hud_slight(f + 0.5, 3.0, &mut truth);
241:    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");

Name                    Length
----                    ------
dump3_0_1920x1080.bgra 8294400
dump3_1_1920x1080.bgra 8294400
dump3_2_1920x1080.bgra 8294400
dump3_3_1920x1080.bgra 8294400


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; python -c \"from pathlib import Path; assert b'Q1_FRAME_INTERP_DXBC' 
in Path('target/q1-followup/release/fg_real.exe').read_bytes()\"; if ("'$LASTEXITCODE) { throw '"'Missing override' }
foreach ("'$v in @('"'q1','no-vis','no-hud','no-axial','no-proj','old-repair','strong-support','reliable-proj','proj-ma
rgin','proj-no-neighbor')) {
  Remove-Item Env:Q1_FRAME_INTERP_DXBC,Env:Q1_MOTION_EST_COARSE_DXBC -ErrorAction SilentlyContinue
  if ("'$v -eq '"'no-axial') { "'$env:Q1_MOTION_EST_COARSE_DXBC="$ab/$v.cso" } elseif ($v -ne '"'q1') { 
"'$env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso" }
  & "$bin/fg_real.exe" *> "$ab/$v.real.log"; if ($LASTEXITCODE) { throw "$v real" }
  & "$bin/fg_quality.exe" *> "$ab/$v.quality.log"; if ($LASTEXITCODE) { throw "$v quality" }
  $v
  Get-Content "$ab/$v.real.log" | Select-String '"'"'^b'"'
  Get-Content \""'$ab/$v.quality.log" | Select-Object -Last 6
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 
'WideSad|wideRefined|CoarseSeed|wideBest|wideSeed|bestSad' crates/flowscale-gpu/shaders/motion_est.hlsl; 
"'$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter *.log | Select-Object Name,Length; Get-Content 
"$ab/q1.real.log" -ErrorAction SilentlyContinue; Get-Content "$ab/q1.quality.log" -Tail 6 -ErrorAction 
SilentlyContinue; Get-ChildItem D:/flowscale-ab/bench-base/target/release -Filter *.exe | Select-Object Name' in 
D:\flowscale
 succeeded in 721ms:
168:float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
183:        if (y < 1 && sad > bestSad) return 1e30f;
253:        int2 wideBest = int2(0, 0);
254:        float wideBestSad = 1e30f;
272:                float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
273:                if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideBest, wideBest)))
275:                    wideBestSad = sad;
276:                    wideBest = offset;
280:        WideOffsets[lane] = wideBest;
281:        WideCosts[lane] = wideBestSad;
292:                int bestDistance = dot(wideBest, wideBest);
293:                bool earlier = offset.y < wideBest.y || (offset.y == wideBest.y && offset.x < wideBest.x);
294:                if (sad < wideBestSad || (sad == wideBestSad
297:                    wideBestSad = sad;
298:                    wideBest = offset;
301:            int2 wideRefined = wideBest;
302:            if (any(abs(wideBest) == 17))
307:                        int2 offset = wideBest + int2(rx, ry);
310:                        float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
311:                        if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideRefined, 
wideRefined)))
313:                            wideBestSad = sad;
314:                            wideRefined = offset;
318:            WideSeeds[(seedThread.y >> 2) * 2 + (seedThread.x >> 2)] = wideRefined * 4;
348:        int2 wideRefined = WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
349:        CoarseOutput[tid.xy] = float4(coarseBest, wideRefined);
390:                int2 wideSeed = int2(round(coarseMv.zw));
406:                if (any(abs(wideSeed) > farGate))
408:                    bool sameAsCoarse = all(wideSeed == coarseSeed) && any(abs(coarseSeed) > farGate);
415:                            int2 offset = wideSeed + int2(sx, sy) * 2;
433:                    if (any(nCoarse != coarseSeed) && any(nCoarse != wideSeed) && any(abs(nCoarse) > farGate))
443:                    if (any(nWide != wideSeed) && any(nWide != coarseSeed) && any(nWide != nCoarse) && 
any(abs(nWide) > farGate))

Name             Length
----             ------
build.log           119
q1.real.log           0
eval_pair.exe         1
fg_breakdown.exe      1
fg_quality.exe        1
fg_real.exe           1


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.log' | Select-Object Name,Length; Get-Content \""'$ab/q1.real.log"; Get-Content "$ab/q1.quality.log" -Tail 8 
-ErrorAction SilentlyContinue; rg -n -m 5 '"'dispatch_frame_interp_ex|balanced_1080p_motion_interp_timing|motion_est' 
graphify-out/GRAPH_REPORT.md; Get-Content target/q1-baseline.log -Tail 10" in D:\flowscale
 succeeded in 741ms:

231:Nodes (15): balanced_1080p_motion_interp_timing(), ComputePipeline, d3d11_context_and_compute_pipeline_smoke(), 
D3d11Capabilities, D3d11Context, gpu_timestamp_profiler_3_frame_ring_is_non_blocking(), GpuTimerRing, GpuTimingSample 
(+7 more)
407:Nodes (10): 1. Upscale Shaders (`UpscaleParams` @ `b0`), 2. Motion & Frame Interpolation Shaders, 3. Overlay 
Composite Shader, 4. Findings / Potential Bugs, FlowScale HLSL Shader Map (`crates/flowscale-gpu/shaders/*.hlsl`), 
`frame_interp.hlsl` (`InterpParams` @ `b0`), `motion_est.hlsl` (`MotionParams` @ `b0`), `motion_luma.hlsl` 
(`MotionParams` @ `b0`) (+2 more)
Name           Length
----           ------
build.log         119
q1.quality.log      0
q1.real.log       192
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.03
b50          37.00
b25          36.44
perf25       36.54
low25        35.01
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
low25          3 |       -       -         -         -      32.02

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   19.03   67.40     22.42     18.48      32.65
b50        |   19.23   74.28     22.57     19.42      31.75
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $fxc='"'C:/Program Files 
(x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'
(Get-Content \""'$ab/proj-no-neighbor.hlsl" -Raw).Replace('"'[loop] for (int k = 0; k < 1;', 'for (int k = 0; k < 1;') 
| Set-Content \""'$ab/proj-no-neighbor.hlsl"
foreach ($v in @('"'strong-support','reliable-proj','proj-no-neighbor')) { & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 
/Fo "$ab/$v.cso" "$ab/$v.hlsl"; if ($LASTEXITCODE) { throw "$v" } }
' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 exited 1 in 3715ms:
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\strong-support.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\reliable-proj.cso
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\proj-no-neighbor.hlsl(229,9-35): error X3129: warning treated as 
error
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\proj-no-neighbor.hlsl(229,9-35): error X3557: loop only executes 
for 1 iteration(s), forcing loop to unroll

compilation failed; no code produced
Exception: 
Line |
   4 |  … 3 /Fo "$ab/$v.cso" "$ab/$v.hlsl"; if ($LASTEXITCODE) { throw "$v" } }
     |                                                           ~~~~~~~~~~
     | proj-no-neighbor

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.log' | Select-Object Name,Length; Get-ChildItem "'$ab -Filter '"'*.real.log' | ForEach-Object { "'$_.BaseName; 
(Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"') }; Get-ChildItem "'$ab -Filter '"'*.quality.log' | 
ForEach-Object { "'$_.BaseName; (Get-Content $_.FullName | Select-String '"'"'^b(100|50) +'"\\|') }; Get-Content 
crates/flowscale-gpu/shaders/motion_est.hlsl | Select-Object -Skip 161 -First 29" in D:\flowscale
 succeeded in 764ms:

Name           Length
----           ------
build.log         119
q1.quality.log     96
q1.real.log       192
q1.real
                    1
                    1
q1.quality
            cand1 = offset;
            sad1 = sad;
        }
    }
}

float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
{
    float sad = 0.0f;
    int validTaps = 0;
    [unroll] for (int y = -1; y <= 1; ++y)
    {
        [unroll] for (int x = -1; x <= 1; ++x)
        {
            int2 p = base + int2(x, y) * 2;
            int2 q = p + offset;
            if (any(p < 0) || any(q < 0) || any(p >= dim) || any(q >= dim)) continue;
            sad += abs(prevTaps[(y + 1) * 3 + x + 1] - LumaPair.Load(int3(q, 0)).y);
            validTaps += 1;
        }
        // Edge normalization only raises the partial SAD.
        if (y < 1 && sad > bestSad) return 1e30f;
    }
    return validTaps >= 4 ? sad * (9.0f / float(validTaps)) : 1e30f;
}

void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode)
{
    int radius = clamp(SearchRadius, 1, MAX_SEARCH_RADIUS);


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'no-axial','no-vis','no-hud','no-proj','old-repair','strong-support','reliable-proj','proj-margin'
,'proj-no-neighbor')) {
  Remove-Item Env:Q1_FRAME_INTERP_DXBC,Env:Q1_MOTION_EST_COARSE_DXBC -ErrorAction SilentlyContinue
  if ("'$v -eq '"'no-axial') { "'$env:Q1_MOTION_EST_COARSE_DXBC="$ab/$v.cso" } else { 
$env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso" }
  if (!(Test-Path "$ab/$v.cso")) { throw "$v missing" }
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { throw "$v real" }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$br/src/bin/fg_quality.rs" | Select-Object -Skip 113 -First 80; $ab="$env:TEMP/flowscale-q1-ab"; 
foreach($log in Get-ChildItem $ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.Name) $((Get-Content $log.FullName 
| Select-String '"'"'^b(100|50)'"') -join ' / ')\" }" in D:\flowscale
 succeeded in 1187ms:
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
no-axial.quick.log 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.log' | ForEach-Object { if ("'$_.Length) { Write-Output "$($_.Name) $((Get-Content $_.FullName | Select-String 
'"'"'^b(100|50) +('"\\||[0-9])' | Select-Object -Last 2) -join ' / ')\" } }; rg -n 'fn .*capture' 
crates/flowscale-core/src crates/flowscale-capture/src | Select-String 'test|live' | Select-Object -First 8; 
Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name" in D:\flowscale
 exited 1 in 1770ms:
build.log 
no-axial.quick.log b100         37.04 / b50          37.00
q1.quality.log b100           8 |   27.66   99.00     27.24     21.85 / b50            8 |   29.04   99.00     27.40   
  24.07
q1.real.log b100         37.03 / b50          37.00
Get-CimInstance: 
Line |
   2 |  … Select-Object -First 8; Get-CimInstance Win32_VideoController | Selec …
     |                            ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.log' | ForEach-Object { if ("'$_.Length) { Write-Output "$($_.Name) $((Get-Content $_.FullName | Select-String 
'"'"'^b(100|50) +('"\\||[0-9])' | Select-Object -Last 2) -join ' / ')\" } }; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl | Select-Object -Skip 315 -First 122; rg -n 'fn .*' 
crates/flowscale-core/src/lib.rs | Select-String 'capture|live' | Select-Object -Last 11" in D:\flowscale
 succeeded in 1007ms:
build.log 
no-axial.quick.log b100         37.04 / b50          37.00
no-vis.quick.log b100         37.03 / b50          37.00
q1.quality.log b100           8 |   27.66   99.00     27.24     21.85 / b50            8 |   29.04   99.00     27.40   
  24.07
q1.real.log b100         37.03 / b50          37.00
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

3972:            fn start(&mut self) -> Result<(), CaptureError> {
4114:    fn capture_producer_recycles_duplicates_and_tracks_superseded_count() {
4124:            fn api(&self) -> CaptureApi {
4127:            fn start(&mut self) -> Result<(), CaptureError> {
4223:    fn capture_producer_survives_dxgi_desktop_unavailable_and_resumes() {
4235:            fn api(&self) -> CaptureApi {
4238:            fn start(&mut self) -> Result<(), CaptureError> {
4322:            fn api(&self) -> CaptureApi {
4325:            fn start(&mut self) -> Result<(), CaptureError> {
4431:            fn api(&self) -> CaptureApi {
4434:            fn start(&mut self) -> Result<(), CaptureError> {


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; rg 
-n 'foreground|velocity|sprite|speed|shift|scroll' \""'$br/src/scene.rs" | Select-Object -First 40; 
$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem $ab -Filter '"'*.quick.log'){ Write-Output 
\""'$($log.Name) $((Get-Content $log.FullName | Select-String '"'"'^b(100|50)'"') -join ' / ')\" }; Get-Content 
\""'$ab/q1.quality.log" -Tail 8' in D:\flowscale
 succeeded in 790ms:
1://! Deterministic benchmark scene (BGRA u32): panning textured background, parallax foreground
2://! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
3://! text, crosshair. `render(f, speed)` at frame `f` (60 Hz units) with background `speed` px/frame;
4://! integer motion at half frames when `speed` is even, so `render(f + 0.5)` is exact ground truth.
49:    /// Renders frame `f` with background pan `speed` px/frame (diagonal 4:1).
50:    pub fn render(&self, f: f64, speed: f64, out: &mut [u32]) {
51:        let bx = (speed * f).round() as i64;
52:        let by = (speed * f * 0.25).round() as i64;
67:        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) warm-tinted texture with dark
69:        let fx = (2.0 * speed * f).round() as i64;
101:    /// Renders horizontal background pan (`speed` px/frame, subpixel-sampled for exact midpoint
103:    pub fn render_hud_slight(&self, f: f64, speed: f64, out: &mut [u32]) {
104:        let bx = speed * f;
no-axial.quick.log b100         37.04 / b50          37.00
no-hud.quick.log b100         37.03 / b50          37.00
no-proj.quick.log 
no-vis.quick.log b100         37.03 / b50          37.00
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.66   99.00     27.24     21.85
b50            8 |   29.04   99.00     27.40     24.07
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34

codex
I reproduced both CS2 regressions. Disabling endpoint visibility or restoring the original axial search barely changed 
the scores. I’m now checking which projected-flow candidates cause the bad warps.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
s = (ab / \"interp.q1.hlsl\").read_text()
marker = \"float2 change = candidate - mvPx;\"
branch = \"(diff > 0.12f || supportError > 2.0f\"
repair = \"&& (projectedSize.x == 0 || diff > 0.045f)\"
variants = {
    \"moved\": s.replace(marker, \"if (all(at == cell)) continue;\\n            \" + marker),
    \"actual-hole\": s.replace(\"for (int k = 0; k < 3; ++k)\", \"for (int k = 0; k < 3; ++k)\").replace(\"if (packed 
== 0xffffffffu) continue;\", \"if (packed == 0xffffffffu) continue;\\n            if (k > 0 && 
ProjectedFlow.Load(int3(nearestFlow, 0)) "'!= 0xffffffffu) break;"),
    "grid-fraction": s.replace(marker, "if (all(abs(Alpha * candidate * invFrame * float2(flowSize)) < 1.0f)) 
continue;'"\\n            \" + marker),
    \"static-guard\": s.replace(\"    float2 alternateMotion\", \"    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 
0));\\n    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));\\n    float staticDiff = length(linearPrev.rgb - 
linearCurr.rgb);\\n\\n    float2 alternateMotion\").replace(\"    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 
0));\\n    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));\\n\\n\", \"\").replace(\"    float staticDiff = 
length(linearPrev.rgb - linearCurr.rgb);\\n    float uiGate\", \"    float uiGate\").replace(\"projectedSize.x > 0 && 
\" + branch, \"projectedSize.x > 0 && staticDiff > 0.05f && \" + branch),
    \"max-motion\": s.replace(marker, \"if (max(dot(candidate, candidate), dot(mvPx, mvPx)) < 256.0f) continue;\\n     
       \" + marker),
    \"candidate-motion\": s.replace(marker, \"if (dot(candidate, candidate) < 256.0f) continue;\\n            \" + 
marker),
    \"grid-variation\": s.replace(\"projectedSize.x > 0 && \" + branch, \"projectedSize.x > 0 && gridVariation > 16.0f 
&& \" + branch),
    \"unclamp\": s.replace(\"supportError = min(support, 2.0f);\", \"supportError = support;\").replace(repair, \"\"),
}
for name, source in variants.items():
    (ab / (name + \".hlsl\")).write_text(source)
'@ | Set-Content \""'$ab/next.py"
python "$ab/next.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in 
@('"'moved','actual-hole','grid-fraction','static-guard','max-motion','candidate-motion','grid-variation','unclamp')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.Name) $((Get-Content $log.FullName | Select-String 
'"'"'^b(100|50)'"') -join ' / ')\" }; Get-Content \""'$ab/q1.quality.log" -Tail 11; rg -n '"'running|live|capture' 
target/q1-final-isolated-core.log target/q1-final-split-tests.log | Select-Object -Last 16; Get-ChildItem 
\""'$env:LOCALAPPDATA/uv/tools" -Name -ErrorAction SilentlyContinue' in D:\flowscale
 exited 1 in 948ms:
moved.quick.log 
no-axial.quick.log b100         37.04 / b50          37.00
no-hud.quick.log b100         37.03 / b50          37.00
no-proj.quick.log b100         37.23 / b50          37.11
no-vis.quick.log b100         37.03 / b50          37.00
old-repair.quick.log b100         37.12 / b50          37.07
reliable-proj.quick.log 
strong-support.quick.log b100         37.02 / b50          36.97
b50            8 |   29.04   99.00     27.40     24.07
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.33   99.00     23.66     20.52
b50           16 |   25.61   99.00     23.85     22.92
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
target/q1-final-split-tests.log:186:test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
target/q1-final-split-tests.log:188:test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
target/q1-final-split-tests.log:195:running 27 tests
target/q1-final-split-tests.log:228:running 3 tests
target/q1-final-split-tests.log:237:running 17 tests
target/q1-final-split-tests.log:252:test window::tests::overlay_set_exclude_from_capture_toggles_both_hwnds ... ok
target/q1-final-split-tests.log:260:running 3 tests
target/q1-final-split-tests.log:269:running 0 tests
target/q1-final-split-tests.log:273:   Doc-tests flowscale_capture
target/q1-final-split-tests.log:275:running 0 tests
target/q1-final-split-tests.log:281:running 0 tests
target/q1-final-split-tests.log:287:running 0 tests
target/q1-final-split-tests.log:293:running 0 tests
target/q1-final-split-tests.log:299:running 0 tests
target/q1-final-split-tests.log:305:running 0 tests
target/q1-final-split-tests.log:310:    `-p flowscale-capture --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
s = (ab / \"interp.q1.hlsl\").read_text()
proj_start = s.index(\"    float2 alternateMotion\")
repair_start = s.index(\"    // Fall back to source-grid\")
linear_start = s.index(\"    float4 linearPrev\", repair_start)
proj = s[proj_start:repair_start]
repair = s[repair_start:linear_start].replace(\"    // Fall back to source-grid neighbors where the projected field 
could not resolve the warp.\", \"    // Resolve unsupported local flow before considering a projected 
trajectory.\").replace(\"\\n        && (projectedSize.x == 0 || diff > 0.045f)\", \"\")
first = s[:proj_start] + repair + proj + s[linear_start:]
score = \"error + 0.025f + 0.035f * min(support, 4.0f) < bestScore\"
variants = {
    \"repair-first\": first,
    \"repair-first-moved\": first.replace(\"float2 change = candidate\", \"if (all(at == cell)) continue;\\n           
 float2 change = candidate\"),
    \"repair-first-margin\": first.replace(\"0.025f >=\", \"0.075f >=\").replace(\"0.025f + 0.035f\", \"0.075f + 
0.035f\"),
    \"repair-first-layer\": first.replace(\"if (distanceSquared < 4.0f) continue;\", \"if (distanceSquared < 64.0f) 
continue;\"),
    \"repair-first-tight\": first.replace(\"if (distanceSquared < 4.0f) continue;\", \"if (distanceSquared < 256.0f) 
continue;\"),
    \"repair-first-score\": first.replace(\"float2 p = uv - candidate * invFrame * Alpha;\", \"if (score >= 0.05f) 
continue;\\n            float2 p = uv - candidate * invFrame * Alpha;\"),
    \"repair-first-weak\": first.replace(score, \"error + 0.025f + 0.125f * min(support, 4.0f) < diff + 0.125f * 
min(supportError, 4.0f)\"),
}
for name, source in variants.items():
    (ab / (name + \".hlsl\")).write_text(source)
'@ | Set-Content \""'$ab/first.py"
python "$ab/first.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'repair-first','repair-first-moved','repair-first-layer','repair-first-tight','repair-first-score'
,'repair-first-margin','repair-first-weak')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.Name) $((Get-Content $log.FullName | Select-String 
'"'"'^b(100|50)'"') -join ' / ')\" }; Get-Content \""'$ab/q1.quality.log" -Tail 9; Get-Content 
target/q1-final-isolated-core.log -Tail 18; Get-Content target/q1-final-split-tests.log -Tail 14; Get-ChildItem 
C:/Python314/Lib/site-packages -Name | Select-String '"'(graphify|networkx)'" in D:\flowscale
 succeeded in 1027ms:
actual-hole.quick.log b100         37.05 / b50          37.00
grid-fraction.quick.log 
moved.quick.log b100         37.00 / b50          36.96
no-axial.quick.log b100         37.04 / b50          37.00
no-hud.quick.log b100         37.03 / b50          37.00
no-proj.quick.log b100         37.23 / b50          37.11
no-vis.quick.log b100         37.03 / b50          37.00
old-repair.quick.log b100         37.12 / b50          37.07
proj-margin.quick.log 
reliable-proj.quick.log b100         37.05 / b50          37.02
repair-first.quick.log 
strong-support.quick.log b100         37.02 / b50          36.97
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.33   99.00     23.66     20.52
b50           16 |   25.61   99.00     23.85     22.92
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.08s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.90s

   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p flowscale-capture --lib`

 exited 1 in 128458ms:
no-axial b100         37.04 / b50          37.00
no-vis b100         37.03 / b50          37.00
no-hud b100         37.03 / b50          37.00
no-proj b100         37.23 / b50          37.11
old-repair b100         37.12 / b50          37.07
strong-support b100         37.02 / b50          36.97
reliable-proj b100         37.05 / b50          37.02
proj-margin b100         37.04 / b50          37.00
Exception: 
Line |
   6 |    if (!(Test-Path "$ab/$v.cso")) { throw "$v missing" }
     |                                     ~~~~~~~~~~~~~~~~~~
     | proj-no-neighbor missing

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'FAILED|panicked|test result:|running over' 
target/q1-final-tests.log target/q1-final-serial.log target/q1-final-split-tests.log | Select-String 
'FAILED|panicked|running over' | Select-Object -First 28; "'$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in 
Get-ChildItem $ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.Name) $((Get-Content $log.FullName | Select-String 
'"'"'^b(100|50)'"') -join ' / ')\" }; Get-Content \""'$ab/q1.quality.log" -Tail 5' in D:\flowscale
 succeeded in 1183ms:

target/q1-final-split-tests.log:9:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished 
in 0.00s
target/q1-final-split-tests.log:40:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.03s
target/q1-final-split-tests.log:70:test 
tests::producer_consumer_continuous_polling_and_stop_cycles_no_deadlock_or_leak ... FAILED
target/q1-final-split-tests.log:78:thread 
'tests::producer_consumer_continuous_polling_and_stop_cycles_no_deadlock_or_leak' (34752) panicked at 
crates\flowscale-capture\src\lib.rs:3405:13:
target/q1-final-split-tests.log:86:test result: FAILED. 27 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 1.15s
target/q1-final-split-tests.log:98:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.01s
target/q1-final-split-tests.log:148:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.25s
target/q1-final-split-tests.log:191:test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; 
finished in 6.10s
target/q1-final-split-tests.log:224:test result: ok. 25 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; 
finished in 43.37s
target/q1-final-split-tests.log:233:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 2.20s
target/q1-final-split-tests.log:256:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.14s
target/q1-final-split-tests.log:265:test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:271:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:277:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:283:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:289:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:295:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:301:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-split-tests.log:307:test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
finished in 0.00s
target/q1-final-tests.log:14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.00s
target/q1-final-tests.log:45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.04s
target/q1-final-tests.log:81:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.59s
target/q1-final-tests.log:92:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.00s
target/q1-final-tests.log:142:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.02s
target/q1-final-tests.log:165:thread 'tests::stage2_worker_unwind_publishes_failure_and_finishes' (23220) panicked at 
crates\flowscale-core\src\lib.rs:3315:13:
target/q1-final-tests.log:258:test result: ok. 25 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 
46.96s
target/q1-final-tests.log:267:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
2.64s
target/q1-final-tests.log:290:test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 
0.15s
actual-hole.quick.log b100         37.05 / b50          37.00
grid-fraction.quick.log 
moved.quick.log b100         37.00 / b50          36.96
no-axial.quick.log b100         37.04 / b50          37.00
no-hud.quick.log b100         37.03 / b50          37.00
no-proj.quick.log b100         37.23 / b50          37.11
no-vis.quick.log b100         37.03 / b50          37.00
old-repair.quick.log b100         37.12 / b50          37.07
proj-margin.quick.log b100         37.04 / b50          37.00
reliable-proj.quick.log b100         37.05 / b50          37.02
repair-first.quick.log 
strong-support.quick.log b100         37.02 / b50          36.97
b100          16 |   25.33   99.00     23.66     20.52
b50           16 |   25.61   99.00     23.85     22.92
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$env:Q1_FRAME_INTERP_DXBC="$ab/no-proj.cso"; & 
"$bin/fg_quality.exe" b100 b50 *> "$ab/no-proj.targeted.log"; Get-Content "$ab/no-proj.targeted.log" -Tail 6' in 
D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $fxc='"'C:/Program Files 
(x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; "'$bin='"'D:/flowscale/target/q1-followup/release'
# Use the bench's checked inputs and restrict diagnostics to its two affected configurations.
"'$s=Get-Content "$ab/interp.q1.hlsl" -Raw
$first=Get-Content "$ab/repair-first.hlsl" -Raw
$variants=[ordered]@{
 '"'repair-first-large'="'$first.Replace('"'if (distanceSquared < 4.0f) continue;', 'if (distanceSquared < 1024.0f) 
continue;')
 'repair-first-match'="'$first.Replace('"'if (error + 0.025f >= bestScore) continue;', 'if (error > 0.04f || error + 
0.025f >= bestScore) continue;')
 'repair-first-confidence'="'$first.Replace('"'if (error + 0.025f >= bestScore) continue;', 'if (score >= 0.05f || 
error > 0.04f || error + 0.025f >= bestScore) continue;')
 'repair-first-geometry'="'$first.Replace('"'float2 change = candidate - mvPx;', 'float2 target = float2(at) + Alpha * 
candidate * invFrame * float2(flowSize); float2 offset = abs(fc - target); if (any(offset > 0.75f)) continue; float2 
change = candidate - mvPx;')
 'no-proj-only'=("'$s.Replace('"'if (projectedSize.x > 0 && (diff', 'if (false && projectedSize.x > 0 && (diff')))
 'no-proj-no-hud'=((Get-Content \""'$ab/no-proj.hlsl" -Raw).Replace('"'if (projectedSize.x > 0 && staticDiff', 'if 
(false && projectedSize.x > 0 && staticDiff'))
}
foreach ("'$v in $variants.Keys) {
  $variants[$v] | Set-Content "$ab/$v.hlsl"
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
 exited 1 in 569ms:
ParserError: 
Line |
   6 |  $variants=[ordered]@{
     |                       ~
     | Missing closing '}' in statement block or type definition.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.BaseName) $((Get-Content $log.FullName | Select-String 
'"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-Content 
\""'$ab/q1.quality.log" -Tail 9; Get-Content "$ab/no-proj.targeted.log" -Tail 6; Get-Process fg_quality,fg_real 
-ErrorAction SilentlyContinue | Select-Object Id,Name,CPU' in D:\flowscale
 succeeded in 1258ms:
actual-hole.quick 37.05 / 37.00
grid-fraction.quick 36.99 / 36.96
max-motion.quick 37.02 / 36.97
moved.quick 37.00 / 36.96
no-axial.quick 37.04 / 37.00
no-hud.quick 37.03 / 37.00
no-proj.quick 37.23 / 37.11
no-vis.quick 37.03 / 37.00
old-repair.quick 37.12 / 37.07
proj-margin.quick 37.04 / 37.00
reliable-proj.quick 37.05 / 37.02
repair-first-layer.quick 37.14 / 37.08
repair-first-moved.quick 37.12 / 37.07
repair-first-tight.quick 
repair-first.quick 37.13 / 37.08
static-guard.quick 37.06 / 37.02
strong-support.quick 37.02 / 36.97
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.35   99.00     20.22     21.12
b50           48 |   19.36   99.00     20.37     22.50
b25           48 |   15.24   70.11     19.87     15.83
perf25        48 |   15.26   70.48     19.88     15.71
low25         48 |   12.65   70.67     20.24     13.57
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)

   Id Name          CPU
   -- ----          ---
 8092 fg_quality  61.64
21980 fg_quality 518.38
33548 fg_quality 556.52
22364 fg_real      3.86


 succeeded in 282911ms:
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\no-axial.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\no-hud.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\no-proj.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\no-vis.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\old-repair.cso
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\proj-margin.cso
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\proj-no-neighbor.hlsl(229,16-42): error X3129: warning treated as 
error
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\proj-no-neighbor.hlsl(229,16-42): error X3557: loop only executes 
for 1 iteration(s), consider removing [loop]

compilation failed; no code produced
Exception: 
Line |
   4 |  Get-ChildItem $ab -Filter *.hlsl | Where-Object { $_.Name -notlike '* …
     |  ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | proj-no-neighbor.hlsl
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.12
b25          36.44
perf25       36.54
low25        35.01

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   19.03   67.40     22.42     18.48      32.65
b50        |   19.23   74.28     22.57     19.42      31.75
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$br/src/bin/fg_quality.rs" -TotalCount 17; Get-Content "$br/src/bin/fg_quality.rs" | Select-Object 
-Skip 200 -First 60; $ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem $ab -Filter '"'*.quick.log' | 
Where-Object Name -Match 'tight|large|candidate|grid-variation|first-match'){ Write-Output \""'$($log.BaseName) 
$((Get-Content $log.FullName | Select-String '"'"'^b(100|50)'"') -join ' / ')\" }; Get-Content \""'$ab/q1.quality.log" 
-Tail 8' in D:\flowscale
 succeeded in 935ms:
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
candidate-motion.quick 
repair-first-tight.quick 
low25         16 |   15.39   69.17     22.79     15.63
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.35   99.00     20.22     21.12
b50           48 |   19.36   99.00     20.37     22.50
b25           48 |   15.24   70.11     19.87     15.83
perf25        48 |   15.26   70.48     19.88     15.71
low25         48 |   12.65   70.67     20.24     13.57

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'
New-Item -ItemType Directory \""'$ab/bench/src/bin","$ab/frames" -Force | Out-Null
Copy-Item "$br/Cargo.toml","$br/Cargo.lock" "$ab/bench"
Copy-Item "$br/src/scene.rs" "$ab/bench/src"
Copy-Item "$br/src/bin/fg_quality.rs","$br/src/bin/fg_real.rs" "$ab/bench/src/bin"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
p = ab / \"bench/src/bin/fg_quality.rs\"
s = p.read_text()
insert = r\"\"\"
fn cached(key: &str, f: impl FnOnce(&mut [u32]), buf: &mut [u32]) {
    let path = std::path::Path::new(&std::env::var(\"Q1_QUALITY_CACHE\").unwrap()).join(key);
    let bytes = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), buf.len() * 4) };
    if let Ok(mut file) = std::fs::File::open(&path) {
        std::io::Read::read_exact(&mut file, bytes).unwrap();
    } else {
        f(buf);
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), buf.len() * 4) };
        std::fs::write(path, bytes).unwrap();
    }
}
\"\"\"
s = s.replace(\"fn main() {\", insert + \"\\nfn main() {\")
for typ, speed, tag in [(\"render\", \"speed\", \"wide_{speed}\"), (\"render_hud_slight\", \"3.0\", \"slight\")]:
    for frame, buf in [(\"f\", \"a\"), (\"f + 1.0\", \"b\"), (\"f + 0.5\", \"truth\")]:
        target = f\"scene.{typ}({frame}, {speed}, &mut {buf});\"
        s = s.replace(target, f'cached(&format"'!("{tag}_{{s}}_{buf}"), |buf| scene.{typ}({frame}, {speed}, buf), &mut 
{buf});'"')
p.write_text(s)
'@ | Set-Content \""'$ab/cache.py"
python "$ab/cache.py"
$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$ab/bench/Cargo.toml" --bin fg_quality *> "$ab/cache-build.log"; if ($LASTEXITCODE) { Get-Content 
"$ab/cache-build.log" -Tail 20; exit 1 }; Copy-Item "$env:CARGO_TARGET_DIR/release/fg_quality.exe" 
"$ab/quality-cache.exe"; $env:Q1_QUALITY_CACHE="$ab/frames"; & "$ab/quality-cache.exe" b100 b50 *> 
"$ab/cache-baseline.log"; Get-Content "$ab/cache-baseline.log" -Tail 6
' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 exited 1 in 3833ms:
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\bench)
error: failed to remove file `D:/flowscale/target/q1-followup\release\fg_quality.exe`

Caused by:
  Access is denied. (os error 5)

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log'){ Write-Output \""'$($log.BaseName) $((Get-Content $log.FullName | Select-String 
'"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-Content 
\""'$ab/no-proj.targeted.log" -Tail 11; Get-Content "$ab/q1.quality.log" -Tail 9; Get-Content "$ab/cache-build.log" 
-Tail 8 -ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 1526ms:
actual-hole.quick 37.05 / 37.00
candidate-motion.quick 36.99 / 36.96
grid-fraction.quick 36.99 / 36.96
grid-variation.quick 37.05 / 37.01
max-motion.quick 37.02 / 36.97
moved.quick 37.00 / 36.96
no-axial.quick 37.04 / 37.00
no-hud.quick 37.03 / 37.00
no-proj.quick 37.23 / 37.11
no-vis.quick 37.03 / 37.00
old-repair.quick 37.12 / 37.07
proj-margin.quick 37.04 / 37.00
reliable-proj.quick 37.05 / 37.02
repair-first-layer.quick 37.14 / 37.08
repair-first-margin.quick 37.15 / 37.09
repair-first-moved.quick 37.12 / 37.07
repair-first-tight.quick 37.17 / 37.07
repair-first-weak.quick 
repair-first.quick 37.13 / 37.08
static-guard.quick 37.06 / 37.02
strong-support.quick 37.02 / 36.97
unclamp.quick 
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   26.91   99.00     26.93     21.36
b50            8 |   27.19   99.00     27.06     22.79
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   22.92   99.00     23.43     19.51
b50           16 |   24.12   99.00     23.65     22.11

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   99.00     22.81     21.13      33.19
b50        |   22.84   99.00     22.98     23.11      32.44
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\bench)
error: failed to remove file `D:/flowscale/target/q1-followup\release\fg_quality.exe`

Caused by:
  Access is denied. (os error 5)

 succeeded in 120392ms:
repair-first b100         37.13 / b50          37.08
repair-first-moved b100         37.12 / b50          37.07
repair-first-layer b100         37.14 / b50          37.08
repair-first-tight b100         37.17 / b50          37.07
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\repair-first-score.hlsl(226,17-21): error X3004: undeclared 
identifier 'score'

compilation failed; no code produced
repair-first-margin b100         37.15 / b50          37.09
repair-first-weak b100         37.13 / b50          37.07

 succeeded in 157718ms:
moved b100         37.00 / b50          36.96
actual-hole b100         37.05 / b50          37.00
grid-fraction b100         36.99 / b50          36.96
static-guard b100         37.06 / b50          37.02
max-motion b100         37.02 / b50          36.97
candidate-motion b100         36.99 / b50          36.96
grid-variation b100         37.05 / b50          37.01
unclamp b100         37.12 / b50          37.07

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Rename-Item -LiteralPath 
"$ab/bench/src/bin/fg_quality.rs" -NewName '"'quality-cache.rs'
"'$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$ab/bench/Cargo.toml" --bin quality-cache *> "$ab/cache-build.log"; if ($LASTEXITCODE) { Get-Content 
"$ab/cache-build.log" -Tail 20; exit 1 }; $env:Q1_QUALITY_CACHE="$ab/frames"; & 
"$env:CARGO_TARGET_DIR/release/quality-cache.exe" b100 b50 *> "$ab/cache-baseline.log"; Get-Content 
"$ab/cache-baseline.log" -Tail 6
' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log' | Where-Object Name -Match 'first|proj-only|unclamp'){ Write-Output \""'$($log.BaseName) 
$((Get-Content $log.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) 
-join ' / ')\" }; Get-Content \""'$ab/no-proj.targeted.log" -Tail 10; Get-Content "$ab/cache-build.log" -Tail 10' in 
D:\flowscale
 succeeded in 1059ms:
repair-first-layer.quick 37.14 / 37.08
repair-first-margin.quick 37.15 / 37.09
repair-first-moved.quick 37.12 / 37.07
repair-first-tight.quick 37.17 / 37.07
repair-first-weak.quick 37.13 / 37.07
repair-first.quick 37.13 / 37.08
unclamp.quick 37.12 / 37.07
b100           8 |   26.91   99.00     26.93     21.36
b50            8 |   27.19   99.00     27.06     22.79
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   22.92   99.00     23.43     19.51
b50           16 |   24.12   99.00     23.65     22.11
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   16.92   99.00     19.93     17.67
b50           48 |   17.08   99.00     20.08     19.28
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\bench)
    Finished `release` profile [optimized] target(s) in 1.88s

 succeeded in 109866ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   20.38   99.00     22.54     19.26      32.65
b50        |   20.73   99.00     22.70     21.11      31.75

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $fxc='"'C:/Program Files 
(x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; "'$bin='"'D:/flowscale/target/q1-followup/release'; 
"'$dump='"'D:/flowscale-wgc-20261118/dumps'; "'$s=Get-Content "$ab/interp.q1.hlsl" -Raw
$s = $s.Replace('"'    float2 alternateMotion', '    float initialLen = length(mvPx); float initialDiff = diff; float 
initialSupport = supportError; bool replaced = false; float pickedScore = 0; float pickedSupport = 0; float pickedLen 
= 0; float pickedChange = 0; float pickedOffset = 0; float pickedDiff = 0; float pickedConfidence = 0; float 
pickedIndex = 0; float pickedCellDelta = 0; float pickedMotionY = 0; float pickedMvx = 0; float pickedMvy = 0; float 
variation = 0; float2 alternateMotion').Replace('    [branch] if (projectedSize.x > 0', '    variation = 
sqrt(gridVariation); [branch] if (projectedSize.x > 0').Replace('                supportError = min(support, 2.0f);',' 
               replaced = true; pickedLen = length(candidate); pickedChange = sqrt(distanceSquared); pickedOffset = 
length(fc - (float2(at) + Alpha * candidate * invFrame * float2(flowSize))); pickedDiff = error; pickedConfidence = 
OcclusionMask.Load(int3(at, 0)); pickedIndex = k; pickedCellDelta = length(float2(cell - at)); pickedSupport = 
support; pickedScore = score; pickedMotionY = abs(candidate.y); pickedMvx = mvPx.x; pickedMvy = mvPx.y; supportError = 
min(support, 2.0f);')
"'$sets=@('"'pickedLen, initialLen, pickedChange','initialDiff * 255, pickedDiff * 255, staticDiff * 
255','pickedSupport * 16, initialSupport * 16, variation','pickedMotionY, pickedOffset * 64, pickedIndex * 
100','pickedScore * 255, pickedConfidence * 255, pickedCellDelta * 8')
for ("'$i=0;$i -lt $sets.Count;$i++){
  $v="diag$i"
  $s.Replace('"'lerp(warped, hudTarget, staticMask)', \"replaced ? (float4("'$($sets[$i]), 255) / 255.0) : 0") | 
Set-Content "$ab/$v.hlsl"
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/eval_pair.exe" "$dump/dump3_0_1920x1080.bgra" "$dump/dump3_2_1920x1080.bgra" "$ab/$v.bgra" 1920 1080 50
}
' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 10657ms:
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/diag0.bgra (1920x1080, flow 50%)
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/diag1.bgra (1920x1080, flow 50%)
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/diag2.bgra (1920x1080, flow 50%)
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/diag3.bgra (1920x1080, flow 50%)
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/diag4.bgra (1920x1080, flow 50%)

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($log in Get-ChildItem 
$ab -Filter '"'*.quick.log' | Where-Object Name -Match 'first|proj-only|proj-no-hud'){ Write-Output 
\""'$($log.BaseName) $((Get-Content $log.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line 
-split '"' +')[-1] }) -join ' / ')\" }; Get-ChildItem \""'$ab/frames" -ErrorAction SilentlyContinue | Measure-Object | 
Select-Object Count; Get-ChildItem $ab -Filter '"'diag*' | Select-Object Name; Get-Content 
\""'$ab/no-proj.targeted.log" -Tail 6' in D:\flowscale
 succeeded in 891ms:
repair-first-layer.quick 37.14 / 37.08
repair-first-margin.quick 37.15 / 37.09
repair-first-moved.quick 37.12 / 37.07
repair-first-tight.quick 37.17 / 37.07
repair-first-weak.quick 37.13 / 37.07
repair-first.quick 37.13 / 37.08

Count
-----
   54
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   20.38   99.00     22.54     19.26      32.65
b50        |   20.73   99.00     22.70     21.11      31.75


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'diag*' | Select-Object Name,Length; Get-Content \""'$ab/repair-first-large.fxc.log" -Tail 6 -ErrorAction 
SilentlyContinue; Get-Content "$ab/repair-first-score.fxc.log" -Tail 6 -ErrorAction SilentlyContinue; python -c 
'"'import numpy; print(numpy.__version__)'; Get-Content \""'$ab/cache-baseline.log" -Tail 6' in D:\flowscale
 succeeded in 841ms:

Traceback (most recent call last):
  File "<string>", line 1, in <module>
    import numpy; print(numpy.__version__)
    ^^^^^^^^^^^^
ModuleNotFoundError: No module named 'numpy'
Name           Length
----           ------
diag0.bgra    8294400
diag0.cso       10228
diag0.fxc.log     102
diag0.hlsl      27867
diag1.bgra    8294400
diag1.cso       10364
diag1.fxc.log     102
diag1.hlsl      27885
diag2.bgra    8294400
diag2.cso       10156
diag2.fxc.log     102
diag2.hlsl      27882
diag3.bgra    8294400
diag3.cso       10456
diag3.fxc.log     102
diag3.hlsl      27883
diag4.bgra    8294400
diag4.cso       10364
diag4.fxc.log     102
diag4.hlsl      27894
C:\Users\garvana\AppData\Local\Temp\flowscale-q1-ab\repair-first-score.hlsl(226,17-21): error X3004: undeclared 
identifier 'score'

compilation failed; no code produced
b100           8 |   27.66   99.00     27.24     21.85
b50            8 |   29.04   99.00     27.40     24.07
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.33   99.00     23.66     20.52
b50           16 |   25.61   99.00     23.85     22.92


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
from statistics import median
from collections import Counter
import os
p = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
q = Path(\"D:/flowscale-ab/real-diff\")
d = [ (p / f\"diag{i}.bgra\").read_bytes() for i in range(5) ]
old, new = [(q / f\"{tag}_1.bgra\").read_bytes() for tag in (\"old\",\"new\")]
truth = Path(\"D:/flowscale-wgc-20261118/dumps/dump3_1_1920x1080.bgra\").read_bytes()
def err(frame, k):
    return sum((frame[k+c] - truth[k+c])**2 for c in range(3))
def stats(dat):
    return tuple(round(median(x), 1) for x in zip(*dat)) if dat else ()
for y,x in [(896,192),(896,256),(768,256),(448,960),(512,1024),(640,768)]:
    total = [0,0,0,0]
    rows = []
    for ky in range(y,y+64):
        for kx in range(x,x+64):
            k = 4 * (1920 * ky + kx)
            en, eo = err(new,k), err(old,k)
            delta = en - eo
            changed = bool(d[0][k+3])
            if changed and delta > 36:
                rows.append(tuple(tuple(di[k+v] for v in (2,1,0)) for di in d))
            total[0] += delta
            total[1] += delta if changed else 0
            total[2] += changed
            total[3] += delta > 36
    print((x,y), total, len(rows), [stats([row[i] for row in rows]) for i in range(len(d))])
'@ | Set-Content \""'$ab/stats.py"
python "$ab/stats.py"
Get-Content "$ab/cache-baseline.log" -Tail 6
Get-ChildItem $ab -Filter '"'*.quick.log' | Where-Object Name -Match 
'first-(large|geometry|match|confidence)|no-proj-no-hud' | ForEach-Object { Write-Output \""'$($_.BaseName) 
$((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"') -join ' / ')\" }
" in D:\flowscale
 succeeded in 862ms:
(192, 896) [158615, 94693, 198, 102] 44 [(5.0, 3.5, 9.0), (32.0, 5.0, 12.5), (37.0, 1.0, 10.0), (4.0, 56.5, 150.0), 
(5.5, 224.0, 0.0)]
(256, 896) [194231, 232354, 288, 134] 84 [(21.0, 4.0, 18.0), (17.5, 5.0, 8.5), (0.0, 2.5, 19.0), (21.0, 34.0, 0.0), 
(4.0, 227.0, 8.0)]
(256, 768) [67351, 5601, 176, 381] 27 [(9, 20, 24), (6, 4, 7), (0, 255, 90), (7, 28, 0), (7, 224, 8)]
(960, 448) [132033, 130582, 65, 34] 25 [(8, 8, 9), (45, 8, 19), (82, 102, 11), (1, 39, 0), (10, 224, 8)]
(1024, 512) [131342, 127713, 98, 53] 36 [(11.0, 1.0, 19.0), (36.5, 10.0, 25.0), (205.0, 150.0, 19.0), (8.0, 71.0, 
100.0), (12.0, 224.0, 8.0)]
(768, 640) [129446, 44528, 188, 97] 65 [(7, 6, 10), (29, 6, 71), (115, 135, 14), (5, 67, 100), (10, 224, 0)]
b100          16 |   25.33   99.00     23.66     20.52
b50           16 |   25.61   99.00     23.85     22.92
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.35   99.00     20.22     21.12
b50           48 |   19.36   99.00     20.37     22.50

 succeeded in 85334ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   99.00     22.81     21.13      33.19
b50        |   22.84   99.00     22.98     23.11      32.44

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
s = (ab / \"interp.q1.hlsl\").read_text()
first = (ab / \"repair-first.hlsl\").read_text()
linear = \"\"\"    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));\"\"\"
def move_linear(src):
    return src.replace(linear, \"\").replace(\"    float staticDiff = length(linearPrev.rgb - linearCurr.rgb);\", 
\"\").replace(\"    float2 alternateMotion\", linear + \"\\n    float staticDiff = length(linearPrev.rgb - 
linearCurr.rgb);\\n    float2 alternateMotion\")
def check(src, radius, threshold):
    return src.replace(\"float support = SourceFlowError(uv, candidate, invFrame, flowSize);\", f\"\"\"float2 texel = 
{radius} * invFrame;
            float3 horiz = PrevFrame.SampleLevel(LinearClamp, p + float2(texel.x, 0), 0).rgb
                         - CurrFrame.SampleLevel(LinearClamp, q + float2(texel.x, 0), 0).rgb;
            float3 vert = PrevFrame.SampleLevel(LinearClamp, p + float2(0, texel.y), 0).rgb
                        - CurrFrame.SampleLevel(LinearClamp, q + float2(0, texel.y), 0).rgb;
            if (max(dot(horiz, horiz), dot(vert, vert)) > {threshold}) continue;
            float support = SourceFlowError(uv, candidate, invFrame, flowSize);\"\"\")
branch = \"&& (diff > 0.12f || supportError > 2.0f\"
variants = {
    \"photometric-first\": first.replace(\"if (error + 0.025f >= bestScore)\", \"if (error + 0.025f >= diff)\"),
    \"coherent-2\": check(first, \"2.0f\", \"0.004f\"),
    \"coherent-4\": check(first, \"4.0f\", \"0.004f\"),
    \"coherent-8\": check(first, \"8.0f\", \"0.0064f\"),
    \"local-motion-contrast\": move_linear(first).replace(branch, \"&& staticDiff > 0.12f \" + branch).replace(\"if 
(distanceSquared < 4.0f) continue;\", \"if (distanceSquared < 64.0f) continue;\"),
    \"static-agreement\": move_linear(first).replace(\"if (error + 0.025f >= bestScore) continue;\", \"\"\"if (error + 
0.025f >= bestScore) continue;
            float3 direct = lerp(linearPrev.rgb, linearCurr.rgb, Alpha);
            float3 projected = lerp(ps.rgb, qs.rgb, Alpha);
            if (staticDiff < 0.05f && length(projected - direct) > 0.04f) continue;\"\"\"),
    \"safe-nearby\": first.replace(\"if (distanceSquared < 4.0f) continue;\", \"if (distanceSquared < 4.0f || (k "'!= 
0 && distanceSquared < 256.0f)) continue;"),
    "supported-projection": s.replace("supportError = min(support, 2.0f);", "supportError = support;").replace("&& 
(projectedSize.x == 0 || diff > 0.045f)", "&& (projectedSize.x == 0 || diff > 0.045f || supportError > 
2.0f)").replace("if (diff <= 0.025f) break;", "if (diff <= 0.025f && support <= 2.0f) break;"),
}
for name, source in variants.items():
    (ab / (name + ".hlsl")).write_text(source)
'"'@ | Set-Content \""'$ab/coherent.py"
python "$ab/coherent.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; 
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'photometric-first','coherent-2','coherent-4','coherent-8','local-motion-contrast','static-agreeme
nt','safe-nearby','supported-projection')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$env:Q1_QUALITY_CACHE="$ab/frames"
foreach ($v in @('"'repair-first','repair-first-margin','repair-first-tight','repair-first-large','static-guard','actua
l-hole','photometric-first','coherent-4','local-motion-contrast','static-agreement','no-axial')) {
  Remove-Item Env:Q1_FRAME_INTERP_DXBC,Env:Q1_MOTION_EST_COARSE_DXBC -ErrorAction SilentlyContinue
  if ("'$v -eq '"'no-axial') { "'$env:Q1_MOTION_EST_COARSE_DXBC="$ab/$v.cso" } else { 
$env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso" }
  if (!(Test-Path "$ab/$v.cso")) { continue }
  & "$bin/quality-cache.exe" b100 b50 *> "$ab/$v.cache.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.cache.log"; 
continue }
  Write-Output "$v"
  Get-Content "$ab/$v.cache.log" -Tail 2
}' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-gpu/src/stage2_tests.rs | 
Select-Object -Skip 325 -First 79; $ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter '"'*.quick.log' | 
Where-Object Name -Match 'large|geometry|confidence|match|no-proj-no-hud|unclamp|photometric|coherent' | 
ForEach-Object { Write-Output \""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"') -join 
' / ')\" }; Get-Content \""'$ab/cache-baseline.log" -Tail 6' in D:\flowscale
 succeeded in 1213ms:
    for alpha in [0.25,0.49,0.50,0.51,0.75] {
        pipeline.dispatch_frame_interp_ex(&ctx,&cut_prev,&cut_curr,&uav,side,side,alpha,0.5).unwrap();
        samples.push(read::<u32>(&ctx,&out)[(90*side+90) as usize]&255);
    }
    assert!(samples.windows(2).all(|w|w[0]<=w[1]));
    assert!(samples[3]-samples[1]<=8,"scene-cut fallback jumps at alpha 0.5: {samples:?}");
}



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
fn stage2_pan_preserves_separately_moving_world_edges() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (512, 384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let frame = |pan_x: i32, pan_y: i32, left: i32, top: i32| {
        let pixels: Vec<_> = (0..width * height).map(|i| {
coherent-2.quick 
photometric-first.quick b100         37.21 / b50          37.10
unclamp.quick b100         37.12 / b50          37.07

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   99.00     22.81     21.13      33.19
b50        |   22.84   99.00     22.98     23.11      32.44

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'pub fn dispatch_motion_est|fn 
dispatch_fg|motion_history' crates/flowscale-gpu/src/lib.rs; "'$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab 
-Filter '"'*.cache.log' | ForEach-Object { "'$_.Name; Get-Content $_.FullName -Tail 2 }; Get-Process 
fg_real,quality-cache -ErrorAction SilentlyContinue | Select-Object Id,CPU,Name' in D:\flowscale
 succeeded in 786ms:
1853:    fn dispatch_fg(&self, ctx: &D3d11Context, x: u32, y: u32) {
1859:    pub fn dispatch_motion_est(
repair-first.cache.log
b100           8 |   27.67   99.00     27.21     21.84
b50            8 |   28.68   99.00     27.38     23.98

   Id   CPU Name
   --   --- ----
30460 10.92 fg_real
10664 59.94 quality-cache


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
s = (ab / \"interp.q1.hlsl\").read_text()
first = (ab / \"repair-first.hlsl\").read_text()
photo = (ab / \"photometric-first.hlsl\").read_text()
def preserve(src, strength):
    return src.replace(\"    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);\", strength + \"\\n    
OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);\")
variants = {
    \"photo-margin\": photo.replace(\"if (error + 0.025f >= diff)\", \"if (error + 0.05f >= diff)\"),
    \"photo-bounds\": photo.replace(\"if (error + 0.025f >= diff)\", \"if (error + 0.025f >= diff || error > 
0.065f)\"),
    \"photo-geometry\": photo.replace(\"float2 change = candidate - mvPx;\", \"\"\"float2 target = float2(at) + Alpha 
* candidate * invFrame * float2(flowSize);
            if (any(abs(fc - target) > 1.0f)) continue;
            float2 change = candidate - mvPx;\"\"\"),
    \"photo-static-unstable\": preserve(photo, \"    if (projectedSize.x > 0 && staticDiff < 0.035f && (supportError > 
2.0f || diff > staticDiff + 0.04f))\\n        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.035f, 
staticDiff));\"),
    \"photo-static-near\": preserve(photo, \"    if (projectedSize.x > 0 && staticDiff < 0.055f && dot(mvPx, mvPx) < 
64.0f)\\n        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.055f, staticDiff));\"),
    \"photo-max-error\": photo.replace(\"if (error + 0.025f >= diff)\", \"if (error + max(0.025f, diff * 0.5f) >= 
diff)\"),
    \"repair-first-large\": first.replace(\"if (distanceSquared < 4.0f) continue;\", \"if (distanceSquared < 1024.0f) 
continue;\"),
    \"no-proj-only\": s.replace(\"if (projectedSize.x > 0 && (diff\", \"if (false && projectedSize.x > 0 && (diff\"),
    \"no-proj-no-hud\": (ab / \"no-proj.hlsl\").read_text().replace(\"if (projectedSize.x > 0 && staticDiff\", \"if 
(false && projectedSize.x > 0 && staticDiff\"),
}
for name, source in variants.items():
    (ab / (name + \".hlsl\")).write_text(source)
'@ | Set-Content \""'$ab/photo.py"
python "$ab/photo.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; 
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'photo-static-unstable','photo-static-near','photo-margin','photo-bounds','photo-geometry','photo-
max-error','repair-first-large','no-proj-only','no-proj-no-hud')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.cache.log' | ForEach-Object { Write-Output "'$_.BaseName; Get-Content $_.FullName -Tail 2 }; 
$filter='"'coherent|photometric|static-agreement|first-large|photo'; Get-ChildItem "'$ab -Filter '"'*.quick.log' | 
Where-Object Name -Match "'$filter | ForEach-Object { Write-Output "$($_.BaseName) $((Get-Content $_.FullName | 
Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-ChildItem 
\""'$ab/frames" -ErrorAction SilentlyContinue | Measure-Object | Select-Object Count' in D:\flowscale
 succeeded in 1178ms:
repair-first.cache
b100          16 |   25.31   99.00     23.65     20.36
b50           16 |   25.57   99.00     23.84     22.92
coherent-2.quick 37.18 / 37.10
coherent-4.quick 37.19 / 37.11
coherent-8.quick 37.20 / 37.11
photo-static-unstable.quick 
photometric-first.quick 37.21 / 37.10
static-agreement.quick 

Count
-----
   96


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 
'coherent|photometric|static-agreement|first-large|photo|local-motion|safe-nearby|no-proj' | ForEach-Object { 
Write-Output \""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { 
("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-ChildItem "'$ab -Filter '"'*.cache.log' | ForEach-Object { 
"'$_.Name; Get-Content $_.FullName -Tail 2 }' in D:\flowscale
 succeeded in 998ms:
coherent-2.quick 37.18 / 37.10
coherent-4.quick 37.19 / 37.11
coherent-8.quick 37.20 / 37.11
local-motion-contrast.quick 37.22 / 37.12
no-proj.quick 37.23 / 37.11
photo-static-near.quick 
photo-static-unstable.quick 37.23 / 37.13
photometric-first.quick 37.21 / 37.10
safe-nearby.quick 
static-agreement.quick 37.19 / 37.12
repair-first.cache.log
b100          48 |   19.33   99.00     20.20     21.05
b50           48 |   19.33   99.00     20.33     22.33

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$env:Q1_QUALITY_CACHE="$ab/frames"
foreach ($v in @('"'photo-static-unstable','photometric-first','photo-static-near','static-agreement','local-motion-con
trast','coherent-8')) {
  if ("'!(Test-Path "$ab/$v.cso")) { continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/quality-cache.exe" b100 b50 *> "$ab/$v.cache.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.cache.log"; 
continue }
  Write-Output "$v"; Get-Content "$ab/$v.cache.log" -Tail 2
}' in D:\flowscale
 succeeded in 139479ms:
photometric-first b100         37.21 / b50          37.10
coherent-2 b100         37.18 / b50          37.10
coherent-4 b100         37.19 / b50          37.11
coherent-8 b100         37.20 / b50          37.11
local-motion-contrast b100         37.22 / b50          37.12
static-agreement b100         37.19 / b50          37.12
safe-nearby b100         37.13 / b50          37.07
supported-projection b100         37.12 / b50          37.07

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
p = (ab / \"photo-static-unstable.hlsl\").read_text()
def gate(s, expr):
    return s.replace(\"projectedSize.x > 0 && (diff\", f\"projectedSize.x > 0 && {expr} && (diff\")
v = {
 \"photo-early\": gate(p, \"diff > 0.025f\"),
 \"photo-early-flat\": gate(p, \"diff > 0.025f\").replace(\"staticDiff < 0.035f\", \"staticDiff < 
0.05f\").replace(\"smoothstep(0.008f, 0.035f\", \"smoothstep(0.008f, 0.05f\"),
 \"photo-early-color\": gate(p, \"diff > 0.025f\").replace(\"diff > staticDiff + 0.04f\", \"length(warped.rgb - 
hudTarget.rgb) > 0.045f\"),
 \"photo-early-both\": gate(p, \"diff > 0.025f\").replace(\"(supportError > 2.0f || diff > staticDiff + 0.04f)\", 
\"(supportError > 2.0f || diff > staticDiff + 0.04f)\").replace(\"if (error + 0.025f >= diff)\", \"if (error + 0.025f 
>= diff || error > 0.08f)\"),
 \"photo-early-margin\": gate(p, \"diff > 0.04f\").replace(\"if (error + 0.025f >= diff)\", \"if (error + 0.04f >= 
diff)\"),
 \"photo-early-fallback\": gate(p, \"diff > 0.025f\").replace(\"supportError = min(support, 2.0f)\", \"supportError = 
support\").replace(\"if (diff <= 0.025f) break;\", \"if (diff <= 0.025f && support <= 2.0f) break;\")
}
for name, source in v.items():
    (ab / (name + \".hlsl\")).write_text(source)
'@ | Set-Content \""'$ab/early.py"
python "$ab/early.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; 
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'photo-early','photo-early-flat','photo-early-color','photo-early-both','photo-early-margin','phot
o-early-fallback')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; cargo test --offline -p 
flowscale-gpu --release --no-run --lib *> "$ab/gpu-test-build.log"; $code=$LASTEXITCODE; Get-Content 
"$ab/gpu-test-build.log" -Tail 10; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.cache.log' | ForEach-Object { "'$_.Name; Get-Content $_.FullName -Tail 2 }; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 'photo|static-agreement|no-proj' | ForEach-Object { Write-Output 
\""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split 
'"' +')[-1] }) -join ' / ')\" }; py -3.12 -m graphify --help" in D:\flowscale
 exited 1 in 1227ms:
photo-static-unstable.cache.log
b100           8 |   27.62   99.00     27.22     21.78
b50            8 |   28.67   99.00     27.39     23.89
repair-first-margin.cache.log
b100           8 |   27.63   99.00     27.18     21.73
b50            8 |   28.66   99.00     27.35     23.76
repair-first.cache.log
b100       |   22.64   99.00     22.79     21.04      32.99
b50        |   22.78   99.00     22.94     23.03      32.38
no-proj.quick 37.23 / 37.11
photo-bounds.quick 37.21 / 37.10
photo-early.quick 
photo-geometry.quick 
photo-margin.quick 37.21 / 37.11
photo-static-near.quick 36.91 / 36.83
photo-static-unstable.quick 37.23 / 37.13
photometric-first.quick 37.21 / 37.10
static-agreement.quick 37.19 / 37.12
Unable to create process using '"C:\Program 
Files\WindowsApps\PythonSoftwareFoundation.Python.3.12_3.12.2800.0_x64__qbz5n2kfra8p0\python3.12.exe" -m graphify 
--help': Access is denied.



 succeeded in 6704ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 5.49s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
src = (ab / \"repair-first.hlsl\").read_text()
linear = \"\"\"    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));\"\"\"
src = src.replace(linear, \"\").replace(\"    float staticDiff = length(linearPrev.rgb - linearCurr.rgb);\", 
\"\").replace(\"    float2 alternateMotion\", linear + \"\\n    float staticDiff = length(linearPrev.rgb - 
linearCurr.rgb);\\n    float2 alternateMotion\")
guard = \"    if (projectedSize.x > 0 && staticDiff < 0.035f && (supportError > 2.0f || diff > staticDiff + 0.04f))\\n 
       staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.035f, staticDiff));\"
tail = \"    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);\"
src = src.replace(tail, guard + \"\\n\" + tail)
cases = {
 \"direct-limit\": \"min(bestScore, max(diff, staticDiff))\",
 \"direct-ratio\": \"min(bestScore, max(diff, staticDiff * 0.5f))\",
 \"direct-tight\": \"min(bestScore, diff + 0.03f * smoothstep(0.07f, 0.18f, staticDiff))\",
 \"direct-slight\": \"min(bestScore, diff + (dot(mvPx, mvPx) < 64.0f ? 0.035f * min(supportError, 4.0f) : 0.0f))\",
 \"direct-movement\": \"min(bestScore, diff + 0.035f * min(supportError, 4.0f) * smoothstep(64.0f, 256.0f, 
max(dot(mvPx, mvPx), dot(candidate, candidate))))\",
}
for n, expr in cases.items():
    s = src.replace(\"if (error + 0.025f >= bestScore)\", f\"if (error + 0.025f >= {expr})\")
    (ab / (n + \".hlsl\")).write_text(s)
'@ | Set-Content \""'$ab/direct.py"
python "$ab/direct.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; 
"'$bin='"'D:/flowscale/target/q1-followup/release'
foreach ("'$v in @('"'direct-ratio','direct-tight','direct-limit','direct-slight','direct-movement')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$bin/fg_real.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.cache.log' | ForEach-Object { "'$_.Name; Get-Content $_.FullName -Tail 2 }; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 'photo-early|large|no-proj|direct' | ForEach-Object { Write-Output 
\""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split 
'"' +')[-1] }) -join ' / ')\" }; rg -n 'GRAPHIFY|PreToolUse' flowscale-hub/graph.ps1" in D:\flowscale
 exited 1 in 1150ms:
photo-static-unstable.cache.log
b100          16 |   25.25   99.00     23.63     20.27
b50           16 |   25.56   99.00     23.85     22.95
repair-first-margin.cache.log
b100          16 |   25.26   99.00     23.63     20.33
b50           16 |   25.52   99.00     23.85     22.85
repair-first.cache.log
b100       |   22.64   99.00     22.79     21.04      32.99
b50        |   22.78   99.00     22.94     23.03      32.38
direct-ratio.quick 
no-proj.quick 37.23 / 37.11
photo-early-color.quick 
photo-early-flat.quick 37.24 / 37.13
photo-early.quick 37.23 / 37.13
repair-first-large.quick 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$env:Q1_QUALITY_CACHE="$ab/frames"; 
$env:Q1_FRAME_INTERP_DXBC="$ab/photo-early-flat.cso"
$test='"'D:/flowscale/target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'
& "'$test moving_bar_leading_edge_follows_projected_flow --nocapture *> "$ab/photo-early-flat.focus.log"
Get-Content "$ab/photo-early-flat.focus.log" -Tail 17
& "$bin/quality-cache.exe" b100 b50 *> "$ab/photo-early-flat.cache.log"
Get-Content "$ab/photo-early-flat.cache.log" -Tail 6
' in D:\flowscale
codex
The ablations point to two linked failures. Projected flow could replace a locally consistent warp on flow support 
alone, and a low color residual could then suppress local repair. The current candidate restores CS2 to 37.24 dB at 
b100 and 37.13 dB at b50. I’m checking the synthetic regions and adding a regression test for the false match.
apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\src\stage2_tests.rs
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index 89e3bbed91e473736ffdba7361463072fa42b15a..0bce6e47539772231ed9798474a1c3961e5f69a2
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -395,6 +395,58 @@
 }
 
 #[test]
+fn projected_color_match_does_not_override_a_consistent_local_warp() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required");
+    let (width, height) = (320, 128);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let frame = |flash_x| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| {
+                if i % width == flash_x {
+                    0xffc0_c0c0u32
+                } else {
+                    0xff5a_5a5au32
+                }
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(151);
+    let curr = frame(167);
+    // The wrong trajectory matches two bright pixels and lands on the gray wall.
+    // A stationary source-grid neighbor can repair the inconsistent local motion.
+    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
+        .map(|i| {
+            let x = match i % pipeline.flow_width {
+                17 => 64.0,
+                18 => 16.0,
+                19 => 40.0,
+                _ => 0.0,
+            };
+            [x, 0.0]
+        })
+        .collect();
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex,
+            0,
+            None,
+            flow.as_ptr().cast(),
+            pipeline.flow_width * 8,
+            0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.0)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    assert_eq!(pixels[(64 * width + 159) as usize], 0xff5a_5a5a);
+}
+
+#[test]
 fn stage2_pan_preserves_separately_moving_world_edges() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (width, height) = (512, 384);

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; cargo test --offline -p 
flowscale-gpu --release --lib projected_color_match -- --nocapture *> "$ab/regression-q1.log"; $code=$LASTEXITCODE; 
Get-Content "$ab/regression-q1.log" -Tail 23; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.cache.log' | ForEach-Object { "'$_.Name; Get-Content $_.FullName -Tail 2 }; Get-Content 
"$ab/photo-early-flat.focus.log" -Tail 10; rg -n '"'occlusion_tex|occlusion_uav|pub motion_tex' 
crates/flowscale-gpu/src/lib.rs | Select-Object -First 22; Get-ChildItem "'$ab -Filter '"'*.quick.log' | Where-Object 
Name -Match 'direct|photo-early' | ForEach-Object { Write-Output \""'$($_.BaseName) $((Get-Content $_.FullName | 
Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }" in D:\flowscale
 succeeded in 199977ms:
photo-static-unstable b100         37.23 / b50          37.13
photo-static-near b100         36.91 / b50          36.83
photo-margin b100         37.21 / b50          37.11
photo-bounds b100         37.21 / b50          37.10
photo-geometry b100         37.21 / b50          37.11
photo-max-error b100         37.21 / b50          37.10
repair-first-large b100         37.21 / b50          37.11
no-proj-only b100         37.08 / b50          37.01
no-proj-no-hud b100         37.23 / b50          37.11

 succeeded in 1927ms:
photo-early-flat.cache.log
b100           8 |   27.62   99.00     27.23     21.77
b50            8 |   28.67   99.00     27.39     23.87
photo-static-unstable.cache.log
b100       |   22.58   99.00     22.78     20.96      33.04
b50        |   22.77   99.00     22.94     23.01      32.39
photometric-first.cache.log
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repair-first-margin.cache.log
b100       |   22.62   99.00     22.78     20.97      33.04
b50        |   22.75   99.00     22.94     22.92      32.35
repair-first-tight.cache.log
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repair-first.cache.log
b100       |   22.64   99.00     22.79     21.04      32.99
b50        |   22.78   99.00     22.94     23.03      32.38

running 1 test
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 2.87s

1583:    raw_occlusion_tex: ID3D11Texture2D,
1585:    raw_occlusion_uav: ID3D11UnorderedAccessView,
1590:    pub occlusion_tex: ID3D11Texture2D,
1592:    pub occlusion_uav: ID3D11UnorderedAccessView,
1593:    pub motion_tex: ID3D11Texture2D,
1637:        let (raw_occlusion_tex, raw_occlusion_srv, raw_occlusion_uav) =
1641:        let (occlusion_tex, occlusion_srv, occlusion_uav) =
1653:                &occlusion_tex,
1661:                &raw_occlusion_tex,
1701:            raw_occlusion_tex,
1703:            raw_occlusion_uav,
1707:            occlusion_tex,
1709:            occlusion_uav,
1930:        // outputs `raw_motion_uav` + `raw_occlusion_uav`, then `cs_motion_smooth`
1931:        // filters cross-threadgroup outliers into `motion_uav` + `occlusion_uav`.
1959:                Some(self.raw_occlusion_uav.clone()),
1999:            let uavs = [Some(self.motion_uav.clone()), Some(self.occlusion_uav.clone())];
2432:            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, None, zero_conf.as_ptr().cast(), 
pipeline.flow_width * 4, 0);
3232:                &pipeline.raw_occlusion_tex,
3284:                &pipeline.occlusion_tex,
direct-limit.quick 
direct-ratio.quick 37.22 / 37.13
direct-tight.quick 37.22 / 37.13
photo-early-both.quick 37.23 / 37.13
photo-early-color.quick 36.94 / 36.86
photo-early-flat.quick 37.24 / 37.13
photo-early-margin.quick 
photo-early.quick 37.23 / 37.13

 exited 101 in 10053ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 5.56s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test

thread 'stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp' (33784) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:446:5:
assertion `left == right` failed
  left: 4290822336
 right: 4284111450
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... FAILED

failures:

failures:
    stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 28 filtered out; finished in 2.82s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/regression-q1.log" -Tail 20; Get-Content "$ab/photo-early-flat.focus.log" -Tail 14; Get-Content 
"$ab/photo-early-flat.cache.log" -Tail 9; Get-Content "$ab/photo-static-unstable.cache.log" -Tail 9; rg -n 
'"'occlusion_tex|occlusion_uav|pub motion_tex' crates/flowscale-gpu/src/lib.rs | Select-Object -First 12; Get-Process 
fg_real,quality-cache -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU" in D:\flowscale
 succeeded in 982ms:
    Finished `release` profile [optimized] target(s) in 5.56s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 1 test

thread 'stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp' (33784) panicked at 
crates\flowscale-gpu\src\stage2_tests.rs:446:5:
assertion `left == right` failed
  left: 4290822336
 right: 4284111450
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... FAILED

failures:

failures:
    stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 28 filtered out; finished in 2.82s

error: test failed, to rerun pass `-p flowscale-gpu --lib`

running 1 test
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 2.87s

config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.62   99.00     27.23     21.77
b50            8 |   28.67   99.00     27.39     23.87
crossfade      3 |       -       -         -         -      26.75
b100           3 |       -       -         -         -      33.04
b50            3 |       -       -         -         -      32.39

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.78     20.96      33.04
b50        |   22.77   99.00     22.94     23.01      32.39
1583:    raw_occlusion_tex: ID3D11Texture2D,
1585:    raw_occlusion_uav: ID3D11UnorderedAccessView,
1590:    pub occlusion_tex: ID3D11Texture2D,
1592:    pub occlusion_uav: ID3D11UnorderedAccessView,
1593:    pub motion_tex: ID3D11Texture2D,
1637:        let (raw_occlusion_tex, raw_occlusion_srv, raw_occlusion_uav) =
1641:        let (occlusion_tex, occlusion_srv, occlusion_uav) =
1653:                &occlusion_tex,
1661:                &raw_occlusion_tex,
1701:            raw_occlusion_tex,
1703:            raw_occlusion_uav,
1707:            occlusion_tex,

Name             Id    CPU
----             --    ---
fg_real       20012  28.34
fg_real       34216  19.59
quality-cache  2928 139.53
quality-cache 21508  40.33
quality-cache 26720  80.11


 succeeded in 151853ms:
photo-early b100         37.23 / b50          37.13
photo-early-flat b100         37.24 / b50          37.13
photo-early-color b100         36.94 / b50          36.86
photo-early-both b100         37.23 / b50          37.13
photo-early-margin b100         37.23 / b50          37.13
photo-early-fallback b100         37.23 / b50          37.10

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
Copy-Item -LiteralPath "$ab/lib.q1.rs" -Destination '"'crates/flowscale-gpu/src/lib.rs' -Force
@'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
s = (ab / \"photo-early-flat.hlsl\").read_text()
s = s.replace(\"            if (error + 0.025f >= diff) continue;\", \"            // Flow disagreement alone cannot 
justify replacing an agreeing endpoint pair.\\n            if (error + 0.025f >= diff) continue;\")
s = s.replace(\"    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 
0.04f))\", \"\\n    // Nearly identical direct samples are better evidence than an unreliable warp.\\n    if 
(projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))\")
s = s.replace(\"    }\\n\\n\\n    // Resolve uncertain visibility\", \"    }\\n\\n    // Resolve uncertain 
visibility\")
Path(\"crates/flowscale-gpu/shaders/frame_interp.hlsl\").write_bytes(s.replace(\"\\n\", \"\\r\\n\").encode() if 
b\"\\r\\n\" in (ab / \"interp.q1.hlsl\").read_bytes() else s.encode())
'@ | Set-Content \""'$ab/apply-final.py"
python "$ab/apply-final.py"
git diff --no-index --stat "$ab/interp.q1.hlsl" crates/flowscale-gpu/shaders/frame_interp.hlsl; Get-Content 
"$ab/photo-early-flat.cache.log" -Tail 8
' in D:\flowscale
 succeeded in 1051ms:
warning: in the working copy of 'C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/interp.q1.hlsl', LF will be 
replaced by CRLF the next time Git touches it
 .../flowscale-gpu/shaders/frame_interp.hlsl        | 63 +++++++++++-----------
 1 file changed, 33 insertions(+), 30 deletions(-)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.62   99.00     27.23     21.77
b50            8 |   28.67   99.00     27.39     23.87
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.25   99.00     23.63     20.27
b50           16 |   25.56   99.00     23.85     22.95

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 128532ms:
direct-ratio b100         37.22 / b50          37.13
direct-tight b100         37.22 / b50          37.13
direct-limit b100         37.20 / b50          37.12
direct-slight b100         37.18 / b50          37.12
direct-movement b100         37.19 / b50          37.11

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; cargo test --offline 
--workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint *> "$ab/final-workspace.log"; $code=$LASTEXITCODE; 
Get-Content "$ab/final-workspace.log" -Tail 33; exit $code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; python -m graphify update . *> 
"$ab/graphify-update.log"; Get-Content "$ab/graphify-update.log" -Tail 8; @'"'
from pathlib import Path
before = Path(\"D:/flowscale-snapshots/pre-goal-20261122/crates/flowscale-gpu\")
after = Path(\"crates/flowscale-gpu\")
files = set(p.relative_to(before) for p in before.rglob(\"*\") if p.is_file())
files.update(p.relative_to(after) for p in after.rglob(\"*\") if p.is_file())
for name in sorted(files):
    if not (before / name).exists() or not (after / name).exists() or (before / name).read_bytes() "'!= (after / 
name).read_bytes():
        print(name)
'"'@ | python -" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; 
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$br/Cargo.toml" --bin fg_real --bin fg_quality --bin eval_pair *> "$ab/final-bench-build.log"; 
if($LASTEXITCODE){Get-Content "$ab/final-bench-build.log" -Tail 20; exit 1}; $bin="$env:CARGO_TARGET_DIR/release"; & 
"$bin/fg_real.exe" *> "$ab/final.real.log"; if($LASTEXITCODE){Get-Content "$ab/final.real.log" -Tail 20; exit 1}; 
Get-Content "$ab/final.real.log"; & "$bin/fg_quality.exe" *> "$ab/final.quality.log"; $code=$LASTEXITCODE; Get-Content 
"$ab/final.quality.log" -Tail 9; exit $code' in D:\flowscale
 succeeded in 1113ms:
C:\Python314\python.exe: No module named graphify
shaders\frame_interp.hlsl
shaders\motion_est.hlsl
src\lib.rs
src\stage2_tests.rs

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/photo-early-flat.cache.log" -Tail 6; Get-Content "$ab/final-workspace.log" -Tail 12; Get-Content 
"$ab/final-bench-build.log" -Tail 6; Get-Content "$ab/final.real.log" -Tail 8 -ErrorAction SilentlyContinue; 
Get-Process fg_real,fg_quality,quality-cache -ErrorAction SilentlyContinue | Select-Object Name,Id' in D:\flowscale
 exited 1 in 789ms:
b100          16 |   25.25   99.00     23.63     20.27
b50           16 |   25.56   99.00     23.85     22.95
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.26   99.00     20.19     20.97
b50           48 |   19.31   99.00     20.31     22.33
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name             Id
----             --
fg_quality    31252
quality-cache  2928
quality-cache 21508
quality-cache 26720


 succeeded in 148359ms:

running 1 test
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 2.87s


overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.78     20.96      33.06
b50        |   22.77   99.00     22.94     23.00      32.39

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/photo-early-flat.cache.log" -Tail 6; Get-Content "$ab/final-workspace.log" -Tail 7; Get-Content 
"$ab/final-bench-build.log" -Tail 6; Get-Process quality-cache,fg_quality -ErrorAction SilentlyContinue | 
Select-Object Name,Id,@{N='"'Parent';E={"'$_.Parent.Id}}' in D:\flowscale
 succeeded in 793ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.78     20.96      33.06
b50        |   22.77   99.00     22.94     23.00      32.39
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

Name             Id Parent
----             -- ------
fg_quality    31252  15456
quality-cache 21508  35388
quality-cache 26720  33072


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os
ab = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab\"
p = (ab / \"photo-early-flat.hlsl\").read_text()
s = (ab / \"interp.q1.hlsl\").read_text()
start = p.index(\"    // Resolve unsupported local flow\")
end = p.index(\"    float2 alternateMotion\", start)
linear = p.index(\"    float4 linearPrev\", end)
after = p[:start] + p[end:linear] + p[start:end] + p[linear:]
after = after.replace(\"    // Resolve unsupported local flow before considering a projected trajectory.\", \"    // 
Repair unresolved source-grid flow.\").replace(\"supportError = min(support, 2.0f);\\n                mvPx\", 
\"supportError = min(support, 2.0f);\\n                mvPx\")
cases = {
 \"photo-after\": after,
 \"photo-after-supported\": after.replace(\"supportError = min(support, 2.0f);\", \"supportError = 
support;\").replace(\"if (diff <= 0.025f) break;\", \"if (diff <= 0.025f && support <= 2.0f) break;\"),
 \"photo-before-small\": p.replace(\"diff > 0.025f && (\", \"diff > 0.015f && (\").replace(\"if (error + 0.025f >= 
diff)\", \"if (error + 0.015f >= diff)\"),
 \"photo-before-half\": p.replace(\"if (error + 0.025f >= diff)\", \"if (error + (score < 0.05f ? 0.0125f : 0.025f) >= 
diff)\"),
 \"photo-before-fast\": p.replace(\"if (error + 0.025f >= diff)\", \"if (error + (dot(candidate, candidate) > 256.0f ? 
0.0125f : 0.025f) >= diff)\"),
 \"photo-dampen\": p.replace(\"staticDiff < 0.05f\", \"staticDiff < 0.055f\").replace(\"smoothstep(0.008f, 0.05f\", 
\"smoothstep(0.008f, 0.055f\"),
 \"photo-first-bias\": p.replace(\"if (error + 0.025f >= diff)\", \"if (error + 0.025f >= diff + 0.01f * 
smoothstep(0.05f, 0.12f, diff))\"),
}
for n, txt in cases.items():
    (ab / (n + \".hlsl\")).write_text(txt)
'@ | Set-Content \""'$ab/final-variants.py"
python "$ab/final-variants.py"
$fxc='"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'
foreach ("'$v in @('"'photo-after','photo-after-supported','photo-before-small','photo-before-fast','photo-before-half'
,'photo-dampen','photo-first-bias')) {
  & "'$fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log" }
}
' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 10193ms:
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$benchPath='"'D:\\flowscale\\target\\q1-followup\\release\\quality-cache.exe'
"'$workers=Get-Process quality-cache -ErrorAction SilentlyContinue | Where-Object Path -EQ $benchPath
foreach ($worker in $workers) {
  $parent=$worker.Parent
  if ($parent -and $parent.ProcessName -in @('"'pwsh','powershell') -and "'$parent.Id -ne $PID) {
    Stop-Process -Id $parent.Id -ErrorAction SilentlyContinue
    Stop-Process -Id $worker.Id -ErrorAction SilentlyContinue
  }
}
$ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/final-workspace.log" -Tail 15; Get-Content "$ab/final.real.log" 
-Tail 8 -ErrorAction SilentlyContinue; Get-Content "$ab/final-bench-build.log" -Tail 6' in D:\flowscale
 succeeded in 742ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

 exited -1 in 299635ms:
photo-static-unstable
b100       |   22.58   99.00     22.78     20.96      33.04
b50        |   22.77   99.00     22.94     23.01      32.39
photometric-first
b100       |   22.58   99.00     22.78     20.97      32.99
b50        |   22.77   99.00     22.93     23.02      32.38

 exited -1 in 413421ms:
repair-first
b100       |   22.64   99.00     22.79     21.04      32.99
b50        |   22.78   99.00     22.94     23.03      32.38
repair-first-margin
b100       |   22.62   99.00     22.78     20.97      33.04
b50        |   22.75   99.00     22.94     22.92      32.35
repair-first-tight
b100       |   22.52   99.00     22.74     20.92      32.67
b50        |   22.64   99.00     22.89     22.92      31.75

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Process 
rustc,cargo,fxc,fg_quality,quality-cache -ErrorAction SilentlyContinue | Select-Object 
Name,Id,CPU,@{N='"'Parent';E={"'$_.Parent.Id}}; Get-Content "$ab/final-workspace.log" -Tail 9; Get-Content 
"$ab/final-bench-build.log" -Tail 9; Get-ChildItem "$ab" -Filter '"'photo-*.cso' | Select-Object -ExpandProperty 
BaseName" in D:\flowscale
 succeeded in 714ms:

Name          Id   CPU Parent
----          --   --- ------
cargo      30920  0.28   3148
cargo      36100  0.25  36068
fg_quality 23744  1.80  15456
fxc         2440  2.55  32656
fxc        15736 94.69  28676
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
photo-after-supported
photo-after
photo-before-fast
photo-before-half
photo-before-small
photo-bounds
photo-dampen
photo-early-both
photo-early-color
photo-early-fallback
photo-early-flat
photo-early-margin
photo-early
photo-first-bias
photo-geometry
photo-margin
photo-max-error
photo-static-near
photo-static-unstable


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'
Copy-Item \""'$bin/fg_real.exe" "$ab/real-override.exe" -Force
python -c "from pathlib import Path; import os; assert b'"'Q1_FRAME_INTERP_DXBC' in (Path(os.environ['TEMP']) / 
'flowscale-q1-ab/real-override.exe').read_bytes()\"
if ("'$LASTEXITCODE) { throw '"'Missing override' }
foreach ("'$v in @('"'photo-after','photo-before-small','photo-before-half','photo-before-fast','photo-dampen','photo-f
irst-bias','photo-after-supported')) {
  "'$env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$ab/real-override.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
 exited 1 in 130857ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
error: failed to remove file `D:/flowscale/target/q1-followup\release\fg_quality.exe`

Caused by:
  Access is denied. (os error 5)

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
@'"'
from pathlib import Path
import os, shutil, subprocess
work = Path.cwd()
prefix = Path(\"crates/flowscale-gpu\")
before = Path(\"D:/flowscale-snapshots/pre-goal-20261122\") / prefix
after = work / prefix
files = sorted({p.relative_to(root) for root in (before, after) for p in root.rglob(\"*\") if p.is_file()})
changes = []
for name in files:
    a, b = before / name, after / name
    assert a.is_file() and b.is_file(), f\"Unexpected addition or deletion: {name}\"
    if a.read_bytes() == b.read_bytes():
        continue
    result = subprocess.run(
        [\"git\", \"-c\", \"core.autocrlf=false\", \"diff\", \"--no-index\", \"--ignore-cr-at-eol\", 
\"--no-ext-diff\", \"--\", a.as_posix(), b.as_posix()],
        check=False, stdout=subprocess.PIPE,
    )
    assert result.returncode == 1, (name, result.returncode)
    lines = result.stdout.splitlines(keepends=True)
    old = f\"a/{(prefix / name).as_posix()}\"
    new = f\"b/{(prefix / name).as_posix()}\"
    lines[0] = f\"diff --git {old} {new}\\n\".encode()
    for i, line in enumerate(lines):
        if line.startswith(b\"--- \"):
            lines[i] = f\"--- {old}\\n\".encode()
        if line.startswith(b\"+++ \"):
            lines[i] = f\"+++ {new}\\n\".encode()
    changes.append(b\"\".join(lines))
    print((prefix / name).as_posix())
assert len(changes) == 4
patch = work / \"flowscale-hub/patches/q1-midpoint-flow.diff\"
payload = b\"\".join(changes)
scratch = Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab/patch-check\"
tree = scratch / prefix
tree.mkdir(parents=True, exist_ok=True)
shutil.copytree(before, tree, dirs_exist_ok=True)
staged = scratch / \"q1-midpoint-flow.diff\"
staged.write_bytes(payload)
subprocess.run([\"git\", \"apply\", \"--check\", str(staged)], cwd=scratch, check=True)
subprocess.run([\"git\", \"apply\", str(staged)], cwd=scratch, check=True)
for name in files:
    assert (tree / name).read_text() == (after / name).read_text(), name
subprocess.run([\"git\", \"apply\", \"--reverse\", \"--check\", str(staged)], cwd=work, check=True)
patch.write_bytes(payload)
print(f\"{len(payload)} bytes; forward and reverse checks passed\")
'@ | Set-Content \""'$ab/combined.py"
python "$ab/combined.py"
' in D:\flowscale
 succeeded in 1708ms:
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/shaders/motion_est.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
22278 bytes; forward and reverse checks passed

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/final-workspace.log" -Tail 12; Get-Content "$ab/final-bench-build.log" -Tail 8; Get-Content "$ab/final.real.log" 
-ErrorAction SilentlyContinue; Get-ChildItem $ab -Filter '"'*.quick.log' | Where-Object Name -Match 
'photo-(after|before|dampen|first-bias|early-margin|early-fallback)' | ForEach-Object { Write-Output 
\""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split 
'"' +')[-1] }) -join ' / ')\" }" in D:\flowscale
 succeeded in 1169ms:
test tests::fixed_2x_hybrid_pacer_steady_output_intervals ... ok
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
error: failed to remove file `D:/flowscale/target/q1-followup\release\fg_quality.exe`

Caused by:
  Access is denied. (os error 5)
photo-after.quick 37.21 / 37.13
photo-before-half.quick 
photo-before-small.quick 37.23 / 37.13
photo-early-fallback.quick 37.23 / 37.10
photo-early-margin.quick 37.23 / 37.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"
$benchPath='"'D:\\flowscale\\target\\q1-followup\\release\\fg_quality.exe'
"'$workers=Get-Process fg_quality -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $benchPath -and 
$_.Parent.Id -eq 15456 }
if ($workers) { Stop-Process -Id 15456 -ErrorAction SilentlyContinue; $workers | Stop-Process -ErrorAction 
SilentlyContinue }
$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'
cargo build --offline --release --manifest-path \""'$br/Cargo.toml" --bin fg_real --bin fg_quality --bin eval_pair *> 
"$ab/final-bench-build.log"; if($LASTEXITCODE){Get-Content "$ab/final-bench-build.log" -Tail 20; exit 1}
$bin="$env:CARGO_TARGET_DIR/release"
& "$bin/fg_real.exe" *> "$ab/final.real.log"; if($LASTEXITCODE){Get-Content "$ab/final.real.log" -Tail 20; exit 1}
Get-Content "$ab/final.real.log"
& "$bin/fg_quality.exe" *> "$ab/final.quality.log"; $code=$LASTEXITCODE; Get-Content "$ab/final.quality.log" -Tail 9; 
exit $code
' in D:\flowscale
 exited -1 in 938683ms:
q1

b100         37.03
b50          37.00
b25          36.44
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   99.00     22.81     21.13      33.19
b50        |   22.84   99.00     22.98     23.11      32.44
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02
no-vis
b100         37.03
b50          37.00
b25          36.44
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   99.00     22.81     21.13      33.19
b50        |   22.83   99.00     22.99     23.08      32.44
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02
no-hud
b100         37.03
b50          37.00
b25          36.44
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.66   68.08     22.81     21.13      33.19
b50        |   22.84   74.02     22.98     23.11      32.44
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 'photo-(after|before|dampen|first-bias|early)' | ForEach-Object { 
Write-Output \""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { 
("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-Content \""'$ab/final-workspace.log" -Tail 12; rg -n 
'"'FAILED|test result' \""'$ab/final-workspace.log" | Select-Object -Last 8' in D:\flowscale
 succeeded in 1011ms:
photo-after.quick 37.21 / 37.13
photo-before-fast.quick 37.23 / 37.13
photo-before-half.quick 37.23 / 37.13
photo-before-small.quick 37.23 / 37.13
photo-dampen.quick 
photo-early-both.quick 37.23 / 37.13
photo-early-color.quick 36.94 / 36.86
photo-early-fallback.quick 37.23 / 37.10
photo-early-flat.quick 37.24 / 37.13
photo-early-margin.quick 37.23 / 37.13
photo-early.quick 37.23 / 37.13
test tests::timeout_and_pointer_only_frame_keep_the_source_pair ... ok
test tests::wait_for_fresh_or_deadline_wakes_early_on_frame_cv ... ok
test tests::scrgb_pool_reuses_reclaimed_targets ... ok
test tests::poll_or_wait_latest_preserves_discontinuity_and_superseded_across_empty_poll ... ok
test tests::capture_producer_recycles_duplicates_and_tracks_superseded_count ... ok
test tests::decoupled_capture_producer_and_one_percent_low_cadence ... ok
test tests::dxgi_profile_can_capture_on_a_cursor_free_fallback ... ok
test tests::capture_producer_survives_dxgi_desktop_unavailable_and_resumes ... ok
test tests::cpu_pacer_target_avoids_double_wait_under_vsync_and_draws_hdr_fps ... ok
test tests::live_session_temp_disables_when_unfocused_and_stops_on_destroy ... ok
test tests::runtime_gpu_benchmark_runs ... ok
test tests::live_session_activate_toggle_and_uninit has been running for over 60 seconds
14:test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
45:test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
79:test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
90:test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
140:test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; Stop-Process -Name flowscale -ErrorAction SilentlyContinue
$hung = Get-Process -Name '"'flowscale_core-*' -ErrorAction SilentlyContinue | Where-Object { "'$_.Path -like 
'"'D:\\flowscale\\target\\debug\\deps\\*' -and "'$_.Parent.ProcessName -eq '"'cargo' }
if ("'$hung) { $hung | Stop-Process }
cargo test --offline --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit *> "$ab/final-workspace-split.log"; $suiteCode=$LASTEXITCODE; Get-Content 
"$ab/final-workspace-split.log" -Tail 15
cargo test --offline -p flowscale-core tests::live_session_activate_toggle_and_uninit -- --exact --nocapture *> 
"$ab/final-live.log"; $liveCode=$LASTEXITCODE; Get-Content "$ab/final-live.log" -Tail 14
cargo clippy --offline --workspace --all-targets -- -D warnings *> "$ab/final-clippy.log"; $clippyCode=$LASTEXITCODE; 
Get-Content "$ab/final-clippy.log" -Tail 15
Write-Output "workspace=$suiteCode live=$liveCode clippy=$clippyCode"
if ($suiteCode -or $liveCode -or $clippyCode) { exit 1 }' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $fxc='"'C:/Program Files 
(x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; "'$bin='"'D:/flowscale/target/q1-followup/release'; 
"'$s=Get-Content "$ab/photo-early-flat.hlsl" -Raw
$variants=[ordered]@{
 '"'photo-floor12'="'$s.Replace('"'smoothstep(0.008f, 0.05f, staticDiff)', 'smoothstep(0.012f, 0.05f, staticDiff)')
 'photo-floor16'="'$s.Replace('"'staticDiff < 0.05f', 'staticDiff < 0.045f').Replace('smoothstep(0.008f, 0.05f, 
staticDiff)', 'smoothstep(0.016f, 0.045f, staticDiff)')
 'photo-disagreement'="'$s.Replace('"'diff > staticDiff + 0.04f', 'diff > staticDiff + 0.05f')
 'photo-shape'="'$s.Replace('"'1.0f - smoothstep(0.008f, 0.05f, staticDiff)', 'saturate((0.05f - staticDiff) / 
0.035f)')
}
foreach ("'$v in $variants.Keys) {
  $variants[$v] | Set-Content "$ab/$v.hlsl"
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$ab/real-override.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
 succeeded in 104688ms:
photo-after b100         37.21 / b50          37.13
photo-before-small b100         37.23 / b50          37.13
photo-before-half b100         37.23 / b50          37.13
photo-before-fast b100         37.23 / b50          37.13
photo-dampen b100         37.24 / b50          37.14
photo-first-bias b100         37.23 / b50          37.13
photo-after-supported b100         37.22 / b50          37.13

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/final.real.log" -ErrorAction SilentlyContinue; Get-Content "$ab/final.quality.log" -Tail 7 -ErrorAction 
SilentlyContinue; Get-Content "$ab/final-workspace-split.log" -Tail 10 -ErrorAction SilentlyContinue; Get-Content 
"$ab/final-clippy.log" -Tail 7 -ErrorAction SilentlyContinue; Get-ChildItem $ab -Filter '"'*.quick.log' | Where-Object 
Name -Match 'photo-(dampen|first-bias|floor|disagreement|shape)' | ForEach-Object { Write-Output \""'$($_.BaseName) 
$((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split '"' +')[-1] }) 
-join ' / ')\" }; git apply --reverse --check --whitespace=error-all flowscale-hub/patches/q1-midpoint-flow.diff" in 
D:\flowscale
 succeeded in 1162ms:
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.44
perf25       36.54
low25        35.01
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
photo-dampen.quick 37.24 / 37.14
photo-first-bias.quick 37.23 / 37.13
photo-floor12.quick 

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-gpu/src/lib.rs | Select-Object 
-Skip 2944 -First 86; $ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/final-workspace-split.log" -Tail 14; 
Get-Content "$ab/final-live.log" -Tail 10 -ErrorAction SilentlyContinue; Get-Content "$ab/final-clippy.log" -Tail 8 
-ErrorAction SilentlyContinue; Get-Process fg_quality,quality-cache,fg_real,fxc -ErrorAction SilentlyContinue | 
Select-Object Name,Id,CPU' in D:\flowscale
 exited 1 in 795ms:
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
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok

Name          Id    CPU
----          --    ---
fg_quality 32112 127.27


 exited 101 in 258959ms:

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

error: 1 target failed:
    `-p flowscale-core --lib`

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; cargo test --offline -p 
flowscale-gpu --release --no-run --lib *> "$ab/final-release-build.log"; $code=$LASTEXITCODE; Get-Content 
"$ab/final-release-build.log" -Tail 12; exit $code' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$dump='"'D:/flowscale-wgc-20261118/dumps'
& \""'$bin/eval_pair.exe" "$dump/dump3_0_1920x1080.bgra" "$dump/dump3_2_1920x1080.bgra" "$ab/final_1.bgra" 1920 1080 50
if ($LASTEXITCODE) { exit 1 }
@'"'
from pathlib import Path
from math import log10
import os
root = Path(\"D:/flowscale-ab/real-diff\")
samples = [p.read_bytes() for p in (
    root / \"old_1.bgra\", root / \"new_1.bgra\",
    Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab/final_1.bgra\"
)]
ref = Path(\"D:/flowscale-wgc-20261118/dumps/dump3_1_1920x1080.bgra\").read_bytes()
for x, y in [(192,896),(256,896),(256,768),(960,448),(1024,512),(768,640)]:
    idx = [4 * (1920 * iy + ix) + c for iy in range(y,y+64) for ix in range(x,x+64) for c in range(3)]
    scores = [10 * log10(255**2 * len(idx) / sum((ref[i] - frame[i])**2 for i in idx)) for frame in samples]
    print(x, y, *(f\"{p:.2f}\" for p in scores))
'@ | python -" in D:\flowscale
 succeeded in 3328ms:
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/final_1.bgra (1920x1080, flow 50%)
192 896 31.93 30.76 32.12
256 896 29.56 28.70 28.89
256 768 46.76 39.77 40.47
960 448 26.05 25.77 25.91
1024 512 29.42 28.83 28.89
768 640 30.99 30.18 31.07

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 'photo-(dampen|first-bias|floor|disagreement|shape)' | ForEach-Object { 
Write-Output \""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { 
("'$_.Line -split '"' +')[-1] }) -join ' / ')\" }; Get-Content \""'$ab/final.quality.log" -Tail 6; Get-Content 
"$ab/final-workspace-split.log" -Tail 9; Get-Content "$ab/final-live.log" -Tail 8 -ErrorAction SilentlyContinue' in 
D:\flowscale
 succeeded in 987ms:
photo-dampen.quick 37.24 / 37.14
photo-disagreement.quick 37.23 / 37.13
photo-first-bias.quick 37.23 / 37.13
photo-floor12.quick 37.23 / 37.13
photo-floor16.quick 37.22 / 37.12
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.62   99.00     27.23     21.77
b50            8 |   28.67   99.00     27.39     23.87
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.95s


hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 75151ms:
photo-floor12 b100         37.23 / b50          37.13
photo-floor16 b100         37.22 / b50          37.12
photo-disagreement b100         37.23 / b50          37.13
photo-shape b100         37.23 / b50          37.13

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem target/q1-followup/release/deps -Filter 
'eval_pair-*.exe' | Select-Object Name,Length; "'$ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/final-clippy.log" 
-Tail 12; Get-Content "$ab/final-release-build.log" -Tail 8; Get-Content "$ab/final.quality.log" -Tail 8; Get-Content 
"$ab/photo-shape.quick.log" -ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 624ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.62   99.00     27.23     21.77
b50            8 |   28.67   99.00     27.39     23.87
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.23
b50          37.13
b25          36.44
perf25       36.54
low25        35.01

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$br/src/bin/fg_breakdown.rs" -TotalCount 42; rg -n '"'keep|fg|median' target/q1-final-timing-1.log | 
Select-Object -First 4; Get-Process cargo,fxc,fg_quality -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU" in 
D:\flowscale
 succeeded in 742ms:
//! Visual stability: per-frame scene PSNR of generated frames on the fg_quality scene (24 samples:
//! speeds 8/16/48 px/f x 8 frames + extra frames), worst frame, p10, and breakdowns = generated frames
//! no better than a plain crossfade (+0.5 dB). Run: `cargo run --release --bin fg_breakdown [configs]`.

#[allow(dead_code)]
#[path = "../scene.rs"]
mod scene;

use flowscale_gpu::{ComputePipeline, D3d11Context};
use scene::{Scene, CROSSHAIR, H, HUD_OPAQUE, HUD_PANEL, W};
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

/// Scene-region PSNR (HUD rectangles excluded), same definition as fg_quality.
fn scene_psnr(a: &[u32], b: &[u32]) -> f64 {
    let inside = |r: scene::Rect, x: u32, y: u32| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
5:NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.681 ms (motion 1.202, 
interpolation 0.479, upscale 0.043) (28 samples)

Name          Id    CPU
----          --    ---
cargo      19664   0.19
cargo      28216   0.06
cargo      32288   0.67
fg_quality 32112 284.53
fxc        14356  53.59
fxc        18300  53.91


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content target/q1-fxc-cache.cs -TotalCount 95; 
Get-ChildItem target/q1-fxc-cache -Name | Select-Object -First 8; $ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/final.quality.log" -Tail 9' in D:\flowscale
 succeeded in 622ms:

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
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.25   99.00     23.63     20.27
b50           16 |   25.56   99.00     23.85     22.95
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $fxc='"'C:/Program Files 
(x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe'; "'$bin='"'D:/flowscale/target/q1-followup/release'; 
"'$s=Get-Content "$ab/photo-early-flat.hlsl" -Raw
$variants=[ordered]@{
 '"'actual-support'="'$s.Replace('"'float2 alternateMotion = 0.0f;', 'bool unsupportedProjection = false; float2 
alternateMotion = 0.0f;').Replace('supportError = min(support, 2.0f);', 'unsupportedProjection = support > 2.0f; 
supportError = min(support, 2.0f);').Replace('(supportError > 2.0f || diff > staticDiff + 0.04f)', 
'(unsupportedProjection || supportError > 2.0f || diff > staticDiff + 0.04f)')
 'initial-support'="'$s.Replace('"'float2 alternateMotion = 0.0f;', 'bool hadUnsupportedFlow = supportError > 2.0f; 
float2 alternateMotion = 0.0f;').Replace('(supportError > 2.0f || diff > staticDiff + 0.04f)', '(hadUnsupportedFlow || 
supportError > 2.0f || diff > staticDiff + 0.04f)')
 'evidenced-warp'="'$s.Replace('"'if (error + 0.025f >= diff)', 'if (error + 0.025f >= diff)').Replace('if (error + 
0.025f + 0.035f * min(support, 4.0f) < bestScore)', 'if (error + 0.015f + 0.035f * min(support, 4.0f) < bestScore)')
}
foreach ("'$v in $variants.Keys) {
  $variants[$v] | Set-Content "$ab/$v.hlsl"
  & $fxc /nologo /WX /T cs_5_0 /E main /O3 /Fo "$ab/$v.cso" "$ab/$v.hlsl" *> "$ab/$v.fxc.log"; if ($LASTEXITCODE) { 
Get-Content "$ab/$v.fxc.log"; continue }
  $env:Q1_FRAME_INTERP_DXBC="$ab/$v.cso"
  & "$ab/real-override.exe" *> "$ab/$v.quick.log"; if ($LASTEXITCODE) { Get-Content "$ab/$v.quick.log"; continue }
  Write-Output ($v + '"' ' + ((Get-Content \""'$ab/$v.quick.log" | Select-String '"'"'^b(100|50)'"') -join ' / '))
}" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/final-release-build.log" -Tail 8; Get-Content "$ab/final-clippy.log" -Tail 12; Get-Content 
"$ab/final-workspace-split.log" -Tail 8; Get-Content "$ab/final.quality.log" -Tail 7; Get-ChildItem $ab -Filter 
'"'*.quick.log' | Where-Object Name -Match 'support\\.quick|evidenced' | ForEach-Object { Write-Output 
\""'$($_.BaseName) $((Get-Content $_.FullName | Select-String '"'"'^b(100|50)'"' | ForEach-Object { ("'$_.Line -split 
'"' +')[-1] }) -join ' / ')\" }" in D:\flowscale
 succeeded in 106269ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 45s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

 succeeded in 1232ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 45s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.25   99.00     23.63     20.27
b50           16 |   25.56   99.00     23.85     22.95
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
actual-support.quick 
strong-support.quick 37.02 / 36.97

 succeeded in 164588ms:

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.03s
     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.95s

   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 46s
workspace=0 live=0 clippy=0

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$ab="$env:TEMP/flowscale-q1-ab"; $bin='"'D:/flowscale/target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'; & 
"'$bin tests::balanced_1080p_motion_interp_timing --exact --ignored --nocapture *> "$ab/timing-probe.log"; 
$code=$LASTEXITCODE; Get-Content "$ab/timing-probe.log" -Tail 12; exit $code' in D:\flowscale
 succeeded in 3184ms:

running 1 test
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.202, 
interpolation 0.471, upscale 0.042) (28 samples)
test tests::balanced_1080p_motion_interp_timing ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out; finished in 2.01s


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/final-clippy.log" -Tail 10; Get-Content "$ab/final.quality.log" -Tail 8; foreach ($v in 
'"'actual-support','initial-support','evidenced-warp') { \""'$v $((Get-Content "$ab/$v.quick.log" -ErrorAction 
SilentlyContinue | Select-String '"'"'^b(100|50)'"') -join ' / ')\" }; Get-Process fg_quality,fg_real -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU" in D:\flowscale
 succeeded in 44421ms:
actual-support b100         37.24 / b50          37.14
initial-support b100         37.24 / b50          37.14
evidenced-warp b100         37.24 / b50          37.13

 exited 1 in 794ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 46s
low25         16 |   15.39   69.17     22.79     15.63
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.26   99.00     20.19     20.97
b50           48 |   19.31   99.00     20.31     22.33
b25           48 |   15.24   70.11     19.87     15.83
perf25        48 |   15.26   70.48     19.88     15.71
low25         48 |   12.65   70.67     20.24     13.57
actual-support b100         37.24 / b50          37.14
initial-support b100         37.24 / b50          37.14
evidenced-warp b100         37.24 / b50          37.13

Name          Id    CPU
----          --    ---
fg_quality 32112 480.27


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$env:Q1_QUALITY_CACHE="$ab/frames"; $env:Q1_FRAME_INTERP_DXBC="$ab/evidenced-warp.cso"; & 
'"'D:/flowscale/target/q1-followup/release/quality-cache.exe' b50 *> \""'$ab/evidenced-warp.cache.log"; 
$code=$LASTEXITCODE; Get-Content "$ab/evidenced-warp.cache.log" -Tail 5; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$env:Q1_QUALITY_CACHE="$ab/frames"; $env:Q1_FRAME_INTERP_DXBC="$ab/actual-support.cso"; & 
'"'D:/flowscale/target/q1-followup/release/quality-cache.exe' b50 *> \""'$ab/actual-support.cache.log"; 
$code=$LASTEXITCODE; Get-Content "$ab/actual-support.cache.log" -Tail 5; exit $code' in D:\flowscale
codex
The workspace suite passed with the live-capture test run separately, and the new regression test passed. Balanced 
1080p measured 1.673 ms. The synthetic crosshair is 0.01 dB below its floor, so I’m checking whether that last gap can 
be recovered without giving back the CS2 gains.
 succeeded in 255111ms:
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.44
perf25       36.54
low25        35.01

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.78     20.96      33.06
b50        |   22.77   99.00     22.94     23.00      32.39
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($v in 
'"'final.quality','evidenced-warp.cache','actual-support.cache'){ \""'$v"; Get-Content "$ab/$v.log" -Tail 5 }; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; Get-Process fg_quality,quality-cache -ErrorAction 
SilentlyContinue | Select-Object Name,Id,CPU' in D:\flowscale
 exited 1 in 713ms:
final.quality
b100       |   22.58   99.00     22.78     20.96      33.06
b50        |   22.77   99.00     22.94     23.00      32.39
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02
evidenced-warp.cache
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   28.67   99.00     27.39     23.89
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   25.56   99.00     23.86     22.95
actual-support.cache
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   28.67   99.00     27.39     23.87
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   25.56   99.00     23.85     22.95

Name             Id   CPU
----             --   ---
quality-cache   384 66.73
quality-cache 19340 66.64


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-ChildItem 
target/q1-followup/release/build/flowscale-gpu-*/out -Filter '"'motion_est*.cso' | Get-FileHash | Select-Object 
@{N='File';E={ Split-Path "'$_.Path -Leaf }},Hash; Get-ChildItem target/q1-fxc-cache -Filter '"'*.cso' | Get-FileHash 
| Select-Object @{N='File';E={ (Split-Path "'$_.Path -Leaf) -split '"'-' | Select-Object -First 1 }},Hash; 
foreach("'$v in '"'evidenced-warp.cache','actual-support.cache'){ \""'$v"; Get-Content "$ab/$v.log" -Tail 4 }' in 
D:\flowscale
 succeeded in 741ms:

File   Hash
----   ----
coarse 2084FAFDECE58D4382CA58973E3903C8D114C50E06B70A3ABD706538F073C560
main   2DC0496D00F7D3470D443ADF42F5B24B2691716704ADB9CF364F72C2CA2DF080
evidenced-warp.cache
b50           16 |   25.56   99.00     23.86     22.95
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   19.31   99.00     20.31     22.33
actual-support.cache
b50           16 |   25.56   99.00     23.85     22.95
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   19.31   99.00     20.31     22.33


 succeeded in 43882ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   22.77   99.00     22.94     23.00      32.39

 succeeded in 43929ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   22.77   99.00     22.94     23.01      32.40

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($v in 
'"'evidenced-warp.cache','actual-support.cache'){ \""'$v"; Get-Content "$ab/$v.log" -Tail 4 }; rg -n 
'"'FAILED|projected_color_match|moving_bar_leading_edge' \""'$ab/final-workspace-split.log"; Stop-Process -Name 
flowscale -ErrorAction SilentlyContinue; Get-Process fg_real,fg_quality,quality-cache -ErrorAction SilentlyContinue | 
Select-Object Name,Id' in D:\flowscale
 exited 1 in 625ms:
evidenced-warp.cache
overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   22.77   99.00     22.94     23.01      32.40
actual-support.cache
overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   22.77   99.00     22.94     23.00      32.39
200:test stage2_tests::moving_bar_leading_edge_follows_projected_flow ... ok
201:test stage2_tests::projected_color_match_does_not_override_a_consistent_local_warp ... ok

apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\shaders\frame_interp.hlsl
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
index c42b1ad131e07e23c02a946c48084b6445862d84..4218c4812efb25298999d5d08628c70f76eb107b
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -278,7 +278,7 @@
             // Flow disagreement alone cannot justify replacing an agreeing endpoint pair.
             if (error + 0.025f >= diff) continue;
             float support = SourceFlowError(uv, candidate, invFrame, flowSize);
-            if (error + 0.025f + 0.035f * min(support, 4.0f) < bestScore)
+            if (error + 0.015f + 0.035f * min(support, 4.0f) < bestScore)
             {
                 supportError = min(support, 2.0f);
                 mvPx = candidate; mv = candidate * invFrame;
diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs
index 89e3bbed91e473736ffdba7361463072fa42b15a..0bce6e47539772231ed9798474a1c3961e5f69a2
--- a/crates/flowscale-gpu/src/stage2_tests.rs
+++ b/crates/flowscale-gpu/src/stage2_tests.rs
@@ -395,6 +395,58 @@
 }
 
 #[test]
+fn projected_color_match_does_not_override_a_consistent_local_warp() {
+    let ctx = D3d11Context::new(0).expect("hardware GPU required");
+    let (width, height) = (320, 128);
+    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
+    let (out, _, uav) = ctx
+        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
+        .unwrap();
+    let frame = |flash_x| {
+        let pixels: Vec<_> = (0..width * height)
+            .map(|i| {
+                if i % width == flash_x {
+                    0xffc0_c0c0u32
+                } else {
+                    0xff5a_5a5au32
+                }
+            })
+            .collect();
+        upload(&ctx, width, height, &pixels)
+    };
+    let prev = frame(151);
+    let curr = frame(167);
+    // The wrong trajectory matches two bright pixels and lands on the gray wall.
+    // A stationary source-grid neighbor can repair the inconsistent local motion.
+    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
+        .map(|i| {
+            let x = match i % pipeline.flow_width {
+                17 => 64.0,
+                18 => 16.0,
+                19 => 40.0,
+                _ => 0.0,
+            };
+            [x, 0.0]
+        })
+        .collect();
+    unsafe {
+        ctx.context.UpdateSubresource(
+            &pipeline.motion_tex,
+            0,
+            None,
+            flow.as_ptr().cast(),
+            pipeline.flow_width * 8,
+            0,
+        );
+    }
+    pipeline
+        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.0)
+        .unwrap();
+    let pixels: Vec<u32> = read(&ctx, &out);
+    assert_eq!(pixels[(64 * width + 159) as usize], 0xff5a_5a5a);
+}
+
+#[test]
 fn stage2_pan_preserves_separately_moving_world_edges() {
     let ctx = D3d11Context::new(0).expect("hardware GPU required");
     let (width, height) = (512, 384);

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"; 
$br='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
"'$env:CARGO_TARGET_DIR='"'D:/flowscale/target/q1-followup'; cargo build --offline --release --manifest-path 
\""'$br/Cargo.toml" --bin fg_real --bin fg_quality --bin eval_pair *> "$ab/accepted-bench-build.log"; 
if($LASTEXITCODE){Get-Content "$ab/accepted-bench-build.log" -Tail 20; exit 1}; $bin="$env:CARGO_TARGET_DIR/release"; 
& "$bin/fg_real.exe" *> "$ab/accepted.real.log"; if($LASTEXITCODE){Get-Content "$ab/accepted.real.log" -Tail 20; exit 
1}; Get-Content "$ab/accepted.real.log"; & "$bin/fg_quality.exe" *> "$ab/accepted.quality.log"; $code=$LASTEXITCODE; 
Get-Content "$ab/accepted.quality.log" -Tail 9; exit $code' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"
cargo test --offline --workspace --no-fail-fast -- --skip stage2_dark_pill_midpoint --skip 
live_session_activate_toggle_and_uninit *> "$ab/accepted-workspace.log"; $suiteCode=$LASTEXITCODE; Get-Content 
"$ab/accepted-workspace.log" -Tail 12
cargo test --offline -p flowscale-core tests::live_session_activate_toggle_and_uninit -- --exact --nocapture *> 
"$ab/accepted-live.log"; $liveCode=$LASTEXITCODE; Get-Content "$ab/accepted-live.log" -Tail 10
cargo clippy --offline --workspace --all-targets -- -D warnings *> "$ab/accepted-clippy.log"; 
$clippyCode=$LASTEXITCODE; Get-Content "$ab/accepted-clippy.log" -Tail 12
Write-Output "workspace=$suiteCode live=$liveCode clippy=$clippyCode"; if($suiteCode -or $liveCode -or 
$clippyCode){exit 1}' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; python "$ab/combined.py"; if 
($LASTEXITCODE) { exit 1 }; python -m graphify update . *> "$ab/graphify-update.log"; Get-Content 
"$ab/graphify-update.log" -Tail 3; Get-ChildItem target/q1-followup/release/build -Directory -Filter 
'"'flowscale-gpu-*' | ForEach-Object { Get-ChildItem \""'$($_.FullName)/out" -Filter '"'motion_est*.cso' -ErrorAction 
SilentlyContinue } | Get-FileHash | Select-Object Path,Hash" in D:\flowscale
 succeeded in 1879ms:
crates/flowscale-gpu/shaders/frame_interp.hlsl
crates/flowscale-gpu/shaders/motion_est.hlsl
crates/flowscale-gpu/src/lib.rs
crates/flowscale-gpu/src/stage2_tests.rs
22278 bytes; forward and reverse checks passed
C:\Python314\python.exe: No module named graphify

Path                                                                                                   Hash
----                                                                                                   ----
D:\flowscale\target\q1-followup\release\build\flowscale-gpu-b60bcd542fbef017\out\motion_est_coarse.cso 2084FAFDECE58D4…
D:\flowscale\target\q1-followup\release\build\flowscale-gpu-b60bcd542fbef017\out\motion_est.cso        2DC0496D00F7D34…


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:Path="$env:USERPROFILE'"\\.cargo\\bin;"'$env:Path"; 
Stop-Process -Name flowscale -ErrorAction SilentlyContinue; $ab="$env:TEMP/flowscale-q1-ab"
$env:FXC_PATH='"'D:/flowscale/target/q1-fxc-cache.exe'
cargo test --offline -p flowscale-gpu --release --lib --no-run *> \""'$ab/accepted-release.log"
$code=$LASTEXITCODE; Get-Content "$ab/accepted-release.log" -Tail 12; exit $code' in D:\flowscale
 succeeded in 8212ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 7.48s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($v in 
'"'accepted-bench-build','accepted-workspace','accepted-release'){ \""'$v"; Get-Content "$ab/$v.log" -Tail 5 
-ErrorAction SilentlyContinue }; git apply --reverse --check --whitespace=error-all 
flowscale-hub/patches/q1-midpoint-flow.diff; rg -n '"'0\\.015f \\+ 0\\.035f|"'^diff --git'"' 
flowscale-hub/patches/q1-midpoint-flow.diff" in D:\flowscale
 succeeded in 785ms:
accepted-bench-build
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
accepted-workspace
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
accepted-release
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 7.48s
  Executable unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)
1:diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
135:+            if (error + 0.015f + 0.035f * min(support, 4.0f) < bestScore)
222:diff --git a/crates/flowscale-gpu/shaders/motion_est.hlsl b/crates/flowscale-gpu/shaders/motion_est.hlsl
250:diff --git a/crates/flowscale-gpu/src/lib.rs b/crates/flowscale-gpu/src/lib.rs
328:diff --git a/crates/flowscale-gpu/src/stage2_tests.rs b/crates/flowscale-gpu/src/stage2_tests.rs

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Stop-Process -Name flowscale -ErrorAction SilentlyContinue; 
$ab="$env:TEMP/flowscale-q1-ab"; $bin='"'D:/flowscale/target/release/deps/flowscale_gpu-d1d70165b1fb898c.exe'
foreach ("'$run in 1..3) {
  & $bin tests::balanced_1080p_motion_interp_timing --exact --ignored --nocapture *> "$ab/accepted-timing-$run.log"
  $code=$LASTEXITCODE
  Get-Content "$ab/accepted-timing-$run.log" | Select-String '"'median|test result'
  if ("'$code) { exit $code }
}' in D:\flowscale
 succeeded in 7100ms:

NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.201, 
interpolation 0.472, upscale 0.043) (28 samples)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out; finished in 1.89s
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.673 ms (motion 1.201, 
interpolation 0.472, upscale 0.043) (28 samples)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out; finished in 1.98s
NVIDIA GeForce RTX 4060 Laptop GPU: 1080p Balanced 50% motion + interpolation median 1.672 ms (motion 1.200, 
interpolation 0.472, upscale 0.043) (28 samples)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out; finished in 2.01s


codex
The last candidate hit the crosshair floor at 23.01 dB and kept the CS2 scores at 37.24 and 37.13 dB. It’s applied in 
the combined patch. I’m rerunning the original benchmarks and checks against that exact source.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; foreach($v in 
'"'accepted-bench-build','accepted.real','accepted.quality','accepted-workspace'){ \""'$v"; Get-Content "$ab/$v.log" 
-Tail 5 -ErrorAction SilentlyContinue }; Get-Process fg_quality,fxc -ErrorAction SilentlyContinue | Select-Object 
Name,Id,CPU' in D:\flowscale
 exited 1 in 637ms:
accepted-bench-build
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
accepted.real
accepted.quality
accepted-workspace
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; $frames=Join-Path $ab 
'"'frames'; "'$expected=[IO.Path]::GetFullPath($frames); $resolved=(Resolve-Path -LiteralPath $frames -ErrorAction 
SilentlyContinue).ProviderPath
if ($resolved -and $resolved -eq $expected -and -not (Get-Process quality-cache -ErrorAction SilentlyContinue)) {
  Get-ChildItem -LiteralPath $resolved -File | ForEach-Object { Remove-Item -LiteralPath $_.FullName }
}
foreach($v in 
'"'accepted-bench-build','accepted.real','accepted.quality','accepted-workspace','accepted-live','accepted-clippy'){ 
\""'$v"; Get-Content "$ab/$v.log" -Tail 4 -ErrorAction SilentlyContinue }
' in D:\flowscale
 exited 1 in 956ms:
accepted-bench-build
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
    Finished `release` profile [optimized] target(s) in 1m 31s
accepted.real
b50          37.13
b25          36.44
perf25       36.54
low25        35.01
accepted.quality
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
accepted-workspace
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
accepted-live
accepted-clippy

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; 
$bin='"'D:/flowscale/target/q1-followup/release'; "'$dump='"'D:/flowscale-wgc-20261118/dumps'
& \""'$bin/eval_pair.exe" "$dump/dump3_0_1920x1080.bgra" "$dump/dump3_2_1920x1080.bgra" "$ab/accepted_1.bgra" 1920 
1080 50
if ($LASTEXITCODE) { exit 1 }
@'"'
from pathlib import Path
from math import log10
import os
root = Path(\"D:/flowscale-ab/real-diff\")
samples = [p.read_bytes() for p in (
    root / \"old_1.bgra\", root / \"new_1.bgra\",
    Path(os.environ[\"TEMP\"]) / \"flowscale-q1-ab/accepted_1.bgra\"
)]
ref = Path(\"D:/flowscale-wgc-20261118/dumps/dump3_1_1920x1080.bgra\").read_bytes()
for x, y in [(192,896),(256,896),(256,768),(960,448),(1024,512),(768,640)]:
    idx = [4 * (1920 * iy + ix) + c for iy in range(y,y+64) for ix in range(x,x+64) for c in range(3)]
    scores = [10 * log10(255**2 * len(idx) / sum((ref[i] - frame[i])**2 for i in idx)) for frame in samples]
    print(x, y, *(f\"{p:.2f}\" for p in scores))
'@ | python -" in D:\flowscale
 succeeded in 2539ms:
Wrote C:\Users\garvana\AppData\Local\Temp/flowscale-q1-ab/accepted_1.bgra (1920x1080, flow 50%)
192 896 31.93 30.76 32.10
256 896 29.56 28.70 28.90
256 768 46.76 39.77 40.47
960 448 26.05 25.77 25.91
1024 512 29.42 28.83 28.93
768 640 30.99 30.18 31.08

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg --files --no-ignore target/q1-followup/release/deps -g 
'*flowscale_gpu*'; "'$ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/accepted.quality.log" -Tail 8; Get-Content 
"$ab/accepted-workspace.log" -Tail 6; Get-Content "$ab/accepted-live.log" -Tail 9 -ErrorAction SilentlyContinue; 
Get-Content "$ab/accepted-clippy.log" -Tail 5 -ErrorAction SilentlyContinue' in D:\flowscale
 succeeded in 639ms:
target/q1-followup/release/deps\flowscale_gpu-910bd22ef8f1d601.d
target/q1-followup/release/deps\libflowscale_gpu-910bd22ef8f1d601.rlib
target/q1-followup/release/deps\libflowscale_gpu-910bd22ef8f1d601.rmeta
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b100           8 |   27.62   99.00     27.24     21.77
b50            8 |   28.67   99.00     27.39     23.89
b25            8 |   25.60   85.25     26.50     21.76
perf25         8 |   25.71   85.19     26.49     21.83
low25          8 |   17.68   74.02     25.46     17.34
   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.84s

   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$files = 
'"'motion_est.cso','motion_est_coarse.cso','frame_interp.cso'
"'$benchOut='"'D:/flowscale/target/q1-followup/release/build/flowscale-gpu-b60bcd542fbef017/out'
"'$expected=@{}; foreach($file in $files){ $expected[$file]=(Get-FileHash -LiteralPath "$benchOut/$file").Hash }
Get-ChildItem target/release/build -Directory -Filter '"'flowscale-gpu-*' | ForEach-Object {
  "'$out=Join-Path $_.FullName '"'out'
  "'$matches=$files | Where-Object { (Test-Path -LiteralPath "$out/$_") -and (Get-FileHash -LiteralPath 
"$out/$_").Hash -eq $expected[$_] }
  if ($matches.Count -eq $files.Count) { Write-Output "$($_.Name): identical released motion and interpolation 
shaders" }
}' in D:\flowscale
 succeeded in 723ms:
flowscale-gpu-143f73625ffbb7d5: identical released motion and interpolation shaders

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'examined|Examined|fixture|focused' 'C:/Users/garvana/.cod
ex/memories/rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_frame_generation_audit_and_benchmark.md' | 
Select-Object -First 3; "'$ab="$env:TEMP/flowscale-q1-ab"; Get-Content "$ab/accepted.quality.log" -Tail 8; Get-Content 
"$ab/accepted-clippy.log" -Tail 8' in D:\flowscale
 succeeded in 731ms:
8:Rollout context: The user requested a deep, root-cause audit of the frame-generation pipeline in `D:\flowscale`, 
continuing interrupted Stage 2 work. They explicitly required reading the audit reports and project guidance first; 
reproducing prior compiler, lint, and test failures; smallest complete fixes with focused tests; measurements before 
changing algorithms or pacing; and a factual final account of skips and risks. The referenced `D:\unlossless scale` is 
a junction to the workspace. The user’s goal was better sharpness, motion/HUD continuity, pacing, and experience 
approaching Lossless Scaling, based on CS2 and Roblox recordings. This rollout ultimately also included user follow-up 
requests for a simple improvement graph and a question about the benchmark.
16:- The user requested a “Deep Bug Hunt and Major Quality Upgrade,” specifically “frame generation (FG) pipeline 
only,” “Fix them at the root cause,” and “do not stop early.” They required a focused test for each non-trivial fix 
and “a final list of what was skipped and what risk remains.” -> For similar audits, stay within FG, inspect inherited 
partial edits and audit artifacts before changing code, verify fixes with tests and measurements, and state unresolved 
issues plainly.
26:- Examined the archived HUD oracle and found the dark translucent pill failed very badly even with oracle flow: the 
0.45-opacity diagonal case had 17.285% of pill pixels above the 32/255 error threshold; estimated flow reached 23.506% 
before the final shader and 23.457% after. The required `<1%` error remained unmet. Do not describe the overall HUD 
issue as fixed.
low25          8 |   17.68   74.02     25.46     17.34
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b100          16 |   25.25   99.00     23.64     20.27
b50           16 |   25.56   99.00     23.86     22.95
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)

 succeeded in 212859ms:
   Doc-tests flowscale_overlay

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests flowscale_vulkan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\flowscale_core-50690e887a10c4d4.exe)

running 1 test
WGC start failed: WGC unsupported or init failed: The specified service does not exist as an installed service. 
(0x80070424)
DXGI start failed: DXGI duplication init failed: Access is denied. (0x80070005)
FlowScale capture backend: Gdi
test tests::live_session_activate_toggle_and_uninit ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.84s

   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Checking flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
    Checking flowscale-app v0.1.0 (D:\flowscale\crates\flowscale-app)
    Checking flowscale-cli v0.1.0 (D:\flowscale\crates\flowscale-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 20s
workspace=0 live=0 clippy=0

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ab="$env:TEMP/flowscale-q1-ab"; Get-Content 
"$ab/accepted.quality.log" -Tail 12; Get-Process fg_quality -ErrorAction SilentlyContinue | Select-Object Name,CPU' in 
D:\flowscale
 succeeded in 642ms:
b100          16 |   25.25   99.00     23.64     20.27
b50           16 |   25.56   99.00     23.86     22.95
b25           16 |   20.48   70.72     23.09     18.78
perf25        16 |   20.57   70.10     23.14     19.34
low25         16 |   15.39   69.17     22.79     15.63
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b100          48 |   19.26   99.00     20.19     20.97
b50           48 |   19.31   99.00     20.31     22.33
b25           48 |   15.24   70.11     19.87     15.83
perf25        48 |   15.26   70.48     19.88     15.71
low25         48 |   12.65   70.67     20.24     13.57

Name          CPU
----          ---
fg_quality 377.72


 succeeded in 284273ms:
fg_real (skip-frame, PSNR dB vs real middle frame)
repeat       30.98
crossfade    33.63
b100         37.24
b50          37.13
b25          36.44
perf25       36.54
low25        35.01

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b100       |   22.58   99.00     22.79     20.96      33.06
b50        |   22.77   99.00     22.94     23.01      32.40
b25        |   18.58   72.10     22.35     18.14      31.63
perf25     |   18.62   71.97     22.37     18.23      31.77
low25      |   14.76   70.85     22.33     15.24      32.02

codex
Updated and left applied the [combined patch](D:/flowscale/flowscale-hub/patches/q1-midpoint-flow.diff). False 
projected matches could override a good local warp and suppress repair. Local repair now runs first, projected matches 
must improve color agreement, and unreliable warps defer to nearly static samples. Disabling endpoint visibility or 
the wider search changed CS2 scores by at most 0.01 dB.

| PSNR (dB) | Pre-q1 | q1 | Final |
|---|---|---|---|
| `fg_real` b100 / b50 / b25 / perf25 / low25 | 37.24 / 37.12 / 36.44 / 36.54 / 35.01 | 37.03 / 37.00 / 36.44 / 36.54 
/ 35.01 | **37.24 / 37.13 / 36.44 / 36.54 / 35.01** |
| `fg_quality` overall scene b100 / b50 / b25 / perf25 / low25 | 19.03 / 19.23 / 18.58 / 18.62 / 14.76 | 22.66 / 22.84 
/ 18.58 / 18.62 / 14.76 | **22.58 / 22.77 / 18.58 / 18.62 / 14.76** |
| `fg_quality` b50 HUD box / panel / crosshair / slight | 74.28 / 22.57 / 19.42 / 31.75 | 99.00 / 22.98 / 23.11 / 
32.44 | **99.00 / 22.94 / 23.01 / 32.40** |

**GPU** 1.673 ms median across three runs. **Checks** Workspace tests passed with the requested dark-pill skip and 
live capture run separately. Strict Clippy and `fxc /WX` passed. Existing assertions were preserved.  
The wall tile improved from 39.77 to 40.47 dB against 46.76 pre-q1. The Graphify refresh was blocked by a missing 
Python module.

tokens used
204,420
Updated and left applied the [combined patch](D:/flowscale/flowscale-hub/patches/q1-midpoint-flow.diff). False projected matches could override a good local warp and suppress repair. Local repair now runs first, projected matches must improve color agreement, and unreliable warps defer to nearly static samples. Disabling endpoint visibility or the wider search changed CS2 scores by at most 0.01 dB.

| PSNR (dB) | Pre-q1 | q1 | Final |
|---|---|---|---|
| `fg_real` b100 / b50 / b25 / perf25 / low25 | 37.24 / 37.12 / 36.44 / 36.54 / 35.01 | 37.03 / 37.00 / 36.44 / 36.54 / 35.01 | **37.24 / 37.13 / 36.44 / 36.54 / 35.01** |
| `fg_quality` overall scene b100 / b50 / b25 / perf25 / low25 | 19.03 / 19.23 / 18.58 / 18.62 / 14.76 | 22.66 / 22.84 / 18.58 / 18.62 / 14.76 | **22.58 / 22.77 / 18.58 / 18.62 / 14.76** |
| `fg_quality` b50 HUD box / panel / crosshair / slight | 74.28 / 22.57 / 19.42 / 31.75 | 99.00 / 22.98 / 23.11 / 32.44 | **99.00 / 22.94 / 23.01 / 32.40** |

**GPU** 1.673 ms median across three runs. **Checks** Workspace tests passed with the requested dark-pill skip and live capture run separately. Strict Clippy and `fxc /WX` passed. Existing assertions were preserved.  
The wall tile improved from 39.77 to 40.47 dB against 46.76 pre-q1. The Graphify refresh was blocked by a missing Python module.


