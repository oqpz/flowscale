# H2 GPT findings, 2026-11-22
Measured freeze: HLSL SHA256 `38f0a74200311049`, lib.rs `335b6be20f91d6aa`; Lambda explicitly 0.04, jumps 8/4/2/1, own confidence. `exp` changed during this run; newer cap-6/consensus changes are NOT covered by these numbers.
Lab: `C:\Users\garvana\AppData\Local\Temp\flowscale-h2-gpt`. No production source edits. Fixtures copied from fgbench; cached pipeline objects, fresh-SRV warmups, and omitted unused full-low shader creation. Original quality numbers reproduced exactly.
Evidence: `results/<variant>/`, `dumps/`, `counter-summary.log`, `pillar-cost-examples.json`, `replay-*.log`, `verify_h2.py`; exact proposed shader/diff: `variants/gatefix.hlsl`, `gatefix.patch`.

1. Pillars: SAD25 compares multiple visibility layers; it can improve the outer patch while destroying an exact central match. This is not just excessive Lambda: global SAD caps and capped medoid penalties worsened the median.
Smoking gun, speed 16/sample 11, jump 4, centre (60,36): (-16,-4) -> (-31,+1); SAD25 1.750 -> 0.834, central SAD9 0.000 -> 0.212. Conditional central support restores this frame 26.425 -> 27.478 dB (C9 27.457).
2. Border: footprint support cannot identify a wrong in-frame alias when the true correspondence is outside the frame. First 32px pair, final jump changes 73 cells, 71 with unsupported true motion; centre (12,508) moves (-4.81,-7.42) -> (8.80,-7.34), away from (-32,-8).
Check correspondence support using a nearby interior cell's vector as well; this preserves the incoming occluded-border estimate. Repair restores b50/32px 39.42 -> 39.53. Keep the interior clamp valid for small grids, as below.
3. HUD: mixed layers remain, and the old stationary test checks only one edge endpoint on an even/even sampling grid. RGB/both-endpoint/odd-grid vetoes recover crosshair to 24.52 but hurt fast-orbit HUD to 24.33; reject them globally.
Repair below recovers medium HUD and crosshair within benchmark tolerance. Fast HUD remains 0.11 dB below C9. Keeping an eight-cell border margin on every iteration reaches 24.74, but slow b100/perf25 fall to 38.27/38.25; that tradeoff is NOT a recommended default.

| PSNR dB, full fixture samples | C9 | Frozen current | Repair `gatefix` |
|---|---:|---:|---:|
| Pillars median b100 / b50 | 26.61 / 26.33 | 26.29 / 25.60 | 26.61 / 26.42 |
| Orbit b100 slow / medium / fast | 32.95 / 31.27 / 27.84 | 38.99 / 33.83 / 28.49 | 39.02 / 33.82 / 28.42 |
| Orbit perf25 slow | 33.89 | 39.85 | 40.04 |
| Orbit HUD b100 medium / fast | 31.89 / 24.64 | 31.73 / 24.46 | 32.46 / 24.53 |
| Crosshair b100 | 24.45 | 24.31 | 24.43 |
| Spikes b50 32px | 39.53 | 39.42 | 39.53 |
| Spikes b100 4px | 31.42 | 36.39 | 36.39 |
| Real CS2 b100 | 37.61 | 37.85 (supplied) | 37.82 |

Diff-style changes for the shader; keep border/alias early-outs and own confidence. `SadPair` returns (SAD25, central SAD9) using the same 25 fetches; SAD9 uses offsets {-2,0,2} on each axis.
```diff
+ // After medoid: do no arbitration if consensus is still the own alias.
+ if (dot(medoid-cands[4],medoid-cands[4]) <= aliasGap2) { OutMotion[tid.xy]=cands[4]; OutConfidence[tid.xy]=confs[4]; return; }
+ float2 ownFit=SadPair(prevTaps,center,cands[4],invFrame); bool layerEdge=ownFit.x>ownFit.y*(25.0f/9.0f)+0.5f;
+ // Apply before scoring BOTH neighbour candidates and all refine candidates:
+ if (layerEdge && Sad9(prevTaps,center,cands[c],invFrame)>ownFit.y+0.01f) continue;
+ if (layerEdge && Sad9(prevTaps,center,v,invFrame)>ownFit.y+0.01f) continue;
+ // Add to supported, before medoid/arbitration:
+ int2 inset=int2(min(uint2(8,8),(FlowSize-1u)>>1)); int2 p=clamp(cell,inset,int2(FlowSize)-1-inset);
+ if(any(p!=cell)) { float2 q=float2(center)+InMotion.Load(int3(p,0)); supported=supported && all(q>=5.0f)&&all(q<=float2(FrameSize)-6.0f); }
```
The measured implementation uses rolled candidate/refine loops; rolling alone was slower, so do not infer an independent optimization from its smaller assembly.

4. Fast-orbit work, captured second pair, b100 guide 240x135 = 32,400 cells. Counters preserve confidence for history/refine; every iteration's motion readback is byte-identical to the uninstrumented shader.
| Jump | Pass alias+support / after HUD veto | Candidate SADs, including own | Cells refined, eight SADs each |
|---|---:|---:|---:|
| 8 | 25,664 / 25,369 | 201,543 | 11,837 |
| 4 | 25,394 / 25,190 | 175,826 | 10,217 |
| 2 | 23,835 / 23,619 | 138,083 | 8,458 |
| 1 | 19,432 / 19,225 | 92,766 | 6,390 |
Fast totals: 22.586M current-frame samples, including 7.380M for refine; slow totals 6.683M. Every iteration still changes 980+ slow / 6,390+ fast cells; a no-change convergence flag cannot skip these passes.
`ORBIT_TIME=1` full motion+interp reproduced fast 3.223 off -> 3.891 on ms; repeats varied (off 1.673-3.101, on 2.876-3.781), so no stable end-to-end speedup claim. Hardware: RTX 4060 Laptop GPU; >2 GiB VRAM remained free.
Isolated replay uses the SAME captured orbit frames/field, original physical ping-pong sizes, GPU timestamps, 10 warmups + 40 samples x3; original final fields assert byte-identical to captured fields. These are coherence-only costs, not whole-pipeline timings.
Paired replay slow/fast medians: original 0.234/0.460 -> medoid-only gate 0.167/0.406 -> full `gatefix` 0.189/0.466 ms. Gate alone saves 0.05-0.08 ms fast; its orbit 39.06/33.83/28.42 is retained closely, but b100 pillars still 26.35 without the central guard.
Alternative exact formulation: two full-resolution R16_FLOAT luma textures; a 16x16 conversion dispatch writes dot(rgb,(.2126,.7152,.0722)), then unbinds conversion SRVs/UAVs; bind luma at t2/t3 and replace `Luma(sample.rgb)` with `sample.r`. Allocate once; include conversion in motion timing. `variants/luma_u.hlsl`, `luma_build.hlsl` and lab `coh_luma` show integration.
R16-only replay original 0.234/0.393 -> 0.210/0.325 ms INCLUDING conversion; full orbit aggregate PSNR changes <=0.01 dB. Quantization changes 129 slow / 531 fast flow cells; this is not bit-exact. R32 costs 0.281/0.412 and is rejected. R16 plus the central/border repair without the medoid gate was also measured: 0.232/0.418 -> 0.240/0.406 ms; `results/final/` contains its six fixtures. R16 plus `gatefix` was not measured.
Other rejected shortcuts: 13 taps cost 0.231/0.392 -> 0.172/0.265 ms, but pillars become 26.23/25.42 and medium HUD 31.51; two jumps [2,1] reduce 4px spikes 36.39 -> 32.98. Symmetric medoid cuts sqrt instructions 73 -> 37 but fast cost rises 0.392 -> 0.420. Removing confidence writes showed no speed gain.

5. Dispatch audit: no current SRV/UAV overlap found; both UAVs and four SRVs are unbound between passes. Four-pass parity returns to field; three passes would leave the final result in scratch. Guide/non-guide use the passed flow_size, ceil(/8), and shader bounds; larger guide scratch allocations are safe because accesses use FlowSize.
Confidence remains the incoming cell's confidence through every pass; it is not remeasured for the adopted vector. That preserves the requested synthesis behavior; donor confidence is not an interchangeable replacement.
Frozen default Lambda was 0.02; the newer lib now fixes it to 0.04. New source drift also removes FLOWSCALE_COH_OFF/LAMBDA and the use_pyramid guard: an off/on benchmark would no longer disable coherence, and radius-4 now gets four extra passes. Preserve a benchmark-only off switch and restrict to the measured paths until low-mode quality/cost is checked. Drift is recorded in candidate-drift*.patch; newer behavior is unmeasured here.
Validation: release benchmark builds, /WX /O3 shaders, GPU replay assertions, counter equivalence, clamp-axis checks 1..64, and all six fixtures for b100/b50/perf25 (fg_real runs all five configs). Graphify refresh unavailable: installed Python has no graphify module.
Remaining risk: fast HUD still regresses, contrast metrics still regress, and a global RGB veto loses orbit quality. No production app build, live capture/gameplay, odd-frame-size runtime test, or complete quality parity claim. Recommendations are research candidates for Claude, not production edits.
