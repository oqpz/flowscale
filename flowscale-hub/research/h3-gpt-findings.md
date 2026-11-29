H3 GPT findings: C11, 2026-11-22

Only this requested report is written under D:/flowscale; all experiments are in `C:/Users/garvana/AppData/Local/Temp/flowscale-h3-gpt` (LAB below). Production code is for Claude.
Freeze SHA256 prefixes: coherence `cfdc973cca29838e`, interpolation `a77ad3021a7cf753`, lib.rs `c16d0e2c227458b6`.
Method: copied C11 crates and fgbench fixtures, source-verified cached shaders, /WX /O3 variants, release harness, explicit benchmark-only hotloading/readbacks. C11 orbit/spikes reproduce supplied results exactly; rolled-loop control is byte-identical in all 15 first-sample orbit outputs. Patches omit laboratory instrumentation/loop changes.

1. Contrast: two mechanisms, with no accepted recovery that preserves the requested b100 scores.
The regional loss partly removes wrong-alias texture energy, while real resampling blur remains near the horizon. First sample, b100, sampled 8x8 blocks; values are contrast ratio / PSNR dB:
| Ground region | Coherence off | C11 |
|---|---:|---:|
| Slow, top y96..351 | 1.012 / 46.62 | 0.996 / 55.65 |
| Fast, middle y352..607 | 1.044 / 26.36 | 0.970 / 27.84 |
| Fast, lower y752..1007 | 0.780 / 28.98 | 0.795 / 28.73 |
An independent camera-geometry warp, using bilinear endpoint samples on 15,872 lower-ground pixels, gives 0.858 contrast / 40.81 dB versus C11 0.882 / 26.41. Even correct flow retains bilinear/source sampling loss; raw contrast alone also counts alias errors.
Four sampled fast b100 phases: off 1.0285..1.0488, C11 0.9603..0.9718; these are sparse phases, not consecutive-video acceptance.
Adopted-vector confidence=1 or confidence remeasured from SAD9 changes aggregate first-sample contrast by <0.001; it is not the dominant loss in these samples.
Integer refinement carries the donor's fractional phase. Round the adopted seed, include its centre in the 3x3 refine, then apply the estimator's central-SAD9 parabolic fit, retaining the SadPair guard: exact `LAB/subguard.patch`. Full b100 slow/medium/fast 38.25/34.16/28.40 -> 38.36/34.21/28.42, but contrast 0.954 -> 0.951; reject as a contrast fix.
Cubic endpoint reconstruction restores aggregate contrast 0.954 -> 0.982 and fast b100/b50 0.968/0.960 -> 0.993/0.986, but b100 becomes 38.16/33.98/28.32. Reject. Exact implementation/diff: `LAB/variants/interp_cubic.hlsl`, `LAB/interp_cubic.patch`. Stronger symmetric sharpening likewise loses accuracy.
Evidence: `LAB/bands.json`, `per-region.json`, `results/temporal_{off,c11}/per-frame.json`, `screen/{conf_one,conf_fit}/`, `results/{subguard,interp_cubic}/`.

2. HUD: agreeing warp taps can both sample a fixed white border and carry it into a translucent interior.
First fast sample: 81.34% of added HUD SSE is button interior; text, shadows and button edges are exact. Raw-white leaks explain 77.07% of final interior SSE. Pixel (170,29): C11 RGB (255,255,255), truth (50,48,49).
The coherentWarp shortcut accepts the agreeing white taps; later layer separation requires chroma corroboration, which rejects the white/gray boundary. Own confidence is high, so it cannot rescue this case.
Minimal measured candidate, immediately before final OutputFrame (exact `LAB/hud-bright-production.patch`):
```hlsl
if (UiThreshold>0.0f && diff<0.012f && min(baseWarped.r,min(baseWarped.g,baseWarped.b))>0.9f
    && staticDiff>0.002f && length(baseWarped.rgb-unwarped.rgb)>0.15f
    && length(prevSample.rgb-CurrFrame.SampleLevel(LinearClamp,uvPrev,0).rgb)<0.002f
    && length(currSample.rgb-PrevFrame.SampleLevel(LinearClamp,uvCurr,0).rgb)<0.002f)
    staticMask=1.0f;
```
Full fixtures, C11 -> bright-border candidate:
| Metric | Before | After |
|---|---:|---:|
| Fast HUD b100 / b50 | 24.46 / 24.45 | 26.57 / 26.39 |
| Medium HUD b25 / perf25 | 31.33 / 30.42 | 35.12 / 33.58 |
| Orbit b100 slow / medium / fast | 38.25 / 34.16 / 28.40 | 38.26 / 34.22 / 28.47 |
All six fixtures: 18 improvements, zero new regressions vs C11 at 0.10 dB / 0.010 contrast tolerance. Broader rule without the bright-tap condition regresses ship actor 18.98 -> 18.68 and board 36.80 -> 36.67: reject it.
Evidence: `LAB/hud-analysis-*.json`, `results/bright/`, `results/stationary12/vs-c11.json`.

3. Low25: coherence causes both listed losses; the odd-parity estimator has only a small independent spikes effect.
Ablations: C11 spikes 28.33 / fast outer 26.74; coherence off 28.48 / 26.90; old estimator alone 28.35 / 26.73; both off/old 28.49 / 26.90.
Smoking gun, spikes 8px first pair, cell (9,33), jump8: exact (-8,-2), SAD25/SAD9=0/0, becomes (-2.093,+4.998), SAD=0.17418/0.05679. Medoid penalty reverses the scores: correct 0.24000, alias 0.21628. Of changed cells, 105 accurate cells become inaccurate.
Minimal fix: after ownFit, preserve a numerically exact own match only on radius4: `if (Pad.x==4u && ownFit.x<1e-6f) { OutMotion[tid.xy]=cands[4]; OutConfidence[tid.xy]=confs[4]; return; }`.
Pass clamped_radius into dispatch_motion_coherence, put it in CoherenceParams.pad[0], and pass 8 in its direct Stage2 test caller. Exact three-file diff: `LAB/low_exact0-production.patch`.
Exact-match guard alone, full low25: spikes 28.33 -> 28.49; slow orbit remains 38.47; medium 30.96 -> 30.95; fast outer remains 26.74. Radius>=5, including protected b100, is unchanged by this guard.
Fast has weak/wrong consensus too: at cell (64,5), geometric motion (62.29,5.26), own (62,5) is changed to (-22,-22). A two-cell correction cap improves outer to 26.82 but loses slow/medium 38.47/30.96 -> 37.68/29.53: reject. Disabling all radius4 coherence restores 26.90 but sacrifices its slow/medium gains; not recommended. Fast low25 outer remains open.
Evidence: `LAB/low-mechanism.json`, `low-fast-mechanism.json`, `results/{low_exact0,low_stepcap,low_no_coh,low_main,low_old}/`.

Validation: release harness builds passed without warnings; four focused GPU tests passed (all-scale low-end search, moving grayscale, projected moving bar, slight-motion HUD). Dark-pill test fails on C11 and candidate; all 30 measured/oracle cases are unchanged or better, worst 31.924% -> 31.904% pixels over 32/255. This is an existing failure, not a green suite.
Combined matrix: 334 metrics across all six fixtures, 20 improvements / zero new regressions vs C11 at the same tolerances; radius>=5 rows from bright, low25 rows freshly rerun with both fixes (`LAB/results/combined/{summary.json,matrix.txt,vs-c11.json}`). `LAB/verify_h3.py` verifies C11 reproduction, readback equivalence, protected orbit gates, low repair and unchanged snapshot hashes.
No production source/settings/deployment edits. No production app build, live gameplay, consecutive playback, or GPU-cost claim. Fixed bright world geometry can mimic the HUD condition; contrast and fast low25 remain unresolved. Graphify query/update failed: installed Python lacks graphify. RTX 4060 Laptop, minimum observed free VRAM 5,673 MiB.
