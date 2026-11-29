# FlowScale `fg_orbit` Computer-Vision Root-Cause Report
**Data:** `D:\flowscale-ab\orbitdump\{slow,medium,fast}-{b100,perf25}` (`f=10`, 1920x1080). Analytic ground/sky flow verified to **56.39 dB** (`a->truth`) / **58.5 dB** (`a->b`). Frame-10 `slow-b100` PSNR reproduces benchmark gap: all **33.35 vs 39.52 dB** crossfade, centre (`r<0.55` excl. avatar) **32.04 vs 43.88 dB** (`slow-perf25`: 34.25 / 33.36 dB).

## 1. Motion Vector Accuracy (`mv.f32` vs Analytic True Flow)
Textured ground (`y<991`, fog dist `s<120`, excl. avatar/HUD; `N=107,071` for b100 `480x270`, `N=6,608` for perf25 `120x67`). `mv~0` = `|mv|<0.5px` while `|true|>=1px`.

| Case (med \|true\|) | Region | <=0.5px | <=1.0px | 11-15px | >15px | mv~0 | medErr | p90Err |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| slow-b100 (3.98px) | all_tex / ctr / out | 37.0 / 46.0 / 33.5% | 57.6 / 66.2 / 54.3% | 4.4 / 3.2 / 4.9% | 13.3 / 14.6 / 12.9% | 0.8 / 1.0 / 0.8% | 0.75 | 19.11 |
| slow-b100 | near_av (4-16 / 4-32) | 71.4 / 73.0% | 90.2 / 91.5% | 0.1 / 0.6% | 1.1 / 0.8% | 1.8 / 0.8% | 0.30 | 0.99 |
| slow-perf25 (3.95px) | all_tex / ctr / out | 38.7 / 48.4 / 35.3% | 60.9 / 71.5 / 57.2% | 3.2 / 1.8 / 3.7% | 11.8 / 12.2 / 11.8% | 0.3 / 0.6 / 0.1% | 0.68 | 16.89 |
| slow-perf25 | near_av (4-16 / 4-32) | 63.3 / 73.7% | 100.0 / 96.0% | 0.0 / 0.0% | 0.0 / 0.0% | 3.3 / 1.0% | 0.40 | 0.86 |
| medium-b100 (13.6px) | all_tex / ctr / out | 30.4 / 38.3 / 27.5% | 49.4 / 57.6 / 46.3% | 3.5 / 3.5 / 3.4% | 29.1 / 25.6 / 30.5% | 0.7 / 0.1 / 0.9% | 1.03 | 35.00 |
| medium-b100 | near_av (4-16 / 4-32) | 43.5 / 43.3% | 65.7 / 62.8% | 2.1 / 2.6% | 17.0 / 18.0% | 0.4 / 0.3% | 0.60 | 27.36 |
| medium-perf25 (13.6px)| all_tex / ctr / out | 29.8 / 34.6 / 28.1% | 50.0 / 52.9 / 48.9% | 3.5 / 4.9 / 3.0% | 26.3 / 29.1 / 25.3% | 0.4 / 0.2 / 0.5% | 1.00 | 30.71 |
| medium-perf25 | near_av (4-16 / 4-32) | 43.3 / 44.4% | 76.7 / 69.7% | 3.3 / 5.1% | 6.7 / 12.1% | 0.0 / 1.0% | 0.61 | 3.22 |
| fast-b100 (45.4px) | all_tex / ctr / out | 11.2 / 16.5 / 9.3% | 23.1 / 31.2 / 20.2% | 2.0 / 1.2 / 2.3% | 59.4 / 54.0 / 61.2% | 0.7 / 0.1 / 0.9% | 31.77 | 89.23 |
| fast-b100 | near_av (4-16 / 4-32) | 16.2 / 16.8% | 30.6 / 31.3% | 0.5 / 0.4% | 57.0 / 55.5% | 0.5 / 0.3% | 24.60 | 44.60 |
| fast-perf25 (45.1px) | all_tex / ctr / out | 9.5 / 16.1 / 7.1% | 17.1 / 28.5 / 13.1% | 2.2 / 3.6 / 1.8% | 64.4 / 49.6 / 69.7% | 0.3 / 0.2 / 0.4% | 40.59 | 92.76 |
| fast-perf25 | near_av (4-16 / 4-32) | 26.7 / 16.2% | 33.3 / 27.3% | 0.0 / 0.0% | 36.7 / 50.5% | 0.0 / 0.0% | 1.88 | 47.84 |

*Flat `fog/sky` (`13.9%` px) has `95.4–98.1%` `mv~0` (0.0% of MSE, ~85 dB).*
**Perspective lattice aliasing & screen-map cliff (`slow-b100`):** The ground texture repeats on a checkerboard world lattice `(±0.5,±0.5), (±1,0), (0,±1)` world units (2D autocorr `+0.36` at `(0.5,0.5)` vs `-0.04` at `(0.5,0)`). In screen px its min period `P_min(y)` shrinks with perspective from **73.4 px** (`y=100`) -> **26.6 px** (`y=500`) -> **15.8 px** (`y=650`) -> **7.6 px** (`y=800`). Fixed `11–15 px` only captures `y~700–830` (`4.4%` overall, `18.7%` in `y=810–900`); unprojecting `mv-true` to world space proves **84.7%** of all `err>5px` cells on `slow-b100` (**89.9%** in `y=540–810`, **71.2%** on the 1-ring; random baseline `25.1%`) land within `0.20` units of a wrong stud lattice period (`slow-perf25`: 84.6%, `med`: 82.7%/82.4%, `fast`: 74.1%/69.5%). Failure clusters sharply below `y=540` once `P_min < ~25 px` enters the search range:

| `slow-b100` Y-band | `P_min` (px) | `err<=1px` | `err>5px` | `11-15px` | `out` PSNR | `mix` PSNR | Share of Total MSE |
|---|---:|---:|---:|---:|---:|---:|---:|
| `y=0–270` (near cam) | 53–80 | 67.9% | 3.7% | 0.1% | 46.2 dB | 50.1 dB | **1.4%** |
| `y=270–540` (mid-near) | 27–50 | 73.6% | 9.0% | 0.1% | 40.3 dB | 51.3 dB | **5.0%** |
| `y=540–810` (mid-far) | 8–24 | 47.8% | 45.0% | 7.0% | **28.5 dB** | 40.3 dB | **73.1%** |
| `y=810–900` (far) | 4–8 | 21.2% | 60.6% | 18.7% | **30.6 dB** | 33.1 dB | **15.9%** |

Across X (`4 cols`), `y=540–810` fails uniformly (`42–48%` `err>5px`); `y=810–900` peaks on outer left/right (`80%/89%` `err>5px`, `31%/22%` in `11–15px`).

## 2. Synthesis vs Vector-Error Attribution
Clean textured ground (`81.9%` px) split by local bilinear MV error (`wMV`/`wTR` = symmetric bilinear warp using `mv`/`true`):

| Case | Clean-G `<=1px` (`%px`/`%MSE` / `out` / `wMV` / `wTR` / `mix`) | Clean-G `>1px` (`%px`/`%MSE` / `out` / `wMV` / `wTR` / `mix`) | Avatar+Halo `%MSE` | HUD `%MSE` |
|---|---|---|---|---|
| slow-b100 | 45.4% / **1.9%** / **47.2** / 50.5 / 50.6 / 43.6 dB | 36.5% / **93.7%** / **29.3** / 28.3 / 43.9 / 38.2 dB | 4.4% | 0.0% |
| slow-perf25 | 47.4% / **2.2%** / **47.6** / 50.9 / 51.2 / 44.0 dB | 34.5% / **89.9%** / **30.1** / 29.6 / 43.6 / 37.8 dB | 7.8% | 0.1% |
| medium-b100 | 38.3% / **2.2%** / **43.7** / 51.5 / 51.6 / 33.7 dB | 43.6% / **91.1%** / **28.0** / 27.4 / 42.8 / 29.9 dB | 4.5% | 2.3% |
| medium-perf25| 37.3% / **0.9%** / **47.1** / 52.7 / 52.8 / 34.4 dB | 44.5% / **88.0%** / **28.1** / 28.4 / 42.7 / 29.7 dB | 4.8% | 6.3% |
| fast-b100 | 17.1% / **3.9%** / **34.3** / 47.2 / 47.3 / 26.2 dB | 64.8% / **86.8%** / **26.6** / 26.4 / 38.7 / 26.3 dB | 2.7% | 6.6% |
| fast-perf25 | 10.0% / **0.7%** / **38.8** / 51.1 / 51.2 / 26.8 dB | 71.8% / **89.9%** / **26.4** / 26.6 / 39.1 / 26.2 dB | 3.0% | 6.4% |

- When 3x3 neighbor cells are all `<=1px`, `slow-b100` reaches **49.92 dB** (beats `wTR` 49.64 dB; `0.5%` of MSE). Synthesis itself is accurate; **~94% of `slow-b100` total MSE comes from wrong vectors** (`16.8%` from `11–15px`, `76.9%` from other aliased shifts).

## 3. Grey Mush (8x8 Local Luma Contrast `std_out / std_truth < 0.7`)
Textured ground blocks (`std_truth>=3`): on `slow-b100`, **5.6%** of blocks drop `<0.7x` (`slow-perf25` 7.0%, `med` 10.6%/14.1%, `fast` 24.4%/33.8%; `mix` is 13.7%/45.9%/60.5%). `95.2%` of `slow-b100` mush lies in `y>=540` (`14.2%` of frame MSE).
- **Vectors in `slow-b100` mush blocks:** **92.4%** have `err>2px` (`15.4%` in `11–15px`), **0.0%** are zero vectors, **92.2%** have **mixed 3x3 neighbors** (`std(mv)>1.5px`; `99.5%` on `slow-perf25`). Only `5.7%` have `err<=1px`.
- **Not a crossfade fallback:** in mush blocks, `RMSE(out, mix)=8.87` vs `RMSE(mix, truth)=3.54`, and `out` is **flatter than `(a+b)/2`** (`mean std`: `truth=8.70`, `mix=7.05`, `warp_a=7.46`, `warp_b=7.40`, `warp_mv=5.32`, **`out=5.10`**; `|warp_a-warp_b|=11.97`). Interpolating between right and ±1-stud-aliased neighbor MVs produces half-period shifts so `warp_a` and `warp_b` **destructively interfere (anti-phase)** into flat grey. (Non-mush aliased blocks keep contrast `med ratio=0.91` but shift studs out-of-phase vs `truth`, driving **80.2%** of frame MSE.)

## 4. Avatar Halo (4–16 px Ring Around Silhouette)
Avatar `x=[853..1066], y=[426..731]`; swinging arms (`a^b`, 2054 px) sit at `y=[487..619]`. `bg->av` = static avatar edge (`<=16px` inside) with `|mv|>1px`; `av->bg` = outside 4–16px ring (`|true|>=1.5px`) with `|mv|<0.5px`.

| Case | Ring 4-16 `out`/`mix` (all) | Clean 4-16 `out`/`mix` (excl. arms) | Ring 0-4 `out` (all/clean) | Ring `<=1px` (`|tr|>=1.5`) | `av->bg` (`|mv|<0.5`) | `bg->av` edge / core (`|mv|>1`) |
|---|---:|---:|---:|---:|---:|---:|
| slow-b100 | 39.4 / 30.5 dB | 43.7 / 46.7 dB | 28.3 / 40.3 dB | 90.9% | **1.2%** | **24.4%** / 9.1% |
| slow-perf25 | 36.4 / 30.5 dB | 42.0 / 46.7 dB | 23.7 / 40.9 dB | 100.0% | **0.0%** | **4.8%** / 0.0% |
| medium-b100 | 30.8 / 28.6 dB | 31.4 / 33.3 dB | 25.8 / 31.3 dB | 59.8% | **0.0%** | **39.5%** / 17.9% |
| medium-perf25 | 31.6 / 28.6 dB | — | 24.4 / — | 68.8%* | **3.1%*** | **8.1%** / 0.0% |
| fast-b100 | 26.8 / 26.1 dB | 26.8 / 28.1 dB | 24.4 / 26.1 dB | 29.6% | **0.4%** | **32.8%** / 6.9% |
| fast-perf25 | 27.3 / 26.1 dB | — | 23.4 / — | 34.4%* | **0.0%*** | **8.1%** / 0.0% |

*\*`medium-perf25`/`fast-perf25` ring accuracy & `av->bg` measured on full 4–16 px ring (`|true|>=1.0px`).*

- **Bleed direction:** **Background vectors bleed INTO the avatar edge** on `b100` (`24–40%` of static edge cells have `|mv|>1px`, vs `5–8%` on `perf25`); **avatar zero vectors do NOT bleed into the background** (`0.0–1.2%`). On `slow-b100`, static torso/head edges are clean (`43.7 dB`), and total halo+avatar error is only `4.4%` of frame MSE (mostly swinging-arm tearing in `0–4 px`).

## 5. Visual Evidence (`slow-b100`, `truth | out | |out-truth|x4 | (a+b)/2`)
- **Worst outer ground (`r>=0.70`, 320,672 256x256, 27.2 vs 34.0 dB mix):** [r2-slow-b100-worst-outer.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-worst-outer.png) — bright grid islands in `|out-truth|x4` show ±1-stud phase jumps + grey-mush seams.
- **Worst centre-ground mush (`r<0.55`, 512,640 256x256, 26.7 vs 34.8 dB mix, 19.8% mush):** [r2-slow-b100-worst-ctr-mush.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-worst-ctr-mush.png) — blocky mosaic tearing right inside `r<0.55`.
- **Avatar halo (816,408 288x340, 33.2 vs 31.2 dB mix):** [r2-slow-b100-avatar-halo.png](file:///D:/flowscale/flowscale-hub/research/r2-slow-b100-avatar-halo.png) — spotless static torso/head, stairstepped swinging arms, and stud-aliasing speckles starting below the ankles (`y>600`).

## 6. Root Cause, Hypothesis Verdict & Implied Fix
- **Hypothesis verdict:** **CONFIRMED for wrong-period aliasing, CONTRADICTED for zero vectors.** `84.7%` of `slow-b100` `err>5px` ground cells (`89.9%` in `y=540–810`) snap to exact world-space stud lattice shifts, causing **93.7%** of frame MSE. Zero vectors on textured ground are **0.8%** (`0.1%` MSE) — they occur only in flat fog/sky (`95%`, 0% MSE).
- **Root cause:** Below `y=540`, perspective shrinks the repeating stud lattice period `<25 px`, placing identical neighboring studs inside the motion search range. With weak motion-magnitude / smoothness regularization (and smaller 4x4 cells in `b100` vs 16x16 in `perf25`), FlowScale locks onto huge ±1-stud jumps (`10–45 px`) even when true motion is `3–6 px`. At slow speed, `(a+b)/2` is still in-phase (`40–44 dB`), so wrong-period warps crater PSNR by `-6` to `-12 dB`; at fast speed, `(a+b)/2` already collapses (`26.3 dB`), so even `23%` accurate cells beat crossfade.
- **Implied fix:** (1) Add a **small-motion / smoothness preference & periodic-ambiguity detector** (compare best vs 2nd-best local cost minima / neighbor median; when multiple minima tie within epsilon, prefer the minimum-displacement or spatially smooth candidate rather than arbitrary ±1-period jumps); (2) **enforce stronger spatial regularization / median filtering** across flow cells (`b100` trails `perf25` by `-0.9 dB` because finer 4x4 cells alias independently and bleed into avatar edges); (3) **confidence-gated blend fallback** when `|warp_a - warp_b|` or 3x3 MV variance spikes (eliminates anti-phase grey mush).
