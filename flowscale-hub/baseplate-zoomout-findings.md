# Baseplate zoomed-out fast orbit: stud tearing (Gemini clip 152859, 6/10) — findings 2026-11-27

Build: main = C21 (frame_interp.hlsl outline fallback, C20 plane_history, C19 plane model).

## Data
- New F8 dumps `D:\flowscale-dumps\20261127-155316` (dump4 = low-angle zoomed-out orbit with visible studs;
  dump1-3 = near top-down, floor reads as flat grey). Old `20261126-165953` dump1/dump4 = zoomed out.
- Replay: `cargo test -p flowscale-gpu --lib -- --ignored --exact stage2_tests::stage2_replay_f9_burst`
  (FLOWSCALE_FG_REPLAY_INPUT=<dumpN_0_WxH.bgra>, FLOWSCALE_FG_REPLAY_OUTPUT=<dir>); Performance radius 5, flow scale 100.

## Observed (new dump4, consecutive pairs)
- Midpoint floor tears into blocks; building cluster torn; avatar + nametags vanish.
- Floor flow is a patchwork: adjacent 4x4 cells pick different magnitudes (stud-period aliases), all with similar
  low residual. Flow magnitude 9-116 px/pair.
- scroll layer NOT active (frac(w) ~0.94 > 0.85). Plane model (texel 4) active on 0->1, 1->2.

## Ground truth attempt (skip-frame: interp f0->f2, compare to real f1), PSNR dB
| burst | main interp | C18 interp | crossfade |
|---|---|---|---|
| new4 all | 19.38 | 19.44 | 18.85 |
| new2 all | 20.25 | 20.31 | 20.10 |
| new3 all | 20.98 | 21.07 | 20.68 |
| old1 all | 26.98 | 27.04 | 27.30 |
| old4 all | 32.00 | 26.59 | 23.98 |
=> Not a C19-C21 regression (main = C18 within 0.1 dB); fast zoomed-out orbits were never tracked
(interp ~ crossfade). Caveat: skip-frame doubles motion vs real 60 fps pairs.

## Dead ends this pass
- ECC floor homography (blurred studs -> featureless floor; residual 7.95 vs zero 8.68: no lock).
- SIFT+RANSAC on floor: 17-60 inliers only on the white patch; extrapolated warp worse than zero motion.

## Open questions for review
1. Why does the plane model not pin the floor cells here (motion_est plane-seed override only for "distinct aliases"
   with SAD <= min(2x+0.1, +0.25))? Is the override gate too strict when every alias ties?
2. Better offline GT for stud floors (uncapped-fps dumps so f0->f2 = one 60 fps step)?
