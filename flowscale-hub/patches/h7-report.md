C18 still ghosts through three paths. At `Alpha=.5`, zero flow averages both raw pixels, bad warps crossfade back toward that same average, and HUD pins target it directly. [frame_interp.hlsl:479](/D:/flowscale-ab/exp/crates/flowscale-gpu/shaders/frame_interp.hlsl:479), [frame_interp.hlsl:693](/D:/flowscale-ab/exp/crates/flowscale-gpu/shaders/frame_interp.hlsl:693)

**1. Fast scroll (a) — extend the vertical search.** `global_motion.hlsl:141–155` searches ±48 px coarse, ±52 best case after refine. At 60/120 the true translation is absent. A rejected, loose, or aliased fit leaves zero-flow averaging or the bad-warp crossfade above. Add vertical-only hypotheses. Risk is repeated-row aliases and a different winning seed.

```hlsl
// global_motion.hlsl, add beside COARSE_T
#define COARSE_BASE (COARSE_S * COARSE_T * COARSE_T)
// At the start of CoarseHypothesis
if (i >= COARSE_BASE) {
    uint j = i - COARSE_BASE;
    s = 0.0f;
    t = float2(0.0f, (j < 9u ? -1.0f : 1.0f) * (56.0f + 8.0f * float(j % 9u)));
    return;
}
// coarse(), replace live
bool live = h < COARSE_BASE + 18u;
```
`flowscale-gpu/src/lib.rs:2090` — use `((72u32 * 13 * 13 + 18) * 8).div_ceil(256)`. Same 381 groups.

**2. Gameplay smear (d) — veto consensus when it worsens the cell center.** `motion_est.hlsl:93–105` uses nine luma taps over 5×5 on a 4 px grid at 100%. Thin objects lose the initial match when scenery owns the taps. At `:755–757` a neighbor can win on any lower SAD, with consensus breaking near ties. `motion_coherence.hlsl:109–132,193–221` treats large parallax as alias disagreement and allows a closer-to-medoid vector to win on 25-tap SAD plus penalty. Center protection currently requires `layerEdge` at `:184`. Risk is preserving some real aliases. This only saves vectors the estimator found.

```hlsl
// motion_coherence.hlsl:201 and :221, replace both acceptance conditions
if (cost < bestCost && fit.y <= ownFit.y + 0.01f)
```
Delete `layerEdge` at `:184`. Separately, `motion_est.hlsl:671–700` lets an active seed >24 px, including a loose fit, overwrite a local winner with up to `1.1*bestFineSad+.01` if it beats zero. Tighten for loose fits first. Risk is losing valid flick recovery.

**3. False layer matches (c) — verify the exact taps that will draw.** `frame_interp.hlsl:336–344` skips neighbor agreement when `diff<=.06`, then reuses that score for a vector up to 1 px away. The tie at `:364–375` mistakes a changed tap plus >.15 color separation for depth. A moving avatar beside static scenery can pass the two still-cell votes at `:320–332`, especially where clamping repeats a vote. Risk from the patch is more texture reads and weaker recovery at screen edges.

```hlsl
// PairError, before sampling
float2 lo = 1.5f * texel, hi = 1.0f - lo;
if (any(a < lo) || any(a > hi) || any(b < lo) || any(b > hi)) return 1.0f;
// Remove currentErr. Replace layerErr, stillErr, and thirdErr at their declarations.
float layerErr = PairError(p, q, invFrame);
float stillErr = PairError(uv, uv, invFrame);
float thirdErr = third && !oneSided && agree >= 3u
    ? PairError(uv - mv * Alpha, uv + mv * (1.0f - Alpha), invFrame) : 1.0f;
```

**4. Highlight tearing and speckle (a, b, c).** `frame_interp.hlsl:403–473` pins steady gradients or nearby high-contrast text when `.5<|mv|<=8` and the warp looks worse. Adjacent pixels can choose different amounts of raw crossfade. `:631–663` can instead pull in a neighboring row through its stationary-tap residual. Its chroma check can miss white spill. `:688–693` is the white-spill **suppressor**. It requires both taps nearly unchanged and all warped channels >.9. Let that strict pin clear `layerFront` at `:692`. Risk is pinning a coincident bright moving edge.
- A highlight that appears or vanishes has no matching trajectory. At `:349–351,394–400` the one-sided escape needs a translation and exactly one good match. It assumes the other raw tap is background, so repeated rows can erase text or pick the wrong row. Require local background evidence before taking that tap. Otherwise use a consistent row endpoint for a detected hover toggle. Risk is a half-frame tint snap.
- `layerFront` also fires on a moving-only win at `:377–392`, fabricates zero support error and full confidence when it swaps vectors, then bypasses separation and all final pins. Keep measured support for downstream visibility and deduplicate still-cell votes. Risk is reintroducing some scroll ghosts.

**5. Low25 and static cursor (a).** `flowscale-gpu/src/lib.rs:1989,2052–2065` clears the model for radius 4 (`low25`), and on missing history. A 16 px grid then leaves many glyphs on zero or aliased flow. Fit translation alone with quarter-res luma on low/first pairs. Risk is GPU cost on the budget path. `fg_menu.rs:302–310` uses radius 8 for `b100`, versus radius 5 for live Performance.
- Cursor-only motion can miss the 32-sample fit floor (`global_motion.hlsl:131`). With no layer, `frame_interp.hlsl:320–360` never even tries its third-vector rule, which also needs 3 agreeing neighbors. A missed cursor lands in the same raw average. Composite a separable cursor once after FG (`flowscale-core/src/lib.rs:1420–1458`). A baked game cursor needs a local sparse match. Risk is pointer mismatch or false matches on glyphs.

**6. Pacing (e) — real gaps are possible.** `flowscale-config/src/pacer.rs:544–576,484–493` can round readiness at `last_phase+2.1 slots` up to 3 slots and count two expired. It emits one ticket. `flowscale-core/src/lib.rs:2892–2906,1366–1369` can skip either step on supersession or latency timeout. `:2743–2757` skips FG across a superseded capture gap. Budget passthrough switches to one real frame after sustained overload (`pacer.rs:372–382,448–476`).
- If traces show late rounding dominates, re-anchor at `earliest` in the late branch. Risk is phase jitter after stalls. `anchored_present_deadline` has no production caller. Held-frame redraw can reuse the source on refresh (`core/src/lib.rs:2776–2799,2975–2979`). At 120→240 one missed slot is 8.33 ms between presents, two are 12.5 ms.

Read-only. Graphify’s launcher lacked its Python module, so I queried the saved graph directly. No replay, branch counters, or display trace to identify which branches fired in the reported clips. Historical replay context came from memory.

