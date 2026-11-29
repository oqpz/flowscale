codex : Reading additional input from stdin...
At D:\flowscale\flowscale-hub\quota_resume.ps1:19 char:5
+     codex exec -m $(if ($env:FLOWSCALE_CODEX_MODEL) { $env:FLOWSCALE_ ...
+     ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (Reading additional input from stdin...:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
OpenAI Codex v0.169.0
--------
workdir: D:\flowscale
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: workspace-write [workdir, /tmp, $TMPDIR]
reasoning effort: medium
reasoning summaries: none
session id: 01a1ff28-b7c5-7333-a869-45c5e80681da
--------
user
FlowScale (D:\flowscale, Rust, Windows D3D11). Follow AGENTS.md: smallest root-cause diff, zero clippy warnings, no 
unrequested abstractions.

PROBLEM: crates/flowscale-capture/src/lib.rs `DxgiDuplicationCapture::pixels_changed` copies PROBE_ROWS rows of every 
accepted DXGI frame into one staging texture, calls `self.context.Flush()`, then spin-maps (DO_NOT_WAIT + yield) up to 
PROBE_READBACK_BUDGET. That stalls the capture thread on the GPU every frame.

TASK: Remove the same-frame stall while keeping the duplicate-frame filter (windows behind the game produce DXGI 
frames with identical game pixels; those must still be dropped, not counted as real frames). Recommended design 
(verify it is sound, or propose better): ring of 2 probe staging textures; copy frame N's rows into slot N%2 without 
Flush; map slot (N-1)%2 with DO_NOT_WAIT. If that readback shows frame N-1 was identical to N-2, report it via the 
existing duplicate/metadata path one frame late ONLY IF that is semantically safe for the consumer; otherwise keep a 
bounded wait but only when the previous readback is not ready. Read how `pixels_changed` result is consumed 
(acquire_frame around the `CapturedFrame::metadata_only(..., true)` return) and the core consumer before choosing. 
Keep `probe_rows_changed` + its tests; extend a unit test where practical.

CONSTRAINTS: Do NOT modify files in the working tree (a benchmark is compiling it). Write ONLY a git-apply-compatible 
unified diff (paths relative to D:\flowscale, preserve CRLF) to 
D:\flowscale\flowscale-hub\patches\iter2-async-probe.diff. Do not run cargo. End with <=8 lines: design chosen, why 
safe, risk.

hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Completed
hook: UserPromptSubmit
hook: UserPromptSubmit Completed
codex
I’ll use Graphify and Ponytail to trace how core consumes duplicate frames, then write and check the patch without 
touching the compiling sources or running Cargo.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content 
C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md -TotalCount 90' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Item flowscale-hub/patches; git status --short -- 
crates/flowscale-capture/src/lib.rs flowscale-hub/patches/iter2-async-probe.diff' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'rg -n -i "pixels_changed|probe_rows_changed|duplicate.frame" 
C:/Users/garvana/.codex/memories/MEMORY.md' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 100' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content RTK.md -TotalCount 60' in D:\flowscale
 succeeded in 335ms:
255:- `crates/flowscale-core/src/lib.rs`, capture `src/lib.rs`, config `src/pacer.rs`, GPU shaders and overlay window 
contain the changes. Capture QPC timestamps drive cadence; ignore timeout/duplicate frames for history and reset phase 
after discontinuity. WGC crops client area to a dedicated texture and recreates its pool on size changes; 
cursor-embedded metadata prevents a duplicate software cursor. Release backbuffer references before `ResizeBuffers`. 
[Task 1]

 exited 1 in 591ms:

    Directory: D:\flowscale\flowscale-hub

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
d----          11/21/2026  7:19 PM                patches
fatal: not a git repository (or any of the parent directories): .git


 succeeded in 729ms:
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.

 succeeded in 1066ms:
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

 succeeded in 990ms:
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

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query 'pixels_changed acquire_frame 
metadata_only core consumer' " in D:\flowscale
 exited 1 in 516ms:
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n \"probe_|PROBE_|pixels_changed|fn 
acquire_frame|ReleaseFrame|copy_texture|metadata_only|last_frame\" crates/flowscale-capture/src/lib.rs
rg -n \"acquire_frame\\(|is_duplicate|metadata_only|frame.duplicate\" crates/flowscale-core/src
Get-ChildItem flowscale-hub/patches -Name" in D:\flowscale
 succeeded in 434ms:
159:    pub fn metadata_only(width: u32, height: u32, timestamp_qpc: i64, is_duplicate: bool) -> Self {
423:    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError>;
473:fn alloc_bgra_copy_texture(
479:    alloc_capture_copy_texture(device, queue, width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
482:fn alloc_capture_copy_texture(
547:    probe_prev: Vec<u8>,
582:            probe_prev: Vec::new(),
592:    /// Whether `tex` differs from the previous accepted frame on `PROBE_ROWS` evenly spaced rows.
595:    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: u32) -> bool {
596:        let rows = PROBE_ROWS.min(height);
618:            self.probe_prev.clear();
627:        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
643:        let changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
790:const PROBE_ROWS: u32 = 32;
791:/// Max time `pixels_changed` waits for the probe readback before keeping the frame.
795:const PROBE_READBACK_BUDGET: Duration = Duration::from_millis(12);
798:fn probe_rows_changed<'a>(
888:        self.probe_prev.clear();
892:    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError> {
974:                    return Ok(Some(CapturedFrame::metadata_only(
981:                let dst_tex = alloc_bgra_copy_texture(&self.device, &self.queue, width, height)?;
1002:                if !self.pixels_changed(&dst_tex, width, height) {
1004:                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
1016:            if let Err(error) = unsafe { dupl.ReleaseFrame() } {
1546:                                            let dst_tex = alloc_capture_copy_texture(
1717:    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError> {
2202:    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError> {
2233:        let dst_tex = alloc_bgra_copy_texture(&self.device, &self.queue, w, h)?;
2289:    fn probe_rows_flag_only_real_pixel_changes() {
2292:        assert!(probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // first frame
2293:        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // phantom duplicate
2294:        assert!(probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8)); // one row changed
2295:        assert!(!probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8));
2296:        assert!(probe_rows_changed(&mut prev, [&a[..]].into_iter(), 8)); // size change
2300:    fn probe_readback_budget_outlasts_fg_gpu_backlog() {
2302:        assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
2351:            q.push_frame(CapturedFrame::metadata_only(1280, 720, 100, false)),
2355:            q.push_frame(CapturedFrame::metadata_only(1280, 720, 200, false)),
2359:            q.push_frame(CapturedFrame::metadata_only(1280, 720, 300, false)),
2385:            queue.push_frame(CapturedFrame::metadata_only(64, 64, timestamp, false));
2395:            q.push_frame(CapturedFrame::metadata_only(1920, 1080, ts, false));
2553:        assert_eq!(CapturedFrame::metadata_only(1, 1, 1, false).format(), None);
2987:        let mut stale = CapturedFrame::metadata_only(64, 64, 100, false);
2989:        let mut middle = CapturedFrame::metadata_only(64, 64, 200, false);
2991:        let mut newest = CapturedFrame::metadata_only(64, 64, 300, false);
3054:            queue.push_frame(CapturedFrame::metadata_only(1280, 720, 1_000, false)),
3062:            queue.push_frame(CapturedFrame::metadata_only(1280, 720, 2_000, false)),
3082:                    queue.push_frame(CapturedFrame::metadata_only(1920, 1080, ts, false)),
3125:            fn acquire_frame(
3158:            .push_frame(CapturedFrame::metadata_only(1280, 720, 100, false));
3161:            .push_frame(CapturedFrame::metadata_only(1280, 720, 200, false));
3198:            fn acquire_frame(
3261:                        .map(|dev| alloc_bgra_copy_texture(dev, &feeder_queue, 64, 64).unwrap());
3404:            let tex = alloc_bgra_copy_texture(&device, &wgc.queue, 64, 64).unwrap();
3422:            .push_frame(CapturedFrame::metadata_only(64, 64, 400, false));
crates/flowscale-core/src\lib.rs:1128:    let frame = frame.filter(|frame| !frame.is_duplicate)?;
crates/flowscale-core/src\lib.rs:1706:                    match capture.acquire_frame(wait_ms) {
crates/flowscale-core/src\lib.rs:1722:                                if !frame.is_duplicate && 
frame.texture.is_some() {
crates/flowscale-core/src\lib.rs:2702:        if let Some(mut captured_frame) = frame.filter(|f| !f.is_duplicate && 
f.texture.is_some()) {
crates/flowscale-core/src\lib.rs:3508:            if let Some(frame) = capture.acquire_frame(0).unwrap() { break 
frame; }
crates/flowscale-core/src\lib.rs:3527:        let mut frame = CapturedFrame::metadata_only(16, 16, 100, false);
crates/flowscale-core/src\lib.rs:3531:        frame.is_duplicate = true;
crates/flowscale-core/src\lib.rs:3978:            fn acquire_frame(
crates/flowscale-core/src\lib.rs:3995:                let mut frame = CapturedFrame::metadata_only(16, 16, 
self.produced as i64 * 10_000, false);
crates/flowscale-core/src\lib.rs:4133:            fn acquire_frame(
crates/flowscale-core/src\lib.rs:4169:            let mut f1 = CapturedFrame::metadata_only(16, 16, 100_000, false);
crates/flowscale-core/src\lib.rs:4171:            let mut f2 = CapturedFrame::metadata_only(16, 16, 200_000, false);
crates/flowscale-core/src\lib.rs:4199:            let mut dup = CapturedFrame::metadata_only(16, 16, 300_000, true);
crates/flowscale-core/src\lib.rs:4244:            fn acquire_frame(
crates/flowscale-core/src\lib.rs:4294:        let mut recovered = CapturedFrame::metadata_only(16, 16, 500_000, false);
crates/flowscale-core/src\lib.rs:4331:            fn acquire_frame(
crates/flowscale-core/src\lib.rs:4370:            let mut frame = CapturedFrame::metadata_only(16, 16, 900_000, false);
crates/flowscale-core/src\lib.rs:4440:            fn acquire_frame(
crates/flowscale-core/src\lib.rs:4460:            let mut frame = CapturedFrame::metadata_only(16, 16, 900_001, false);
iter1-mmcss.diff

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-capture/src/lib.rs
$s[112..190]
$s[527..657]
$s[780..1048]
$c=Get-Content crates/flowscale-core/src/lib.rs
$c[1694..1752]
rg -n "Instant|WAS_STILL_DRAWING|fn stop|fn start|struct FrameQueue" crates/flowscale-capture/src/lib.rs' in 
D:\flowscale
 succeeded in 498ms:
        offset_top: i32,
        offset_right: i32,
        offset_bottom: i32,
    ) -> Result<Self, CaptureError> {
        let left = i64::from(rect.0) + i64::from(offset_left.max(0));
        let top = i64::from(rect.1) + i64::from(offset_top.max(0));
        let right = i64::from(rect.2) - i64::from(offset_right.max(0));
        let bottom = i64::from(rect.3) - i64::from(offset_bottom.max(0));
        let width = right - left;
        let height = bottom - top;
        if !(1..=i64::from(i32::MAX)).contains(&width)
            || !(1..=i64::from(i32::MAX)).contains(&height)
        {
            return Err(CaptureError::LargeOffset {
                width: width.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
                height: height.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
            });
        }
        Ok(Self {
            left: left as i32,
            top: top as i32,
            width: width as u32,
            height: height as u32,
        })
    }
}

/// A captured frame (GPU texture + QPC timestamp).
#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub texture: Option<ID3D11Texture2D>,
    pub width: u32,
    pub height: u32,
    pub timestamp_qpc: i64,
    pub is_duplicate: bool,
}

impl CapturedFrame {
    /// Returns the actual GPU texture format, or `None` for metadata-only frames.
    pub fn format(&self) -> Option<DXGI_FORMAT> {
        self.texture
            .as_ref()
            .map(|texture| texture_desc(texture).Format)
    }

    /// Creates a metadata-only frame (useful for pacing and ring-queue tests).
    pub fn metadata_only(width: u32, height: u32, timestamp_qpc: i64, is_duplicate: bool) -> Self {
        Self {
            texture: None,
            width,
            height,
            timestamp_qpc,
            is_duplicate,
        }
    }
}

/// RAII wrapper around a Win32 auto-reset or manual-reset event `HANDLE`.
pub struct Win32Event {
    handle: HANDLE,
}

unsafe impl Send for Win32Event {}
unsafe impl Sync for Win32Event {}

impl Win32Event {
    /// Creates an unnamed Win32 event.
    pub fn new(manual_reset: bool, initial_state: bool) -> WinResult<Self> {
        let handle = unsafe { CreateEventW(None, manual_reset, initial_state, None)? };
        Ok(Self { handle })
    }

    /// Signals the event.
    pub fn signal(&self) {
        unsafe {
            let _ = SetEvent(self.handle);
        }
    }

    dump_dir: Option<std::path::PathBuf>,
    dump_left: u32,
    dump_key_down: bool,
    dump_seq: u32,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    output1: IDXGIOutput1,
    region: CaptureRegion,
    dedup: bool,
    duplication: Option<IDXGIOutputDuplication>,
    queue: Arc<FrameRingQueue>,
    cursor_embedded: bool,
    last_mouse_update_time: i64,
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
        changed |= row != stored;
        stored.copy_from_slice(row);
    }
    changed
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
        loop {
            if self.duplication.is_none() {
                let Some(delay_ms) = recovery_delay_ms(recovery_attempts) else {
                    return Err(CaptureError::DxgiRecoveryFailed(last_recovery_error));
                };
                recovery_attempts += 1;
                thread::sleep(Duration::from_millis(delay_ms));
                unsafe { self.device.GetDeviceRemovedReason() }
                    .map_err(|error| CaptureError::DeviceError(error.to_string()))?;
                match self.create_duplication() {
                    Ok(duplication) => {
                        self.ensure_upright(&duplication)?;
                        self.duplication = Some(duplication);
                        self.cursor_embedded = false;
                        self.last_mouse_update_time = 0;
                        self.discontinuity_pending = true;
                    }
                    Err(error) if desktop_unavailable(error.code()) => {
                        return Err(CaptureError::DxgiDesktopUnavailable);
                    }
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
        Some(Arc::clone(&self.queue))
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
11:use std::time::{Duration, Instant};
37:    DXGI_ERROR_WAS_STILL_DRAWING, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_MOVE_RECT,
422:    fn start(&mut self) -> Result<(), CaptureError>;
470:    fn stop(&mut self);
627:        let deadline = Instant::now() + PROBE_READBACK_BUDGET;
634:                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING && Instant::now() < deadline => 
thread::yield_now(),
855:    let deadline = Instant::now() + Duration::from_millis(u64::from(timeout_ms));
860:                let remaining = deadline.saturating_duration_since(Instant::now());
876:    fn start(&mut self) -> Result<(), CaptureError> {
1062:    fn stop(&mut self) {
1378:    fn start(&mut self) -> Result<(), CaptureError> {
1777:    fn stop(&mut self) {
2188:    fn start(&mut self) -> Result<(), CaptureError> {
2270:    fn stop(&mut self) {
2375:        let start = std::time::Instant::now();
2567:        let started = std::time::Instant::now();
2631:        let start = Instant::now();
2847:        let deadline = std::time::Instant::now() + Duration::from_secs(1);
2862:                std::time::Instant::now() < deadline,
2922:            let deadline = std::time::Instant::now() + Duration::from_secs(2);
2941:                    std::time::Instant::now() < deadline,
2952:                let deadline = std::time::Instant::now() + Duration::from_secs(2);
2964:                            std::time::Instant::now() < deadline,
3122:            fn start(&mut self) -> Result<(), CaptureError> {
3143:            fn stop(&mut self) {
3194:            fn start(&mut self) -> Result<(), CaptureError> {
3213:            fn stop(&mut self) {
3341:        let t0 = std::time::Instant::now();
3424:        let t0 = std::time::Instant::now();

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-core/src/lib.rs
$s[1747..1780]
$s=Get-Content crates/flowscale-capture/src/lib.rs
$s[1048..1073]
$s[2290..2306]
python -c "from pathlib import Path; b=Path('"'crates/flowscale-capture/src/lib.rs').read_bytes(); 
print(len(b.splitlines()),b.count(b'\\r\\n'),b.count(b'\\n'))\"
rg -n \"poll_dxgi_frame|pixels_changed\\(\" --glob \"*.rs\" crates" in D:\flowscale
 succeeded in 548ms:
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
                                    guard,
                                    Duration::from_millis(100),
                                    |_| {
                                        !stop_bg.load(Ordering::Acquire)
                                            && !paused_bg.load(Ordering::Acquire)
                                    },
                                );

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
3429 3381 3429
crates\flowscale-capture\src\lib.rs:595:    fn pixels_changed(&mut self, tex: &ID3D11Texture2D, width: u32, height: 
u32) -> bool {
crates\flowscale-capture\src\lib.rs:854:fn poll_dxgi_frame(timeout_ms: u32, mut acquire: impl FnMut(u32) -> 
WinResult<()>) -> WinResult<()> {
crates\flowscale-capture\src\lib.rs:931:            if let Err(error) = poll_dxgi_frame(timeout_ms, |wait| unsafe {
crates\flowscale-capture\src\lib.rs:1002:                if !self.pixels_changed(&dst_tex, width, height) {
crates\flowscale-capture\src\lib.rs:2632:        let error = poll_dxgi_frame(8, |wait| {
crates\flowscale-capture\src\lib.rs:2642:        assert!(poll_dxgi_frame(0, |_| {
crates\flowscale-capture\src\lib.rs:2649:        poll_dxgi_frame(100, |_| {
crates\flowscale-capture\src\lib.rs:2656:        let error = poll_dxgi_frame(100, |_| {

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -A13 'fn update_cursor_state|fn cursor_embedded\\(' 
crates/flowscale-capture/src/lib.rs | Select-Object -First 55
"'$s=Get-Content crates/flowscale-capture/src/lib.rs; $s[69..109]
python -c "from pathlib import Path; s=Path('"'crates/flowscale-capture/src/lib.rs').read_bytes().splitlines(True); 
print([i for i,l in enumerate(s,1) if not l.endswith(b'\\r\\n')])\"" in D:\flowscale
 succeeded in 526ms:
451:    fn cursor_embedded(&self) -> bool {
452-        false
453-    }
454-    fn take_discontinuity(&mut self) -> bool {
455-        false
456-    }
457-    /// Drains and returns any queued frames discarded internally by the backend since the last call.
458-    fn take_superseded_count(&self) -> u32 {
459-        0
460-    }
461-    /// DXGI desktop updates represented by `AccumulatedFrames`, distinct from queue eviction.
462-    fn take_accumulated_frames(&self) -> u64 {
463-        0
464-    }
--
715:    fn update_cursor_state(&mut self, info: &DXGI_OUTDUPL_FRAME_INFO) {
716-        (self.last_mouse_update_time, self.cursor_embedded) = dxgi_cursor_state(
717-            self.last_mouse_update_time,
718-            self.cursor_embedded,
719-            info.LastMouseUpdateTime,
720-            info.PointerPosition.Visible.as_bool(),
721-        );
722-    }
723-}
724-
725-const DXGI_RECOVERY_BACKOFF_MS: [u64; 6] = [10, 25, 50, 100, 200, 400];
726-
727-fn recovery_delay_ms(attempt: usize) -> Option<u64> {
728-    DXGI_RECOVERY_BACKOFF_MS.get(attempt).copied()
--
1038:    fn cursor_embedded(&self) -> bool {
1039-        self.cursor_embedded
1040-    }
1041-
1042-    fn take_accumulated_frames(&self) -> u64 {
1043-        self.accumulated_frames.swap(0, Ordering::Relaxed)
1044-    }
1045-
1046-    fn take_discontinuity(&mut self) -> bool {
1047-        std::mem::take(&mut self.discontinuity_pending)
1048-    }
1049-
1050-    fn ready_len(&self) -> usize {
1051-        self.queue.ready_len()
--
1751:    fn cursor_embedded(&self) -> bool {
1752-        self.session_status
1753-            .actual_cursor_capture_enabled
1754-            .unwrap_or(false)
1755-    }
1756-
1757-    fn take_superseded_count(&self) -> u32 {
1758-        self.queue.take_superseded_count()
1759-    }
1760-
    DeviceError(String),
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LargeOffset { width, height } => {
                write!(f, "capture offset exceeds window size ({width}x{height})")
            }
            Self::DxgiInit(msg) => write!(f, "DXGI duplication init failed: {msg}"),
            Self::AccessLost => write!(f, "DXGI duplication access lost"),
            Self::DxgiDesktopUnavailable => write!(f, "DXGI cannot access the current desktop"),
            Self::DxgiUnsupportedRotation { rotation } => write!(
                f,
                "DXGI output rotation {:?} requires upright WGC capture",
                rotation.0
            ),
            Self::DxgiRecoveryFailed(msg) => {
                write!(f, "DXGI duplication recovery failed: {msg}")
            }
            Self::WgcItemClosed => write!(f, "Windows closed the WGC capture item"),
            Self::WgcUnsupported(msg) => write!(f, "WGC unsupported or init failed: {msg}"),
            Self::DeviceError(msg) => write!(f, "D3D11 capture error: {msg}"),
        }
    }
}

impl std::error::Error for CaptureError {}

/// Validated capture sub-rectangle inside a window or output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureRegion {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

impl CaptureRegion {
    /// Computes a cropped capture region from `(left, top, right, bottom)` and inward offsets.
    pub fn from_rect_and_offsets(
[648, 649, 650, 651, 652, 653, 654, 655, 656, 657, 658, 659, 660, 661, 662, 663, 664, 665, 666, 667, 668, 669, 670, 
671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 692, 693, 
694, 695]

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-capture/src/lib.rs; 
$s[2268..2293]; $s[3215..3268]
rg -n "test_device|create_test|WARP|D3D11CreateDevice|cursor_embedded" crates/flowscale-capture/src/lib.rs' in 
D:\flowscale
 succeeded in 444ms:

    fn stop(&mut self) {
        self.started = false;
        self.staging_tex = None;
        self.pixels.release_gdi_cache();
        self.queue.clear();
    }
}

impl Drop for GdiCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_rows_flag_only_real_pixel_changes() {
        let (a, b) = ([1u8; 8], [2u8; 8]);
        let mut prev = Vec::new();
        assert!(probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // first frame
        assert!(!probe_rows_changed(&mut prev, [&a[..], &a[..]].into_iter(), 8)); // phantom duplicate
        assert!(probe_rows_changed(&mut prev, [&a[..], &b[..]].into_iter(), 8)); // one row changed
            }
        }

        let mut device = None;
        let levels = [D3D_FEATURE_LEVEL_11_0];
        let created = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        };
        let device = created.ok().and(device);

        let queue = Arc::new(FrameRingQueue::new(2).unwrap());
        let mut backend: Box<dyn CaptureBackend> = Box::new(ThreadedMockBackend {
            queue: Arc::clone(&queue),
            started: false,
        });

        for cycle in 0..3 {
            backend.start().unwrap();
            let recycler = backend
                .frame_recycler()
                .expect("CaptureBackend::frame_recycler should be Some");
            let stop_flag = Arc::new(AtomicBool::new(false));
            let mailbox: Arc<Mutex<Option<CapturedFrame>>> = Arc::new(Mutex::new(None));
            let consumed = Arc::new(AtomicUsize::new(0));

            // Simulate WGC/DXGI source feeding frames at ~144 Hz while consumer recycles.
            let feeder_stop = Arc::clone(&stop_flag);
            let feeder_queue = Arc::clone(&queue);
            let feeder_device = device.clone();
            let feeder = thread::spawn(move || {
                let mut ts = (cycle as i64 + 1) * 100_000;
                while !feeder_stop.load(Ordering::Relaxed) {
                    ts += 1;
                    let tex = feeder_device
                        .as_ref()
                        .map(|dev| alloc_bgra_copy_texture(dev, &feeder_queue, 64, 64).unwrap());
                    feeder_queue.push_frame(CapturedFrame {
                        texture: tex,
                        width: 64,
                        height: 64,
                        timestamp_qpc: ts,
                        is_duplicate: false,
                    });
                    thread::sleep(Duration::from_millis(2));
451:    fn cursor_embedded(&self) -> bool {
539:    cursor_embedded: bool,
575:            cursor_embedded: false,
716:        (self.last_mouse_update_time, self.cursor_embedded) = dxgi_cursor_state(
718:            self.cursor_embedded,
733:    cursor_embedded: bool,
740:        (last_mouse_update_time, cursor_embedded)
883:        self.cursor_embedded = false;
911:                        self.cursor_embedded = false;
1038:    fn cursor_embedded(&self) -> bool {
1039:        self.cursor_embedded
1751:    fn cursor_embedded(&self) -> bool {
2670:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
2676:            D3D11CreateDevice(
2751:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
2772:            D3D11CreateDevice(
2982:            D3D11CreateDevice, D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
3008:            D3D11CreateDevice(
3183:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
3222:            D3D11CreateDevice(
3355:            D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
3358:            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
3364:            D3D11CreateDevice(
3378:                D3D11CreateDevice(
3380:                    D3D_DRIVER_TYPE_WARP,

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates/flowscale-capture/src/lib.rs; 
$s[2660..2750]; $s[0..22]' in D:\flowscale
 succeeded in 387ms:
        assert_eq!(calls, 1, "recovery errors must reach the duplication owner");
    }

    #[test]
    fn dxgi_recreates_duplication_after_acquire_with_an_outstanding_frame() {
        use windows::Win32::Graphics::Direct3D::{
            D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0,
        };
        use windows::Win32::Graphics::Direct3D11::{
            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
        };

        let mut device = None;
        let mut context = None;
        if unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
        }
        .is_err()
        {
            eprintln!("DXGI recovery fixture requires D3D11 hardware");
            return;
        }
        let device = device.unwrap();
        let dxgi: IDXGIDevice = device.cast().unwrap();
        let adapter = unsafe { dxgi.GetAdapter() }.unwrap();
        let Ok(output) = (unsafe { adapter.EnumOutputs(0) }) else {
            eprintln!("DXGI recovery fixture requires an attached output");
            return;
        };
        let region = CaptureRegion {
            left: 0,
            top: 0,
            width: 16,
            height: 16,
        };
        let mut capture = DxgiDuplicationCapture::new(
            device,
            context.unwrap(),
            output.cast().unwrap(),
            region,
            2,
        )
        .unwrap();
        if let Err(error) = capture.start() {
            eprintln!("DXGI recovery fixture requires desktop duplication: {error}");
            return;
        }

        let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource = None;
        let acquired = unsafe {
            capture.duplication.as_ref().unwrap().AcquireNextFrame(
                250,
                &mut frame_info,
                &mut resource,
            )
        };
        if let Err(error) = acquired {
            eprintln!("DXGI recovery fixture could not acquire a desktop frame: {error}");
            return;
        }
        drop(resource);

        // Deliberately leave the lease outstanding so the next AcquireNextFrame fails.
        capture
            .acquire_frame(250)
            .expect("DXGI should recreate the duplication");
        assert!(capture.take_discontinuity());
        assert!(!capture.take_discontinuity());
        eprintln!("DXGI outstanding-frame recovery exercised on hardware");
    }

    #[test]
    fn gdi_capture_and_wgc_resize_close_smoke() {
        use windows::core::w;
        use windows::Win32::Foundation::{HMODULE, LPARAM, LRESULT, WPARAM};
        use windows::Win32::Graphics::Direct3D::{
            D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0,
        };
        use windows::Win32::Graphics::Direct3D11::{
            D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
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

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$c=Get-Content crates/flowscale-core/src/lib.rs; 
$c[3496..3520]; $s=Get-Content crates/flowscale-capture/src/lib.rs; $s[414..437]
rg -n '"'acquire_frame\\(' crates --glob '*.rs' | rg -v 'fn 
acquire_frame|flowscale-core.src.lib|flowscale-capture.src.lib'" in D:\flowscale
 exited 1 in 436ms:
            &profile,
            &EngineConfig::default(),
            false,
        )
        .expect("cursor-free backend could not start");
        assert!(!matches!(capture.api(), CaptureApi::Dxgi));
        assert!(!capture.cursor_embedded());
        let deadline = std::time::Instant::now()+Duration::from_secs(2);
        let frame = loop {
            swapchain.present(SyncMode::Off).unwrap();
            pump_window_messages();
            if let Some(frame) = capture.acquire_frame(0).unwrap() { break frame; }
            assert!(std::time::Instant::now()<deadline,"fallback produced no frame");
            thread::sleep(Duration::from_millis(2));
        };
        assert_eq!((frame.width, frame.height), (64, 64));
        assert!(frame.texture.is_some());
        eprintln!("DXGI profile produced a frame via {:?}", capture.api());
        capture.stop();
    }

    #[test]
    fn timeout_and_pointer_only_frame_keep_the_source_pair() {
        let Ok(ctx) = D3d11Context::new(0) else {
            assert!(fresh_capture(None).is_none());
        self.frame_ready.signal();
    }
}

/// Common trait implemented by all capture backends.
pub trait CaptureBackend: Send {
    fn api(&self) -> CaptureApi;
    fn start(&mut self) -> Result<(), CaptureError>;
    fn acquire_frame(&mut self, timeout_ms: u32) -> Result<Option<CapturedFrame>, CaptureError>;
    /// Non-blocking acquire of the next ready frame (`acquire_frame(0)`).
    fn try_acquire_frame(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
        self.acquire_frame(0)
    }
    /// Non-blocking drain returning only the freshest queued frame (recycling older ones).
    fn drain_latest_frame(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
        self.acquire_frame(0)
    }
    /// Non-blocking check for whether at least one frame is queued and ready.
    fn has_ready_frame(&self) -> bool {
        self.ready_len() > 0
    }
    /// Non-blocking peek at the next queued frame's QPC timestamp without consuming it.
    fn peek_next_timestamp_qpc(&self) -> Option<i64> {
        None

codex
Core immediately discards frames marked duplicate. A late verdict could therefore discard a real frame after a 
duplicate has already been counted. The patch will keep each probe with its own texture, timestamp, and cursor state, 
and drain pending probes even when the desktop goes idle.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n \"UpdateSubresource\\(\" 
crates/flowscale-capture/src/lib.rs crates/flowscale-gpu/src | Select-Object -First 8
Get-Content crates/flowscale-capture/src/lib.rs | Select-Object -Skip 517 -First 12
Get-Content C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -Skip 229 -First 15" in D:\flowscale
 succeeded in 416ms:
crates/flowscale-gpu/src\stage2_tests.rs:7:    unsafe { ctx.context.UpdateSubresource(&tex, 0, None, 
pixels.as_ptr().cast(), w * 4, 0) };
crates/flowscale-gpu/src\stage2_tests.rs:155:            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, 
oracle_mv.as_ptr().cast(), pipeline.flow_width * 8, 0);
crates/flowscale-gpu/src\stage2_tests.rs:156:            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, 
None, oracle_confidence.as_ptr().cast(), pipeline.flow_width * 4, 0);
crates/flowscale-gpu/src\stage2_tests.rs:183:        ctx.context.UpdateSubresource(
crates/flowscale-gpu/src\stage2_tests.rs:186:        ctx.context.UpdateSubresource(
crates/flowscale-gpu/src\stage2_tests.rs:250:    unsafe { 
ctx.context.UpdateSubresource(&capture,0,None,pixels.as_ptr().cast(),64*8,0); }
crates/flowscale-gpu/src\lib.rs:1009:                            gpu.context.UpdateSubresource(
crates/flowscale-gpu/src\lib.rs:1046:                            gpu.context.UpdateSubresource(

fn texture_desc(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc
}

/// DXGI Desktop Duplication capture backend (`IDXGIOutputDuplication`).
pub struct DxgiDuplicationCapture {
    /// Debug: `FLOWSCALE_FRAME_DUMP_DIR` set -> F9 saves the next 4 real frames as raw BGRA.
    dump_dir: Option<std::path::PathBuf>,
    dump_left: u32,
### rollout_summary_files

- rollout_summaries/2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\14\rollout-2026-11-14T15-18-38-01a1da3
5-c218-7ef1-b1ba-bc34bc4b6389.jsonl, updated_at=2026-11-15T10:05:18+00:00, 
thread_id=01a1da35-c218-7ef1-b1ba-bc34bc4b6389)

### keywords

- FlowScale, DXGI AccessLost, WGC crop, QPC, FrametimeTracker, PMv2, DXCap, SwitchDesktop, shader, cursor

## Task 2: Advance Lossless Scaling behavior similarity, partial

### rollout_summary_files

- rollout_summaries/2026-11-14T13-18-38-N56V-flowscale_capture_pacing_and_lossless_scaling_parity.md 
(cwd=\\?\D:\flowscale, rollout_path=\\?\C:\Users\garvana\.codex\sessions\2026\11\14\rollout-2026-11-14T15-18-38-01a1da3
5-c218-7ef1-b1ba-bc34bc4b6389.jsonl, updated_at=2026-11-15T10:05:18+00:00, 
thread_id=01a1da35-c218-7ef1-b1ba-bc34bc4b6389)

### keywords

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import difflib
p=Path('crates/flowscale-capture/src/lib.rs')
b=p.read_bytes()
s=b.decode().replace('\\r\\n','\\n')
def rep(a,c):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,c)
rep('/// DXGI Desktop Duplication capture backend', '''#[derive(Default)]
struct ProbeSlot {
    staging: Option<ID3D11Texture2D>,
    pending: Option<(CapturedFrame, bool)>,
    flush_after: Option<Instant>,
}

/// DXGI Desktop Duplication capture backend''')
rep(\"    /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.\\n    
probe: Option<ID3D11Texture2D>,\",'''    probes: [ProbeSlot; 2],
    probe_size: (u32, u32),
    delivered_cursor: bool,''')
rep('            probe: None,','''            probes: Default::default(),
            probe_size: (0, 0),
            delivered_cursor: false,''')
i=s.index('    /// Whether \\x60tex\\x60 differs')
j=s.index('            let desc =',i)
s=s[:i]+'''    fn queue_probe(&mut self, frame: CapturedFrame) -> Result<(), CaptureError> {
        let index = usize::from(self.probes[0].pending.is_some());
        let slot = &mut self.probes[index];
        debug_assert"'!(slot.pending.is_none());
        if let Some(tex) = &frame.texture {
            let (width, height) = (frame.width, frame.height);
            let rows = PROBE_ROWS.min(height);
            if slot.staging.as_ref().is_none_or(|p| {
                let d = texture_desc(p);
                d.Width != width || d.Height != rows
            }) {
'"'''+s[j:]
i=s.index('            let desc =',i)
j=s.index('            let mut probe = None;',i)
s=s[:i]+''.join('    '+line for line in s[i:j].splitlines(True))+s[j:]
i=s.index('            let mut probe = None;',i)
j=s.index('    /// Saves consecutive',i)
s=s[:i]+'''                let mut probe = None;
                unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
                    .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
                slot.staging = probe;
            }
            let probe = slot.staging.as_ref().expect(\"created probe texture\");
            for i in 0..rows {
                let y = (2 * i + 1) * height / (2 * rows);
                let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
                unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
            }
            slot.flush_after = Some(Instant::now() + Duration::from_millis(1));
        }
        slot.pending = Some((frame, self.cursor_embedded));
        Ok(())
    }

    fn poll_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
        let slot = &mut self.probes[0];
        let Some((frame, _)) = &slot.pending else { return Ok(None) };
        let mut changed = true;
        if frame.texture.is_some() {
            let probe = slot.staging.as_ref().expect(\"pending pixel probe\");
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if let Err(e) = unsafe {
                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
            } {
                if e.code() "'!= DXGI_ERROR_WAS_STILL_DRAWING {
                    self.probes = Default::default();
                    self.probe_prev.clear();
                    return Err(CaptureError::DeviceError(e.to_string()));
                }
                // An idle desktop may never submit a small command buffer on its own.
                if slot.flush_after.is_some_and(|deadline| Instant::now() >= deadline) {
                    unsafe { self.context.Flush() };
                    for slot in &mut self.probes {
                        slot.flush_after = None;
                    }
                }
                return Ok(None);
            }
            let size = (frame.width, frame.height);
            if self.probe_size != size {
                self.probe_prev.clear();
                self.probe_size = size;
            }
            let row_bytes = frame.width as usize * 4;
            let data = mapped.pData as *const u8;
            let pitch = mapped.RowPitch as usize;
            let sampled = (0..PROBE_ROWS.min(frame.height) as usize)
                .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
            changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
            unsafe { self.context.Unmap(probe, 0) };
        }
        let (mut frame, cursor) = slot.pending.take().expect("pending frame");
        slot.flush_after = None;
        self.probes.rotate_left(1);
        self.delivered_cursor = cursor;
        if let Some(tex) = frame.texture.take() {
            if changed {
                self.maybe_dump_frame(&tex, frame.width, frame.height);
                frame.texture = Some(tex);
            } else {
                self.queue.recycle_texture(tex);
                frame.is_duplicate = true;
            }
        }
        Ok(Some(frame))
    }

'"'''+s[j:]
i=s.index('/// Max time \\x60pixels_changed'); j=s.index('\\n\\n',i)
s=s[:i]+s[j+1:]
rep('        self.probe_prev.clear();\\n        Ok(())','''        self.probes = Default::default();
        self.delivered_cursor = false;
        self.probe_prev.clear();
        Ok(())''')
rep('        let mut recovery_attempts = 0;','''        if let Some(frame) = self.poll_probe()? {
            return Ok(Some(frame));
        }
        // Leave the oldest readback in flight and use the second slot for lookahead.
        let timeout_ms = if self.probes[0].pending.is_some() {
            if self.probes[1].pending.is_some() {
                if timeout_ms "'!= 0 {
                    thread::sleep(Duration::from_millis(1));
                }
                return Ok(None);
            }
            timeout_ms.min(1)
        } else {
            timeout_ms
        };
        let mut recovery_attempts = 0;'"''')
rep('                        self.discontinuity_pending = true;', '''                        self.probes = 
Default::default();
                        self.probe_prev.clear();
                        self.delivered_cursor = false;
                        self.discontinuity_pending = true;''')
i=s.index('                if "'!self.pixels_changed'"');j=s.index('                Ok(Some(CapturedFrame {',i)
s=s[:i]+s[j:]
rep('            return result;\\n        }\\n    }\\n\\n    fn recycle_frame_texture','''            if let 
Some(frame) = result? {
                self.queue_probe(frame)?;
            }
            self.delivered_cursor = self.cursor_embedded;
            return Ok(None);
        }
    }

    fn recycle_frame_texture''')
rep('        self.cursor_embedded\\n    }\\n\\n    fn take_accumulated','        self.delivered_cursor\\n    }\\n\\n   
 fn take_accumulated')
rep('        self.duplication = None;\\n        self.started = false;', '        self.duplication = None;\\n        
self.probes = Default::default();\\n        self.started = false;')
rep('            let result = (|| {\\n                if self.dedup','            let result: Result<_, CaptureError> 
= (|| {\\n                if self.dedup')
i=s.index('    #[test]\\n    fn probe_readback_budget');j=s.index('    #[test]',i+8)
s=s[:i]+s[j:]
# Reuse the on-hardware DXGI fixture for an ordered A,A,B,A sequence before the lease recovery check.
i=s.index('        if let Err(error) = capture.start()',s.index('fn dxgi_recreates_duplication'))
s=s[:i]+'''        for pair in [[(1, 0u8), (2, 0)], [(3, 1), (4, 0)]] {
            for (stamp, pixel) in pair {
                let tex = alloc_bgra_copy_texture(&capture.device, &capture.queue, 16, 16).unwrap();
                let pixels = [pixel; 16 * 16 * 4];
                unsafe { capture.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), 64, 0) };
                capture.queue_probe(CapturedFrame {
                    texture: Some(tex), width: 16, height: 16, timestamp_qpc: stamp, is_duplicate: false,
                }).unwrap();
            }
            for (stamp, _) in pair {
                let deadline = Instant::now() + Duration::from_secs(2);
                let frame = loop {
                    if let Some(frame) = capture.poll_probe().unwrap() { break frame; }
                    assert"'!(Instant::now() < deadline, "probe did not drain on idle desktop");
                    thread::sleep(Duration::from_millis(1));
                };
                assert_eq!(frame.timestamp_qpc, stamp);
                assert_eq!(frame.is_duplicate, stamp == 2);
                assert_eq!(frame.texture.is_some(), stamp != 2);
            }
        }
'"'''+s[i:]
# Diff exact bytes. Keep existing LF-only source context and conventional LF patch control records.
orig=b.splitlines(True)
new=s.encode().splitlines(True)
m=difflib.SequenceMatcher(None,[x.rstrip(b'\\r\\n') for x in orig],[x.rstrip(b'\\n') for x in new],autojunk=False)
for op,i,j,k,l in m.get_opcodes():
 new[k:l]=orig[i:j] if op=='equal' else [x.rstrip(b'\\n')+b'\\r\\n' for x in new[k:l]]
name=p.as_posix().encode()
patch=b''.join(difflib.diff_bytes(difflib.unified_diff,orig,new,b'a/'+name,b'b/'+name))
Path('flowscale-hub/patches/iter2-async-probe.diff').write_bytes(patch)

'@ | python -
if ("'$LASTEXITCODE -eq 0) { git apply --check -- flowscale-hub/patches/iter2-async-probe.diff }' in D:\flowscale
 succeeded in 526ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content crates/flowscale-capture/Cargo.toml
Get-ChildItem target -Directory -Name
Get-Command rustfmt,rustc,clippy-driver -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
Get-Content flowscale-hub/patches/iter2-async-probe.diff -Tail 85
rg -n "include!|env!|include_str!|CARGO_" crates/flowscale-capture/src/lib.rs' in D:\flowscale
 exited 1 in 6528ms:
[package]
name = "flowscale-capture"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
flowscale-abi.workspace = true
flowscale-config.workspace = true
windows.workspace = true
debug
release
tmp
                     return Ok(None);
                 }
@@ -999,11 +1060,6 @@
                         Some(&src_box),
                     );
                 }
-                if !self.pixels_changed(&dst_tex, width, height) {
-                    self.queue.recycle_texture(dst_tex);
-                    return Ok(Some(CapturedFrame::metadata_only(width, height, timestamp_qpc, true)));
-                }
-                self.maybe_dump_frame(&dst_tex, width, height);
                 Ok(Some(CapturedFrame {
                     texture: Some(dst_tex),
                     width,
@@ -1023,7 +1079,11 @@
                     return Err(CaptureError::DeviceError(error.to_string()));
                 }
             }
-            return result;
+            if let Some(frame) = result? {
+                self.queue_probe(frame)?;
+            }
+            self.delivered_cursor = self.cursor_embedded;
+            return Ok(None);
         }
     }
 
@@ -1036,7 +1096,7 @@
     }
 
     fn cursor_embedded(&self) -> bool {
-        self.cursor_embedded
+        self.delivered_cursor
     }
 
     fn take_accumulated_frames(&self) -> u64 {
@@ -1061,6 +1121,7 @@
 
     fn stop(&mut self) {
         self.duplication = None;
+        self.probes = Default::default();
         self.started = false;
         self.discontinuity_pending = false;
         self.last_timestamp_qpc.store(0, Ordering::Relaxed);
@@ -2297,12 +2358,6 @@
     }
 
     #[test]
-    fn probe_readback_budget_outlasts_fg_gpu_backlog() {
-        // A timed-out readback keeps the frame, so a short budget counts phantom DXGI frames.
-        assert!(PROBE_READBACK_BUDGET >= Duration::from_millis(11));
-    }
-
-    #[test]
     fn dxgi_updates_outside_game_region_are_not_game_frames() {
         let region = CaptureRegion { left: 80, top: 80, width: 960, height: 540 };
         let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
@@ -2711,6 +2766,27 @@
             2,
         )
         .unwrap();
+        for pair in [[(1, 0u8), (2, 0)], [(3, 1), (4, 0)]] {
+            for (stamp, pixel) in pair {
+                let tex = alloc_bgra_copy_texture(&capture.device, &capture.queue, 16, 16).unwrap();
+                let pixels = [pixel; 16 * 16 * 4];
+                unsafe { capture.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), 64, 0) };
+                capture.queue_probe(CapturedFrame {
+                    texture: Some(tex), width: 16, height: 16, timestamp_qpc: stamp, is_duplicate: false,
+                }).unwrap();
+            }
+            for (stamp, _) in pair {
+                let deadline = Instant::now() + Duration::from_secs(2);
+                let frame = loop {
+                    if let Some(frame) = capture.poll_probe().unwrap() { break frame; }
+                    assert!(Instant::now() < deadline, "probe did not drain on idle desktop");
+                    thread::sleep(Duration::from_millis(1));
+                };
+                assert_eq!(frame.timestamp_qpc, stamp);
+                assert_eq!(frame.is_duplicate, stamp == 2);
+                assert_eq!(frame.texture.is_some(), stamp != 2);
+            }
+        }
         if let Err(error) = capture.start() {
             eprintln!("DXGI recovery fixture requires desktop duplication: {error}");
             return;

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem "$env:USERPROFILE/.rustup/toolchains" -Name
Get-ChildItem target/debug/deps -Name -Include 
'"'libflowscale_abi*.rlib','libwindows-*.rlib','libflowscale_config*.rlib'
Get-ChildItem target/debug/.fingerprint -Filter 'flowscale-capture-*' | Select-Object -First 5 -ExpandProperty Name
rg -n 'edition' Cargo.toml" in D:\flowscale
 succeeded in 453ms:
stable-x86_64-pc-windows-gnu
stable-x86_64-pc-windows-msvc
libflowscale_abi-1af75c48f2cce4be.rlib
libflowscale_abi-a70331ee916d501f.rlib
libflowscale_abi-c43ad2e6cc37ed22.rlib
libflowscale_config-0283704da0eb4af1.rlib
libflowscale_config-7adb82e4ad81f966.rlib
libflowscale_config-86ce744021012caa.rlib
libflowscale_config-9494f46a3f10879a.rlib
libflowscale_config-a28624e71922ab33.rlib
libflowscale_config-a88564bb91705e78.rlib
libflowscale_config-c1bc26ae91320da3.rlib
libflowscale_config-ca9360cc176d571c.rlib
libflowscale_config-e8bb603d66b1dceb.rlib
libflowscale_config-f1b0e2a3bf773ba4.rlib
libwindows-010e0bf9eeabc8c5.rlib
libwindows-0654103d71766174.rlib
libwindows-0bd948b09b87b8e0.rlib
libwindows-419c2498ae230e64.rlib
libwindows-872a58fd8bd4bf6e.rlib
libwindows-9c0e31fceeb6a867.rlib
libwindows-ad7e1c74b3d3869f.rlib
libwindows-af671945b89fcd20.rlib
libwindows-b944abf8eb216e86.rlib
libwindows-d96f58e925268112.rlib
libwindows-ff6d8349929ee77d.rlib
flowscale-capture-0be19059434b0d6b
flowscale-capture-1dd5080dd5ac38ca
flowscale-capture-2f5485ce0d98d006
flowscale-capture-3b3eb8e2c1084807
flowscale-capture-50c6197fad550971
17:edition = "2021"

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "python -c \"from pathlib import Path; 
d=Path('target/debug/.fingerprint'); 
files=sorted(d.glob('flowscale-capture-*/test-lib-flowscale_capture.json'),key=lambda 
x:x.stat().st_mtime,reverse=True); print(files[0],files[0].read_text()[:1700]); 
f=next(d.glob('windows-*/lib-windows')); print(f, f.read_bytes())\"
Get-Content rust-toolchain.toml -ErrorAction SilentlyContinue
Get-Content \""'$env:USERPROFILE/.rustup/settings.toml" -TotalCount 10' in D:\flowscale
 succeeded in 431ms:
target\debug\.fingerprint\flowscale-capture-df3f39961de1e308\test-lib-flowscale_capture.json {"rustc":15627630490011464
49,"features":"[]","declared_features":"[]","target":2614468219700768712,"profile":1722584277633009122,"path":128368217
08660797530,"deps":[[533611329809150325,"flowscale_config",false,11182382238859341194],[13813187969102878582,"windows",
false,14808017949398164297],[14122471088400470282,"flowscale_abi",false,9552834478327751668]],"local":[{"CheckDepInfo":
{"dep_info":"debug\\.fingerprint\\flowscale-capture-df3f39961de1e308\\dep-test-lib-flowscale_capture","checksum":false}
}],"rustflags":[],"config":6913349474146145032,"compile_kind":0}
target\debug\.fingerprint\windows-010e0bf9eeabc8c5\lib-windows b'7c1e4e126cfee4c8'
version = "12"
default_toolchain = "stable-x86_64-pc-windows-msvc"
profile = "default"

[overrides]

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import difflib
p=Path('crates/flowscale-capture/src/lib.rs')
b=p.read_bytes()
s=b.decode().replace('\\r\\n','\\n')
def rep(a,c):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,c)
rep('/// DXGI Desktop Duplication capture backend', '''#[derive(Default)]
struct ProbeSlot {
    staging: Option<ID3D11Texture2D>,
    pending: Option<(CapturedFrame, bool)>,
    flush_after: Option<Instant>,
}

/// DXGI Desktop Duplication capture backend''')
rep(\"    /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.\\n    
probe: Option<ID3D11Texture2D>,\",'''    probes: [ProbeSlot; 2],
    probe_size: (u32, u32),
    delivered_cursor: bool,''')
rep('            probe: None,','''            probes: Default::default(),
            probe_size: (0, 0),
            delivered_cursor: false,''')
i=s.index('    /// Whether \\x60tex\\x60 differs')
j=s.index('            let desc =',i)
s=s[:i]+'''    fn queue_probe(&mut self, frame: CapturedFrame) -> Result<(), CaptureError> {
        let index = usize::from(self.probes[0].pending.is_some());
        let slot = &mut self.probes[index];
        debug_assert"'!(slot.pending.is_none());
        if let Some(tex) = &frame.texture {
            let (width, height) = (frame.width, frame.height);
            let rows = PROBE_ROWS.min(height);
            if slot.staging.as_ref().is_none_or(|p| {
                let d = texture_desc(p);
                d.Width != width || d.Height != rows
            }) {
'"'''+s[j:]
i=s.index('            let desc =',i)
j=s.index('            let mut probe = None;',i)
s=s[:i]+''.join('    '+line for line in s[i:j].splitlines(True))+s[j:]
i=s.index('            let mut probe = None;',i)
j=s.index('    /// Saves consecutive',i)
s=s[:i]+'''                let mut probe = None;
                unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
                    .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
                slot.staging = probe;
            }
            let probe = slot.staging.as_ref().expect(\"created probe texture\");
            for i in 0..rows {
                let y = (2 * i + 1) * height / (2 * rows);
                let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
                unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
            }
            slot.flush_after = Some(Instant::now() + Duration::from_millis(1));
        }
        slot.pending = Some((frame, self.cursor_embedded));
        Ok(())
    }

    fn poll_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
        let slot = &mut self.probes[0];
        let Some((frame, _)) = &slot.pending else { return Ok(None) };
        let mut changed = true;
        if frame.texture.is_some() {
            let probe = slot.staging.as_ref().expect(\"pending pixel probe\");
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if let Err(e) = unsafe {
                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
            } {
                if e.code() "'!= DXGI_ERROR_WAS_STILL_DRAWING {
                    self.probes = Default::default();
                    self.probe_prev.clear();
                    return Err(CaptureError::DeviceError(e.to_string()));
                }
                // An idle desktop may never submit a small command buffer on its own.
                if slot.flush_after.is_some_and(|deadline| Instant::now() >= deadline) {
                    unsafe { self.context.Flush() };
                    for slot in &mut self.probes {
                        slot.flush_after = None;
                    }
                }
                return Ok(None);
            }
            let size = (frame.width, frame.height);
            if self.probe_size != size {
                self.probe_prev.clear();
                self.probe_size = size;
            }
            let row_bytes = frame.width as usize * 4;
            let data = mapped.pData as *const u8;
            let pitch = mapped.RowPitch as usize;
            let sampled = (0..PROBE_ROWS.min(frame.height) as usize)
                .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
            changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
            unsafe { self.context.Unmap(probe, 0) };
        }
        let (mut frame, cursor) = slot.pending.take().expect("pending frame");
        slot.flush_after = None;
        self.probes.rotate_left(1);
        self.delivered_cursor = cursor;
        if let Some(tex) = frame.texture.take() {
            if changed {
                self.maybe_dump_frame(&tex, frame.width, frame.height);
                frame.texture = Some(tex);
            } else {
                self.queue.recycle_texture(tex);
                frame.is_duplicate = true;
            }
        }
        Ok(Some(frame))
    }

'"'''+s[j:]
i=s.index('/// Max time \\x60pixels_changed'); j=s.index('\\n\\n',i)
s=s[:i]+s[j+1:]
rep('        self.probe_prev.clear();\\n        Ok(())','''        self.probes = Default::default();
        self.delivered_cursor = false;
        self.probe_prev.clear();
        Ok(())''')
rep('        let mut recovery_attempts = 0;','''        if let Some(frame) = self.poll_probe()? {
            return Ok(Some(frame));
        }
        // Leave the oldest readback in flight and use the second slot for lookahead.
        let timeout_ms = if self.probes[0].pending.is_some() {
            if self.probes[1].pending.is_some() {
                if timeout_ms "'!= 0 {
                    thread::sleep(Duration::from_millis(1));
                }
                return Ok(None);
            }
            timeout_ms.min(1)
        } else {
            timeout_ms
        };
        let mut recovery_attempts = 0;'"''')
rep('                        self.discontinuity_pending = true;', '''                        self.probes = 
Default::default();
                        self.probe_prev.clear();
                        self.delivered_cursor = false;
                        self.discontinuity_pending = true;''')
i=s.index('                if "'!self.pixels_changed'"');j=s.index('                Ok(Some(CapturedFrame {',i)
s=s[:i]+s[j:]
rep('            return result;\\n        }\\n    }\\n\\n    fn recycle_frame_texture','''            if let 
Some(frame) = result? {
                self.queue_probe(frame)?;
            }
            self.delivered_cursor = self.cursor_embedded;
            return Ok(None);
        }
    }

    fn recycle_frame_texture''')
rep('        self.cursor_embedded\\n    }\\n\\n    fn take_accumulated','        self.delivered_cursor\\n    }\\n\\n   
 fn take_accumulated')
rep('        self.duplication = None;\\n        self.started = false;', '        self.duplication = None;\\n        
self.probes = Default::default();\\n        self.started = false;')
rep('            let result = (|| {\\n                if self.dedup','            let result: Result<_, CaptureError> 
= (|| {\\n                if self.dedup')
i=s.index('    #[test]\\n    fn probe_readback_budget');j=s.index('    #[test]',i+8)
s=s[:i]+s[j:]
# Reuse the on-hardware DXGI fixture for an ordered A,A,B,A sequence before the lease recovery check.
i=s.index('        if let Err(error) = capture.start()',s.index('fn dxgi_recreates_duplication'))
s=s[:i]+'''        for pair in [[(1, 0u8), (2, 0)], [(3, 1), (4, 0)]] {
            for (stamp, pixel) in pair {
                let tex = alloc_bgra_copy_texture(&capture.device, &capture.queue, 16, 16).unwrap();
                let pixels = [pixel; 16 * 16 * 4];
                unsafe { capture.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), 64, 0) };
                capture.queue_probe(CapturedFrame {
                    texture: Some(tex), width: 16, height: 16, timestamp_qpc: stamp, is_duplicate: false,
                }).unwrap();
            }
            for (stamp, _) in pair {
                let deadline = Instant::now() + Duration::from_secs(2);
                let frame = loop {
                    if let Some(frame) = capture.poll_probe().unwrap() { break frame; }
                    assert"'!(Instant::now() < deadline, "probe did not drain on idle desktop");
                    thread::sleep(Duration::from_millis(1));
                };
                assert_eq!(frame.timestamp_qpc, stamp);
                assert_eq!(frame.is_duplicate, stamp == 2);
                assert_eq!(frame.texture.is_some(), stamp != 2);
            }
        }
'"'''+s[i:]
i=s.index('pub struct DxgiDuplicationCapture')
j=s.index('/// Windows.Graphics.Capture',i)
t=s[i:j]
t=t.replace('self.cursor_embedded','self.desktop_cursor_embedded').replace('    cursor_embedded: bool,\\n    
last_mouse','    desktop_cursor_embedded: bool,\\n    last_mouse').replace('            cursor_embedded: false,','     
       desktop_cursor_embedded: false,').replace('delivered_cursor','cursor_embedded')
s=s[:i]+t+s[j:]
# Diff exact bytes. Keep existing LF-only source context and conventional LF patch control records.
orig=b.splitlines(True)
new=s.encode().splitlines(True)
m=difflib.SequenceMatcher(None,[x.rstrip(b'\\r\\n') for x in orig],[x.rstrip(b'\\n') for x in new],autojunk=False)
for op,i,j,k,l in m.get_opcodes():
 new[k:l]=orig[i:j] if op=='equal' else [x.rstrip(b'\\n')+b'\\r\\n' for x in new[k:l]]
name=p.as_posix().encode()
patch=b''.join(difflib.diff_bytes(difflib.unified_diff,orig,new,b'a/'+name,b'b/'+name))
Path('flowscale-hub/patches/iter2-async-probe.diff').write_bytes(patch)

import subprocess,json,os
d=Path('target/debug/.fingerprint')
f=max(d.glob('flowscale-capture-*/test-lib-flowscale_capture.json'),key=lambda x:x.stat().st_mtime)
driver=Path.home()/'.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/clippy-driver.exe'
args=[str(driver),'--test','--edition=2021','--crate-name','flowscale_capture','-L','dependency=target/debug/deps','--e
mit=metadata','-o','NUL','-Dwarnings']
for _,name,_,key in json.loads(f.read_text())['deps']:
 h=key.to_bytes(8,'little').hex()
 fp=next(x for x in d.glob('*/lib-'+name) if x.read_text()==h)
 lib=Path('target/debug/deps')/('lib'+name+'-'+fp.parent.name.rsplit('-',1)[1]+'.rlib')
 args+=['--extern',name+'='+str(lib)]
env=dict(os.environ,CARGO_MANIFEST_DIR=str(p.parents[1].resolve()))
raise SystemExit(subprocess.run(args+['-'],input=b''.join(new),env=env).returncode)

'@ | python -" in D:\flowscale
 exited 1 in 1225ms:
error: failed to write NUL: The system cannot move the file to a different disk drive. (os error 17)

error: aborting due to 1 previous error


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import difflib
p=Path('crates/flowscale-capture/src/lib.rs')
b=p.read_bytes()
s=b.decode().replace('\\r\\n','\\n')
def rep(a,c):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,c)
rep('/// DXGI Desktop Duplication capture backend', '''#[derive(Default)]
struct ProbeSlot {
    staging: Option<ID3D11Texture2D>,
    pending: Option<(CapturedFrame, bool)>,
    flush_after: Option<Instant>,
}

/// DXGI Desktop Duplication capture backend''')
rep(\"    /// Staging copy of sampled rows plus the previous frame's rows, to drop pixel-identical frames.\\n    
probe: Option<ID3D11Texture2D>,\",'''    probes: [ProbeSlot; 2],
    probe_size: (u32, u32),
    delivered_cursor: bool,''')
rep('            probe: None,','''            probes: Default::default(),
            probe_size: (0, 0),
            delivered_cursor: false,''')
i=s.index('    /// Whether \\x60tex\\x60 differs')
j=s.index('            let desc =',i)
s=s[:i]+'''    fn queue_probe(&mut self, frame: CapturedFrame) -> Result<(), CaptureError> {
        let index = usize::from(self.probes[0].pending.is_some());
        let slot = &mut self.probes[index];
        debug_assert"'!(slot.pending.is_none());
        if let Some(tex) = &frame.texture {
            let (width, height) = (frame.width, frame.height);
            let rows = PROBE_ROWS.min(height);
            if slot.staging.as_ref().is_none_or(|p| {
                let d = texture_desc(p);
                d.Width != width || d.Height != rows
            }) {
'"'''+s[j:]
i=s.index('            let desc =',i)
j=s.index('            let mut probe = None;',i)
s=s[:i]+''.join('    '+line for line in s[i:j].splitlines(True))+s[j:]
i=s.index('            let mut probe = None;',i)
j=s.index('    /// Saves consecutive',i)
s=s[:i]+'''                let mut probe = None;
                unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut probe)) }
                    .map_err(|e| CaptureError::DeviceError(e.to_string()))?;
                slot.staging = probe;
            }
            let probe = slot.staging.as_ref().expect(\"created probe texture\");
            for i in 0..rows {
                let y = (2 * i + 1) * height / (2 * rows);
                let row = D3D11_BOX { left: 0, top: y, front: 0, right: width, bottom: y + 1, back: 1 };
                unsafe { self.context.CopySubresourceRegion(probe, 0, 0, i, 0, tex, 0, Some(&row)) };
            }
            slot.flush_after = Some(Instant::now() + Duration::from_millis(1));
        }
        slot.pending = Some((frame, self.cursor_embedded));
        Ok(())
    }

    fn poll_probe(&mut self) -> Result<Option<CapturedFrame>, CaptureError> {
        let slot = &mut self.probes[0];
        let Some((frame, _)) = &slot.pending else { return Ok(None) };
        let mut changed = true;
        if frame.texture.is_some() {
            let probe = slot.staging.as_ref().expect(\"pending pixel probe\");
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if let Err(e) = unsafe {
                self.context.Map(probe, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut mapped))
            } {
                if e.code() "'!= DXGI_ERROR_WAS_STILL_DRAWING {
                    self.probes = Default::default();
                    self.probe_prev.clear();
                    return Err(CaptureError::DeviceError(e.to_string()));
                }
                // An idle desktop may never submit a small command buffer on its own.
                if slot.flush_after.is_some_and(|deadline| Instant::now() >= deadline) {
                    unsafe { self.context.Flush() };
                    for slot in &mut self.probes {
                        slot.flush_after = None;
                    }
                }
                return Ok(None);
            }
            let size = (frame.width, frame.height);
            if self.probe_size != size {
                self.probe_prev.clear();
                self.probe_size = size;
            }
            let row_bytes = frame.width as usize * 4;
            let data = mapped.pData as *const u8;
            let pitch = mapped.RowPitch as usize;
            let sampled = (0..PROBE_ROWS.min(frame.height) as usize)
                .map(|i| unsafe { std::slice::from_raw_parts(data.add(i * pitch), row_bytes) });
            changed = probe_rows_changed(&mut self.probe_prev, sampled, row_bytes);
            unsafe { self.context.Unmap(probe, 0) };
        }
        let (mut frame, cursor) = slot.pending.take().expect("pending frame");
        slot.flush_after = None;
        self.probes.rotate_left(1);
        self.delivered_cursor = cursor;
        if let Some(tex) = frame.texture.take() {
            if changed {
                self.maybe_dump_frame(&tex, frame.width, frame.height);
                frame.texture = Some(tex);
            } else {
                self.queue.recycle_texture(tex);
                frame.is_duplicate = true;
            }
        }
        Ok(Some(frame))
    }

'"'''+s[j:]
i=s.index('/// Max time \\x60pixels_changed'); j=s.index('\\n\\n',i)
s=s[:i]+s[j+1:]
rep('        self.probe_prev.clear();\\n        Ok(())','''        self.probes = Default::default();
        self.delivered_cursor = false;
        self.probe_prev.clear();
        Ok(())''')
rep('        let mut recovery_attempts = 0;','''        if let Some(frame) = self.poll_probe()? {
            return Ok(Some(frame));
        }
        // Leave the oldest readback in flight and use the second slot for lookahead.
        let timeout_ms = if self.probes[0].pending.is_some() {
            if self.probes[1].pending.is_some() {
                if timeout_ms "'!= 0 {
                    thread::sleep(Duration::from_millis(1));
                }
                return Ok(None);
            }
            timeout_ms.min(1)
        } else {
            timeout_ms
        };
        let mut recovery_attempts = 0;'"''')
rep('                        self.discontinuity_pending = true;', '''                        self.probes = 
Default::default();
                        self.probe_prev.clear();
                        self.delivered_cursor = false;
                        self.discontinuity_pending = true;''')
i=s.index('                if "'!self.pixels_changed'"');j=s.index('                Ok(Some(CapturedFrame {',i)
s=s[:i]+s[j:]
rep('            return result;\\n        }\\n    }\\n\\n    fn recycle_frame_texture','''            if let 
Some(frame) = result? {
                self.queue_probe(frame)?;
            }
            self.delivered_cursor = self.cursor_embedded;
            return Ok(None);
        }
    }

    fn recycle_frame_texture''')
rep('        self.cursor_embedded\\n    }\\n\\n    fn take_accumulated','        self.delivered_cursor\\n    }\\n\\n   
 fn take_accumulated')
rep('        self.duplication = None;\\n        self.started = false;', '        self.duplication = None;\\n        
self.probes = Default::default();\\n        self.started = false;')
rep('            let result = (|| {\\n                if self.dedup','            let result: Result<_, CaptureError> 
= (|| {\\n                if self.dedup')
i=s.index('    #[test]\\n    fn probe_readback_budget');j=s.index('    #[test]',i+8)
s=s[:i]+s[j:]
# Reuse the on-hardware DXGI fixture for an ordered A,A,B,A sequence before the lease recovery check.
i=s.index('        if let Err(error) = capture.start()',s.index('fn dxgi_recreates_duplication'))
s=s[:i]+'''        for pair in [[(1, 0u8), (2, 0)], [(3, 1), (4, 0)]] {
            for (stamp, pixel) in pair {
                let tex = alloc_bgra_copy_texture(&capture.device, &capture.queue, 16, 16).unwrap();
                let pixels = [pixel; 16 * 16 * 4];
                unsafe { capture.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), 64, 0) };
                capture.queue_probe(CapturedFrame {
                    texture: Some(tex), width: 16, height: 16, timestamp_qpc: stamp, is_duplicate: false,
                }).unwrap();
            }
            for (stamp, _) in pair {
                let deadline = Instant::now() + Duration::from_secs(2);
                let frame = loop {
                    if let Some(frame) = capture.poll_probe().unwrap() { break frame; }
                    assert"'!(Instant::now() < deadline, "probe did not drain on idle desktop");
                    thread::sleep(Duration::from_millis(1));
                };
                assert_eq!(frame.timestamp_qpc, stamp);
                assert_eq!(frame.is_duplicate, stamp == 2);
                assert_eq!(frame.texture.is_some(), stamp != 2);
            }
        }
'"'''+s[i:]
i=s.index('pub struct DxgiDuplicationCapture')
j=s.index('/// Windows.Graphics.Capture',i)
t=s[i:j]
t=t.replace('self.cursor_embedded','self.desktop_cursor_embedded').replace('    cursor_embedded: bool,\\n    
last_mouse','    desktop_cursor_embedded: bool,\\n    last_mouse').replace('            cursor_embedded: false,','     
       desktop_cursor_embedded: false,').replace('delivered_cursor','cursor_embedded')
s=s[:i]+t+s[j:]
# Diff exact bytes. Keep existing LF-only source context and conventional LF patch control records.
orig=b.splitlines(True)
new=s.encode().splitlines(True)
m=difflib.SequenceMatcher(None,[x.rstrip(b'\\r\\n') for x in orig],[x.rstrip(b'\\n') for x in new],autojunk=False)
for op,i,j,k,l in m.get_opcodes():
 new[k:l]=orig[i:j] if op=='equal' else [x.rstrip(b'\\n')+b'\\r\\n' for x in new[k:l]]
name=p.as_posix().encode()
patch=b''.join(difflib.diff_bytes(difflib.unified_diff,orig,new,b'a/'+name,b'b/'+name))
assert Path('flowscale-hub/patches/iter2-async-probe.diff').read_bytes()==patch

import subprocess,json,os
d=Path('target/debug/.fingerprint')
f=max(d.glob('flowscale-capture-*/test-lib-flowscale_capture.json'),key=lambda x:x.stat().st_mtime)
driver=Path.home()/'.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/clippy-driver.exe'
args=[str(driver),'--test','--edition=2021','--crate-name','flowscale_capture','-L','dependency=target/debug/deps','--e
mit=metadata=-','-Dwarnings']
for _,name,_,key in json.loads(f.read_text())['deps']:
 h=key.to_bytes(8,'little').hex()
 fp=next(x for x in d.glob('*/lib-'+name) if x.read_text()==h)
 lib=Path('target/debug/deps')/('lib'+name+'-'+fp.parent.name.rsplit('-',1)[1]+'.rlib')
 args+=['--extern',name+'='+str(lib)]
env=dict(os.environ,CARGO_MANIFEST_DIR=str(p.parents[1].resolve()))
raise SystemExit(subprocess.run(args+['-'],input=b''.join(new),env=env,stdout=subprocess.DEVNULL).returncode)

'@ | python -
if ("'$LASTEXITCODE -eq 0) { git apply --check -- flowscale-hub/patches/iter2-async-probe.diff }' in D:\flowscale
 succeeded in 1143ms:
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-ChildItem -Force -File | Sort-Object LastWriteTime 
-Descending | Select-Object -First 3 Name,Length
git apply --stat -- flowscale-hub/patches/iter2-async-probe.diff' in D:\flowscale
 succeeded in 468ms:

 crates/flowscale-capture/src/lib.rs |  236 +++++++++++++++++++++++------------
 1 file changed, 156 insertions(+), 80 deletions(-)
Name                Length
----                ------
MEMORY.md             5589
Cargo.toml            2077
dxgi_bench_rows.txt    154


codex
[iter2-async-probe.diff](D:/flowscale/flowscale-hub/patches/iter2-async-probe.diff) uses two staging textures and 
polls the oldest probe without blocking. Each verdict stays with its original texture and timestamp, so a duplicate 
cannot suppress the next real frame.  
`git apply --check` passed. The patched capture crate and its tests type-checked with zero Clippy warnings. Cargo was 
not run.  
GPU timing remains unmeasured. Sustained GPU backlog can fill both slots and delay capture.  

tokens used
47,865
[iter2-async-probe.diff](D:/flowscale/flowscale-hub/patches/iter2-async-probe.diff) uses two staging textures and polls the oldest probe without blocking. Each verdict stays with its original texture and timestamp, so a duplicate cannot suppress the next real frame.  
`git apply --check` passed. The patched capture crate and its tests type-checked with zero Clippy warnings. Cargo was not run.  
GPU timing remains unmeasured. Sustained GPU backlog can fill both slots and delay capture.  


