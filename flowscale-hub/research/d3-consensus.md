# D3 consensus (Claude + GPT xhigh + Gemini neon-high), 2026-11-23
- Diagnosis agreed: flat avatar cells take ground motion (aperture + ground-dominated votes); b100 coherence runs on the 8 px guide.
- Rejected: Claude's new segment-fit pass (zero-guard freezes moving interiors, blended edge colours, axis split breaks slanted edges, cost, wrong pitch).
- Step 1 (Gemini; Claude agrees): motion_est global-model near-tie override only when the local best is a near-zero alias (|fineOffset| <= searchRad); otherwise strict win. Fixes (39,-41) head-top vectors (yaw slides along flat edge).
- Step 2 (GPT + Gemini): colour-gate votes in existing passes: motion_coherence medoid votes + eligible candidates (cell-centre prev RGB), then fine consensus + smooth support if needed.
- Gates: full fgbench -Ref vs C16 + flick ref 20261123-090123; GPU time measured separately.

## Results (fg_orbit + flick, -Ref 20261123-090123 = C16)
- Step 1 tie gate (20261123-091952): REJECTED. 22 REFREG: flick b100 all -1.12, avatar -0.48, perf25 all -1.34 (many ground cells' local best is a far wide-seed alias, so the gate removed the model's needed tie win).
- Step 2 colour-gated coherence (20261123-091959): REJECTED. 35 REFREG: avatar down in every orbit speed (-0.1..-0.74, perf25 flick avatar -0.74), slow centre -0.87; gains: flick b100 halo +1.17, centre +1.75, all +0.57.
- Conclusion: vote gating moves the error, it does not remove it; the flat avatar parts need motion that agrees with their own edges (an observability fit), which all three judged too costly/risky as proposed. Main stays C16.
