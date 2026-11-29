# D3 Critique (Gemini): Flat-Segment Proposal vs Real Code

## 1. Diagnosis: Partial Agree, Missed Half of Cause
- **Agree**: `frame_interp.hlsl` not main fault. Flat layers have `diff<=0.025`, so `L412` skips uncovered snap and `ProjectFlow` (`L107`) ranks by `|p-q|` (~0 for wrong flat vector). Bad flow field is real bug.
- **Disagree / Missed**:
  - `motion_smooth.hlsl` not "SAD median". It 3x3 mode filter (`L104-131`), breaks flat `0==0` tie via `candSad < centerSad*0.85+0.002` (`L138`).
  - **Missed `motion_est.hlsl` fine pass + `global_motion`**: at `flick` (-41 px), `searchRad=8` and coarse local (`±21`, `L382`) miss -41; flat cells hit `sad<=0.005` on wrong match, skipping `useHistory` (`L623`) & group consensus (`L756`). Worse, `L697` (`globalSad <= bestFineSad*1.1+0.01`) overwrites exact `(0,-41)` on horizontal head-top edge with `globalSeed = s*v_prev+t ≈ (+40,-41)` (yaw `tx` slides along flat edge, `globalSad==0`, `zeroSad` huge). That where `(39,-41)` born, not just coherence.
  - **Missed `DenseFlowGuide` (`lib.rs:1991,2135-2160`)**: at `b100` (`pct=100, radius=8`), est/smooth/coherence ALL run on **8 px guide cells**, then `motion_refine.hlsl` upsamples 8->4 px only if `PatchSad>0.015` (`L52`). `COHERENCE_JUMPS=[8,4,2,1]` (`lib.rs:1404`) = **64,32,16,8 px**; Jump 8/4 puts 6-8 of 9 taps on ground -> ground always wins unweighted luma-only medoid (`motion_coherence.hlsl:49,120`).

## 2. Concrete Failure Cases of Proposal
1. **Wrong grid / history split (`lib.rs:2068,2112,2136-2160`)**: after coherence at `b100` is 8 px guide (`R=8` = 64 px), not 4 px flow. Putting pass after `motion_refine` (4 px) misses `guide.motion_srv`, so next frame `motion_history` + `global_motion` stay poisoned. At `b50`/`b25`, `R=8` explodes to 64/128 px.
2. **Blended edge mean kills own lookup**: edge cell (`range>0.1`) straddles avatar+ground; mean colour 50/50 blend (yellow+grey -> RGB dist ~0.35 >> `dc=0.06`), so flat interior rejects own boundary cells.
3. **Axis-only x/y normal breaks diagonals & rotating arms**: arms rotate ±25°, hulls/shoulders diagonal; splitting x-only/y-only feeds bogus `(39,-41)` tangential x into vertical-gradient median and assumes rigid translation.
4. **Zero-SAD HUD guard fails both ways**: moving flat torso wider than shift (`orbit_slow`/`medium`) overlaps self -> `zeroSad==0==min` -> **freezes moving avatar**. Translucent HUD (`hud_panel`) has moving bg -> `zeroSad!=min` -> **drags HUD onto world**.
5. **No connectivity across `R=8`**: jumps gaps between same-colour parts (two arms, arm/head, sky split by pillar/ship). Fog-flattened studs (`range<0.02`) merge into wrong segments.
6. **Shader cost / spill**: `(2R+1)^2=289` neighbours per flat cell cannot fit weighted median in `cs_5_0` regs without local-mem spill + needs prepass for cell mean/range. Sky/board frames (>50% flat) blow iGPU budget (`0.05-0.1ms` way too low).

## 3. Better / Simpler Alternative (Zero New Passes)
Fix poisoning at source before `motion_refine.hlsl`, so `guide.motion_srv` + all flow scales benefit:
1. **`motion_coherence.hlsl:75-130,185-206` (`lib.rs:2136`) — Bilateral + structure-weighted medoid**:
   - Sample 4-tap bilinear cell-mean RGB + 4-tap luma span per stencil tap (averages 13 px studs so periodic ground stays `w_col≈1`; yellow avatar vs grey ground gives `w_col≈0`).
   - Weight medoid votes (`L123-124`) by `w_col * w_struct` (`w_struct = 0.1 + saturate(span/0.05)`): blocks ground at Jump 8/4, lets locked avatar corners/edges (10x vote over flat interior, since `sadConf=1` on flat cells at `motion_est.hlsl:779`) flood flat interiors across Jump 4/2/1. Scale `Lambda` (`L185,200`) by `sum_other_w_col/8`.
   - Use RGB L1 in `SadPair` (`L49-63`, like `motion_refine.hlsl:26`) to stop isoluminant bleed.
2. **`motion_est.hlsl:697` — Stop `global_motion` tie-hijack**: allow `globalSad <= bestFineSad*1.1+0.01` tie-override only when `dot(fineOffset,fineOffset) <= searchRad*searchRad` (actual near-zero periodic alias); else require strict win (`globalSad < bestFineSad*0.85`).
3. **`motion_smooth.hlsl:138` — Colour-gate flat tie-break**: require cell-mean RGB close before `0 < 0.002` replaces flat cell with neighbor mode.

## 4. `fgbench.ps1` Keys That Show Regressions (tol: 0.10 dB / 0.010 contrast)
- **Avatar freeze / arm break / flick**: `orbit_{slow,medium,fast,flick}.{b100,b50,b25,perf25,low25}.{avatar,halo,centre,all,worst}`
- **HUD drag (translucent/static)**: `quality.*.{hud_panel,hud_box,hud_slight,crosshair,scene}`, `orbit_*.*.hud`, `ship.*.hud`
- **Diagonal/thin geometry + flat board**: `ship.{b100,b50,b25,perf25,low25}.{ship,lines,board,all,worst}`
- **Fogged studs / periodic coherence**: `orbit.*.{outer,contrast,all,worst}`, `orbit_*.*.{outer,contrast}`, `spikes.*.{4,8,16,32,overall,worst}`
- **Shaded real game & worst-case**: `real.{b100,b50,b25,perf25,low25}`, `breakdown.{b100,b50,perf25,low25}.{worst,p10,median}`
- **Blind spot**: `fgbench.ps1` has no GPU-time gate; also check `balanced_1080p_motion_interp_timing` (`lib.rs:3270`) / `FLOWSCALE_EMULATE_IGPU` for register spill.
