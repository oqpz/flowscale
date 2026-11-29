# H5 GPT: flick avatar boundary audit
Status: NO candidate meets the full brief. Avatar target missed; low25 timing recheck failed. TEMP work: `%TEMP%\flowscale-h5-gpt`.
Baseline: frozen C13; original harness copied to TEMP because fgbench.ps1 writes into read-only D:\flowscale-ab.
Build: same Cargo dependencies, original fixture/assets, release, FXC /WX /O3. Only paths redirected; shader cache skips unchanged bytecode.
Graph query and TEMP update failed (C:\Python314 lacks graphify); saved graph inspected, then current callers/shaders read directly.

Mechanisms:
- b100 searches an 8 px guide, refines to 4 px; its coarse_layer shader is disabled by width > 24*coarse_width and guide.is_none().
- Shared wide seeds cover 4x4 coarse cells. At f=15.5 head y=567..634, guide centers 564/572 have all-ground/all-head 5x5-span patches: neither sees the top boundary. Local +/-8 cannot recover a missing -36.984 px seed.
- Flat patches admit many equal matches; minimum-length ties favor slow vectors. Mixed foreground/ground patches instead fit the wrong layer or a periodic ground alias.
- Confidence uses normalized SAD, not match uniqueness. Flat wrong matches remain confident; smooth/coherence/refine cannot manufacture the missing layer evidence. Coherence/refine removal measurably worsens this sample.
- Even enabled coarse_layer accepts only SAD < 0.002 across nine quarter-resolution taps. Head-top probe (952,572), f=15.5: zero SAD 0.7474, -36 px SAD 0.0829, -40 px SAD 0.5161. True-near seed rejected.
- Main synthesis defect: uncovered = smoothstep(2,3,supportError) treats flow disagreement as visibility evidence. It replaces even agreeing warped colors with a current-frame tap/endpoint. Aperture ambiguity becomes temporal snapping and doubled edges.
- f=15.5 C13/candidate mv.f32 are byte-identical (SHA256 9eb8dc33a74c6caff4791fa46a1d87120981ce2a5a5d62cfe4cab164eaa7b22c). Inspected dumps: neck holes disappear; top/arm errors remain. Gain comes from synthesis, not improved ME.
- Projection ranks only center color residual/confidence; ties use packed source index. Repair needs lower color error, so an agreeing wrong flat-layer trajectory can survive. No general foreground ordering exists.
- The metric is a swept silhouette union, not current avatar pixels. At f=15.5 it contains 97,616 pixels, only 39,072 actual avatar. Perfect actual-avatar pixels plus unchanged C13 elsewhere score 25.490 dB (baseline reconstruction 21.544). Ground alias error also limits the requested score.

Measured ablations, f=15.5, b100 avatar dB (same harness/sample):
| Variant | Avatar |
|---|---:|
| C13 | 21.54 |
| bypass smooth / coherence / dense refine | 21.84 / 20.55 / 21.28 |
| avatar-only oracle vertical flow / oracle plus HUD off | 24.76 / 25.29 |
| estimated flow, HUD off | 23.98 |
| bypass uncovered fallback | 24.30 |
| require diff > 0.025 for uncovered fallback | 23.96 |
| enable existing layer seed plus fallback gate | 24.17 |
| relax layer SAD to 0.1 plus layer enable/gate | 24.47 |
| flat-color boundary search plus fallback gate | 24.90 |
Oracle uses known avatar translation; arms still deform. It is diagnostic, never a candidate fix.
Boundary search alone: aggregate avatar 22.74, worse than C13 22.83; rejected. Layer-enable alone: 23.26; insufficient.
Boundary search plus fallback gate: aggregate avatar 24.34, halo 26.09, all 26.55; still misses 26 dB and adds a search. Rejected.

Smallest candidate, frame_interp.hlsl near line 410:
```diff
     float uncovered = smoothstep(2.0f, 3.0f, supportError);
-    [branch] if (uncovered > 0.0f)
+    // Flat layers can disagree in flow while both warped colors still agree.
+    [branch] if (uncovered > 0.0f && diff > 0.025f)
```
Exact patch: `%TEMP%\flowscale-h5-gpt\candidate\candidate.patch`.
Candidate leaves ME, smooth, coherence, dense refine, projection, HUD settings and public APIs unchanged.

Comparator defect: fgbench_compare.py concatenates orbit/flick logs; flick's --overall overwrites normal orbit.*. Compare standard logs alone against the reference, then add orbit_flick.* separately (TEMP compare_results.py).
Full release suite: orbit, ship, spikes, quality, real, breakdown, flick; original harness restored for this run. All binaries exited 0. FXC /WX /O3 passed; no compiler warnings.
Reference 20261122-195615: all 334 metrics present; 0 regressions at 0.10 dB / 0.010 contrast. Worst drops: 0.05 dB (orbit_medium.b100.hud), 0.002 contrast (orbit_fast.b100).
Flick b100 C13 -> candidate: all 26.39 -> 26.50; halo 26.08 -> 26.09; avatar 22.83 -> 23.95 dB. perf25 avatar 23.62 -> 23.78; halo 26.02 -> 26.03.
Avatar per sample, C13 -> candidate: f11 22.40 -> 24.19; f12.5 24.71 -> 24.76; f14 23.39 -> 23.94; f15.5 21.54 -> 23.96; f17 21.03 -> 22.33 dB.
Raw evidence: TEMP candidate/{build.log,fg_*.log,summary.json,regressions.json,dump,panels.png}; baseline/dump.log; diagnostic/*.log; region-bound.json.
GPU: ORBIT_FLICK=12 ORBIT_TIME=1, original 48-frame loop, b100 + low25, six counterbalanced pairs; motion+interpolation GPU ms only. No quality job ran concurrently.
b100 recheck medians: 2.177 -> 2.164 ms (-0.013). low25 first block: 3.640 -> 3.443 (-0.197); recheck: 3.698 -> 4.263 (+0.565), FAIL versus +0.200 budget.
Timing varies even in unchanged ME; first b100 baseline was 10.473 ms. Do not claim a kernel speedup or certify low25 from pooled medians. Raw runs: candidate/time-*.log, timing.json, timing-recheck.json.
Decision: keep this two-line visibility fix as a partial candidate for Claude, not a completed flick fix. Reliable foreground boundary seeds and ground alias recovery remain; no tested minimal diff reaches 26 dB within all gates.
Final source hash check: all 55 production crate files unchanged, frozen copy matches c13-ring. Only this requested report was written under D:\flowscale; all experiments stayed in TEMP.
Limits: no live Roblox/LS comparison; fixture quality and GPU compute timestamps only. Production adoption belongs to Claude.
