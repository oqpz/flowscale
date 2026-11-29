# H1: coherence regression findings

Frozen C4 HLSL SHA256: 032ad20719cb05f0; Lambda=0.02, own confidence. Current exp subsequently differs; no production source was edited.
Evidence root: `C:\Users\garvana\AppData\Local\Temp\flowscale-h1-gpt` (sandbox could not write D:\flowscale-ab). Full candidate: `variants/support_patch.hlsl`; runs: `results/`; readbacks: `dumps/`; ledger: `measurement-ledger.json`.
Flat pan: clamped out-of-grid neighbours give unavailable border motion medoid votes; clamped SAD also scores unsupported correspondences. First 32-px pair: C4 changes 43 of 31,255 truth-valid cells; the candidate leaves all 31,255 exactly (-32,-8).
Border smoking gun, centre (36,12): exact (-32,-8) has SAD=0 but medoid penalty=0.634; (5.698,5.204) wins with SAD=0.419 + penalty=0.184. These costs are CPU re-evaluations of dumped inputs. Dropping invalid neighbours alone recovered first-pair b50 32px 38.58->39.54.
HUD: a 9x9 mixed-layer patch chooses a different layer than the cell centre. Static white glyph centre (1508,68): (0,0)->(-1,0), although SAD worsens 0.152->0.159; medoid penalty rewards the move. Conversely, slight-HUD f=38 cell (9,6) changes (-3,0)->(0.131,-0.123), raising centre RGB error 0->0.703.
Two 8x8 cells explain 602,737 extra RGB SSE in that slight-HUD frame (net HUD increase 563,099). Refine adds integers to a float seed; it does not truncate the subpixel fit. Global rounded cost + zero-motion protection still gave only panel/slight 22.60/31.70 dB; rejected.
Proposed changes below: keep the incoming field when the jump stencil or any candidate/refine footprint lacks real support (5px = 4px tap radius + 1px refine); veto coherence on stationary high-contrast patch structure. No Rust, confidence, jump, Lambda or synthesis changes.
```diff
--- a/crates/flowscale-gpu/shaders/motion_coherence.hlsl
+++ b/crates/flowscale-gpu/shaders/motion_coherence.hlsl
@@ -78,0 +79,8 @@
+    if (any(cell < int(Jump)) || any(cell + int(Jump) >= int2(FlowSize)))
+    { OutMotion[tid.xy] = cands[4]; OutConfidence[tid.xy] = confs[4]; return; }
+    bool fullSupport = all(center >= 5) && all(center <= int2(FrameSize) - 6);
+    [unroll] for (int t = 0; t < 9; ++t) {
+        float2 p = float2(center) + cands[t];
+        fullSupport = fullSupport && all(p >= 5.0f) && all(p <= float2(FrameSize) - 6.0f);
+    }
+    if (!fullSupport) { OutMotion[tid.xy] = cands[4]; OutConfidence[tid.xy] = confs[4]; return; }
@@ -79,0 +88 @@
+    float currTaps[25];
@@ -84,0 +94 @@
+            currTaps[j * 5 + i] = Luma(CurrFrame.Load(int3(q, 0)).rgb);
@@ -85,0 +96,13 @@
+
+    bool stationaryEdge = false;
+    [unroll] for (int edgeTap = 0; edgeTap < 25; ++edgeTap) {
+        [unroll] for (int axis = 0; axis < 2; ++axis) {
+            int next = min(edgeTap + (axis == 0 ? 1 : 5), 24);
+            bool valid = axis == 0 ? edgeTap % 5 < 4 : edgeTap < 20;
+            float dp = prevTaps[next] - prevTaps[edgeTap], dq = currTaps[next] - currTaps[edgeTap];
+            stationaryEdge = stationaryEdge || (valid && abs(prevTaps[edgeTap] - currTaps[edgeTap]) < 0.002f
+                && min(abs(dp), abs(dq)) > 0.1f && dp * dq > 0.0f
+                && abs(dp - dq) < 0.5f * max(abs(dp), abs(dq)));
+        }
+    }
+    if (stationaryEdge) { OutMotion[tid.xy] = cands[4]; OutConfidence[tid.xy] = confs[4]; return; }
```
Full-sample PSNR dB (higher is better); baseline is fgbench/baseline.json. Candidate = both changes above:

| Metric | Baseline | C4 | Candidate |
|---|---:|---:|---:|
| Studs b100, 8 / 16 / 32 px | 46.77 / 42.37 / 39.43 | 46.22 / 41.98 / 38.34 | 46.77 / 42.37 / 39.39 |
| Studs b50, 32 px | 39.53 | 38.27 | 39.43 |
| HUD panel b100 | 22.98 | 22.53 | 22.94 |
| HUD slight b50 | 32.40 | 31.63 | 32.66 |
| Ship HUD b100 / perf25 | 21.33 / 21.61 | 21.03 / 21.02 | 21.25 / 21.36 |
| Fast-orbit HUD b100 | 24.64 | 24.43 | 24.58 |
| Orbit b100 slow / medium / fast | 32.95 / 31.27 / 27.84 | 38.81 / 34.13 / 28.46 | 38.47 / 34.02 / 28.59 |
| Studs b100, 4 px | 31.42 | 36.57 | 36.45 |
| Ship all b100 | 28.18 | 29.16 | 28.95 |

Separate HUD ablation (stationary veto only): panel 22.94, slight 32.65, ship HUD 21.25, fast-orbit HUD 24.73, slow orbit 38.66 dB. Thus the border and HUD mechanisms are independently supported.
Exact-midpoint f=38 HUD: C4 29.41 -> candidate 35.35 dB (baseline 32.31). The point-error guard alternative recovered means but worsened fast-orbit HUD to 24.04; rejected.
Residuals: perf25 ship HUD is still 21.36 vs 21.61 baseline; perf25 slight HUD 32.15 vs 32.32 (C4 32.58). Cell (9,8) at f=38 still drifts toward zero. The stationary detector is incomplete; this is a measured candidate, not a complete HUD fix.
Tradeoffs: slow orbit loses 0.34 dB vs C4 but retains +5.52 vs baseline; ship all loses 0.21 but retains +0.77; 4px studs loses 0.12 but retains +5.03. Sparse-tap/low-contrast translucent strokes and wider 25% flow footprints need follow-up; widening the detector is not validated.
Checks: release bench build and FXC /WX /O3 passed; verify_h1.py checks vector truth, static glyphs, exact-midpoint SSE and eight target metrics within 0.10 dB of baseline. Full spikes/quality/ship: b100,b50,perf25; orbit: b100. No live-game, GPU-time, b25/low25 or production-build claims; Graphify module unavailable.
Reproduce from evidence root: `python run.py support_patch fg_quality,fg_ship,fg_spikes b100,b50,perf25`; `python run.py support_patch fg_orbit b100`; `python verify_h1.py`.
