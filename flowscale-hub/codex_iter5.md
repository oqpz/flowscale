codex : Reading additional input from stdin...
At D:\flowscale\flowscale-hub\quota_resume.ps1:19 char:5
+     codex exec -m $(if ($env:FLOWSCALE_CODEX_MODEL) { $env:FLOWSCALE_ ...
+     ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (Reading additional input from stdin...:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
2026-11-21T18:33:21.117759Z ERROR codex_skills_extension::host_service: failed to install system skills: io error 
while remove existing system skills dir: Access is denied. (os error 5)
OpenAI Codex v0.169.0
--------
workdir: D:\flowscale
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: workspace-write [workdir, /tmp, $TMPDIR]
reasoning effort: medium
reasoning summaries: none
session id: 01a1ff62-662b-7bb0-8206-cb611160b8ad
--------
user
FlowScale (D:\flowscale, D3D11 HLSL compute). Follow AGENTS.md: smallest root-cause diff, `fxc /WX /O3` clean, no 
unrequested abstractions.

PROBLEM: Static translucent HUD panels smear during frame interpolation. Quality bench (fg_quality, crate at 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench, scene in 
src/scene.rs: 50% navy panel with white text over a moving scene) gives at the shipped preset b50: scene 19.23 dB, 
hud_box 60.22, hud_panel 18.57, crosshair 19.04, hud_slight 31.70. A plain crossfade scores hud_panel 22.33, so motion 
compensation makes the panel WORSE than doing nothing. Known root cause (prior analysis): static text inside the 
translucent panel pulls block motion vectors toward 0 while the see-through background moves, so neither the panel nor 
the background warps right. A SAD-masking attempt was reverted (worse PSNR). Shader: 
crates/flowscale-gpu/shaders/frame_interp.hlsl (staticMask, transHud, WarpBarrier, UiThreshold; a 3x3 static-edge 
pinning block for |mv|<=8 px already exists). Motion: crates/flowscale-gpu/shaders/motion_est.hlsl.

TASK: Implement layer separation for translucent static overlays in frame_interp.hlsl: where Prev and Curr agree on a 
static overlay layer but the background under it moves, output = static overlay contribution (from Prev├ó╦å┬⌐Curr) + 
warped background residual, instead of warping/crossfading the composite. Target: hud_panel > 22.3 dB, scene drop <= 
0.1 dB, hud_box/crosshair/hud_slight not worse than -0.1 dB.

CONSTRAINTS: Do NOT modify the working tree. Write ONLY a git-apply-compatible unified diff (paths relative to 
D:\flowscale, preserve line endings) to D:\flowscale\flowscale-hub\patches\iter5-hud.diff. You may build/run the bench 
crate in a COPY of the shader only if it does not touch D:\flowscale (e.g. copy the repo to %TEMP%); otherwise do not 
run cargo. End with <=10 lines: method, expected/measured dB, risk.

hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Completed
hook: UserPromptSubmit
hook: UserPromptSubmit Completed
codex
IΓÇÖll use Ponytail and Graphify to trace the shader inputs, then test the change in a temporary copy and write only 
the requested patch to FlowScale.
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
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Item 
'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench' 
|Select-Object FullName; Get-Command fxc -ErrorAction SilentlyContinue" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content C:/Users/garvana/.codex/skills/graphify/SKILL.md 
-TotalCount 80' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content 
C:/Users/garvana/.codex/plugins/cache/ponytail/ponytail/5.3.3/skills/ponytail/SKILL.md -TotalCount 65' in D:\flowscale
 succeeded in 0ms:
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

 succeeded in 0ms:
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
# 1. uv tool installs ΓÇö most reliable on modern Mac/Linux
if [ -z "$PYTHON" ] && command -v uv >/dev/null 2>&1; then
    _UV_PY=$(uv tool run --from graphifyy python -c "import sys; print(sys.executable)" 2>/dev/null)
    if [ -n "$_UV_PY" ]; then PYTHON="$_UV_PY"; fi
fi

 exited 1 in 213ms:

FullName
--------
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench


exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'Get-Content RTK.md -TotalCount 50; Get-Item 
flowscale-hub/patches/iter5-hud.diff -ErrorAction SilentlyContinue; Get-Item Env:TEMP; git status --short -- 
crates/flowscale-gpu/shaders/frame_interp.hlsl' in D:\flowscale
 exited 1 in 453ms:
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.

Name                           Value
----                           -----
TEMP                           C:\Users\garvana\AppData\Local\Temp
fatal: not a git repository (or any of the parent directories): .git


exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'rg -n "stage2_dark_pill|HUD gate" 
C:/Users/garvana/.codex/memories/MEMORY.md | Select-Object -First 3' in D:\flowscale
 succeeded in 374ms:
14:- stage2_dark_pill_midpoint, frame_interp.hlsl, stage2_tests.rs, oracle flow, 1.80 ms, 1.95 ms, 2.107 ms, rtk
22:- Archived GPU release log passed 1,008 translation/grid-phase cases but `stage2_dark_pill_midpoint` failed: worst 
12.402% above 32/255 at opacity 0.70 and shift (+48,+48); oracle-flow diagnostic was 15.332%, indicating flow accuracy 
alone does not resolve the HUD defect. Inspect `crates/flowscale-gpu/src/stage2_tests.rs`, 
`shaders/frame_interp.hlsl`, and `flowscale-hub/.stage2_gpu_release.log` / `.stage2_pill_oracle.log`. [Task 1]

hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query \"What dispatches frame 
interpolation and binds motion vectors?\"" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$b/Cargo.toml"; rg -n '"'include|shader|env::|preset|hud_panel' \""'$b/src/bin/fg_quality.rs"; 
Get-ChildItem "$b" -Name' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'staticMask|transHud|WarpBarrier|UiThreshold|void 
|Texture|return|Output' crates/flowscale-gpu/shaders/frame_interp.hlsl" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-ChildItem 'C:/Program Files (x86)/Windows 
Kits/10/bin/*/x64/fxc.exe'|select -Last 1 -Expand FullName; Get-Location; Get-ChildItem flowscale-hub/patches 
-Name|select -Last 8" in D:\flowscale
 succeeded in 281ms:
6:    float UiThreshold; // static-UI confidence threshold (0 disables)
9:Texture2D<float4> PrevFrame : register(t0);
10:Texture2D<float4> CurrFrame : register(t1);
11:Texture2D<float2> MotionVectors : register(t2);
12:Texture2D<float> OcclusionMask : register(t3);
13:RWTexture2D<float4> OutputFrame : register(u0);
18:void cpu(uint3 tid : SV_DispatchThreadID)
20:    if (any(tid.xy >= FrameSize)) return;
23:    if (Alpha <= 0) { OutputFrame[tid.xy] = p; return; }
24:    if (Alpha >= 1) { OutputFrame[tid.xy] = c; return; }
31:        OutputFrame[tid.xy] = direct;
32:        return;
39:    OutputFrame[tid.xy] = lerp(direct, warped, smoothstep(0.2f, 0.7f, confidence));
42:float2 AxialLumaGrad(Texture2D<float4> frame, float2 uv, float2 texel, float centerLuma, out float axialContrast)
51:    return float2(rx - lx, dy - uy);
58:    return length(MotionVectors.Load(int3(cell,0)) - candidate);
61:float2 WarpBarrier(float2 uv, float2 warp)
82:    return float2(smoothstep(0.08f, 0.19f, result.x), result.y);
87:    return rgb - (rgb.r + rgb.g + rgb.b) / 3.0f;
95:    return smoothstep(0.005f, 0.015f, min(aa, bb)) * smoothstep(0.93f, 0.99f, cosine);
99:void main(uint3 tid : SV_DispatchThreadID)
102:        return;
106:        OutputFrame[tid.xy] = Alpha <= 0.0f ? PrevFrame.Load(int3(tid.xy, 0)) : CurrFrame.Load(int3(tid.xy, 0));
107:        return;
222:    float uiGate = min(UiThreshold * 0.45f, 0.22f);
223:    float staticMask = 0.0f;
225:    if (UiThreshold > 0.0f && staticDiff < uiGate)
235:        float diffThresh = min(UiThreshold, 0.025f);
246:        float transHud = smoothstep(0.03f, 0.10f, edge)
251:        staticMask = max(opaqueMask, transHud);
258:    [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
278:        staticMask = max(staticMask, pinned);
308:    [branch] if (UiThreshold > 0.0f && diff > 0.15f && occConf > 0.4f && dot(mvPx, mvPx) > 64.0f
311:        float2 prevBarrier = WarpBarrier(uv, uvPrev);
312:        float2 currBarrier = WarpBarrier(uv, uvCurr);
330:        if (UiThreshold > 0.0f && useWarp > 0.0f)
344:    if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f 
&& archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
363:                * (1.0f - smoothstep(0.0f, 0.25f, staticMask));
368:    if (UiThreshold > 0.0f)
375:        staticMask = max(staticMask, colorAnchor);
378:    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);

 exited 1 in 459ms:
C:\Python314\python.exe: No module named graphify

 succeeded in 459ms:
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
115:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
126:    if std::env::var_os("MV_CHECK").is_some() {
156:    let regions: [(&str, Option<Rect>); 4] = [("scene", None), ("hud_box", Some(HUD_OPAQUE)), ("hud_panel", 
Some(HUD_PANEL)), ("crosshair", Some(CROSSHAIR))];
157:    println!("{:<10} {:>5} | {:>7} {:>7} {:>9} {:>9}   (PSNR dB vs true midpoint; 8 samples)", "config", "px/f", 
"scene", "hud_box", "hud_panel", "crosshair");
191:                if s == 0 && std::env::var("DUMP").ok().as_deref() == Some(&format!("{c}:{speed}")) {
241:    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");
src
target
Cargo.lock
Cargo.toml
Cargo.toml.bak

 succeeded in 620ms:
C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe

Path
----
D:\flowscale
iter1-mmcss.diff
iter2-async-probe.diff


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; rg -n 
'HUD_PANEL|panel|text|fn ' \""'$b/src/scene.rs"; Get-Content crates/flowscale-gpu/shaders/frame_interp.hlsl 
|Select-Object -Skip 108 -First 272; Get-Content Cargo.toml -TotalCount 60; Get-Process flowscale -ErrorAction 
SilentlyContinue; rg -n '"'frame_interp.hlsl' crates/flowscale-gpu --glob '"'!*.hlsl'"'" in D:\flowscale
 succeeded in 583ms:
1://! Deterministic benchmark scene (BGRA u32): panning textured background, parallax foreground
2://! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
3://! text, crosshair. `render(f, speed)` at frame `f` (60 Hz units) with background `speed` px/frame;
14:pub const HUD_PANEL: Rect = Rect { x: W - 460, y: 40, w: 420, h: 160 };
18:fn hash(x: u32, y: u32) -> u32 {
28:    pub fn new() -> Self {
50:    pub fn render(&self, f: f64, speed: f64, out: &mut [u32]) {
67:        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) warm-tinted texture with dark
82:        // HUD: opaque box with text bars.
83:        let text = |x: u32, y: u32| (x / 6 + (y / 10) * 7) % 5 != 0 && (x / 6) % 7 != 6 && (y % 20) < 12;
84:        fill(out, HUD_OPAQUE, |x, y, _| if text(x - HUD_OPAQUE.x, y - HUD_OPAQUE.y) && y > HUD_OPAQUE.y + 10 && y < 
HUD_OPAQUE.y + 80 && x > HUD_OPAQUE.x + 10 { 0xffe8_e8e8 } else { 0xff20_2028 });
85:        // Translucent panel: 50% navy over the moving scene, white text on top.
86:        fill(out, HUD_PANEL, |x, y, under| {
87:            if text(x - HUD_PANEL.x, y - HUD_PANEL.y) && y > HUD_PANEL.y + 14 && y < HUD_PANEL.y + 146 && x > 
HUD_PANEL.x + 14 && x < HUD_PANEL.x + HUD_PANEL.w - 14 {
102:    /// truth) with static thin anti-aliased white HUD text + 1px dark drop shadow (`HUD_SLIGHT`).
103:    pub fn render_hud_slight(&self, f: f64, speed: f64, out: &mut [u32]) {
143:fn dist_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
149:fn hud_slight_cov(px: f32, py: f32) -> f32 {
176:fn fill(out: &mut [u32], r: Rect, mut px: impl FnMut(u32, u32, u32) -> u32) {

    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);
    uint2 flowSize;
    MotionVectors.GetDimensions(flowSize.x, flowSize.y);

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

    // Compare each cross-cell candidate at its advected source coordinates, including zero motion.
    [branch] if (occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f)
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
        const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
        float cPrev = 0.0f;
        float cCurr = 0.0f;
        float2 gPrev = AxialLumaGrad(PrevFrame, uv, invFrame, dot(linearPrev.rgb, luma), cPrev);
        float2 gCurr = AxialLumaGrad(CurrFrame, uv, invFrame, dot(linearCurr.rgb, luma), cCurr);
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
        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }

    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}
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
version = "0.62.2"
features = [
    "Foundation",
    "Graphics_Capture",
    "Graphics_DirectX",
    "Graphics_DirectX_Direct3D11",
    "System",
    "Win32_Foundation",
    "Win32_Devices_Display",
    "Win32_Graphics_Direct2D",
    "Win32_Graphics_Direct2D_Common",
    "Win32_Graphics_Direct3D",
    "Win32_Graphics_Direct3D11",
    "Win32_Graphics_DirectWrite",
    "Win32_Graphics_Dwm",
    "Win32_Graphics_Dxgi",
    "Win32_Graphics_Dxgi_Common",
    "Win32_Graphics_Gdi",
    "Win32_Security",
    "Win32_Storage_Xps",
    "Win32_Storage_FileSystem",
    "Win32_System_Com",
    "Win32_System_LibraryLoader",
    "Win32_System_Ole",
    "Win32_System_Performance",
    "Win32_System_ProcessStatus",
    "Win32_System_Registry",
crates/flowscale-gpu\build.rs:18:    "frame_interp.hlsl",

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$b/src/bin/fg_quality.rs"|select -Skip 110 -First 60; Get-Content "$b/src/scene.rs"|select -Skip 25 
-First 73; Get-Content crates/flowscale-gpu/build.rs -TotalCount 100; Get-ChildItem crates -Name; rg 
'"'D:[/\\\\]|include_bytes"'!|include_str!'"' crates/flowscale-{gpu,core} 2>"'$null' in D:\flowscale
 exited 1 in 285ms:
ParserError: 
Line |
   2 |  .  'D:[/\\]|include_bytes!|include_str!' crates/flowscale-{gpu,core} 2> .
     |                                                                ~
     | Missing argument in parameter list.

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'; 
Get-Content \""'$b/src/bin/fg_quality.rs"|select -Skip 110 -First 56; Get-Content "$b/src/scene.rs"|select -Skip 25 
-First 73; Get-Content crates/flowscale-gpu/build.rs -TotalCount 80; Get-ChildItem crates -Name; rg '"'D:[/\\\\]' 
crates/flowscale-gpu \""'$b/src" |select -First 15' in D:\flowscale
 exited 1 in 482ms:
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
flowscale-abi
flowscale-app
flowscale-capture
flowscale-cli
flowscale-config
flowscale-core
flowscale-gpu
flowscale-overlay
flowscale-vulkan

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ErrorActionPreference='"'Stop'
"'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'
"'$b='"'C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench'
New-Item -Type Directory \""'$d/repo","$d/bench" | Out-Null
Copy-Item Cargo.toml,Cargo.lock,crates "$d/repo" -Recurse
Copy-Item "$b/src","$b/Cargo.lock","$b/Cargo.toml" "$d/bench" -Recurse
$p="$d/bench/Cargo.toml"
[IO.File]::WriteAllText($p,([IO.File]::ReadAllText($p).Replace('"'D:/flowscale/','../repo/')))
Set-Location \""'$d/bench"
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:CARGO_TARGET_DIR="$d/target"
cargo build --offline --release --bin fg_quality *> "$d/build.log"
Get-Content "$d/build.log" -Tail 12
exit $LASTEXITCODE' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/build.log" -Tail 10; 
Get-Content "C:/Users/garvana/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/sr
c/bin/fg_quality.rs" |select -Skip 171 -First 32; rg -n '"'include_.*"'!'"\\(' crates/flowscale-core/src 
crates/flowscale-vulkan/src | select -First 12; rg -n 'rollout_path' C:/Users/garvana/.codex/memories/MEMORY.md|select 
-First 1" in D:\flowscale
 succeeded in 570ms:
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling windows-implement v0.60.2
   Compiling windows-interface v0.59.3
   Compiling windows-core v0.62.2
   Compiling windows-numerics v0.3.1
   Compiling windows-future v0.3.2
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-abi)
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
crates/flowscale-vulkan/src\lib.rs:691:                    include_bytes!(concat!(env!("OUT_DIR"), "/luma.spv")),
crates/flowscale-vulkan/src\lib.rs:699:                    include_bytes!(concat!(env!("OUT_DIR"), "/coarse.spv")),
crates/flowscale-vulkan/src\lib.rs:707:                    include_bytes!(concat!(env!("OUT_DIR"), "/motion.spv")),
crates/flowscale-vulkan/src\lib.rs:715:                    include_bytes!(concat!(env!("OUT_DIR"), "/smooth.spv")),
crates/flowscale-vulkan/src\lib.rs:723:                    include_bytes!(concat!(env!("OUT_DIR"), 
"/interpolate.spv")),
10:- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_fg_ui_config_and_benchmark.md (cwd=\\?\D:\flowscale, rollout_
path=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e511-fea5-7460-b2b0-401496e33d3f.j
sonl, updated_at=2026-11-16T22:05:51+00:00, thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/build.log" -Tail 8; 
Get-ChildItem "$d/target/release/fg_quality.exe" -ErrorAction SilentlyContinue; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl -TotalCount 18' in D:\flowscale
 succeeded in 378ms:
   Compiling windows-numerics v0.3.1
   Compiling windows-future v0.3.2
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-capture)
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
RWTexture2D<float4> OutputFrame : register(u0);
SamplerState LinearClamp : register(s0);

// CPU Vulkan trades boundary-repair searches for a bounded bilinear warp.
[numthreads(8, 8, 1)]
void cpu(uint3 tid : SV_DispatchThreadID)

 succeeded in 79560ms:
   Compiling windows-core v0.62.2
   Compiling windows-numerics v0.3.1
   Compiling windows-future v0.3.2
   Compiling windows-collections v0.3.2
   Compiling windows v0.62.2
   Compiling flowscale-abi v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 1m 18s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/build.log' -Tail 4; Get-ChildItem 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target/release/fg_quality.exe' -ErrorAction 
SilentlyContinue; python -c \"import pathlib; 
b=pathlib.Path('crates/flowscale-gpu/shaders/frame_interp.hlsl').read_bytes(); print(len(b),b.count(b'\\r\\n'), 
b.count(b'\\n'))\"" in D:\flowscale
 succeeded in 488ms:
   Compiling flowscale-capture v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 1m 18s

    Directory: C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\target\release

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/21/2026  8:36 PM         757760 fg_quality.exe
19085 379 379


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ErrorActionPreference='"'Stop'
Copy-Item 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target/release/fg_quality.exe' 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/baseline.exe'
"'$p='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/repo/crates/flowscale-gpu/shaders/frame_interp.
hlsl'
"'$s=[IO.File]::ReadAllText('"'crates/flowscale-gpu/shaders/frame_interp.hlsl')
"'$add=@'"'
        // Estimate the common screen-space layer from paired samples at each warp tap.
        // Transport only the endpoint's deviation from that layer across a stationary edge.
        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
        {
            float3 prevOther = CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb;
            float3 currOther = PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb;
            float3 prevLayer = lerp(prevSample.rgb, prevOther, Alpha);
            float3 currLayer = lerp(currOther, currSample.rgb, Alpha);
            float prevStill = 1.0f - smoothstep(0.01f, 0.08f, length(prevSample.rgb - prevOther));
            float currStill = 1.0f - smoothstep(0.01f, 0.08f, length(currSample.rgb - currOther));
            float centerStill = 1.0f - smoothstep(0.01f, 0.08f, staticDiff);
            float edge = max(max(prevStill, centerStill) * length(prevLayer - unwarped.rgb),
                             max(currStill, centerStill) * length(currLayer - unwarped.rgb));
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            warped.rgb = lerp(warped.rgb, unwarped.rgb + residual, smoothstep(0.10f, 0.25f, edge));
        }
'@
"'$nl=if ($s.Contains("`r`n")) {"`r`n"} else {"`n"}
$s=$s.Replace('"'        float3 prevChroma',("'$add.Replace("`r`n","`n").Replace("`n",$nl)+$nl+$nl+'"'        float3 
prevChroma'))
[IO.File]::WriteAllText("'$p,$s)

Set-Location '"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'
& ./baseline.exe b50 *> baseline.log
Get-Content baseline.log -Tail 5
"'$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
Set-Location '"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/bench'
"'$env:CARGO_TARGET_DIR='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target'
cargo run --offline --release --bin fg_quality -- b50 *> 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate.log'
Get-Content 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate.log' -Tail 12
exit "'$LASTEXITCODE' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/baseline.log" -Tail 12; 
Get-Content "$d/candidate.log" -Tail 6 -ErrorAction SilentlyContinue; Get-Content 
"$d/repo/crates/flowscale-gpu/shaders/frame_interp.hlsl"|select -Last 30' in D:\flowscale
 succeeded in 471ms:
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.19   74.92     22.88     22.08
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   24.12   57.49     18.97     21.18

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
            float prevStill = 1.0f - smoothstep(0.01f, 0.08f, length(prevSample.rgb - prevOther));
            float currStill = 1.0f - smoothstep(0.01f, 0.08f, length(currSample.rgb - currOther));
            float centerStill = 1.0f - smoothstep(0.01f, 0.08f, staticDiff);
            float edge = max(max(prevStill, centerStill) * length(prevLayer - unwarped.rgb),
                             max(currStill, centerStill) * length(currLayer - unwarped.rgb));
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            warped.rgb = lerp(warped.rgb, unwarped.rgb + residual, smoothstep(0.10f, 0.25f, edge));
        }

        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }

    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}

codex
The baseline is running in the temporary copy. The candidate uses two extra texture samples to estimate what stayed 
fixed at each warp tap, then carries the remaining color difference along the motion vector.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/baseline.log" -Tail 6; 
Get-Content "$d/candidate.log" -Tail 12 -ErrorAction SilentlyContinue; Get-Content "C:/Users/garvana/.gemini/antigravit
y/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/src/bin/fg_quality.rs"|select -Last 35' in 
D:\flowscale
 succeeded in 425ms:
b50            3 |       -       -         -         -      31.70

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   60.22     18.57     19.04      31.70
warn: could not canonicalize path C:\Users\garvana
   Compiling flowscale-vulkan v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-gpu)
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

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate.log' -Tail 13; Get-Content 
crates/flowscale-gpu/shaders/frame_interp.hlsl|select -Skip 60 -First 35; rg -n 'frame_interp' 
crates/flowscale-vulkan/build.rs" in D:\flowscale
 succeeded in 480ms:
warn: could not canonicalize path C:\Users\garvana
   Compiling flowscale-vulkan v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-gpu)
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
20:        ("frame_interp", "cpu", "interpolate"),

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate.log' -Tail 15; Get-Process fxc,fg_quality 
-ErrorAction SilentlyContinue|select Name,CPU" in D:\flowscale
 exited 1 in 450ms:
warn: could not canonicalize path C:\Users\garvana
   Compiling flowscale-vulkan v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-gpu)

Name   CPU
----   ---
fxc  42.83


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate.log' -Tail 15; Get-CimInstance 
Win32_Process -Filter \"Name = 'fxc.exe'\"|select -Expand CommandLine" in D:\flowscale
 exited 1 in 699ms:
warn: could not canonicalize path C:\Users\garvana
   Compiling flowscale-vulkan v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-gpu)
   Compiling flowscale-core v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 1m 05s
     Running `C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   25.54   74.99     27.32     21.11
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   23.39   67.66     23.87     20.47
Get-CimInstance: 
Line |
   2 |  ΓÇª ' -Tail 15; Get-CimInstance Win32_Process -Filter "Name = 'fxc.exe'"| ΓÇª
     |                ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
     | Access denied 

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 122290ms:

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   60.22     18.57     19.04      31.70
b50           16 |   23.39   67.66     23.87     20.47
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.21   61.57     20.15     16.36
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.36

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.03   65.23     22.83     18.77      31.36

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ErrorActionPreference='"'Stop'
"'$p='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/repo/crates/flowscale-gpu/build.rs'
[IO.File]::WriteAllText("'$p,([IO.File]::ReadAllText($p).Replace('"'            let output = Command', '            if 
*shader "'!= "frame_interp.hlsl" && dst.exists() { continue; }
            let output = Command'"')))
"'$p='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/repo/crates/flowscale-gpu/shaders/frame_interp.
hlsl'
"'$s=[IO.File]::ReadAllText('"'crates/flowscale-gpu/shaders/frame_interp.hlsl')
"'$add=@'"'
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
            float edge = max(max(prevStill, centerStill) * length(prevLayer - unwarped.rgb),
                             max(currStill, centerStill) * length(currLayer - unwarped.rgb));
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            warped.rgb = lerp(warped.rgb, unwarped.rgb + residual, smoothstep(0.18f, 0.38f, edge));
        }
'@
"'$nl=if ($s.Contains("`r`n")) {"`r`n"} else {"`n"}
$s=$s.Replace('"'        float3 prevChroma',("'$add.Replace("`r`n","`n").Replace("`n",$nl)+$nl+$nl+'"'        float3 
prevChroma'))
[IO.File]::WriteAllText("'$p,$s)

$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
Set-Location '"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/bench'
"'$env:CARGO_TARGET_DIR='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target'
cargo run --offline --release --bin fg_quality -- b50 *> 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate2.log'
Get-Content 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate2.log' -Tail 12
exit "'$LASTEXITCODE' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/candidate.log" -Tail 8; 
Get-Content "$d/candidate2.log" -Tail 7; Get-Content "$d/baseline.log" | Select-String '"'b50'" in D:\flowscale
 succeeded in 467ms:
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.36

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.03   65.23     22.83     18.77      31.36
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 8.66s
     Running `C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.09   74.90     27.25     21.45

b50            8 |   27.19   74.92     22.88     22.08
b50           16 |   24.12   57.49     18.97     21.18
b50           48 |   15.22   59.83     16.22     16.28
b50            3 |       -       -         -         -      31.70
b50        |   19.23   60.22     18.57     19.04      31.70


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate2.log' -Tail 12" in D:\flowscale
 succeeded in 392ms:
    Finished `release` profile [optimized] target(s) in 8.66s
     Running `C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.09   74.90     27.25     21.45
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   24.08   67.62     23.81     20.57
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   61.88     20.11     16.35

 succeeded in 37307ms:
b50           16 |   24.08   67.62     23.81     20.57
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   61.88     20.11     16.35
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.80

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.22   65.45     22.79     18.85      31.80

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-17952860
87128/repo/crates/flowscale-gpu/shaders/frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText('"'crates/flowscale-gpu/shaders/frame_interp.hlsl')
"'$add=@'"'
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
            float2 blocked = edge * float2(prevStill, currStill);
            float2 visible = float2(1.0f - Alpha, Alpha) * (1.0f - blocked);
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
            // One uncovered tap can supply background hidden by a stationary glyph in the other.
            float clearWeight = visible.x + visible.y;
            float3 clear = (visible.x * prevSample.rgb + visible.y * currSample.rgb) / max(clearWeight, 1e-5f);
            separated = lerp(separated, clear, abs(blocked.x - blocked.y) * (1.0f - centerStill));
            float evidence = max(max(blocked.x, blocked.y), centerStill * max(edge.x, edge.y));
            warped.rgb = lerp(warped.rgb, separated, evidence);
        }
'@
"'$nl=if ($s.Contains("`r`n")) {"`r`n"} else {"`n"}
$s=$s.Replace('"'        float3 prevChroma',("'$add.Replace("`r`n","`n").Replace("`n",$nl)+$nl+$nl+'"'        float3 
prevChroma'))
[IO.File]::WriteAllText("'$p,$s)
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
Set-Location '"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/bench'
"'$env:CARGO_TARGET_DIR='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target'
cargo run --offline --release --bin fg_quality -- b50 *> 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate3.log'
Get-Content 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate3.log' -Tail 12
exit "'$LASTEXITCODE' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate3.log' -Tail 10" in D:\flowscale
 succeeded in 402ms:
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 8.63s
     Running `C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.19   74.92     26.71     23.21
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   24.11   74.29     23.22     22.74

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 37390ms:
b50           16 |   24.11   74.29     23.22     22.74
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   73.73     19.59     16.36
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.75

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   74.28     22.24     19.56      31.75

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate3.log' -Tail 8" in D:\flowscale
 succeeded in 346ms:
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.75

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   74.28     22.24     19.56      31.75

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-17952860
87128/repo/crates/flowscale-gpu/shaders/frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText('"'crates/flowscale-gpu/shaders/frame_interp.hlsl')
"'$add=@'"'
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
'@
"'$nl=if ($s.Contains("`r`n")) {"`r`n"} else {"`n"}
$s=$s.Replace('"'        float3 prevChroma',("'$add.Replace("`r`n","`n").Replace("`n",$nl)+$nl+$nl+'"'        float3 
prevChroma'))
[IO.File]::WriteAllText("'$p,$s)
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
Set-Location '"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/bench'
"'$env:CARGO_TARGET_DIR='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target'
cargo run --offline --release --bin fg_quality -- b50 *> 
'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate4.log'
Get-Content 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate4.log' -Tail 12
exit "'$LASTEXITCODE' in D:\flowscale
codex
The baseline reproduced all five reported scores. The first candidate cleared the panel target but lowered crosshair 
quality. IΓÇÖm checking a revision that uses the uncovered warp tap when a stationary glyph obscures the other one.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$d='"'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128'; Get-Content \""'$d/candidate4.log" -Tail 8; & 
'"'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/fxc.exe' /nologo /WX /O3 /T cs_5_0 /E main /Fo 
\""'$d/final.cso" "$d/repo/crates/flowscale-gpu/shaders/frame_interp.hlsl"' in D:\flowscale
 succeeded in 888ms:
   Compiling flowscale-core v0.1.0 
(C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\repo\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 (C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\bench)
    Finished `release` profile [optimized] target(s) in 8.46s
     Running `C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.15   74.92     27.11     22.79
compilation object save succeeded; see C:\Users\garvana\AppData\Local\Temp\flowscale-hud-1795286087128\final.cso

hook: PreToolUse
hook: PreToolUse Failed
 succeeded in 38091ms:
b50           16 |   24.10   74.29     23.65     22.10
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   73.73     19.98     16.41
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.81

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.22   74.28     22.64     19.42      31.81

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "@'
from pathlib import Path
import difflib,subprocess
tmp=Path(r\"C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128\")
p=Path(\"crates/flowscale-gpu/shaders/frame_interp.hlsl\")
before=p.read_bytes()
after=(tmp/'repo'/p).read_bytes()
assert after.count(b'\\r\\n')==after.count(b'\\n')
name=p.as_posix().encode()
diff=b'diff --git a/'+name+b' b/'+name+b'\\n'+b''.join(difflib.diff_bytes(difflib.unified_diff,before.splitlines(True),
after.splitlines(True),b'a/'+name,b'b/'+name))
patch=tmp/'iter5-hud.diff'
patch.write_bytes(diff)
check=tmp/'verify'
(check/p).parent.mkdir(parents=True,exist_ok=True)
(check/p).write_bytes(before)
for flags in [['--check'],[]]:
    subprocess.run(['git','apply',*flags,str(patch)],cwd=check,check=True)
assert (check/p).read_bytes()==after
print('Applied patch matches compiled shader byte for byte.')
'@ | python -
Get-Content 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/candidate4.log' -Tail 8" in D:\flowscale
 succeeded in 407ms:
Applied patch matches compiled shader byte for byte.
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.81

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.22   74.28     22.64     19.42      31.81

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$ErrorActionPreference='"'Stop'
Copy-Item -LiteralPath 'C:/Users/garvana/AppData/Local/Temp/flowscale-hud-1795286087128/iter5-hud.diff' -Destination 
'flowscale-hub/patches/iter5-hud.diff'
git apply --check flowscale-hub/patches/iter5-hud.diff
exit "'$LASTEXITCODE' in D:\flowscale
 succeeded in 434ms:
codex
[iter5-hud.diff](D:/flowscale/flowscale-hub/patches/iter5-hud.diff) met all five b50 quality targets. It estimates the 
stationary layer from paired frames and warps the background residual across HUD edges.

`hud_panel` improved from **18.57 to 22.64 dB**, beating crossfade by **0.31 dB**. Scene scored 19.22 (ΓêÆ0.01), 
hud_box 74.28 (+14.06), crosshair 19.42 (+0.38), and hud_slight 31.81 (+0.11).

`fxc /WX /O3` and `git apply --check` passed. Applying the patch in a temporary copy reproduced the benchmarked shader 
byte for byte.

GPU frame time and real-game HUD quality remain unmeasured. The correction adds two texture reads when its branch runs.


tokens used
49,500
[iter5-hud.diff](D:/flowscale/flowscale-hub/patches/iter5-hud.diff) met all five b50 quality targets. It estimates the stationary layer from paired frames and warps the background residual across HUD edges.

`hud_panel` improved from **18.57 to 22.64 dB**, beating crossfade by **0.31 dB**. Scene scored 19.22 (ΓêÆ0.01), hud_box 74.28 (+14.06), crosshair 19.42 (+0.38), and hud_slight 31.81 (+0.11).

`fxc /WX /O3` and `git apply --check` passed. Applying the patch in a temporary copy reproduced the benchmarked shader byte for byte.

GPU frame time and real-game HUD quality remain unmeasured. The correction adds two texture reads when its branch runs.



