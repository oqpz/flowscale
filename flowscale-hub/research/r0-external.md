# External designs (Claude, 2026-11-22) — sources: alternativeto.net/software/lossless-scaling, gpuopen FidelityFX docs
- Only FG alternatives: lsfg-vk (source-available Linux LSFG port, no algorithm docs public), OptiScaler (wraps FSR3 FG).
- AMD FidelityFX Optical Flow 1.1 (open): luminance + 6 downscaled levels (7 total, SPD). Fixed 8x8 blocks, SAD cost.
  7 iterations of search -> filter -> upscale; each level's search is CENTRED on the upscaled previous-level vector
  (small window), so fine levels cannot jump to a wrong period. Upscale: vector x2, then choose among 4 candidates
  (own + 3 neighbours) by 4x4 SAD. Filter: from a 3x3 group keep the vector with minimum sum of differences to the
  others (vector median) -> spatial coherence. Max motion 512 px. Scene change: 9-bin luma histogram.
- AMD FidelityFX Frame Interpolation: disocclusion masks per direction drop the reprojection direction that is
  occluded (single-source sampling, not a blend); colour blended by masks + colour similarity; holes filled by an
  inpainting pyramid (closest colours). HUD: uses a HUD-less back buffer when available.
- Relevance to the Roblox stud collapse: a 13 px period is ~3.25 px at FlowScale's 1/4 luma level, so FlowScale's
  +-17 wide search at that level contains ~10 equal-cost minima per axis; with a smaller-|v| tie-break this picks
  wrong periods / zero. A deep pyramid where coarse levels average the studs away (period < 1 px at 1/8+) gives a
  coherent camera-motion seed, and +-small refinement around it cannot alias.
