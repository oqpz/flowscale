# Claude evidence (2026-11-22 14:1x) — measured, not hypotheses

## Benchmark baseline (fgbench\baseline.json = current accepted build, main tree)
fg_orbit slow orbit (0.35 deg/frame): b100 all 32.95 / centre 31.57 / outer 33.49 dB, contrast kept 0.954;
crossfade 38.97 / 43.74 / 40.52 (contrast 0.860); repeat 34.68. => on slow orbits FlowScale's warp is WORSE than
not warping. Medium (1.2 deg/f): b100 31.27 vs crossfade 31.79. Fast (4 deg/f): b100 27.84 vs crossfade 26.76.
fg_ship (task4 "space ship" fixture, 30 FPS): b100 all 28.18, board 35.27, lines 18.91, ship 18.38, HUD 21.33 (crossfade HUD 27.24).

## Ablation A1 (exact, isolated tree): remove frame_interp.hlsl generic late static pin (GPT suspect #1)
orbit slow b100 32.95 -> 32.36 dB (worse), contrast 0.954 -> 0.970 (better); orbit overall contrast 0.982 -> 1.002;
ship all 28.18 -> 28.37, ship HUD 21.33 -> 21.22; 39 metrics up / 64 down. => the pin is NOT the main cause; it was
partly masking bad warps with crossfade. Keep as a secondary item.

## Vector accuracy vs ANALYTIC true flow (orbit dump slow-b100, flow cells on ground, avatar/HUD excluded)
- centre (r<=0.55): true |v| median 2.2 px; within 0.5 px 45.5%, within 1 px 65.4%, wrong >5 px 23.5%.
- outer: true |v| median 4.9 px; within 0.5 px 30.7%, within 1 px 49.9%, wrong >5 px 31.9%; near-zero-but-moving 8.1%.
- perf25 same picture; medium orbit worse (outer wrong >5 px 42%).
- wrong (>5 px) error magnitudes spread 5..200 px (not one stud period); median |dx| 10.7, |dy| 2.5 (mostly horizontal).
- by ground distance (projected stud size ~ 1150/dist px): dist<12: wrong 4.4% (within1 69.5%); 12-20: 9.3%;
  20-35 (studs ~42 px): 44.0%; 35-60 (~24 px): 49.8%; 60-200 (~9 px, fogged, foreshortened): 73.5% wrong, within1 14.7%.
=> ROOT CAUSE (measured): motion estimation fails on the distant / foreshortened / low-contrast part of the ground
plane (= outer + upper screen), producing large wrong vectors (garbage, partly periodic), while the true camera
flow there is small and SMOOTH. Synthesis then cannot be good; fallbacks turn it into grey.

## External reference (r0-external.md)
AMD FidelityFX Optical Flow: 7-level pyramid, 8x8 SAD, each level searches only near the upscaled coarser
vector, 4-candidate upscale, 3x3 vector-median filter. Coarse levels average periodic texture away -> coherent
camera motion; fine levels cannot jump periods.
