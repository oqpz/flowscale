**1. Lock scroll phase across the list body.** In C17 `frame_interp.hlsl:151–287` and exp8 `:168–304`, the nearest-cell anchor changes every ~4 px. The `d00..d11` weights drop vectors ≥2 px away. Repair and projected-flow picks then switch vectors per pixel. A single glyph can sample several scroll phases. Bad-warp fallback mixes both unshifted rows at α=.5. That explains the doubles and is the first slicing suspect.

C17 `:295–365,523–585` adds static-edge, layer-separation and white-spill pins. Exp8 `:334–410,641–703` adds hard still/layer/third-vector/endpoint switches. `PairError` needs two matching axial neighbors, so a stroke can pass where its AA edge fails. `layerFront` bypasses separation and the final pin only on passing pixels. White-spill is conditional, so test it separately from the grid seams.

**Smallest fix.** At exp8 `:156` or C17 `:139`, branch on a verified list-body region shared across rows and glyphs. Exclude fixed chrome and an independently verified cursor region. Use one signed `dy` everywhere inside, including on a one-sided tap. `lo` and `hi` are the list viewport’s valid pixel-center UV bounds.

```hlsl
if (scrollBody && (scrollFit || scrollCut)) {
    if (scrollCut) { OutputFrame[tid.xy] = PrevFrame.Load(int3(tid.xy, 0)); return; }
    float2 v = float2(0.0f, dy / float(FrameSize.y));
    float2 p = uv - Alpha * v, q = uv + (1.0f - Alpha) * v;
    float a = all(p >= lo) && all(p <= hi) ? 1.0f - Alpha : 0.0f;
    float b = all(q >= lo) && all(q <= hi) ? Alpha : 0.0f;
    OutputFrame[tid.xy] = a + b > 0.0f
        ? (a * PrevFrame.SampleLevel(LinearClamp, p, 0) + b * CurrFrame.SampleLevel(LinearClamp, q, 0)) / (a + b)
        : PrevFrame.Load(int3(tid.xy, 0));
    return;
}
```

**Gate.** Exp8 `global_motion.hlsl:213–217` and `frame_interp.hlsl:322–334` can all veto real scroll. `w<1.5` measures changed *informative samples*. Moving scenery can push it over half, raise the residual above `.3×`, make `s>0` win, and remove the two near-zero cells. Stride-3 taps can also count one clamped border cell twice. Give scroll its own confidence. Require a unique near-vertical match across distinct label bands plus stationary menu chrome or explicit menu state. Full-screen UI without chrome needs the latter for a hard gameplay exclusion. Pure vertical pans can produce identical pixel evidence. Risk of the body warp is dragging the visible 3D backdrop through text gaps.

**2. Search signed shifts across the height.** At `global_motion.hlsl:141–195`, replace the 18 seeds after replay. Summed `abs(dx)` loses polarity and column identity. A same-coordinate changed-column mask can discard the destination stroke. Repeated arrows and separators still alias at row pitch. Keep signed gradients at their x coordinates and score changed, textured anchors against unrestricted destination rows. Penalize lost overlap.

```hlsl
RWTexture2D<float> ScrollCost : register(u2); // (2*Hq-1, 1)
groupshared float3 scrollSum[128];
float2 GradX(int2 p) {
    return LumaPair.Load(int3(p + int2(1,0),0)) - LumaPair.Load(int3(p - int2(1,0),0));
}
[numthreads(128,1,1)]
void scroll_coarse(uint3 g : SV_GroupID, uint lane : SV_GroupIndex) {
    uint w,h; LumaPair.GetDimensions(w,h); // host skips w<3
    int d = int(g.x) - int(h) + 1;
    float3 s = 0;
    for (uint i=lane; i<512; i+=128) {
        uint z=(i+1u)*747796405u; z^=z>>16;
        float2 j=(float2(z&255u,(z>>8)&255u)+0.5f)/256.0f;
        int2 p=int2((float2(i%32u,i/32u)+j)*float2(w-2u,h)/float2(32,16))+int2(1,0);
        float2 a=GradX(p); if (abs(a.x)<0.035f || abs(a.x-a.y)<0.025f) continue;
        s.z++; int2 q=p+int2(0,d); if (q.y<0 || q.y>=int(h)) continue;
        s.x+=saturate(abs(a.x-GradX(q).y)/0.12f); s.y++;
    }
    scrollSum[lane]=s; GroupMemoryBarrierWithGroupSync();
    for (uint k=64; k>0; k>>=1) {
        if (lane<k) scrollSum[lane]+=scrollSum[lane+k];
        GroupMemoryBarrierWithGroupSync();
    }
    s=scrollSum[0];
    if (lane==0) ScrollCost[g.xy]=s.y>=max(32.0f,0.5f*s.z) ? (s.x+0.35f*(s.z-s.y))/s.z : 2.0f;
}
```

`lib.rs:2052–2094` dispatch after luma, including first pair without history. `scroll_coarse=(2Hq−1,1,1)` or 539 groups at 1080p. Pick 3 minima ≥3 quarter rows apart with `(1,1,1)`. Append 27 fine hypotheses at `h=893..919` with `s=0; t=float2(0,4.0f*seedY[(h-893u)/9u]+float((h-893u)%9u)-4.0f);`. Fine `(29,1,1)`, camera coarse `(381,1,1)`, resolve `(1,1,1)`. Keep a separate scroll winner. Verify full-res signed gradients both ways, support across distinct label bands, and a margin over the best different shift. Risk is sparse anchors or coarse alias dropping the true seed. Thresholds above are starting values.

**3. Cut confirmed snaps.** A 300+ px step alone cannot distinguish a snap from fast tweening. Classify once per pair after scroll fit and before interpolation using a known snap signal, or treat insufficient overlap and ambiguous peaks as a cut policy inside the confirmed menu. Keep Prev in the list until Curr’s real timestamp. Keep world FG when available. A cut deliberately holds until the jump.

**4. Attribute HOLDs before changing pacing.** Exp8 `:409` directly returns a real tap. Both builds can approach Curr through disocclusion (`C17 :427`, exp8 `:545`). Static pins target a crossfade, and `nearestReal` is 50/50 at α=.5. Separately, C17 core `lib.rs:2752,2776–2798,2892–2906` can skip FG or leave the last display frame up. Correlate source ID, α, drop reason, displayed PresentMon time and pixel phase. A valid 2× scroll pair should step `.5,.5`. Shader phase repair cannot recover a missed display slot.

Read-only. Graphify wrapper lacked its module. Replay and proposed HLSL remain unverified. Use `fg_menu.rs:303–360` vgrad and phase at `perf100`, with moving `MENU_BG`, plus the real clip and a vertical gameplay pan.

