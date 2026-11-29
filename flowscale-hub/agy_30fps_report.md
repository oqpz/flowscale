# 30 FPS DXGI vs WGC Frame-Generation Analysis (p30-120022)

**Hypothesis ("phantom/superseded DXGI captures cause the stalls/jumps"):** **Confirmed for jumps & pacing drift; nuanced for long display stalls.** DXGI has 227 PHANTOM + 199 superseded captures (WGC: 0 PHANTOM, 3 superseded), driving **20/24 (83.3%)** of DXGI jumps (`disp` or `cont > 25 ms`) within ±3 outputs of PHANTOM/AFTER-SKIP (**23/24 = 95.8%** including `superseded>0`). Long display stalls (`disp > 25 ms`) are rare in both (DXGI 4, WGC 3). DXGI has **2,067** `>2 ms` content-vs-display mismatches vs **6** in WGC: only **52.2%** sit within ±3 outputs of PHANTOM/AFTER-SKIP because 1 Hz PHANTOM bursts poison the pacer's smoothed `interval` (median 15.4 vs 16.67 ms → ~64.8 FPS), creating downstream drift on REAL-NEW outputs.

## 1. Capture Classification (30 s scored window)
| Run | Total | REAL-NEW (step=1) | PHANTOM (step=0) | AFTER-SKIP (step≥2) | Superseded (ev/sum) | Output FPS |
|---|---:|---:|---:|---:|---:|---:|
| 30-dxgi-1 | 979 | 900 | 79 | 0 | 68 / 68 | 65.07 |
| 30-dxgi-2 | 975 | 900 | 75 | 0 | 64 / 64 | 64.73 |
| 30-dxgi-3 | 972 | 898 | 73 | 1 | 66 / 67 | 64.53 |
| 30-wgc-1 | 899 | 898 | 0 | 1 | 1 / 1 | 59.83 |
| 30-wgc-2 | 900 | 900 | 0 | 0 | 0 / 0 | 59.93 |
| 30-wgc-3 | 898 | 896 | 0 | 2 | 2 / 2 | 59.77 |

## 2. Pacing & Content Errors: Near (±3 outputs of PHANTOM/AFTER-SKIP) vs Elsewhere
| Backend / Scope | Transitions | disp >25 ms | cont >25 ms | Jump (either >25 ms) | Mismatch >2 ms |
|---|---:|---:|---:|---:|---:|
| DXGI Near (±3) | 1,808 (31.0%) | 1 (25.0%) | 20 (90.9%) | 20 (83.3%) | 1,080 (52.2%) |
| DXGI Elsewhere | 4,019 (69.0%) | 3 (75.0%) | 2 (9.1%) | 4 (16.7%) | 987 (47.8%) |
| WGC Near (±3) | 21 (0.4%) | 3 (100%) | 3 (50.0%) | 3 (50.0%) | 3 (50.0%) |
| WGC Elsewhere | 5,362 (99.6%) | 0 (0.0%) | 3 (50.0%) | 3 (50.0%) | 3 (50.0%) |

Per-run DXGI jumps (near/far): `dxgi-1` 5/1, `dxgi-2` 6/2, `dxgi-3` 9/1; `>2 ms` mismatch: 389/344, 358/340, 333/303. Adding `superseded>0` anchors lifts DXGI near share to **23/24 (95.8%)** jumps and **1,420/2,067 (68.7%)** mismatches. WGC's 3 elsewhere jumps are 1 dropped output/run (`cont=33.3 ms`).

## 3. Periodicity of DXGI PHANTOM & Superseded Events
**No ~3 s period; exact 1.0 s periodic bursts.** Every 1.0 s, DXGI emits a ~0.4 s burst of 2–4 PHANTOM captures (max gap 1.008 s; 0 gaps ≥1.2 s) and 1–3 `superseded>0` events (within-burst <0.1 s, between-burst 0.8–1.0 s). WGC has 0 PHANTOM and 3 `superseded` events total (single gap 20.14 s in `wgc-3`).

| DXGI Event (n gaps) | [0,0.1)s | [0.1,0.3)s | [0.3,0.5)s | [0.5,0.8)s | [0.8,1.0)s | [1.0,1.2)s | ≥1.2 s | p50 / mean |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| PHANTOM (224) | 5 | 104 | 26 | 85 | 3 | 1 | 0 | 0.408 / 0.396 s |
| Superseded>0 (195) | 81 | 23 | 2 | 12 | 73 | 4 | 0 | 0.236 / 0.455 s |

## 4. Timestamp Quality: `captured - game present_end` (ms)
| Backend & Class | n | min | p05 | p25 | p50 | mean | p75 | p95 | max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| DXGI REAL-NEW | 2,698 | -0.10 | 1.44 | 1.63 | 1.75 | 2.61 | 2.30 | 6.86 | 22.33 |
| DXGI PHANTOM | 227 | 2.01 | 5.19 | 9.09 | 18.10 | 17.67 | 25.50 | 31.74 | 33.17 |
| WGC REAL-NEW | 2,694 | 1.04 | 1.63 | 3.77 | 5.73 | 6.19 | 7.88 | 13.05 | 22.00 |

DXGI REAL-NEW timestamps are tighter than WGC (p50 1.75 vs 5.73 ms; 1 negative at -0.10 ms), while DXGI PHANTOM captures span the full 33.3 ms game-frame interval (p50 18.10 ms, max 33.17 ms), consistent with mid-frame desktop re-acquisitions.
