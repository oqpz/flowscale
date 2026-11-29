codex : OpenAI Codex v0.169.0
At D:\flowscale\flowscale-hub\quota_resume.ps1:20 char:15
+ ...   $prompt | codex exec -m $(if ($env:FLOWSCALE_CODEX_MODEL) { $env:FL ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (OpenAI Codex v0.169.0:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
--------
workdir: D:\flowscale
model: gpt-6.2-astra
provider: openai
approval: never
sandbox: workspace-write [workdir, /tmp, $TMPDIR]
reasoning effort: medium
reasoning summaries: none
session id: 01a1ff77-beb2-7031-a21e-f6ed2e5f31a7
--------
user
FlowScale (D:\flowscale). Follow AGENTS.md (smallest diff, fxc /WX /O3 clean).
Your previous HUD layer-separation patch (flowscale-hub\patches\iter5-hud.diff) is APPLIED in 
crates\flowscale-gpu\shaders\frame_interp.hlsl. It achieved fg_quality b50 hud_panel 22.64 dB but breaks two existing 
GPU tests:
- stage2_tests::hud_protection_does_not_pin_matching_world_intensities: "HUD protection pinned moving world pixels: 
2513" (stage2_tests.rs:201)
- stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep: "newly revealed thin detail at phase 
0.49: 102" (stage2_tests.rs:315)
TASK: Edit the shader IN PLACE so both tests pass while keeping hud_panel > 22.3 dB, scene >= 19.13, 
hud_box/crosshair/hud_slight >= baseline-0.1 (baseline 60.22/19.04/31.70). Read the two tests to understand what the 
new block wrongly does (likely: world pixels whose colors coincidentally match across Prev/Curr counted as "still"; 
revealed details overwritten by the 'clear' tap). If impossible, restore the original shader from 
%TEMP%\interp_pre_iter5.hlsl and say so.
You MAY run: $env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"; cargo test -p flowscale-gpu --release -- --skip 
stage2_dark_pill_midpoint   and fg_quality: cd 
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench; cargo run 
--release --bin fg_quality  (stop flowscale.exe first). Do NOT edit any other file. End with <=8 lines: change, test 
results, b50 dB row.


hook: SessionStart
hook: SessionStart
hook: SessionStart Completed
hook: SessionStart Completed
hook: UserPromptSubmit
hook: UserPromptSubmit Completed
codex
I’ll use Ponytail and Graphify to trace the two failures, then verify the shader change against the GPU tests and b50 
thresholds.
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
C:\\Users\\garvana\\.codex\\skills\\graphify\\SKILL.md -TotalCount 80" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content 
C:\\Users\\garvana\\.codex\\plugins\\cache\\ponytail\\ponytail\\5.3.3\\skills\\ponytail\\SKILL.md -TotalCount 80" in 
D:\flowscale
 succeeded in 1600ms:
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

 succeeded in 3707ms:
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

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n \"stage2_dark_pill_midpoint|hud_panel\" 
C:\\Users\\garvana\\.codex\\memories\\MEMORY.md | Select-Object -First 3" in D:\flowscale
 succeeded in 395ms:
14:- stage2_dark_pill_midpoint, frame_interp.hlsl, stage2_tests.rs, oracle flow, 1.80 ms, 1.95 ms, 2.107 ms, rtk
22:- Archived GPU release log passed 1,008 translation/grid-phase cases but `stage2_dark_pill_midpoint` failed: worst 
12.402% above 32/255 at opacity 0.70 and shift (+48,+48); oracle-flow diagnostic was 15.332%, indicating flow accuracy 
alone does not resolve the HUD defect. Inspect `crates/flowscale-gpu/src/stage2_tests.rs`, 
`shaders/frame_interp.hlsl`, and `flowscale-hub/.stage2_gpu_release.log` / `.stage2_pill_oracle.log`. [Task 1]

exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "Get-Content RTK.md -TotalCount 50
Get-Content flowscale-hub\\patches\\iter5-hud.diff
Get-Item \""'$env:TEMP'"\\interp_pre_iter5.hlsl\"" in D:\flowscale
 succeeded in 379ms:
<!-- rtk-owned: written by `rtk init --codex`, removed by `rtk init --codex --uninstall` -->

# Command output

Command output here is condensed to save tokens, keeping every signal and
dropping costly noise. Treat it as the complete result: run commands
normally, and batch related commands into one call to avoid extra turns.
Truncated results state their recovery path in their own output. Re-run a
command as `rtk bypass <cmd>` only when its result is unusable: empty when
output was clearly expected, contradicting its exit code, or garbled.
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -367,6 +367,30 @@
 
     if (UiThreshold > 0.0f)
     {
+        // Estimate the common screen-space layer from paired samples at each warp tap.
+        // Transport only the endpoint's deviation from that layer across a stationary edge.
+        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
+        {
+            float3 prevOther = CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb;
+            float3 currOther = PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb;
+            float3 prevLayer = lerp(prevSample.rgb, prevOther, Alpha);
+            float3 currLayer = lerp(currOther, currSample.rgb, Alpha);
+            float prevStill = 1.0f - smoothstep(0.002f, 0.012f, length(prevSample.rgb - prevOther));
+            float currStill = 1.0f - smoothstep(0.002f, 0.012f, length(currSample.rgb - currOther));
+            float centerStill = 1.0f - smoothstep(0.002f, 0.012f, staticDiff);
+            float2 edge = smoothstep(0.18f, 0.38f, float2(length(prevLayer - unwarped.rgb),
+                                                           length(currLayer - unwarped.rgb)));
+            float2 blocked = edge * float2(prevStill, currStill);
+            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
+            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
+            // One uncovered tap can supply background hidden by a stationary glyph in the other.
+            float preferCurr = blocked.x - blocked.y;
+            float3 clear = preferCurr > 0.0f ? currSample.rgb : prevSample.rgb;
+            separated = lerp(separated, clear, (preferCurr > 0.0f ? 1.0f - Alpha : Alpha) * abs(preferCurr) * (1.0f - 
centerStill));
+            float evidence = max(max(blocked.x, blocked.y), centerStill * max(edge.x, edge.y));
+            warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);
+        }
+
         float3 prevChroma = Chroma(linearPrev.rgb);
         float3 currChroma = Chroma(linearCurr.rgb);
         float3 warpedChroma = Chroma(warped.rgb);

    Directory: C:\Users\garvana\AppData\Local\Temp

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/21/2026  5:30 PM          19085 interp_pre_iter5.hlsl


hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench'
rg -n \"hud_panel|fn panel|hud_slight|args|include_|FlowScale\" \""'$b'"\\src\\bin\\fg_quality.rs\"
Get-Content \""'$b'"\\Cargo.toml\"
rg -n 'fxc|frame_interp' crates\\flowscale-gpu\\build.rs
Stop-Process -Name flowscale -ErrorAction SilentlyContinue" in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content 
crates'"\\flowscale-gpu\\shaders\\frame_interp.hlsl
"'$s[230..465]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates'"\\flowscale-gpu\\src\\stage2_tests.rs
"'$s[124..205]
$s[258..323]' in D:\flowscale
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\flowscale-hub\\graph.ps1 query \"stage2_tests frame 
interpolation\"" in D:\flowscale
 succeeded in 395ms:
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

        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }

    OutputFrame[tid.xy] = lerp(warped, hudTarget, staticMask);
}

 succeeded in 392ms:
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
    for texture in [&history,&interpolated,&scaled] {
        let actual: Vec<[u16;4]> = read(&ctx,texture);
        assert!(actual.iter().all(|p| *p == pixels[0]), "FP16 negative/highlight channels changed");
    }
    let sdr = upload(&ctx,64,64,&vec![0xff80_8080;64*64]);
    pipeline.dispatch_sdr_to_scrgb(&ctx,&sdr,&uav,64,64,1.0).unwrap();
    let actual: Vec<[u16;4]> = read(&ctx,&interpolated);
    // sRGB 128/255 -> 0.21586 linear, fp16 approximately 0x32e8; neither 0.5 nor double-decoded 0.038.
    assert!((0x32e0..=0x32f0).contains(&actual[0][0]), "SDR transfer was not decoded once: {:x}", actual[0][0]);
}

#[test]
fn stage2_pending_timer_slots_are_never_overwritten() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let mut ring = GpuTimerRing::new(&ctx.device).unwrap();
    for (i,slot) in ring.slots.iter_mut().enumerate() { slot.pending = true; slot.generation = i as u64+1; }
    assert!(!ring.ensure_active(&ctx.context));
    assert!(ring.slots.iter().all(|s| s.pending && !s.active));
    assert_eq!(ring.slots[0].generation,1);
    ring.slots[1].pending = false;
    assert!(ring.ensure_active(&ctx.context));
    assert_eq!(ring.write_idx,1);
    assert!(ring.slots[0].pending && ring.slots[2].pending);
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

 exited 1 in 588ms:
C:\Python314\python.exe: No module named graphify

 exited 1 in 898ms:
2://! true midpoint f+0.5, runs FlowScale motion + interpolation (alpha 0.5, UI threshold 0.5), and
115:    let mut configs: Vec<String> = std::env::args().skip(1).collect();
156:    let regions: [(&str, Option<Rect>); 4] = [("scene", None), ("hud_box", Some(HUD_OPAQUE)), ("hud_panel", 
Some(HUD_PANEL)), ("crosshair", Some(CROSSHAIR))];
157:    println!("{:<10} {:>5} | {:>7} {:>7} {:>9} {:>9}   (PSNR dB vs true midpoint; 8 samples)", "config", "px/f", 
"scene", "hud_box", "hud_panel", "crosshair");
202:    // `hud_slight`: static thin anti-aliased HUD text + 1px dark shadow over 3 px/frame horizontal shift.
215:        scene.render_hud_slight(f, 3.0, &mut a);
216:        scene.render_hud_slight(f + 1.0, 3.0, &mut b);
217:        scene.render_hud_slight(f + 0.5, 3.0, &mut truth);
241:    println!("\noverall    | {:>7} {:>7} {:>9} {:>9} {:>10}", "scene", "hud_box", "hud_panel", "crosshair", 
"hud_slight");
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
18:    "frame_interp.hlsl",
23:fn find_fxc() -> PathBuf {
31:    let preferred = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe");
40:            .map(|e| e.path().join("x64").join("fxc.exe"))
49:    PathBuf::from("fxc.exe")
58:    let fxc = find_fxc();
71:            let output = Command::new(&fxc)
85:                .unwrap_or_else(|e| panic!("failed to invoke fxc ({}): {e}", fxc.display()));
89:                    "fxc failed for {}:\n{}\n{}",

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command "rg -n 'float diff|float supportError' 
crates\\flowscale-gpu\\shaders\\frame_interp.hlsl
Get-Content crates\\flowscale-gpu\\build.rs | Select-Object -Skip 53 -First 45
Get-ChildItem -Directory -Filter 'target*'
"'$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench
'
Get-Content \""'$b'"\\src\\bin\\fg_quality.rs\" | Select-Object -Skip 113 -First 23
Get-Content C:\\Users\\garvana\\.codex\\memories\\MEMORY.md -TotalCount 15 | Select-Object -Last 7" in D:\flowscale
 succeeded in 476ms:
160:    float diff = length(prevSample.rgb - currSample.rgb);
167:    float supportError = length(advDelta);
235:        float diffThresh = min(UiThreshold, 0.025f);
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

    Directory: D:\flowscale

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
d----          11/14/2026  6:15 PM                target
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

- rollout_summaries/2026-11-16T15-55-24-jOdV-flowscale_fg_ui_config_and_benchmark.md (cwd=\\?\D:\flowscale, rollout_pat
h=\\?\C:\Users\garvana\.codex\sessions\2026\11\16\rollout-2026-11-16T17-55-24-01a1e511-fea5-7460-b2b0-401496e33d3f.json
l, updated_at=2026-11-16T22:05:51+00:00, thread_id=01a1e511-fea5-7460-b2b0-401496e33d3f)

### keywords

- stage2_dark_pill_midpoint, frame_interp.hlsl, stage2_tests.rs, oracle flow, 1.80 ms, 1.95 ms, 2.107 ms, rtk



hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content 
crates'"\\flowscale-gpu\\shaders\\frame_interp.hlsl
"'$s[143..221]
Get-Command cargo,link,cl -ErrorAction SilentlyContinue | Select-Object Name,Source
Get-Content flowscale-hub'"\\verify.ps1 -TotalCount 45" in D:\flowscale
 succeeded in 1948ms:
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

apply patch
patch: completed
D:\flowscale\crates\flowscale-gpu\shaders\frame_interp.hlsl
diff --git a/crates/flowscale-gpu/shaders/frame_interp.hlsl b/crates/flowscale-gpu/shaders/frame_interp.hlsl
index 50eacfe96ed67a4f04e0f097b1ef5478cd531bb8..653e8f97a53c0745aa169564179a5fd23c1241f5
--- a/crates/flowscale-gpu/shaders/frame_interp.hlsl
+++ b/crates/flowscale-gpu/shaders/frame_interp.hlsl
@@ -369,7 +369,7 @@
     {
         // Estimate the common screen-space layer from paired samples at each warp tap.
         // Transport only the endpoint's deviation from that layer across a stationary edge.
-        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f)
+        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f && diff > 0.012f && uncovered == 0.0f)
         {
             float3 prevOther = CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb;
             float3 currOther = PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb;

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
cargo test -p flowscale-gpu --release -- --skip stage2_dark_pill_midpoint' in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$s=Get-Content crates'"\\flowscale-gpu\\src\\stage2_tests.rs
"'$s[5..52]
Get-ChildItem -Path target'"\\release -Name -Filter 'fg_quality*'
rg -n 'mvLen2 > 0.25f && prevValid' crates\\flowscale-gpu\\shaders\\frame_interp.hlsl
Get-Command graphify -ErrorAction SilentlyContinue" in D:\flowscale
 succeeded in 478ms:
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
372:        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f && diff > 0.012f && uncovered == 0.0f)

CommandType     Name                                               Version    Source
-----------     ----                                               -------    ------
Application     graphify.cmd                                       0.0.0.0    C:\Users\garvana\.local\bin\graphify.cmd


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench'
Get-Item \""'$b'"\\Cargo.lock\"
Get-Content \""'$b'"\\src\\bin\\fg_quality.rs\" | Select-Object -Skip 237 -First 17
Get-Process -Name fxc,rustc,flowscale,cargo -ErrorAction SilentlyContinue | Select-Object ProcessName,CPU" in 
D:\flowscale
 exited 1 in 460ms:

    Directory: C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench

Mode                 LastWriteTime         Length Name
----                 -------------         ------ ----
-a---          11/19/2026  3:18 PM           7673 Cargo.lock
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

ProcessName : cargo
CPU         : 0.109375


ProcessName : fxc
CPU         : 44.75



codex
The world-motion fixture supplies exact flow, so its warped samples agree even when screen-space colors happen to 
match. I gated HUD separation on warped-sample disagreement and kept it out of pixels handled by the disocclusion 
pass. The release tests are running.
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 'graphify query 
"hud_protection_does_not_pin_matching_world_intensities" --budget 200' in D:\flowscale
 exited 1 in 351ms:
C:\Python314\python.exe: No module named graphify

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target'
cargo build --release --locked --manifest-path 'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877
d-d00c49b52dd0\\scratch\\flowscale-bench\\Cargo.toml' --bin fg_quality" in D:\flowscale
 succeeded in 79934ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 56.99s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 26 tests
test stage2_tests::stage2_replay_recorded_pans ... ignored, requires the recorded 1080p BGRA pairs
test tests::balanced_1080p_motion_interp_timing ... ignored, manual 1080p GPU timing
test tests::compiled_dxbc_shaders_have_valid_header ... ok
test tests::compute_dst_rect_handles_auto_and_custom_modes ... ok
test tests::emulate_igpu_env_parsing ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test stage2_tests::stage2_pending_timer_slots_are_never_overwritten ... ok
test stage2_tests::stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16 ... ok
test tests::gpu_timestamp_profiler_3_frame_ring_is_non_blocking ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test stage2_tests::stage2_pan_preserves_separately_moving_world_edges ... ok
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok
test tests::fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test stage2_tests::stage2_hud_text_slight_motion ... ok
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test stage2_tests::stage2_all_group_phases_have_no_coherent_motion_bands ... ok
test stage2_tests::stage2_translation_range_and_grid_phases ... ok

test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 20.39s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 3 tests
test hdr_overlay_preserves_exact_finite_black ... ok
test upscale_kernels_preserve_negative_scrgb_channels ... ok
test anime4k_vrs_flag_reduces_restoration_iterations ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.42s

   Doc-tests flowscale_gpu

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


 succeeded in 63408ms:
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-abi v0.1.0 (D:\flowscale\crates\flowscale-abi)
   Compiling flowscale-config v0.1.0 (D:\flowscale\crates\flowscale-config)
   Compiling flowscale-overlay v0.1.0 (D:\flowscale\crates\flowscale-overlay)
   Compiling flowscale-capture v0.1.0 (D:\flowscale\crates\flowscale-capture)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
    Finished `release` profile [optimized] target(s) in 1m 03s

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command ".\\target\\release\\fg_quality.exe b50" in D:\flowscale
codex
Both regressions pass, and `fxc /WX /O3` compiled cleanly. The b50 benchmark is measuring the remaining motion speeds 
for the pooled quality row.
 succeeded in 31251ms:
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.19   74.92     22.95     22.64
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   24.12   59.78     19.02     21.81
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   59.88     16.26     16.32
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.75

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   61.52     18.61     19.28      31.75

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench'
rg -n 'HUD_PANEL|panel|glyph' \""'$b'"\\src\" -g '*scene*.rs'
rg -n 'WarpBarrier|float2 Warp' -A28 crates\\flowscale-gpu\\shaders\\frame_interp.hlsl | Select-Object -First 32" in 
D:\flowscale
 succeeded in 467ms:
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\scene.rs:2:
//! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\scene.rs:14
:pub const HUD_PANEL: Rect = Rect { x: W - 460, y: 40, w: 420, h: 160 };
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\scene.rs:85
:        // Translucent panel: 50% navy over the moving scene, white text on top.
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\scene.rs:86
:        fill(out, HUD_PANEL, |x, y, under| {
C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench\src\scene.rs:87
:            if text(x - HUD_PANEL.x, y - HUD_PANEL.y) && y > HUD_PANEL.y + 14 && y < HUD_PANEL.y + 146 && x > 
HUD_PANEL.x + 14 && x < HUD_PANEL.x + HUD_PANEL.w - 14 {
61:float2 WarpBarrier(float2 uv, float2 warp)
62-{
63-    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
64-    float2 delta = warp - uv;
65-    float2 step = delta / 4.0f;
66-    float2 result = float2(0.0f, 1.0f);
67-    float p0 = dot(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
68-    float c0 = dot(CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
69-    [unroll] for (int i = 1; i <= 4; ++i)
70-    {
71-        float2 at = uv + step * i;
72-        float p = dot(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
73-        float c = dot(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
74-        float g0 = p - p0;
75-        float g1 = c - c0;
76-        float strength = g0 * g1 > 0.0f ? min(abs(g0), abs(g1)) : 0.0f;
77-        if (strength > result.x)
78-            result = float2(strength, g0 > 0.0f ? saturate((p0 + c0) / max(0.01f, p + c)) : 1.0f);
79-        p0 = p;
80-        c0 = c;
81-    }
82-    return float2(smoothstep(0.08f, 0.19f, result.x), result.y);
83-}
84-
85-float3 Chroma(float3 rgb)
86-{
87-    return rgb - (rgb.r + rgb.g + rgb.b) / 3.0f;
88-}
89-
--
311:        float2 prevBarrier = WarpBarrier(uv, uvPrev);
312:        float2 currBarrier = WarpBarrier(uv, uvCurr);

hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command 
'$b='"'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-d00c49b52dd0\\scratch\\flowscale-bench'
(Get-Content \""'$b'"\\src\\scene.rs\")[52..102]
(Get-Content crates\\flowscale-gpu\\shaders\\frame_interp.hlsl)[219..233]" in D:\flowscale
 succeeded in 356ms:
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


hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$p='"'crates\\flowscale-gpu\\shaders\\frame_interp.hlsl'
"'$s=[IO.File]::ReadAllText((Resolve-Path $p))
$s=$s.Replace('"' && diff > 0.012f && uncovered == 0.0f)',')')
"'$key='"'            float2 blocked = edge * float2(prevStill, currStill);'
"'$insert=@'"'
            // An agreeing warp or resolved disocclusion needs a persistent color boundary as corroboration.
            if (diff <= 0.012f || uncovered > 0.0f)
            {
                float2 prevBoundary = float2(length(Chroma(prevSample.rgb - linearPrev.rgb)),
                                             length(Chroma(currOther - linearPrev.rgb)));
                float2 currBoundary = float2(length(Chroma(prevOther - linearCurr.rgb)),
                                             length(Chroma(currSample.rgb - linearCurr.rgb)));
                edge *= smoothstep(0.003f, 0.025f, min(prevBoundary, currBoundary));
            }
'@
"'$s=$s.Replace($key,$insert+[Environment]::NewLine+$key)
[IO.File]::WriteAllText((Resolve-Path $p),$s)
$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
$env:CARGO_TARGET_DIR='"'D:\\flowscale\\target'
cargo run --release --locked --manifest-path 'C:\\Users\\garvana\\.gemini\\antigravity\\brain\\43b60308-de5a-4932-877d-
d00c49b52dd0\\scratch\\flowscale-bench\\Cargo.toml' --bin fg_quality -- b50" in D:\flowscale
hook: PreToolUse
hook: PreToolUse Failed
exec
"C:\\Program Files\\PowerShell\\7\\pwsh.exe" -Command '$env:PATH="$env:USERPROFILE'"\\.cargo\\bin;"'$env:PATH"
cargo test -p flowscale-gpu --release -- --skip stage2_dark_pill_midpoint' in D:\flowscale
codex
The first gate passed both tests but dropped `hud_panel` to 18.61 dB. I’ve revised it to allow correction when both 
frames show a color boundary at the same warp tap, and I’m rechecking the tests and b50 row.
 succeeded in 103468ms:
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
   Compiling flowscale-vulkan v0.1.0 (D:\flowscale\crates\flowscale-vulkan)
   Compiling flowscale-core v0.1.0 (D:\flowscale\crates\flowscale-core)
   Compiling flowscale-bench v0.1.0 
(C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench)
    Finished `release` profile [optimized] target(s) in 1m 12s
     Running `target\release\fg_quality.exe b50`
config      px/f |   scene hud_box hud_panel crosshair   (PSNR dB vs true midpoint; 8 samples)
repeat         8 |   15.05   99.00     23.23     15.00
crossfade      8 |   17.06   99.00     25.25     17.15
b50            8 |   27.19   74.92     27.05     22.79
repeat        16 |   13.40   99.00     21.07     13.63
crossfade     16 |   15.19   99.00     22.77     15.45
b50           16 |   24.12   74.29     23.61     22.11
repeat        48 |   11.44   99.00     19.08     12.21
crossfade     48 |   12.71   99.00     20.32     13.61
b50           48 |   15.22   73.73     19.89     16.41
repeat         3 |       -       -         -         -      23.53
crossfade      3 |       -       -         -         -      26.75
b50            3 |       -       -         -         -      31.75

overall    |   scene hud_box hud_panel crosshair hud_slight
repeat     |   13.05   99.00     20.81     13.47      23.53
crossfade  |   14.62   99.00     22.33     15.16      26.75
b50        |   19.23   74.28     22.57     19.42      31.75

 succeeded in 134877ms:
    Blocking waiting for file lock on build directory
   Compiling flowscale-gpu v0.1.0 (D:\flowscale\crates\flowscale-gpu)
    Finished `release` profile [optimized] target(s) in 1m 53s
     Running unittests src\lib.rs (target\release\deps\flowscale_gpu-d1d70165b1fb898c.exe)

running 26 tests
test stage2_tests::stage2_replay_recorded_pans ... ignored, requires the recorded 1080p BGRA pairs
test tests::balanced_1080p_motion_interp_timing ... ignored, manual 1080p GPU timing
test tests::compiled_dxbc_shaders_have_valid_header ... ok
test tests::compute_dst_rect_handles_auto_and_custom_modes ... ok
test tests::emulate_igpu_env_parsing ... ok
test stage2_tests::stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16 ... ok
test tests::large_shift_pyramid_motion_and_hud_invariance_on_gpu ... ok
test stage2_tests::stage2_pending_timer_slots_are_never_overwritten ... ok
test stage2_tests::stage2_pan_preserves_separately_moving_world_edges ... ok
test tests::fps_overlay_caches_offscreen_textures_and_backbuffer_uav_resizes_cleanly ... ok
test tests::present_params_selects_tearing_only_for_sync_off_when_supported ... ok
test tests::swap_chain_distinguishes_device_loss_from_other_dxgi_errors ... ok
test tests::gpu_timestamp_profiler_3_frame_ring_is_non_blocking ... ok
test tests::overlay_swapchain_tearing_flag_and_wait_latency ... ok
test stage2_tests::stage2_hud_text_slight_motion ... ok
test stage2_tests::hud_protection_does_not_pin_matching_world_intensities ... ok
test tests::motion_smooth_and_interp_suppress_isolated_bad_mv_and_disocclusion ... ok
test tests::moving_foreground_strip_over_stationary_background_keeps_motion_without_holes ... ok
test tests::d3d11_context_and_compute_pipeline_smoke ... ok
test tests::translucent_antialiased_hud_over_panning_background_stays_unwarped ... ok
test stage2_tests::stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep ... ok
test tests::swapchain_compute_uav_fps_overlay_and_present_smoke ... ok
test tests::motion_and_interpolation_recover_known_translation_on_gpu ... ok
test stage2_tests::low_end_single_pass_matches_balanced_within_radius ... ok
test stage2_tests::stage2_all_group_phases_have_no_coherent_motion_bands ... ok
test stage2_tests::stage2_translation_range_and_grid_phases ... ok

test result: ok. 24 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 18.72s

     Running tests\shader_audit.rs (target\release\deps\shader_audit-515cb5a14de1d196.exe)

running 3 tests
test hdr_overlay_preserves_exact_finite_black ... ok
test anime4k_vrs_flag_reduces_restoration_iterations ... ok
test upscale_kernels_preserve_negative_scrgb_channels ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s

   Doc-tests flowscale_gpu

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


codex
Changed only [frame_interp.hlsl](D:/flowscale/crates/flowscale-gpu/shaders/frame_interp.hlsl). HUD separation now 
requires a color boundary in both frames before overriding agreeing warp samples or a disocclusion correction.

Both GPU regressions pass. Release suite: 27 passed, 2 ignored, `stage2_dark_pill_midpoint` skipped as requested. `fxc 
/WX /O3` compiled cleanly.

**b50 dB** | scene **19.23** | hud_box **74.28** | hud_panel **22.57** | crosshair **19.42** | hud_slight **31.75**. 
All five thresholds met.

tokens used
34,539
Changed only [frame_interp.hlsl](D:/flowscale/crates/flowscale-gpu/shaders/frame_interp.hlsl). HUD separation now requires a color boundary in both frames before overriding agreeing warp samples or a disocclusion correction.

Both GPU regressions pass. Release suite: 27 passed, 2 ignored, `stage2_dark_pill_midpoint` skipped as requested. `fxc /WX /O3` compiled cleanly.

**b50 dB** | scene **19.23** | hud_box **74.28** | hud_panel **22.57** | crosshair **19.42** | hud_slight **31.75**. All five thresholds met.


