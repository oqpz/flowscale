# Step 1 task state
Agreed to C1 amendments/order; signoff has 17 lines. ONLY motion_est, motion_smooth, lib.rs changed in production.
Original source snapshot: patches/s1-before. No git metadata exists here.
Same-session baseline GPU (ms): Balanced/100 1.691, Balanced/50 1.720, Performance/25 1.276, Low/25 0.690.
First candidate GPU (ms): 1.632, 1.572, 1.132, 0.680; all delta gates passed.
Known-translation GPU test and unique-center weighted medoid passed. Periodic pan failed 80/1936 at full scale; raw was correct, border uniqueness let invalid border anchors override interior in smoothing. Added censored-U rejection; verification pending.
Exact fgbench command failed on write denial to D:/flowscale-ab; interrupted its robocopy retries. Workspace-local copy retains truth/metrics/baseline; destinations inside target/fgbench-s1, adds nested-workspace isolation and bench exit checks. First local run compiling at fgbench/20261122-143042.
Next: periodic verification; collect local all-six quality, iterate within Step 1, then workspace tests/clippy/GPU/Graphify and s1.diff. Never move baseline or weaken assertions.

Final candidate: all evaluated integer candidates contribute U; 2px shortlist basin exclusion vs 1px fine basin; unknown/clipped basins stay low U; subpixel cannot promote U. History near-ties require support, and min length now follows the neighbor-anchor check.
Final frozen run: fgbench/20261122-144917, s1-final-driver.log, session 85708. Earlier r1/r2 were interrupted after orbit diagnostics (33.29/34.56 and 33.32/34.51 slow b100/perf25), not complete six-fixture results.
Final workspace/clippy sequence session 42677; workspace-final.log filters stage2_dark_pill_midpoint and separately runs activation. Activation passed via the built debug binary, GDI fallback (WGC service unavailable, DXGI access denied), log s1-live-final.log.
Final release test build session 34453. Run final four GPU timings after the quality suite finishes to avoid contention. Initial two Clippy precedence warnings in test data fixed with parentheses, no assertion changes.
Graphify update attempted: Python314 has no graphify module; both wrappers point at that interpreter. Baseline SHA256 7364402cc0807ef07d33f327de1fd5d443a6163201669e24f2b751f8a0fd39ac.
