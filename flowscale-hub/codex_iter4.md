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
session id: 01a1ff6c-2f44-76f1-a739-e68ebdf89664
--------
user
FlowScale (D:\flowscale, Rust, D3D11). Follow AGENTS.md: smallest root-cause diff, zero clippy warnings, no 
unrequested abstractions.

PROBLEM: When FgBudgetGuard (crates/flowscale-config/src/pacer.rs) changes level and the flow scale changes, the 
render loop in crates/flowscale-core/src/lib.rs rebuilds the pipeline on the render thread (`budget_rebuild` -> 
`*pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, budget_flow_pct(flow_scale_pct, level))`). Creating 
textures/shaders mid-session causes a one-frame hitch exactly when the GPU is already overloaded (iGPU budget 
downgrade). Levels map to only a few distinct flow pcts (see `budget_flow_pct`: e.g. 100,50,25).

TASK: Make budget level changes hitch-free: cache the ComputePipeline per distinct flow pct for the current input size 
(lazily built on first use, reused on later swaps; cleared when input size / resources change). Do NOT eagerly build 
all levels at session start on low-VRAM iGPUs unless cheap â€” prefer lazy cache. Check what ComputePipeline holds 
(crates/flowscale-gpu/src/lib.rs) â€” if it holds per-sequence motion history that must not be shared, handle it. Keep 
the existing rule: budget swaps do NOT reset `previous`, tracker or timeline. Add one focused unit test if a pure 
helper is introduced; otherwise none.

CONSTRAINTS: Do NOT modify the working tree (a benchmark is running it). Write ONLY a git-apply-compatible unified 
diff (paths relative to D:\flowscale, preserve CRLF) to D:\flowscale\flowscale-hub\patches\iter4-budget-swap.diff, 
against the CURRENT file contents. Do not run cargo. End with <=8 lines: design, VRAM cost, risk.

hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Completed
hook: UserPromptSubmit
hook: UserPromptSubmit Completed
codex
I’ll use Graphify and Ponytail to trace pipeline ownership and history, then write the patch and check that it applies 
without touching the benchmark sources.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content -TotalCount 60 RTK.md' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content -TotalCount 85 
C:/Users/garvana/.codex/skills/graphify/SKILL.md' in D:\flowscale
 succeeded in 3860ms:
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.

 succeeded in 1675ms:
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

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -m 3 'budget|FlowScale capture' 
C:/Users/garvana/.codex/memories/MEMORY.md" in D:\flowscale
 succeeded in 262ms:
18:- For this FG-only bug hunt the user requested smallest complete root-cause fixes, focused tests, measured timing 
against a 1.80 ms budget, and an explicit skipped-work/risk list. [Task 1]
27:- The source timing threshold was 1.95 ms, while the requested budget was 1.80 ms; an archived candidate median was 
2.107 ms. A passing relaxed test does not establish the requested budget, and the fresh check/clippy/test command had 
no captured final result. Treat HUD and timing gates as incomplete. [Task 1]
90:applies_to: cwd=D:\Deskpet1; reuse_rule=paths, pinned versions, deployed hashes, and current UX are 
checkout/time-specific; reuse the acceptance, composer, filesystem-verification, budget, and handoff rules for related 
agent integrations.

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content -TotalCount 75 
C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md' in D:\flowscale
 succeeded in 388ms:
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

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content flowscale-hub/graph.ps1 -TotalCount 65
.\\flowscale-hub\\graph.ps1 query \"How does the render loop rebuild ComputePipeline when the budget flow scale 
changes?\"" in D:\flowscale
 exited 1 in 444ms:
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    & "C:\Python314\python.exe" -m graphify @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'struct ComputePipeline|impl ComputePipeline|history|pub 
fn |Cell<' crates/flowscale-gpu/src/lib.rs | Select-String 
'ComputePipeline|history|Cell<|flow|reset|interpol|sequence|pair'" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'pipeline|budget_flow_pct|budget_rebuild|resources =' 
crates/flowscale-core/src/lib.rs" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Location
Get-Command graphify -ErrorAction SilentlyContinue
Get-ChildItem flowscale-hub/patches -Name | Select-Object -Last 10
git ls-files --eol -- crates/flowscale-core/src/lib.rs' in D:\flowscale
 succeeded in 263ms:
697:        let pipeline = ComputePipeline::new(&ctx, 1280, 720).map_err(|e| e.to_string())?;
726:            pipeline
1093:    *resources = None;
1279:fn budget_flow_pct(user_pct: i32, level: u8) -> i32 {
1369:    pipeline: &ComputePipeline,
1393:        pipeline.dispatch_upscale_ex(
2237:    let mut resources = None;
2245:    let mut budget_rebuild = false;
2325:        if std::mem::take(&mut budget_rebuild) {
2326:            // Swap only the flow-sized pipeline: frame history, tracker and timeline stay valid,
2328:            if let Some((pipeline, _)) = resources.as_mut() {
2329:                *pipeline = ComputePipeline::new_with_flow_scale(
2333:                    budget_flow_pct(flow_scale_pct, budget.level()),
2720:                let pipeline =
2721:                    ComputePipeline::new_with_flow_scale(&ctx, size.0, size.1, budget_flow_pct(flow_scale_pct, 
budget.level()))
2727:                resources = Some((pipeline, interpolation));
2779:        let Some((pipeline, interpolation)) = resources.as_ref() else { continue; };
2816:                    pipeline,
2861:                    budget_rebuild = budget_flow_pct(flow_scale_pct, level) != budget_flow_pct(flow_scale_pct, 
prev_level);
2895:                if let Some(sample) = pipeline.last_gpu_timing_sample() {
2902:                    pipeline.dispatch_motion_est(&ctx,prev,src,in_w,in_h,budget_search_radius(search_radius,budget
.level())).map_err(|e|e.to_string())?;
2907:                    pipeline
2937:                let gpu_ms = pipeline
2973:            let gpu_ms = pipeline
3026:        if let Some(sample) = pipeline.last_gpu_timing_sample() {
3220:        assert_eq!((0..=FG_BUDGET_MAX_LEVEL).map(|l| budget_flow_pct(100, l)).collect::<Vec<_>>(), [100, 50, 25, 
25, 25]);
3221:        assert_eq!(budget_flow_pct(25, 1), 25, "never raises a lighter user setting");
3302:    fn stage2_pipeline_invalidation_discards_incompatible_history_on_empty_polls() {

 succeeded in 481ms:

1317:pub fn measure_fg_stages(ctx: &D3d11Context, w: u32, h: u32, flow_scale_pct: i32, search_radius: i32, frames: 
usize)
1553:pub struct ComputePipeline {
1611:impl ComputePipeline {
1617:    pub fn new_with_flow_scale(


 exited 1 in 678ms:

fatal: not a git repository (or any of the parent directories): .git
Path
----
D:\flowscale

Path               : C:\Users\garvana\.local\bin\graphify.cmd
Extension          : .cmd
Definition         : C:\Users\garvana\.local\bin\graphify.cmd
Source             : C:\Users\garvana\.local\bin\graphify.cmd
Version            : 0.0.0.0
Visibility         : Public
OutputType         : {System.String}
Name               : graphify.cmd
CommandType        : Application
ModuleName         : 
Module             : 
RemotingCapability : PowerShell
Parameters         : 
ParameterSets      : 
HelpUri            : 
FileVersionInfo    : File:             C:\Users\garvana\.local\bin\graphify.cmd
                     InternalName:     
                     OriginalFilename: 
                     FileVersion:      
                     FileDescription:  
                     Product:          
                     ProductVersion:   
                     Debug:            False
                     Patched:          False
                     PreRelease:       False
                     PrivateBuild:     False
                     SpecialBuild:     False
                     Language:         
                     

iter1-mmcss.diff
iter2-async-probe.diff
iter3-wgc-jitter.diff
iter5-hud.diff


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$a=Get-Content crates/flowscale-gpu/src/lib.rs
$a[1545..1755]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'invalidate|resources|last_size' 
crates/flowscale-core/src/lib.rs
rg -n 'last_gpu_timing_sample|dispatch_motion_est|dispatch_frame_interp|RefCell|Mutex|Atomic' crates/flowscale-gpu/src
graphify query 'ComputePipeline' --budget 220" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$a=Get-Content crates/flowscale-core/src/lib.rs
$a[1070..1100]; $a[1272..1296]; $a[2227..2250]; $a[2317..2344]; $a[2699..2749]; $a[2768..2787]; $a[2846..2868]; 
$a[2887..2947]' in D:\flowscale
 succeeded in 407ms:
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
    match value {
        None => 1,
        Some(v) => v.trim().parse::<u32>().ok().filter(|f| *f >= 2).unwrap_or(10).min(50),
    }
}

impl ComputePipeline {
    pub fn new(ctx: &D3d11Context, width: u32, height: u32) -> Result<Self, GpuError> {
        Self::new_with_flow_scale(ctx, width, height, 100)
    }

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
            cs_motion_luma: ctx.create_compute_shader(MOTION_LUMA_DXBC)?,
            cs_motion_smooth: ctx.create_compute_shader(MOTION_SMOOTH_DXBC)?,
            cs_frame_interp: ctx.create_compute_shader(FRAME_INTERP_DXBC)?,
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
        ctx.update_constant_buffer(&self.interp_cb, &params)?;
        unsafe {
            ctx.context.CSSetShader(&self.cs_sdr_to_scrgb, None);
            ctx.context.CSSetConstantBuffers(0, Some(&[Some(self.interp_cb.clone())]));
            ctx.context.CSSetShaderResources(0, Some(&[Some(input.clone())]));
            ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&Some(output.clone())), None);
            ctx.context.Dispatch(w.div_ceil(8), h.div_ceil(8), 1);
            ctx.context.CSSetShaderResources(0, Some(&[None]));
            ctx.context.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
        }
        Ok(())
    }

    /// Returns the most recently resolved non-blocking GPU stage timings `(motion_ms, interp_ms, upscale_ms)`.
    pub fn last_gpu_timings(&self) -> Option<(f32, f32, f32)> {
        self.last_gpu_timing_sample().map(|sample| (sample.motion_ms.unwrap_or(0.0), 
sample.interpolation_ms.unwrap_or(0.0), sample.upscale_ms.unwrap_or(0.0)))
    }

    /// None stages were not dispatched in this generation, rather than unresolved zero timings.
    pub fn last_gpu_timing_sample(&self) -> Option<GpuTimingSample> {
        self.timer_ring.lock().unwrap().last_timings
    }

    #[allow(clippy::too_many_arguments)] // Mirrors the shader's input/output dispatch parameters.
    pub fn dispatch_upscale(
        &self,
        ctx: &D3d11Context,
        scaling_type: ScalingType,
        input_srv: &ID3D11ShaderResourceView,
        output_uav: &ID3D11UnorderedAccessView,
        in_w: u32,
        in_h: u32,
        out_w: u32,
        out_h: u32,
        sharpness: i32,
    ) -> Result<(), GpuError> {
        self.dispatch_upscale_ex(
            ctx,
            scaling_type,
            input_srv,
            output_uav,
            in_w,
            in_h,

 succeeded in 424ms:
        }
    }
}
impl Drop for CursorClipGuard { fn drop(&mut self) { self.release(); } }

struct SessionFinishedGuard<'a> {
    finished: Arc<AtomicBool>,
    reporter: &'a SessionReporter,
    hwnd: isize,
    restored_rect: Option<RECT>,
}
impl Drop for SessionFinishedGuard<'_> {
    fn drop(&mut self) {
        if let Some(rect) = self.restored_rect { restore_window_bounds(HWND(self.hwnd as *mut _), rect); }
        if thread::panicking() {
            self.reporter.emit_state(StatusCode::Disabled, self.hwnd, 0, 0, 0, 0, false, 1.0, 
ErrorCode::CaptureFailed);
        }
        self.finished.store(true, Ordering::Release);
    }
}

fn invalidate_render_resources<R,H>(resources: &mut Option<R>, history: &mut Option<H>) -> Option<H> {
    *resources = None;
    history.take()
}

struct PhysicalWindowCoordinates(DPI_AWARENESS_CONTEXT);

impl PhysicalWindowCoordinates {
    fn enter() -> Self {
        Self(unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) })
/// The ladder runs on integrated GPUs only; on a dGPU, game load inflating FG timings must never
/// lower the user's flow scale / motion search (max level 0 disables the guard).
fn budget_max_level(dedicated_vram_mb: u64) -> u8 {
    if flowscale_config::is_integrated_gpu(dedicated_vram_mb) { FG_BUDGET_MAX_LEVEL } else { 0 }
}

fn budget_flow_pct(user_pct: i32, level: u8) -> i32 {
    match level {
        0 => user_pct,
        1 => user_pct.min(50),
        _ => user_pct.min(25),
    }
}

fn budget_search_radius(user_radius: i32, level: u8) -> i32 {
    if level >= 3 {
        user_radius.min(LOW_END_SEARCH_RADIUS)
    } else {
        user_radius
    }
}

/// Output slot the cost guard budgets against: the planned slot rescaled to the rolling-average
/// capture cadence. Hitch bursts shrink the fast pacing EMA (`schedule_dt`) for a moment, which
/// must not read as GPU overload; the slot is never tighter than planned.
    );
    let (mut interp_mode, mut sched) = build_interp_scheduler(&profile, &config, refresh_hz);

    let watcher = WindowWatcher::new(hwnd, Some(overlay.hwnd()), overlay.backdrop_hwnd());
    let mut clip_guard = CursorClipGuard::new();
    let mut speed_guard: Option<CursorSpeedGuard> = None;
    let mut search_radius = search_radius_for_fg_size(profile.frame_generation_size);
    let mut previous: Option<(ID3D11ShaderResourceView, ID3D11Texture2D, bool)> = None;
    let mut scrgb_pool = ScRgbPool::default();
    let mut resources = None;
    let mut input_size = (0, 0);
    let mut fg_work = FgWorkEstimate {
        motion_ms: 1.0,
        interpolation_ms: 0.5,
        upscale_ms: 0.5,
    };
    let mut budget = FgBudgetGuard::new(budget_max_level(ctx.caps.dedicated_vram_mb));
    let mut budget_rebuild = false;
    let mut timeline = {
        let t = reporter.telemetry.lock().unwrap();
        OutputTimeline::continuing_from(t.output_id,t.expired_output_slots)
    };
    let mut source_id = 0i64;
    let mut previous_source_id = 0i64;
                (interp_mode, sched) =
                    build_interp_scheduler(&next_profile, &next_config, refresh_hz);
                profile = next_profile;
                config = next_config;
                back_buffer_needs_frame = true;
            }
        }
        if std::mem::take(&mut budget_rebuild) {
            // Swap only the flow-sized pipeline: frame history, tracker and timeline stay valid,
            // so a budget level change doesn't drop FG frames or re-anchor pacing mid-game.
            if let Some((pipeline, _)) = resources.as_mut() {
                *pipeline = ComputePipeline::new_with_flow_scale(
                    &ctx,
                    input_size.0,
                    input_size.1,
                    budget_flow_pct(flow_scale_pct, budget.level()),
                )
                .map_err(|e| e.to_string())?;
            }
        }
        display_changed |= overlay.take_display_change();
        geometry_dirty |= display_changed;

        let state = watcher.snapshot();
        if state.destroyed {
            reporter.emit_state(
                StatusCode::Disabled,
                hwnd_raw,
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
                let pipeline =
                    ComputePipeline::new_with_flow_scale(&ctx, size.0, size.1, budget_flow_pct(flow_scale_pct, 
budget.level()))
                        .map_err(|e| e.to_string())?;
                let interpolation = fg_requested
                    .then(|| ctx.create_rw_texture(size.0, size.1, internal_format))
                    .transpose()
                    .map_err(|e| e.to_string())?;
                resources = Some((pipeline, interpolation));
                input_size = size;
                if let Some(old_tex) = previous.take().and_then(|(_, tex, _)| scrgb_pool.reclaim(tex)) {
                    producer.recycle_texture(old_tex);
                }
                speed_guard = None;
                tracker.break_capture_sequence();
                profiler.break_sequence();
                timeline.reset();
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
        }
        let holding = current.is_none();
        let Some(src) = current
            .as_ref()
            .map(|(srv, _)| srv)
            .or_else(|| previous.as_ref().map(|(srv, _, _)| srv))
        else {
            thread::sleep(Duration::from_millis(1));
            continue;
        };
        let Some((pipeline, interpolation)) = resources.as_ref() else { continue; };
        let (in_w, in_h) = input_size;
        let dst = compute_dst_rect(
            in_w,
            in_h,
            out_w,
            out_h,
            profile.scaling_mode,
            profile.scaling_fit_mode,
            profile.scale_factor,
                    dt * drain.update(queue_depth).min(1.0)
                }
                InterpolationMode::Fixed { .. } | InterpolationMode::Adaptive { .. } => dt,
            };
            sched.set_passthrough(budget.is_passthrough());
            let steps = sched.plan_interval(schedule_dt);
            let mut motion_ready = false;
            if let Some(first) = steps.first() {
                let prev_level = budget.level();
                let interval = budget_interval(first.output_dt_sec, capture_dt, schedule_dt);
                let level = budget.update(pacer.now_sec(), fg_work.seconds_for(true, true), interval);                
if level != prev_level {
                    let reason = budget_reason(level);
                    eprintln!("{reason}");
                    reporter.telemetry.lock().unwrap().fg_budget_reason = reason.into();
                    budget_rebuild = budget_flow_pct(flow_scale_pct, level) != budget_flow_pct(flow_scale_pct, 
prev_level);
                }
                let measured = profiler.average_fps();
                presented_fps = if measured > 0.0 {
                    measured
                } else {
                    (1.0 / first.output_dt_sec) as f32
                };
            }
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
                let Some(ticket) = prepare_output(&sc,&pacer,&mut timeline,reporter,source_id,source_time,step.alpha,st
ep.output_dt_sec,output_trace.as_mut()).map_err(|e|e.to_string())? else { continue; };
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
                        .map_err(|e| e.to_string())?;
                    interp_srv
                } else {
                    src
                };
                if let Some(trace) = output_trace.as_mut() {
                    trace.event("fg", pacer.now_sec(), format_args!(
                        "output={} source={} motion={} interpolated={} start={:.9} interp_start={:.9}",
                        ticket.output_id, source_id, needs_motion, step.is_interpolated,
                        fg_start.unwrap_or_default(), interp_start.unwrap_or_default(),
                    ));
                }
                let Some((presented_at, present_ms)) = present(
                    srv,
                    presented_fps,
                    ticket,
                    output_trace.as_mut(),
                )? else { continue; };
                timeline.record_submission(presented_at - f64::from(present_ms) / 1000.0);
                let gpu_ms = pipeline
                    .last_gpu_timings()
                    .map(|(m, i, u)| m + i + u)
                    .unwrap_or(0.0);
                let out_dt_ms = profiler
                    .record_present_timestamp(presented_at, cap_ms, gpu_ms, present_ms)
                    .map_or(0.0, |d| d * 1_000.0);
                let measured = profiler.average_fps();
                if measured > 0.0 {
                    presented_fps = measured;
                }
                if let Some(csv) = csv_logger.as_mut() {

 exited 1 in 448ms:
1092:fn invalidate_render_resources<R,H>(resources: &mut Option<R>, history: &mut Option<H>) -> Option<H> {
1093:    *resources = None;
2237:    let mut resources = None;
2267:    // Inspect the latest snapshot even if settings changed while resources were starting.
2292:                    if let Some(tex) = invalidate_render_resources(&mut resources, &mut previous).and_then(|(_, 
tex, _)| scrgb_pool.reclaim(tex)) { producer.recycle_texture(tex); }
2328:            if let Some((pipeline, _)) = resources.as_mut() {
2719:            if size != input_size || resources.is_none() {
2727:                resources = Some((pipeline, interpolation));
2761:                resources.as_ref().unwrap().0.dispatch_sdr_to_scrgb(&ctx, &input, &linear_uav, size.0, size.1, 
sdr_white_scale).map_err(|e| e.to_string())?;
2779:        let Some((pipeline, interpolation)) = resources.as_ref() else { continue; };
3304:            let mut resources=Some((50,FrameGenerationType::Lsfg3));
3306:            assert_eq!(invalidate_render_resources(&mut resources,&mut held),held_id);
3307:            for _ in 0..3 { assert!(resources.as_ref().zip(held.as_ref()).is_none()); }
3308:            resources=Some((75,FrameGenerationType::Off));
3309:            assert!(resources.as_ref().zip(held.as_ref()).is_none());
3311:            assert!(resources.as_ref().zip(held.as_ref()).is_some());
3312:            assert_eq!(invalidate_render_resources(&mut resources,&mut held),Some(43));
3826:        // Live crop/queue settings must replace resources even while the target is paused.
crates/flowscale-gpu/src\stage2_tests.rs:70:                    
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:109:                    pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, 
h, radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:142:        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:143:        
pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:158:        
pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:191:        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 
0.5, threshold).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:218:        
pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:256:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,64,64,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:257:    
pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,64,64,0.5,0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:300:    pipeline.dispatch_motion_est(&ctx,&prev,&curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:302:        
pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,side,side,alpha,0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:320:    
pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:322:        pipeline.dispatch_frame_interp_ex(&ctx, &cut_prev, &cut_curr, 
&uav, side, side, alpha, 0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:327:        
pipeline.dispatch_frame_interp_ex(&ctx,&cut_prev,&cut_curr,&uav,side,side,alpha,0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:359:    pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:360:    pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, 
height, 0.5, 0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:401:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:402:        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, 
width, height, 0.5, 0.5).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:470:        pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, 
8).unwrap();
crates/flowscale-gpu/src\stage2_tests.rs:471:        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 
0.5, 0.5).unwrap();
crates/flowscale-gpu/src\lib.rs:7:use std::sync::Mutex;
crates/flowscale-gpu/src\lib.rs:448:    cached_uavs: Mutex<Vec<(usize, ID3D11Texture2D, ID3D11UnorderedAccessView)>>,
crates/flowscale-gpu/src\lib.rs:551:            cached_uavs: Mutex::new(Vec::new()),
crates/flowscale-gpu/src\lib.rs:800:    scratch: Mutex<FpsOverlayScratch>,
crates/flowscale-gpu/src\lib.rs:850:            scratch: Mutex::new(FpsOverlayScratch::default()),
crates/flowscale-gpu/src\lib.rs:1300:/// Low-end search radius: below 5 `dispatch_motion_est` skips the luma + coarse 
pyramid passes,
crates/flowscale-gpu/src\lib.rs:1337:        pipeline.dispatch_motion_est(ctx, &prev, &curr, w, h, search_radius)?;
crates/flowscale-gpu/src\lib.rs:1338:        pipeline.dispatch_frame_interp_ex(ctx, &prev, &curr, &interp_uav, w, h, 
0.5, 0.2)?;
crates/flowscale-gpu/src\lib.rs:1343:            pipeline.last_gpu_timing_sample().filter(|s| s.generation > 
last_generation)
crates/flowscale-gpu/src\lib.rs:1597:    timer_ring: Mutex<GpuTimerRing>,
crates/flowscale-gpu/src\lib.rs:1662:        let timer_ring = Mutex::new(GpuTimerRing::new(&ctx.device)?);
crates/flowscale-gpu/src\lib.rs:1729:        self.last_gpu_timing_sample().map(|sample| 
(sample.motion_ms.unwrap_or(0.0), sample.interpolation_ms.unwrap_or(0.0), sample.upscale_ms.unwrap_or(0.0)))
crates/flowscale-gpu/src\lib.rs:1733:    pub fn last_gpu_timing_sample(&self) -> Option<GpuTimingSample> {
crates/flowscale-gpu/src\lib.rs:1851:    pub fn dispatch_motion_est(
crates/flowscale-gpu/src\lib.rs:2008:    pub fn dispatch_frame_interp(
crates/flowscale-gpu/src\lib.rs:2018:        self.dispatch_frame_interp_ex(ctx, prev_srv, curr_srv, out_uav, w, h, 
alpha, 0.0)
crates/flowscale-gpu/src\lib.rs:2022:    pub fn dispatch_frame_interp_ex(
crates/flowscale-gpu/src\lib.rs:2262:            .dispatch_motion_est(&ctx, &in_srv, &in_srv, 64, 64, 8)
crates/flowscale-gpu/src\lib.rs:2265:            .dispatch_frame_interp_ex(&ctx, &in_srv, &in_srv, &out_uav, 64, 64, 
0.5, 0.5)
crates/flowscale-gpu/src\lib.rs:2321:            pipeline.dispatch_motion_est(&ctx, &prev, curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:2342:            .dispatch_frame_interp(&ctx, &prev, &curr, &interp_uav, SIDE, SIDE, 
0.5)
crates/flowscale-gpu/src\lib.rs:2382:                .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, 
SIDE, 0.5, threshold)
crates/flowscale-gpu/src\lib.rs:2414:            pipeline.dispatch_frame_interp_ex(&ctx, &object_prev, &object_curr, 
&interp_uav, SIDE, SIDE, alpha, 0.0).unwrap();
crates/flowscale-gpu/src\lib.rs:2436:        pipeline.dispatch_frame_interp_ex(&ctx, &edge_frame, &edge_frame, 
&interp_uav, SIDE, SIDE, 0.5, 0.0).unwrap();
crates/flowscale-gpu/src\lib.rs:2786:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
search_radius_for_fg_size(FrameGenerationSize::Balanced))
crates/flowscale-gpu/src\lib.rs:2787:            .expect("dispatch_motion_est failed");
crates/flowscale-gpu/src\lib.rs:2823:            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, 
SIDE, 0.5, 0.2)
crates/flowscale-gpu/src\lib.rs:2824:            .expect("dispatch_frame_interp_ex failed");
crates/flowscale-gpu/src\lib.rs:2892:            pipeline.dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 
8).unwrap();
crates/flowscale-gpu/src\lib.rs:2893:            pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, 
SIDE, SIDE, 0.5, 0.2).unwrap();
crates/flowscale-gpu/src\lib.rs:2984:                .dispatch_motion_est(&ctx, &prev_srv, &curr_srv, 128, 128, 8)
crates/flowscale-gpu/src\lib.rs:2987:                .dispatch_frame_interp_ex(&ctx, &prev_srv, &curr_srv, 
&interp_uav, 128, 128, 0.5, 0.15)
crates/flowscale-gpu/src\lib.rs:3284:            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, 
SIDE, 0.75, 0.0)
crates/flowscale-gpu/src\lib.rs:3371:            .dispatch_motion_est(&ctx, &prev, &curr, SIDE, SIDE, 8)
crates/flowscale-gpu/src\lib.rs:3377:            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, 
SIDE, 0.5, 0.5)
crates/flowscale-gpu/src\lib.rs:3481:            .dispatch_motion_est(
crates/flowscale-gpu/src\lib.rs:3495:            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &interp_uav, SIDE, 
SIDE, 0.5, 0.2)
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n -A25 'struct FgWorkEstimate' 
crates/flowscale-core/src/lib.rs
"'$a=Get-Content crates/flowscale-core/src/lib.rs
$a[2282..2317]
python -c "from pathlib import Path; b=Path('"'crates/flowscale-core/src/lib.rs').read_bytes(); 
print(b.count(b'\\r\\n'),b.count(b'\\n')); print(repr(b.splitlines(True)[2325])); 
print(repr(Path('flowscale-hub/patches/iter3-wgc-jitter.diff').read_bytes()[:160]))\"" in D:\flowscale
 succeeded in 516ms:
1243:struct FgWorkEstimate {
1244-    motion_ms: f32,
1245-    interpolation_ms: f32,
1246-    upscale_ms: f32,
1247-}
1248-
1249-impl FgWorkEstimate {
1250-    fn observe(&mut self, sample: GpuTimingSample) {
1251-        if let Some(ms) = sample.motion_ms {
1252-            self.motion_ms = ms;
1253-        }
1254-        if let Some(ms) = sample.interpolation_ms {
1255-            self.interpolation_ms = ms;
1256-        }
1257-        if let Some(ms) = sample.upscale_ms {
1258-            self.upscale_ms = ms;
1259-        }
1260-    }
1261-
1262-    fn seconds_for(&self, interpolated: bool, needs_motion: bool) -> f64 {
1263-        let interpolation = if interpolated { self.interpolation_ms } else { 0.0 };
1264-        let motion = if needs_motion { self.motion_ms } else { 0.0 };
1265-        f64::from(self.upscale_ms + interpolation + motion) / 1000.0
1266-    }
1267-}
1268-
                if session_needs_restart(&profile, &next_profile, &config, &next_config) {
                    return Ok(SessionExit::Restart);
                }

                let next_flow_pct = resolve_flow_pct(&next_profile, &next_config);
                if next_flow_pct != flow_scale_pct
                    || next_profile.frame_generation_type != profile.frame_generation_type
                {
                    flow_scale_pct = next_flow_pct;
                    if let Some(tex) = invalidate_render_resources(&mut resources, &mut previous).and_then(|(_, tex, 
_)| scrgb_pool.reclaim(tex)) { producer.recycle_texture(tex); }
                    tracker.break_capture_sequence(); sched.reset_phase(); timeline.reset();
                }
                if next_config.fps_counter != config.fps_counter {
                    fps_overlay = FpsOverlay::from_config(&next_config.fps_counter).ok();
                }
                if next_profile.clip_cursor != profile.clip_cursor {
                    geometry_dirty = true;
                    if !next_profile.clip_cursor { clip_guard.release(); }
                }
                if !next_profile.cursor_sensitivity {
                    speed_guard = None;
                }
                if next_profile.display_id != profile.display_id
                    || next_profile.multi_display_mode != profile.multi_display_mode
                {
                    geometry_dirty = true;
                }
                if next_profile.max_frame_latency != profile.max_frame_latency {
                    let _ = sc.set_max_frame_latency(next_profile.max_frame_latency.max(1) as u32);
                }
                search_radius = search_radius_for_fg_size(next_profile.frame_generation_size);
                drain = QueueDrainingController::new(
                    next_config.capture.queue_draining_momentum,
                    next_profile.queue_target.clamp(0, 2) as usize,
                );
                (interp_mode, sched) =
4522 4522
b'            // Swap only the flow-sized pipeline: frame history, tracker and timeline stay valid,\r\n'
b'--- a/crates/flowscale-core/src/lib.rs\r\n+++ b/crates/flowscale-core/src/lib.rs\r\n@@ -1325,9 +1325,10 @@\r\n }\r\n 
\r\n fn prepare_output(sc: &OverlaySwapChain, pacer: '

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$a=Get-Content crates/flowscale-core/src/lib.rs
$a[2740..2774];$a[2800..2842];$a[2954..2978]
rg -n '"'let mut resources|budget_rebuild|resources.as_ref\\(\\).unwrap\\(\\).0|resources = Some\\(\\(pipeline' --glob 
'"'!*.diff'"' --glob '"'!*.json'"' crates/flowscale-core" in D:\flowscale
 succeeded in 463ms:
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
                resources.as_ref().unwrap().0.dispatch_sdr_to_scrgb(&ctx, &input, &linear_uav, size.0, size.1, 
sdr_white_scale).map_err(|e| e.to_string())?;
                producer.recycle_texture(tex);
                tex = linear;
            }
            let srv = ctx
                .create_srv(&tex, internal_format)
                .map_err(|e| e.to_string())?;
            current = Some((srv, tex));
        }
        let holding = current.is_none();
        let Some(src) = current
            .as_ref()
            .map(|(srv, _)| srv)
            .or_else(|| previous.as_ref().map(|(srv, _, _)| srv))
        else {
            pacing_dt
        } else if capture_dt > 0.0 {
            capture_dt
        } else {
            1.0 / 60.0
        };
        let cap_ms = (if capture_dt > 0.0 { capture_dt } else { dt } * 1_000.0) as f32;
        let present =
            |srv: &ID3D11ShaderResourceView,
             fps: f32,
             ticket: ScheduledOutput,
             trace: Option<&mut OutputTrace>| {
                draw_and_present(
                    &ctx,
                    &sc,
                    pipeline,
                    fps_overlay.as_ref(),
                    srv,
                    in_w,
                    in_h,
                    out_w,
                    out_h,
                    dst,
                    client,
                    region,
                    refresh_hz,
                    &profile,
                    &config,
                    cap_fps.round() as u32,
                    fps.round() as u32,
                    &pacer,
                    ticket,
                    reporter,
                    sdr_white_scale,
                    trace,
                )
                .map_err(|e| e.to_string())
            };

        if generate {
            let (_, interp_srv, interp_uav) = interpolation.as_ref().unwrap();
            let (prev, _, _) = previous.as_ref().unwrap();
            let schedule_dt = match interp_mode {
                        step.is_interpolated,
                        step.alpha,
                        presented_fps,
                        profiler.one_percent_low_fps(),
                    );
                }
            }
        } else {
            if !holding {
                sched.reset_phase();
                let measured = profiler.average_fps();
                presented_fps = if measured > 0.0 { measured } else { cap_fps };
            }
            let ticket = prepare_output(&sc,&pacer,&mut timeline,reporter,source_id,tracker.last_timestamp_sec().unwrap
_or(0.0),1.0,dt,output_trace.as_mut()).map_err(|e|e.to_string())?;
            if let Some((presented_at, present_ms)) = 
ticket.map(|ticket|present(src,presented_fps,ticket,output_trace.as_mut())).transpose()?.flatten() {
            if fg_requested {
                timeline.record_submission(presented_at - f64::from(present_ms) / 1000.0);
            }
            let gpu_ms = pipeline
                .last_gpu_timings()
                .map(|(m, i, u)| m + i + u)
                .unwrap_or(0.0);
            let out_dt_ms = profiler
                .record_present_timestamp(presented_at, cap_ms, gpu_ms, present_ms)
                .map_or(0.0, |d| d * 1_000.0);
crates/flowscale-core\src\lib.rs:2237:    let mut resources = None;
crates/flowscale-core\src\lib.rs:2245:    let mut budget_rebuild = false;
crates/flowscale-core\src\lib.rs:2325:        if std::mem::take(&mut budget_rebuild) {
crates/flowscale-core\src\lib.rs:2727:                resources = Some((pipeline, interpolation));
crates/flowscale-core\src\lib.rs:2761:                resources.as_ref().unwrap().0.dispatch_sdr_to_scrgb(&ctx, 
&input, &linear_uav, size.0, size.1, sdr_white_scale).map_err(|e| e.to_string())?;
crates/flowscale-core\src\lib.rs:2861:                    budget_rebuild = budget_flow_pct(flow_scale_pct, level) != 
budget_flow_pct(flow_scale_pct, prev_level);
crates/flowscale-core\src\lib.rs:3304:            let mut resources=Some((50,FrameGenerationType::Lsfg3));

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'HashMap|BTreeMap|std::collections|let mut 
flow_scale_pct' crates/flowscale-core/src/lib.rs
Get-Content crates/flowscale-core/src/lib.rs -TotalCount 66" in D:\flowscale
 succeeded in 402ms:
2184:    let mut flow_scale_pct = resolve_flow_pct(&profile, &config);
4131:        use std::collections::VecDeque;
//! Clean-room `flowscale-core` engine runtime and C ABI (`cdylib` + `rlib`).

#![allow(clippy::too_many_arguments)]

use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

mod cpu_vulkan;

use flowscale_abi::{
    CaptureApi, ErrorCode, FrameGenerationType, Lsfg3Mode, ScalingMode, ScalingProfile,
    StatusCallback, StatusCode, StatusEvent, SyncMode,
};
use flowscale_capture::{
    CaptureBackend, CaptureError, CaptureRegion, CapturedFrame, DxgiDuplicationCapture,
    FrameRingQueue, GdiCapture, WgcCapture,
};
use flowscale_config::pacer::{present_deadline, FrametimeProfiler, OutputTimeline, ScheduledOutput};
use flowscale_config::{
    EngineConfig, FgBudgetGuard, FrametimeTracker, GameProfile, HybridPacer, InterpolationMode,
    InterpolationScheduler, QueueDrainingController,
};
use flowscale_gpu::{
    compute_dst_rect, search_radius_for_fg_size, LOW_END_SEARCH_RADIUS, ComputePipeline, D3d11Context, FpsOverlay,
    FrameLatencyWait, GpuError, GpuTimingSample, OverlaySwapChain, PresentOutcome,
};
use flowscale_overlay::{
    enumerate_adapters, enumerate_displays, extract_cursor_rgba, get_adapter_names_joined,
    get_display_names_joined, get_dwm_refresh_rate, get_foreground_window,
    get_refresh_rate_for_rect, get_window_title_and_exe, is_windows_build_at_least,
    resize_window_for_scale, set_cursor_clip, AdapterInfo, CursorSnapshot, CursorSpeedGuard,
    DisplayInfo, OverlayWindow, WindowWatcher,
};
use serde::{Deserialize, Serialize};
use windows::core::{w, Interface, BSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D11::{ID3D11ShaderResourceView, ID3D11Texture2D, ID3D11UnorderedAccessView};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT};
use windows::Win32::Graphics::Dxgi::IDXGIOutput1;
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
    REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, GetCurrentProcess,
    GetCurrentThread, OpenProcessToken, SetThreadPriority, THREAD_PRIORITY,
    THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
};
use windows::Win32::UI::HiDpi::{
    SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetClientRect, GetCursorInfo, GetClipCursor, GetSystemMetrics, PeekMessageW, SetWindowPos,
    TranslateMessage, CURSORINFO, CURSOR_SHOWING, MSG, PM_REMOVE, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE,
    SWP_NOZORDER,
};

/// Live snapshot of engine status, target window state, dimensions, and FPS counters.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
from difflib import unified_diff
path = 'crates/flowscale-core/src/lib.rs'
data = Path(path).read_bytes()
assert data.count(b'\\n') == data.count(b'\\r\\n')
old = data.decode().replace('\\r\\n', '\\n')
s = old
def replace(a,b):
    global s
    assert s.count(a) == 1, a
    s = s.replace(a,b)
replace('    let mut budget_rebuild = false;\\n','')
a = s.index('        if std::mem::take(&mut budget_rebuild)')
b = s.index('        display_changed |=',a)
s = s[:a] + s[b:]
a = s.index('                let pipeline =\\n',s.index('if size "'!= input_size || resources.is_none()'"'))
b = s.index('                let interpolation =',a)
s = s[:a] + s[b:]
replace('resources = Some((pipeline, interpolation));','resources = Some((Vec::new(), interpolation));')
replace('            let prev_captured_at = tracker.last_timestamp_sec();','''            // Slot zero is active, 
including on held-frame redraws. Motion is rebuilt per frame pair.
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
            let prev_captured_at = tracker.last_timestamp_sec();''')
replace('resources.as_ref().unwrap().0.dispatch_sdr_to_scrgb','pipelines[0].1.dispatch_sdr_to_scrgb')
replace('let Some((pipeline, interpolation)) = resources.as_ref() else { continue; };','let Some((pipelines, 
interpolation)) = resources.as_ref() else { continue; };\\n        let pipeline = &pipelines[0].1;')
replace('                    budget_rebuild = budget_flow_pct(flow_scale_pct, level) "'!= 
budget_flow_pct(flow_scale_pct, prev_level);'"\\n','')
patch = ''.join(unified_diff(old.splitlines(True),s.splitlines(True),'a/'+path,'b/'+path))
out = Path('flowscale-hub/patches/iter4-budget-swap.diff')
out.write_bytes(patch.replace('\\n','\\r\\n').encode())
'@ | python -
if ("'$LASTEXITCODE -eq 0) { git apply --check --verbose flowscale-hub/patches/iter4-budget-swap.diff }' in 
D:\flowscale
 succeeded in 518ms:
Checking patch crates/flowscale-core/src/lib.rs...

codex
[iter4-budget-swap.diff](D:/flowscale/flowscale-hub/patches/iter4-budget-swap.diff) passed `git apply --check` against 
the current CRLF source. The patch was left unapplied.

Each distinct flow percentage is built on first use and reused until resize or resource invalidation. Budget swaps 
preserve `previous`, tracker, and timeline. Motion is recomputed for each frame pair before interpolation.

At 1080p, visiting both 50% and 25% adds about 3.1 MiB of texture storage beyond the 100% pipeline, plus shader, 
query, and driver overhead. A first visit can still hitch. Cargo, Clippy, and live frame timing were not run.
tokens used
35,601
[iter4-budget-swap.diff](D:/flowscale/flowscale-hub/patches/iter4-budget-swap.diff) passed `git apply --check` against the current CRLF source. The patch was left unapplied.

Each distinct flow percentage is built on first use and reused until resize or resource invalidation. Budget swaps preserve `previous`, tracker, and timeline. Motion is recomputed for each frame pair before interpolation.

At 1080p, visiting both 50% and 25% adds about 3.1 MiB of texture storage beyond the 100% pipeline, plus shader, query, and driver overhead. A first visit can still hitch. Cargo, Clippy, and live frame timing were not run.

