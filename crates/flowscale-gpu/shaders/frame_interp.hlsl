// Clean-room bidirectional motion-compensated frame interpolation with occlusion & static-UI protection (cs_5_0).
cbuffer InterpParams : register(b0)
{
    uint2 FrameSize;
    float Alpha;       // interpolation factor in [0, 1]
    float UiThreshold; // static-UI confidence threshold (0 disables)
    uint RecoverEndpoint; // Performance motion field
    uint UseOutlineMask;
    uint SmoothFastTurns;
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> MotionVectors : register(t2);
Texture2D<float> OcclusionMask : register(t3);
Texture2D<uint> ProjectedFlow : register(t4);
Texture2D<float4> GlobalModel : register(t5); // texel 0 stores camera, texel 1 scroll, texel 5.w the w=3 fit ratio
Texture2D<uint4> OutlineMask : register(t6); // StaticOutline's axial walks, exact (outline_classify/reach)
Texture2D<float> HudPanel : register(t7); // 1 inside a see-through HUD panel (hud_panel)
RWTexture2D<uint> Projection : register(u1);
RWTexture2D<float4> OutputFrame : register(u0);
SamplerState LinearClamp : register(s0);

// CPU Vulkan trades boundary-repair searches for a bounded bilinear warp.
[numthreads(8, 8, 1)]
void cpu(uint3 tid : SV_DispatchThreadID)
{
    if (any(tid.xy >= FrameSize)) return;
    float4 p = PrevFrame.Load(int3(tid.xy, 0));
    float4 c = CurrFrame.Load(int3(tid.xy, 0));
    if (Alpha <= 0) { OutputFrame[tid.xy] = p; return; }
    if (Alpha >= 1) { OutputFrame[tid.xy] = c; return; }
    float4 direct = lerp(p, c, Alpha);
    float3 delta = abs(p.rgb - c.rgb);
    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);
    float2 motionPixels = MotionVectors.SampleLevel(LinearClamp, uv, 0);
    if (max(delta.r, max(delta.g, delta.b)) < 0.002f && dot(motionPixels, motionPixels) < 0.25f)
    {
        OutputFrame[tid.xy] = direct;
        return;
    }
    float2 motion = motionPixels / float2(FrameSize);
    float confidence = saturate(OcclusionMask.SampleLevel(LinearClamp, uv, 0));
    float4 warped = lerp(
        PrevFrame.SampleLevel(LinearClamp, uv - motion * Alpha, 0),
        CurrFrame.SampleLevel(LinearClamp, uv + motion * (1.0f - Alpha), 0), Alpha);
    OutputFrame[tid.xy] = lerp(direct, warped, smoothstep(0.2f, 0.7f, confidence));
}

float4 AxialLumaDelta(Texture2D<float4> frame, float2 uv, float2 texel, float centerLuma)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float rx = dot(frame.SampleLevel(LinearClamp, uv + float2(texel.x, 0.0f), 0).rgb, luma);
    float lx = dot(frame.SampleLevel(LinearClamp, uv - float2(texel.x, 0.0f), 0).rgb, luma);
    float dy = dot(frame.SampleLevel(LinearClamp, uv + float2(0.0f, texel.y), 0).rgb, luma);
    float uy = dot(frame.SampleLevel(LinearClamp, uv - float2(0.0f, texel.y), 0).rgb, luma);
    return float4(rx, lx, dy, uy) - centerLuma;
}

// Protect opaque and semi-transparent/anti-aliased HUDs via axial luma gradient agreement.
float StationaryHudMask(float2 uv, float2 invFrame, float3 linearPrev, float3 linearCurr,
    float staticDiff, float diff, float uiGate, bool protectFlatInterior, bool requireEdge)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float4 pAxial = AxialLumaDelta(PrevFrame, uv, invFrame, dot(linearPrev, luma));
    float4 qAxial = AxialLumaDelta(CurrFrame, uv, invFrame, dot(linearCurr, luma));
    float2 gPrev = pAxial.xz - pAxial.yw;
    float2 gCurr = qAxial.xz - qAxial.yw;
    float4 pMagnitude = abs(pAxial);
    float4 qMagnitude = abs(qAxial);
    float cPrev = max(max(pMagnitude.x, pMagnitude.y), max(pMagnitude.z, pMagnitude.w));
    float cCurr = max(max(qMagnitude.x, qMagnitude.y), max(qMagnitude.z, qMagnitude.w));
    float edge = min(length(gPrev), length(gCurr));
    float gradErr = length(gPrev - gCurr) / (length(gPrev) + length(gCurr) + 0.02f);

    float diffThresh = min(UiThreshold, 0.025f);
    float contrast = max(cPrev, cCurr);
    float staticSteady = (staticDiff < 0.004f) ? 1.0f : saturate(1.0f - staticDiff / max(contrast * 0.35f, 0.005f));
    // Opposing edges cancel the centered gradient of thin opaque lines.
    float lineContrast = min(cPrev, cCurr);
    float thinLine = smoothstep(0.08f, 0.16f, lineContrast);
    float opaqueMask = (1.0f - saturate(staticDiff / max(diffThresh, 1e-4f))) * staticSteady
        * max(thinLine, 1.0f - smoothstep(0.02f, 0.10f, gradErr));
    if (requireEdge)
        opaqueMask *= max(thinLine, smoothstep(0.03f, 0.10f, edge));

    float transUpper = max(0.09f, uiGate);
    float transLo = min(0.08f, transUpper - 0.01f);
    float transHud = smoothstep(0.03f, 0.10f, edge)
        * (1.0f - smoothstep(0.28f, 0.62f, gradErr))
        * (1.0f - smoothstep(transLo, transUpper, staticDiff))
        * smoothstep(0.01f, 0.06f, diff - staticDiff);

    // At an opaque boundary, the moving exterior can disagree while the interior stays flat.
    float4 flat = max(pMagnitude, qMagnitude);
    if (protectFlatInterior && staticDiff < 0.002f
        && min(flat.x, flat.y) < 0.001f && min(flat.z, flat.w) < 0.001f)
        return 1.0f;
    return max(opaqueMask, transHud);
}

float SourceFlowError(float2 uv, float2 candidate, float2 invFrame, uint2 flowSize)
{
    float2 source = uv - Alpha * candidate * invFrame;
    int2 cell = clamp(int2(round(source * float2(flowSize) - 0.5f)), int2(0,0), int2(flowSize)-1);
    return length(MotionVectors.Load(int3(cell,0)) - candidate);
}

// Shape mismatch between Prev around `a` and Curr around `b`: the neighbourhoods compared after removing
// their centre colours. A tint or brightness change keeps the shape; a wrong trajectory does not.
// y: how much shape there is (Prev), x: the mismatch.
float2 StructureError(float2 a, float2 b, float2 texel)
{
    const float2 taps[4] = { float2(2, 0), float2(-2, 0), float2(0, 2), float2(0, -2) };
    float3 p0 = PrevFrame.SampleLevel(LinearClamp, a, 0).rgb;
    float3 c0 = CurrFrame.SampleLevel(LinearClamp, b, 0).rgb;
    float2 e = 0.0f;
    [unroll] for (int i = 0; i < 4; ++i)
    {
        float3 dp = PrevFrame.SampleLevel(LinearClamp, a + taps[i] * texel, 0).rgb - p0;
        e.x += length(dp - (CurrFrame.SampleLevel(LinearClamp, b + taps[i] * texel, 0).rgb - c0));
        e.y += length(dp);
    }
    return 0.25f * e;
}

// StructureError at one place without its worst tap: along a straight tint border one tap lies outside the
// toggled patch, while a moving 1-2 px stroke misses all four. y: shape in either frame (a pointer arriving
// over a flat panel has its shape only in Curr), also without its strongest tap (the toggled border itself).
float2 InPlaceStructureError(float2 a, float2 texel)
{
    const float2 taps[4] = { float2(2, 0), float2(-2, 0), float2(0, 2), float2(0, -2) };
    float3 p0 = PrevFrame.SampleLevel(LinearClamp, a, 0).rgb;
    float3 c0 = CurrFrame.SampleLevel(LinearClamp, a, 0).rgb;
    float3 e = 0.0f;
    float3 worst = 0.0f;
    [unroll] for (int i = 0; i < 4; ++i)
    {
        float3 dp = PrevFrame.SampleLevel(LinearClamp, a + taps[i] * texel, 0).rgb - p0;
        float3 dc = CurrFrame.SampleLevel(LinearClamp, a + taps[i] * texel, 0).rgb - c0;
        float3 m = float3(length(dp - dc), length(dp), length(dc));
        e += m;
        worst = max(worst, m);
    }
    float3 trimmed = (e - worst) / 3.0f;
    return float2(trimmed.x, max(trimmed.y, trimmed.z));
}

// Colour distance between Prev at `a` and Curr at `b`, trusted only when at least 2 of the 4 cross
// neighbours also match: a thin stroke moves without the background beside it, but a lone colour
// coincidence has no matching neighbours.
float PairError(float2 a, float2 b, float2 texel)
{
    float2 lo = 1.5f * texel, hi = 1.0f - lo; // clamped taps repeat the border: no evidence
    if (any(a < lo) || any(a > hi) || any(b < lo) || any(b > hi)) return 1.0f;
    float center = length(PrevFrame.SampleLevel(LinearClamp, a, 0).rgb - CurrFrame.SampleLevel(LinearClamp, b, 0).rgb);
    if (center >= 0.5f) return center; // max(center, 0.5f) == center either way
    const float2 taps[4] = { float2(1, 0), float2(-1, 0), float2(0, 1), float2(0, -1) };
    uint agree = 0u;
    [unroll] for (int i = 0; i < 4; ++i)
        agree += length(PrevFrame.SampleLevel(LinearClamp, a + taps[i] * texel, 0).rgb
            - CurrFrame.SampleLevel(LinearClamp, b + taps[i] * texel, 0).rgb) < 0.06f ? 1u : 0u;
    return agree >= 2u ? center : max(center, 0.5f);
}

bool MovingEndpointMatches(float2 a, float2 b, float2 texel)
{
    if (PairError(a, b, texel) >= 0.11f)
        return false;
    float2 shape = StructureError(a, b, texel);
    return shape.y > 0.045f && shape.x < 0.03f + 0.4f * shape.y;
}

bool BrightStrokeOverFlatBackground(float3 stroke, float3 background, Texture2D<float4> frame, float2 uv, float2 texel)
{
    float dark = min(stroke.r, min(stroke.g, stroke.b));
    float bright = max(stroke.r, max(stroke.g, stroke.b));
    if (dark < 0.28f || dark >= 0.98f || bright - dark > 0.38f)
        return false;
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float4 edges = abs(AxialLumaDelta(frame, uv, 2.0f * texel, dot(background, luma)));
    return max(max(edges.x, edges.y), max(edges.z, edges.w)) < 0.045f;
}

float2 WarpBarrier(float2 uv, float2 warp)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float2 delta = warp - uv;
    float2 step = delta / 4.0f;
    float2 result = float2(0.0f, 1.0f);
    float p0 = dot(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    float c0 = dot(CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    [unroll] for (int i = 1; i <= 4; ++i)
    {
        float2 at = uv + step * i;
        float p = dot(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
        float c = dot(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
        float g0 = p - p0;
        float g1 = c - c0;
        float strength = g0 * g1 > 0.0f ? min(abs(g0), abs(g1)) : 0.0f;
        if (strength > result.x)
            result = float2(strength, g0 > 0.0f ? saturate((p0 + c0) / max(0.01f, p + c)) : 1.0f);
        p0 = p;
        c0 = c;
    }
    return float2(smoothstep(0.08f, 0.19f, result.x), result.y);
}

float2 LoadSilhouetteCorner(int2 i0, int2 maxFlow, int c)
{
    int2 cell = clamp(i0 + int2(c & 1, c >> 1), int2(0, 0), maxFlow);
    return MotionVectors.Load(int3(cell, 0));
}

float4 ResolveSilhouetteBoundary(float2 uv, float2 invFrame, int2 i0, uint2 flowSize,
    float2 mvPx, float diff, float4 resolved)
{
    float bestErr = 2.0f;
    float secondErr = 2.0f;
    float4 bestColor = resolved;
    float3 secondColor = resolved.rgb;
    float2 bestMv = mvPx;
    int2 maxFlow = int2(flowSize) - 1;
    float2 lo = 1.5f * invFrame;
    float2 hi = 1.0f - lo;

    [loop] for (int c = 0; c < 4; ++c)
    {
        float2 cand = LoadSilhouetteCorner(i0, maxFlow, c);
        float2 delta = cand - mvPx;
        if (dot(delta, delta) <= 4.0f || all(cand == bestMv))
            continue;
        float2 p = uv - cand * invFrame * Alpha;
        float2 q = uv + cand * invFrame * (1.0f - Alpha);
        if (any(p < lo) || any(p > hi) || any(q < lo) || any(q > hi))
            continue;
        [branch] if (!(SourceFlowError(uv, cand, invFrame, flowSize) < 2.0f))
            continue;
        float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
        float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
        float err = length(ps.rgb - qs.rgb);
        if (err < bestErr)
        {
            secondErr = bestErr;
            secondColor = bestColor.rgb;
            bestErr = err;
            bestColor = lerp(ps, qs, Alpha);
            bestMv = cand;
        }
        else if (err < secondErr)
        {
            secondErr = err;
            secondColor = lerp(ps.rgb, qs.rgb, Alpha);
        }
    }

    // An equally good match on another layer makes the midpoint ambiguous.
    if (bestErr >= min(0.045f, diff - 0.02f)
        || (secondErr <= bestErr + 0.015f && length(secondColor - bestColor.rgb) > 0.05f))
        return resolved;

    float2 bestP = uv - bestMv * invFrame * Alpha;
    float2 bestQ = uv + bestMv * invFrame * (1.0f - Alpha);
    if (UiThreshold > 0.0f && (WarpBarrier(uv, bestP).x > 0.15f || WarpBarrier(uv, bestQ).x > 0.15f))
        return resolved;

    float2 shape = StructureError(bestP, bestQ, invFrame);
    if (shape.y < 0.045f || shape.x >= 0.03f + 0.35f * shape.y
        || PairError(bestP, bestQ, invFrame) >= 0.045f)
        return resolved;

    return bestColor;
}

// Strength of the first stationary luma edge (same-sign step in Prev and Curr onto a still pixel) met
// walking `steps` times by `stepPx` from uv. 2 px steps: 4 px skipped a 3 px outline at one pixel phase.
// `found` only grows, so the walk stops once it reaches `limit` (callers cannot tell a larger value apart).
// p0/c0: Prev/Curr luma at uv. Taps are fetched 4 at a time so their latencies overlap (a tap-by-tap walk
// is one dependent round trip per step); each is then tested in walk order with the same stop rule.
float StaticEdge(float2 uv, float p0, float c0, float2 texel, float2 stepPx, int steps, float limit)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float found = 0.0f;
    [loop] for (int i = 1; i <= steps && found < limit; i += 4)
    {
        float4 p, c;
        [unroll] for (int j = 0; j < 4; ++j)
        {
            float2 at = uv + stepPx * texel * (i + j);
            p[j] = dot(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
            c[j] = dot(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb, luma);
        }
        [unroll] for (int k = 0; k < 4; ++k)
        {
            if (i + k > steps || found >= limit)
                break;
            float g0 = p[k] - p0;
            float g1 = c[k] - c0;
            if (g0 * g1 > 0.0f && abs(p[k] - c[k]) < 0.02f)
                found = max(found, smoothstep(0.08f, 0.19f, min(abs(g0), abs(g1))));
            p0 = p[k];
            c0 = c[k];
        }
    }
    return found;
}

#ifndef OUTLINE_AXIAL_FALLBACK
float RayMax(int2 p, int2 step, int first, uint bits, float limit)
{
    const float3 weights = float3(0.2126f, 0.7152f, 0.0722f);
    float best = 0.0f;
    [loop] while (bits && best < limit)
    {
        int2 at = p + (first + int(firstbitlow(bits))) * abs(step);
        int2 from = clamp(at - step, 0, int2(FrameSize) - 1);
        at = clamp(at, 0, int2(FrameSize) - 1);
        float gp = dot(PrevFrame.Load(int3(at, 0)).rgb, weights) - dot(PrevFrame.Load(int3(from, 0)).rgb, weights);
        float gc = dot(CurrFrame.Load(int3(at, 0)).rgb, weights) - dot(CurrFrame.Load(int3(from, 0)).rgb, weights);
        best = max(best, smoothstep(0.08f, 0.19f, min(abs(gp), abs(gc))));
        bits &= bits - 1u;
    }
    return best;
}

float AxialEnclosure(uint2 p)
{
    uint2 padded = p + 1u, local = padded % 16u, tile = padded / 16u;
    uint2 at = uint2(tile.x * 32, tile.y);
    uint2 x = OutlineMask.Load(int3(at + uint2(local.y * 2 + (local.x & 1), 0), 0)).xy;
    uint2 y = OutlineMask.Load(int3(at + uint2(local.x * 2 + (local.y & 1), 0), 0)).zw;
    x = (x >> (local.x / 2 + uint2(1,0))) & 0xffffff;
    y = (y >> (local.y / 2 + uint2(1,0))) & 0xffffff;
    if (!all(uint4(x, y))) return 0.0f;
    float v = RayMax(p, int2(2,0), 1, x.x, 1.0f);
    v = min(v, RayMax(p, int2(-2,0), -24, x.y, v));
    v = min(v, RayMax(p, int2(0,2), 1, y.x, v));
    return min(v, RayMax(p, int2(0,-2), -24, y.y, v));
}
#endif

// 1 when a stationary edge lies within 48 px in all four axis directions: the pixel is inside a
// screen-fixed outline (a translucent HUD box), not beside a line. Unless `anyLeg`, one of the warp legs
// (px from the pixel) must also reach a stationary edge first: content scrolling inside a panel keeps
// its warp, and most moving pixels stop after the short leg walks.
float StaticOutline(float2 uv, float2 texel, bool anyLeg, float2 legA, float2 legB, float axial)
{
    const float3 luma = float3(0.2126f, 0.7152f, 0.0722f);
    float enclosed = axial;
    float p0 = dot(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    float c0 = dot(CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb, luma);
    [branch] if (!anyLeg)
    {
        // Legs are only tested against 0.5: stop as soon as a walk exceeds it (limit = next float above 0.5).
        const float AboveHalf = asfloat(0x3f000001u);
        float lenA = length(legA);
        float lenB = length(legB);
        float leaves = StaticEdge(uv, p0, c0, texel, legA * (2.0f / max(lenA, 1e-3f)), min(int(ceil(lenA * 0.5f)), 24), AboveHalf);
        if (leaves <= 0.5f)
            leaves = StaticEdge(uv, p0, c0, texel, legB * (2.0f / max(lenB, 1e-3f)), min(int(ceil(lenB * 0.5f)), 24), AboveHalf);
        enclosed = leaves > 0.5f ? enclosed : 0.0f;
    }
#ifdef OUTLINE_AXIAL_FALLBACK
    const float2 dirs[4] = { float2(2, 0), float2(-2, 0), float2(0, 2), float2(0, -2) };
    [loop] for (int d = 0; d < 4 && enclosed > 0.0f; ++d)
        enclosed = min(enclosed, StaticEdge(uv, p0, c0, texel, dirs[d], 24, enclosed));
#endif
    return enclosed;
}

float3 Chroma(float3 rgb)
{
    return rgb - (rgb.r + rgb.g + rgb.b) / 3.0f;
}

float StationaryChroma(float3 a, float3 b)
{
    float aa = dot(a, a);
    float bb = dot(b, b);
    float cosine = dot(a, b) * rsqrt(max(1e-5f, aa * bb));
    return smoothstep(0.005f, 0.015f, min(aa, bb)) * smoothstep(0.93f, 0.99f, cosine);
}

void ProjectFlow(uint2 cell, uint2 flowSize)
{
    if (any(cell >= flowSize))
        return;
    float2 motion = MotionVectors.Load(int3(cell, 0));
    float2 uv = (float2(cell) + 0.5f) / float2(flowSize);
    float2 end = uv + motion / float2(FrameSize);
    float3 p = PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb;
    float3 q = CurrFrame.SampleLevel(LinearClamp, end, 0).rgb;
    float residual = length(p - q) + 0.10f * (1.0f - OcclusionMask.Load(int3(cell, 0)));
    float2 target = float2(cell) + Alpha * motion * float2(flowSize) / float2(FrameSize);
    int2 dest = int2(round(target));
    // Both projections rank competing sources by photometric residual.
    uint score = uint(254.0f * saturate(residual));
    uint packed = (score << 24) | (cell.y << 12) | cell.x;
    if (all(dest >= 0) && all(dest < int2(flowSize)))
    {
        InterlockedMin(Projection[dest], packed);
        uint2 size;
        Projection.GetDimensions(size.x, size.y);
        if (size.y == 3u * flowSize.y && dot(motion, motion) >= 576.0f && residual < 0.18f)
        {
            float2 difference = motion - MotionVectors.Load(int3(dest, 0));
            if (dot(difference, difference) >= 144.0f)
                InterlockedMin(Projection[dest + int2(0, 2u * flowSize.y)], packed);
        }
    }
    int2 endCell = int2(round(float2(cell) + motion * float2(flowSize) / float2(FrameSize)));
    if (all(endCell >= 0) && all(endCell < int2(flowSize)))
        InterlockedMin(Projection[endCell + int2(0, flowSize.y)], packed);
}

[numthreads(8, 8, 1)]
void project_flow(uint3 tid : SV_DispatchThreadID)
{
    uint2 flowSize;
    MotionVectors.GetDimensions(flowSize.x, flowSize.y);
    ProjectFlow(tid.xy, flowSize);
}

// Where a turn (roll, yaw, vertical shift, see wide_yaw.hlsl) takes a point of Prev, both in -1..1.
float2 Turned(float2 p, float3 turn)
{
    float2 q = float2(p.x + turn.y, p.y * sqrt(1.0f + turn.y * turn.y)) / max(1.0f - turn.y * p.x, 0.1f);
    float rollSin, rollCos;
    sincos(turn.x, rollSin, rollCos);
    float aspect = float(FrameSize.x) / float(FrameSize.y);
    return float2(rollCos * q.x + rollSin * q.y / aspect, -rollSin * q.x * aspect + rollCos * q.y + turn.z);
}

// The cell moves with the turn, not with a layer on top of the world.
bool Turns(int2 cell, float3 turn, uint2 flowSize)
{
    float2 p = 2.0f * (float2(cell) + 0.5f) / float2(flowSize) - 1.0f;
    float2 off = MotionVectors.Load(int3(cell, 0)) - 0.5f * (Turned(p, turn) - p) * float2(FrameSize);
    return dot(off, off) < 144.0f;
}

// The same shape at the same place in both frames of a fast turn: HUD.
bool FixedOnScreen(float2 uv)
{
    float2 texel = 1.0f / float2(FrameSize);
    float2 shape = InPlaceStructureError(uv, texel);
    // Inside a thick stroke (an icon) there is no shape, but both sides of it differ in both frames.
    float3 p = PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb;
    float3 c = CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb;
    const float2 sides[4] = { float2(10, 0), float2(-10, 0), float2(0, 10), float2(0, -10) };
    bool4 apart;
    [unroll] for (int i = 0; i < 4; ++i)
    {
        float2 at = uv + sides[i] * texel;
        apart[i] = min(length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - p),
            length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - c)) > 0.15f;
    }
    return (shape.y > 0.04f && shape.x < 0.3f * shape.y)
        || (length(p - c) < 0.08f && ((apart.x && apart.y) || (apart.z && apart.w)));
}

// In a fast turn the field bends too much to be read cell by cell: the world is drawn by the exact turn.
// False where a layer lies on top (a weapon, the HUD) or neither frame shows the world.
bool TurningWorld(float2 uv, float3 turn, uint2 flowSize, out float4 color)
{
    int2 maxFlow = int2(flowSize) - 1;
    uint top = ProjectedFlow.Load(int3(int2(uv * float2(flowSize)), 0));
    bool covered = (top != 0xffffffffu && !Turns(int2(top & 0xfffu, (top >> 12) & 0xfffu), turn, flowSize)) || FixedOnScreen(uv);
    // Undo the part of the turn done by now: vertical shift, roll, yaw.
    float aspect = float(FrameSize.x) / float(FrameSize.y);
    float yaw = tan(Alpha * atan(turn.y));
    float2 p = 2.0f * uv - 1.0f;
    p.y -= Alpha * turn.z;
    float rollSin, rollCos;
    sincos(-Alpha * turn.x, rollSin, rollCos);
    p = float2(rollCos * p.x + rollSin * p.y / aspect, -rollSin * p.x * aspect + rollCos * p.y);
    p = float2(p.x - yaw, sqrt(1.0f + yaw * yaw) * p.y) / max(1.0f + yaw * p.x, 0.1f);
    float2 before = 0.5f * p + 0.5f;
    float2 after = 0.5f * Turned(p, turn) + 0.5f;

    float2 border = 0.5f / float2(FrameSize);
    bool seenBefore = all(before >= border) && all(before <= 1.0f - border);
    bool seenAfter = all(after >= border) && all(after <= 1.0f - border);
    bool matched = !seenBefore; // a turning cell of Prev landed here and looks the same, or Prev did not reach this far
    [unroll] for (int i = 0; i < 4; ++i)
    {
        int2 corner = int2(i & 1, i >> 1);
        seenBefore = seenBefore && Turns(clamp(int2(floor(before * float2(flowSize) - 0.5f)) + corner, int2(0, 0), maxFlow), turn, flowSize);
        int2 cell = clamp(int2(floor(after * float2(flowSize) - 0.5f)) + corner, int2(0, 0), maxFlow);
        uint landed = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
        if (landed != 0xffffffffu)
        {
            bool turns = Turns(int2(landed & 0xfffu, (landed >> 12) & 0xfffu), turn, flowSize);
            bool fits = float(landed >> 24) < 0.15f * 254.0f;
            matched = matched || (turns && fits);
            seenAfter = seenAfter && (turns || !fits);
        }
    }
    seenBefore = seenBefore && !FixedOnScreen(before);
    seenAfter = seenAfter && matched && !FixedOnScreen(after);
    float4 a = PrevFrame.SampleLevel(LinearClamp, before, 0);
    float4 b = CurrFrame.SampleLevel(LinearClamp, after, 0);
    color = seenBefore && seenAfter ? lerp(a, b, Alpha) : seenBefore ? a : b;
    return !covered && (seenBefore || seenAfter);
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (tid.x >= FrameSize.x || tid.y >= FrameSize.y)
        return;

    [branch] if (Alpha <= 0.0f || Alpha >= 1.0f)
    {
        OutputFrame[tid.xy] = Alpha < 0.5f ? PrevFrame.Load(int3(tid.xy, 0)) : CurrFrame.Load(int3(tid.xy, 0));
        return;
    }

    float4 camera = GlobalModel.Load(int3(0, 0, 0));
    // A roughly measured turn: the motion field follows it when it fits well enough, else show a real frame.
    [branch] if (camera.w == 3.0f && (SmoothFastTurns == 0u || GlobalModel.Load(int3(5, 0, 0)).w >= 0.72f))
    {
        OutputFrame[tid.xy] = Alpha < 0.5f ? PrevFrame.Load(int3(tid.xy, 0)) : CurrFrame.Load(int3(tid.xy, 0));
        return;
    }

    uint2 flowSize;
    MotionVectors.GetDimensions(flowSize.x, flowSize.y);
    float2 uv = (float2(tid.xy) + 0.5f) / float2(FrameSize);
    uint2 projectedSize;
    ProjectedFlow.GetDimensions(projectedSize.x, projectedSize.y);
    float panel = UiThreshold > 0.0f ? HudPanel.SampleLevel(LinearClamp, uv, 0) : 0.0f;
    [branch] if (camera.w == 3.0f && projectedSize.x > 0)
    {
        float4 world;
        [branch] if (TurningWorld(uv, camera.xyz, flowSize, world))
        {
            [branch] if (UiThreshold > 0.0f)
            {
                float4 before = PrevFrame.Load(int3(tid.xy, 0)), after = CurrFrame.Load(int3(tid.xy, 0));
                float still = length(before.rgb - after.rgb);
                float gate = min(UiThreshold * 0.45f, 0.22f);
                float hold = panel;
                [branch] if (still < gate)
                    hold = max(hold, StationaryHudMask(uv, 1.0f / float2(FrameSize),
                        before.rgb, after.rgb, still, length(world.rgb - before.rgb), gate, false, true));
                world = lerp(world, lerp(before, after, Alpha), hold);
            }
            OutputFrame[tid.xy] = world;
            return;
        }
    }
    // Edge-preserving 4-tap bilateral MV + occlusion upsampling removes 8x8 block stepping without blurring motion edges.
    // The sign-flipped MAD keeps FXC from carrying this cell into the late silhouette branch.
    float2 fc = -mad(-uv, float2(flowSize), 0.5f);
    int2 i0 = int2(floor(fc));
    float2 f = fc - float2(i0);
    int2 maxFlow = int2(flowSize) - 1;

    int2 p00 = clamp(i0, int2(0, 0), maxFlow);
    int2 p10 = clamp(i0 + int2(1, 0), int2(0, 0), maxFlow);
    int2 p01 = clamp(i0 + int2(0, 1), int2(0, 0), maxFlow);
    int2 p11 = clamp(i0 + int2(1, 1), int2(0, 0), maxFlow);

    int2 nearestFlow = clamp(int2(round(fc)), int2(0, 0), maxFlow);
    float2 mvNearest = MotionVectors.Load(int3(nearestFlow, 0));
    float occNearest = saturate(OcclusionMask.Load(int3(nearestFlow, 0)));

    float2 mv00 = MotionVectors.Load(int3(p00, 0));
    float2 mv10 = MotionVectors.Load(int3(p10, 0));
    float2 mv01 = MotionVectors.Load(int3(p01, 0));
    float2 mv11 = MotionVectors.Load(int3(p11, 0));

    float occ00 = saturate(OcclusionMask.Load(int3(p00, 0)));
    float occ10 = saturate(OcclusionMask.Load(int3(p10, 0)));
    float occ01 = saturate(OcclusionMask.Load(int3(p01, 0)));
    float occ11 = saturate(OcclusionMask.Load(int3(p11, 0)));

    float2 d00 = mv00 - mvNearest;
    float2 d10 = mv10 - mvNearest;
    float2 d01 = mv01 - mvNearest;
    float2 d11 = mv11 - mvNearest;
    float gridVariation = max(max(dot(d00, d00), dot(d10, d10)), max(dot(d01, d01), dot(d11, d11)));
    const float HudFringeStillMotion2 = 4.0f;
    bool cornerStill = min(min(dot(mv00, mv00), dot(mv10, mv10)), min(dot(mv01, mv01), dot(mv11, mv11))) <= HudFringeStillMotion2;

    float w00 = (1.0f - f.x) * (1.0f - f.y) * saturate(1.0f - dot(d00, d00) / 4.0f) * lerp(0.25f, 1.0f, occ00);
    float w10 = f.x * (1.0f - f.y) * saturate(1.0f - dot(d10, d10) / 4.0f) * lerp(0.25f, 1.0f, occ10);
    float w01 = (1.0f - f.x) * f.y * saturate(1.0f - dot(d01, d01) / 4.0f) * lerp(0.25f, 1.0f, occ01);
    float w11 = f.x * f.y * saturate(1.0f - dot(d11, d11) / 4.0f) * lerp(0.25f, 1.0f, occ11);

    float wSum = w00 + w10 + w01 + w11;
    float2 mvPx = (wSum > 1e-4f) ? (mv00 * w00 + mv10 * w10 + mv01 * w01 + mv11 * w11) / wSum : mvNearest;
    float occConf = (wSum > 1e-4f) ? (occ00 * w00 + occ10 * w10 + occ01 * w01 + occ11 * w11) / wSum : occNearest;
    float2 invFrame = 1.0f / float2(FrameSize);
    float2 mv = mvPx * invFrame;

    float2 uvPrev = saturate(uv - mv * Alpha);
    float2 uvCurr = saturate(uv + mv * (1.0f - Alpha));

    float4 prevSample = PrevFrame.SampleLevel(LinearClamp, uvPrev, 0);
    float4 currSample = CurrFrame.SampleLevel(LinearClamp, uvCurr, 0);
    float diff = length(prevSample.rgb - currSample.rgb);

    // 1-step forward advection check along Prev(p)->Curr(p+mv) at motion boundaries.
    float2 uvAdv = saturate(uv - Alpha * mv);
    int2 advFlow = clamp(int2(round(uvAdv * float2(flowSize) - 0.5f)), int2(0, 0), maxFlow);
    float2 mvAdv = all(advFlow == nearestFlow) ? mvNearest : MotionVectors.Load(int3(advFlow, 0));
    float2 advDelta = mvAdv - mvPx;
    float supportError = length(advDelta);
    [branch]
    if (dot(advDelta, advDelta) > 1.0f)
    {
        float2 advUvPrev = saturate(uv - (mvAdv * invFrame) * Alpha);
        float2 advUvCurr = saturate(uv + (mvAdv * invFrame) * (1.0f - Alpha));
        float4 advPrev = PrevFrame.SampleLevel(LinearClamp, advUvPrev, 0);
        float4 advCurr = CurrFrame.SampleLevel(LinearClamp, advUvCurr, 0);
        float advDiff = length(advPrev.rgb - advCurr.rgb);
        float advSupport = SourceFlowError(uv,mvAdv,invFrame,flowSize);
        if (advDiff + min(advSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.01f)
        {
            supportError = advSupport;
            mvPx = mvAdv;
            mv = mvPx * invFrame;
            uvPrev = advUvPrev;
            uvCurr = advUvCurr;
            prevSample = advPrev;
            currSample = advCurr;
            diff = advDiff;
            occConf = max(occConf, saturate(OcclusionMask.Load(int3(advFlow, 0))));
        }
    }

    // Resolve unsupported local flow before considering a projected trajectory.
    [branch] if ((occConf < 0.40f || (diff > 0.15f && occConf < 0.65f) || supportError > 3.0f))
    {
        const int2 repairDirs[4] = { int2(-2,0), int2(2,0), int2(0,-2), int2(0,2) };
        [unroll] for (int ri = 0; ri < 4; ++ri)
        {
            int2 nc = clamp(nearestFlow + repairDirs[ri], int2(0,0), maxFlow);
            float2 candidate = MotionVectors.Load(int3(nc,0));
            if (all(candidate == mvPx)) continue;
            float2 p = uv - candidate * invFrame * Alpha;
            float2 q = uv + candidate * invFrame * (1.0f-Alpha);
            if (any(p < 0) || any(p > 1) || any(q < 0) || any(q > 1)) continue;
            float4 ps = PrevFrame.SampleLevel(LinearClamp,p,0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp,q,0);
            float error = length(ps.rgb-qs.rgb);
            float candidateSupport = SourceFlowError(uv,candidate,invFrame,flowSize);
            if (error + min(candidateSupport,4.0f)*0.125f < diff + min(supportError,4.0f)*0.125f - 0.005f)
            {
                supportError = candidateSupport;
                mvPx = candidate; mv = candidate * invFrame;
                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
                occConf = saturate(OcclusionMask.Load(int3(nc,0)));
            }
        }
    }

    float2 alternateMotion = 0.0f;
    float alternateScore = 1.0f;
    [branch] if (projectedSize.x > 0 && diff > 0.025f && (diff > 0.12f || supportError > 2.0f
        || (diff > 0.05f && gridVariation > 4.0f)))
    {
        // Follow the local trajectory across the gap before looking across its edge.
        float2 gridMotion = abs(mvPx) * invFrame * float2(flowSize);
        int2 axis = gridMotion.x >= gridMotion.y ? int2(1, 0) : int2(0, 1);
        [loop] for (int k = 0; k < 3; ++k)
        {
            // Cells: centre, -axis, +axis (selected, not indexed: no indexable temp).
            int2 cell = clamp(nearestFlow + (k == 0 ? int2(0, 0) : k == 1 ? -axis : axis), int2(0,0), maxFlow);
            uint packed = ProjectedFlow.Load(int3(cell, 0));
            if (packed == 0xffffffffu) continue;
            int2 at = int2(packed & 0xfffu, (packed >> 12) & 0xfffu);
            float2 candidate = MotionVectors.Load(int3(at, 0));
            float2 change = candidate - mvPx;
            float distanceSquared = dot(change, change);
            if (distanceSquared < 4.0f) continue;
            float score = float(packed >> 24) / 254.0f;
            if (distanceSquared > 16.0f && score < alternateScore && dot(candidate, candidate) > 16.0f)
            {
                alternateMotion = candidate;
                alternateScore = score;
            }
            float2 p = uv - candidate * invFrame * Alpha;
            float2 q = uv + candidate * invFrame * (1.0f - Alpha);
            if (any(p < 0) || any(p > 1) || any(q < 0) || any(q > 1)) continue;
            float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
            float error = length(ps.rgb - qs.rgb);
            float bestScore = diff + 0.035f * min(supportError, 4.0f);
            // Flow disagreement alone cannot justify replacing an agreeing endpoint pair.
            if (error + 0.025f >= diff) continue;
            float support = SourceFlowError(uv, candidate, invFrame, flowSize);
            if (error + 0.015f + 0.035f * min(support, 4.0f) < bestScore)
            {
                supportError = min(support, 2.0f);
                mvPx = candidate; mv = candidate * invFrame;
                uvPrev = p; uvCurr = q; prevSample = ps; currSample = qs; diff = error;
                occConf = saturate(OcclusionMask.Load(int3(at, 0)));
                if (diff <= 0.025f) break;
            }
        }
    }

    float4 linearPrev = PrevFrame.Load(int3(tid.xy, 0));
    float4 linearCurr = CurrFrame.Load(int3(tid.xy, 0));

    // Two-layer pixels: thin foreground (scrolling menu text, arrows) over a still background shares a
    // flow cell with the majority layer, and the blend fallback doubles it. The frame-wide translation
    // fitted on changed pixels (global_motion.hlsl scroll model) is the moving layer's exact vector.
    int layerTap = -1;       // one-sided still pixel: 0 Prev, 1 Curr
    bool layerFront = false; // the pixel follows the moving layer: not static UI
    float4 layer = GlobalModel.Load(int3(1, 0, 0));
    float2 layerMv = layer.yz;
    // Only for a pure translation that moves a minority of the frame (the still majority is the
    // background: a menu over a paused scene); a HUD over a pan or turn keeps the existing path.
    // The integer part of w distinguishes tight, loose, and tight sparse matches.
    // A list scrolls vertically: a mostly horizontal fit is the cursor or a pan, not a scroll.
    uint stillCells = 0u;
    bool scrollActive = UiThreshold > 0.0f && layer.w > 0.5f && frac(layer.w) < 0.85f
        && dot(layerMv, layerMv) >= 4.0f && abs(layerMv.x) <= 0.5f * abs(layerMv.y);
    bool sparseScroll = layer.w >= 3.0f;
    float2 v = layerMv * invFrame;
    [branch] if (scrollActive)
    {
        // A still layer must exist nearby. On periodic texture a pan whose step is a multiple of the
        // period looks still pixel by pixel (stud floors), but its flow cells move and the pan explains
        // its pixels as well. Witnesses: still flow cells (exact zeros are rare at small search radii),
        // or pixels that standing still explains and the scroll does not (blind to small scrolls over
        // smooth backdrops).
        [unroll] for (int ry = -1; ry <= 1; ++ry)
            [unroll] for (int rx = -1; rx <= 1; ++rx)
            {
                int2 cell = nearestFlow + int2(rx, ry) * 3; // off-grid cells are not clamped (one cell, one vote)
                float2 cv = MotionVectors.Load(int3(clamp(cell, int2(0, 0), maxFlow), 0));
                stillCells += all(cell >= 0) && all(cell <= maxFlow) && dot(cv, cv) < 1.0f ? 1u : 0u;
            }
        const float2 ring8[8] = { float2(12, 0), float2(-12, 0), float2(0, 12), float2(0, -12),
                                  float2(9, 9), float2(-9, 9), float2(9, -9), float2(-9, -9) };
        [unroll] for (int k = 0; k < 8; ++k)
        {
            float2 x = uv + ring8[k] * invFrame;
            float3 p0 = PrevFrame.SampleLevel(LinearClamp, x, 0).rgb;
            float3 c0 = CurrFrame.SampleLevel(LinearClamp, x, 0).rgb;
            float3 c1 = CurrFrame.SampleLevel(LinearClamp, x + v, 0).rgb;
            stillCells += length(p0 - c0) < 0.04f && length(p0 - c1) > 0.08f ? 1u : 0u;
        }
    }
    float2 scrollPrev = uv - v * Alpha;
    float2 scrollCurr = uv + v * (1.0f - Alpha);
    float layerErr = 1.0f;
    bool texturedMatch = false;
    // A tight fit can cover the entire local flow grid; corroborate it with text structure.
    [branch] if (stillCells >= 2u || (scrollActive && (layer.w < 2.0f || sparseScroll)))
    {
        layerErr = PairError(scrollPrev, scrollCurr, invFrame);
        // A whole row can scroll with no still flow cells nearby. Require text structure as corroboration.
        if (stillCells < 2u && layerErr < 0.04f)
        {
            float2 shape = StructureError(scrollPrev, scrollCurr, invFrame);
            texturedMatch = shape.y > 0.045f && shape.x < 0.035f + 0.25f * shape.y;
        }
    }
    [branch] if (stillCells >= 2u || texturedMatch)
    {
        // Only two motions exist here: still and the layer. Any other cell vector is an alias (the
        // aperture of a vertical stroke under vertical scroll) and is not trusted.
        // Score the exact taps each vector will draw (a near-match vector's score is not its own).
        float stillErr = PairError(uv, uv, invFrame);
        // A third motion (a cursor) is the vector 3+ cells of the 3x3 neighbourhood share besides still
        // and the layer (aperture aliases of strokes scatter); it is used where the layer does not verify.
        float2 cells[9];
        [unroll] for (int k = 0; k < 9; ++k)
        {
            int2 cell = nearestFlow + int2(k % 3 - 1, k / 3 - 1);
            // Off-grid neighbours: a distinct far vector each, so they never vote (no clamped repeats).
            cells[k] = all(cell >= 0) && all(cell <= maxFlow) ? MotionVectors.Load(int3(cell, 0))
                : float2(1e6f * float(k + 1), 0.0f);
        }
        float2 thirdMv = 0.0f;
        uint thirdVotes = 0u;
        [loop] for (uint c = 0; c < 9; ++c)
        {
            int2 at = nearestFlow + int2(c % 3 - 1, c / 3 - 1);
            float2 candidate = MotionVectors.Load(int3(at, 0));
            if (!(any(at < 0) || any(at > maxFlow) || candidate.x >= 1e6f || dot(candidate, candidate) < 1.0f || dot(candidate - layerMv, candidate - layerMv) < 1.0f))
            {
                uint votes = 0u;
                [unroll] for (int m = 0; m < 9; ++m)
                    votes += dot(cells[m] - candidate, cells[m] - candidate) < 1.0f ? 1u : 0u;
                if (votes > thirdVotes) { thirdVotes = votes; thirdMv = candidate; }
            }
        }
        float2 tv = thirdMv * invFrame;
        // One-sided layer explanation of the still pixel: its Prev colour left with the layer (show
        // Curr) or its Curr colour arrived with it (show Prev); the tap shown must be background.
        float gone = PairError(uv, uv + v, invFrame);
        float came = PairError(uv - v, uv, invFrame);
        bool oneSided = min(gone, came) < 0.03f && max(gone, came) > 0.06f && length(linearPrev.rgb - linearCurr.rgb) > 0.08f;
        float thirdErr = thirdVotes >= 3u ? PairError(uv - tv * Alpha, uv + tv * (1.0f - Alpha), invFrame) : 1.0f;
        // The shown one-sided tap must not be the third object itself (where the cursor left or arrived).
        if (oneSided && thirdVotes >= 3u)
            oneSided = (gone < came ? PairError(uv - tv, uv, invFrame) : PairError(uv, uv + tv, invFrame)) >= 0.04f;
        bool useLayer = layerErr < 0.04f;
        float2 moving = useLayer ? layerMv : thirdErr < 0.04f ? thirdMv : mvPx;
        float movingErr = useLayer ? layerErr : thirdErr;
        float2 bestMv = mvPx;
        if (movingErr < 0.04f && stillErr < 0.04f)
        {
            // In a sparse panel a single moving tap can drag matching fixed chrome into the list.
            float2 mp = uv - moving * invFrame * Alpha;
            float2 mq = uv + moving * invFrame * (1.0f - Alpha);
            float4 ps = PrevFrame.SampleLevel(LinearClamp, mp, 0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp, mq, 0);
            float prevChange = length(ps.rgb - CurrFrame.SampleLevel(LinearClamp, mp, 0).rgb);
            float currChange = length(qs.rgb - PrevFrame.SampleLevel(LinearClamp, mq, 0).rgb);
            bool front = (sparseScroll ? min(prevChange, currChange) : max(prevChange, currChange)) > 0.08f
                && length(lerp(ps.rgb, qs.rgb, Alpha) - lerp(linearPrev.rgb, linearCurr.rgb, Alpha)) > 0.15f;
            if (front && texturedMatch)
                front = StructureError(uv, uv, invFrame).y < 0.045f;
            bestMv = front ? moving : float2(0.0f, 0.0f);
        }
        else if (movingErr < 0.04f)
            bestMv = moving;
        else if (stillErr < 0.04f)
            bestMv = float2(0.0f, 0.0f);
        // Neither verifies (anti-aliased stroke edges, rows entering under the chrome). Inside the list
        // (nearby pixels that only the scroll explains) the pixel follows the one scroll vector: per-pixel
        // fallbacks (ME alias, raw tap, blend) slice glyphs row by row and hold or double them.
        bool bodyLock = false;
        [branch] if (movingErr >= 0.04f && stillErr >= 0.04f)
        {
            const float2 ring8[8] = { float2(6, 0), float2(-6, 0), float2(0, 6), float2(0, -6),
                                      float2(4, 4), float2(-4, 4), float2(4, -4), float2(-4, -4) };
            uint ringLayer = 0u;
            [unroll] for (int r = 0; r < 8; ++r)
            {
                float2 x = uv + ring8[r] * invFrame;
                float3 a = PrevFrame.SampleLevel(LinearClamp, x - v * Alpha, 0).rgb;
                float3 b = CurrFrame.SampleLevel(LinearClamp, x + v * (1.0f - Alpha), 0).rgb;
                float3 s0 = PrevFrame.SampleLevel(LinearClamp, x, 0).rgb;
                float3 s1 = CurrFrame.SampleLevel(LinearClamp, x, 0).rgb;
                ringLayer += length(a - b) < 0.06f && length(s0 - s1) > 0.08f ? 1u : 0u;
            }
            bodyLock = ringLayer >= 2u;
            if (bodyLock)
                bestMv = layerMv;
        }
        // A verified moving-layer pixel: static-UI pins and layer separation would put the still
        // background back over it.
        layerFront = bodyLock || (movingErr < 0.04f && all(bestMv == moving) && dot(bestMv, bestMv) >= 1.0f);
        if (any(bestMv != mvPx))
        {
            mvPx = bestMv; mv = bestMv * invFrame;
            uvPrev = uv - mv * Alpha; uvCurr = uv + mv * (1.0f - Alpha);
            prevSample = PrevFrame.SampleLevel(LinearClamp, uvPrev, 0);
            currSample = CurrFrame.SampleLevel(LinearClamp, uvCurr, 0);
            diff = length(prevSample.rgb - currSample.rgb);
            supportError = 0.0f;
            occConf = 1.0f;
        }
        else if (min(movingErr, stillErr) >= 0.04f && oneSided && !bodyLock)
            layerTap = gone < came ? 1 : 0;
        // A list tap on still chrome (the row enters or leaves under a bar): use the list side only.
        [branch] if (bodyLock)
        {
            bool pStill = PairError(uvPrev, uvPrev, invFrame) < 0.04f;
            bool qStill = PairError(uvCurr, uvCurr, invFrame) < 0.04f;
            // The copied tap must itself be on screen (a clamped tap is not the list).
            float2 from = uv - mv * Alpha, to = uv + mv * (1.0f - Alpha); // uvPrev and uvCurr may be clamped already
            bool qOn = all(to >= 0.0f) && all(to <= 1.0f);
            bool pOn = all(from >= 0.0f) && all(from <= 1.0f);
            if (pStill && !qStill && qOn) { prevSample = currSample; diff = 0.0f; }
            else if (qStill && !pStill && pOn) { currSample = prevSample; diff = 0.0f; }
        }
    }
    if (layerTap >= 0)
    {
        OutputFrame[tid.xy] = layerTap == 1 ? linearCurr : linearPrev;
        return;
    }
    // Tint toggle (a highlight row following a still menu's cursor, a flash): the colour changed in place
    // and the neighbourhood kept its shape exactly, better than along the warp. Tracking the toggled band
    // pulls unrelated backdrop in (a scrambled band); the in-place crossfade is the change itself. A moving
    // thin line changes its own neighbourhood by about the colour change, so it never qualifies.
    // Only on a mostly still frame (a menu over a paused scene: layer.x = 1 + changed share): in motion a
    // moving smooth surface looks like a tint change.
    // A flat or finely textured toggled patch (a highlight over flat backdrop tiles) has no shape for the warp
    // to win with, and a chance colour match elsewhere is no evidence of motion: there the in-place change is
    // the default unless the warp matches the neighbourhood clearly better and is itself clean and coherent
    // (a flat icon moving on the still screen). Strong shape (a pointer, glyph edges) keeps the old burden.
    [branch] if (UiThreshold > 0.0f && !layerFront && layer.x > 1.0f && layer.x < 1.25f)
    {
        float tint = length(linearPrev.rgb - linearCurr.rgb);
        [branch] if (tint > 0.04f)
        {
            float2 still = StructureError(uv, uv, invFrame);
            float2 warp = StructureError(uvPrev, uvCurr, invFrame);
            float warpShape = warp.x;
            bool shapedToggle = diff > 0.04f && still.x < 0.25f * tint && still.y > 0.025f
                && still.x + 0.02f < warpShape;
            float2 weak = InPlaceStructureError(uv, invFrame);
            bool doubtfulWarp = diff > 0.025f || supportError > 1.0f || gridVariation > 4.0f || warpShape > 0.015f;
            // A pointer crossing the toggled row at the midpoint only: both warp taps agree on a colour the
            // in-place change never shows, far from it (a chance backdrop match differs by about the
            // backdrop's own contrast), and the object left its source (a static glyph that the warp lands
            // on in both frames is still there: copying it in is a ghost).
            bool farColor = diff < 0.025f
                && length(lerp(prevSample.rgb, currSample.rgb, Alpha) - lerp(linearPrev.rgb, linearCurr.rgb, Alpha)) > 0.5f;
            // Pure-tint frame (global_motion, Model texel 4 .w): nothing textured moved, so a coherent warp of
            // flat colour, or one onto static structure, is a highlight that toggled rather than a bar sliding.
            bool flatTintFrame = GlobalModel.Load(int3(4, 0, 0)).w > 0.5f;
            bool sourceMoved = false;
            [branch] if (farColor || (flatTintFrame && !doubtfulWarp && warp.y >= 0.06f))
                sourceMoved = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) > 0.1f
                    || length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) > 0.1f;
            bool bringsObject = farColor && sourceMoved;
            bool flatWarp = flatTintFrame && (warp.y < 0.06f || !sourceMoved);
            // A highlight changes the colour moderately; a pointer body arriving over a panel (white on dark)
            // is a far larger change and keeps the warp.
            bool flatToggle = tint < 0.45f && weak.y < 0.06f && weak.x < 0.25f * tint && (doubtfulWarp || flatWarp)
                && !bringsObject && !(warpShape + 0.02f < weak.x);
            if (shapedToggle || flatToggle)
            {
                OutputFrame[tid.xy] = lerp(linearPrev, linearCurr, Alpha);
                return;
            }
        }
    }

    float staticDiff = length(linearPrev.rgb - linearCurr.rgb);
    float uiGate = min(UiThreshold * 0.45f, 0.22f);
    float staticMask = 0.0f;
    [branch] if (UiThreshold > 0.0f && staticDiff < uiGate)
        staticMask = StationaryHudMask(uv, invFrame, linearPrev.rgb, linearCurr.rgb,
            staticDiff, diff, uiGate, projectedSize.x > 0, false);

    // Slight motion (<=8 px): thin HUD glyphs and their AA/shadow pixels share 8x8 flow blocks with
    // moving scenery. Pin a pixel when its 3x3 neighbourhood holds stationary high-contrast
    // structure and the unwarped blend explains it better than the warp.
    float mvLen2 = dot(mvPx, mvPx);
    // A nearly exact match with coherent source flow is stronger evidence than a shared hue.
    bool coherentWarp = diff < 0.003f && mvLen2 >= 144.0f && supportError < 1.0f
        && occConf > 0.7f && gridVariation < 1.0f;
    [branch] if (UiThreshold > 0.0f && mvLen2 > 0.25f && mvLen2 <= 64.0f && staticMask < 1.0f
        && diff > staticDiff && staticDiff < 0.3f)
    {
        const float3 lumaW = float3(0.2126f, 0.7152f, 0.0722f);
        float centerLuma = dot(linearPrev.rgb, lumaW);
        float stableEdges = 0.0f;
        [unroll] for (int dy = -1; dy <= 1; ++dy)
        {
            [unroll] for (int dx = -1; dx <= 1; ++dx)
            {
                int2 q = clamp(int2(tid.xy) + int2(dx, dy), int2(0, 0), int2(FrameSize) - 1);
                float3 a = PrevFrame.Load(int3(q, 0)).rgb;
                float3 b = CurrFrame.Load(int3(q, 0)).rgb;
                float still = 1.0f - smoothstep(0.02f, 0.06f, length(a - b));
                stableEdges += still * smoothstep(0.06f, 0.14f, abs(dot(a, lumaW) - centerLuma));
            }
        }
        float pinned = smoothstep(1.5f, 3.0f, stableEdges)
            * smoothstep(0.0f, 0.03f, diff - staticDiff)
            * (1.0f - smoothstep(0.12f, 0.3f, staticDiff));
        staticMask = max(staticMask, pinned);
    }

    // Visibility is explicit: clamping a coordinate does not make an unavailable source valid.
    float2 sourcePrev = uv - mv * Alpha;
    float2 sourceCurr = uv + mv * (1.0f - Alpha);
    float prevValid = all(sourcePrev >= 0.5f * invFrame) && all(sourcePrev <= 1.0f - 0.5f * invFrame) ? 1.0f : 0.0f;
    float currValid = all(sourceCurr >= 0.5f * invFrame) && all(sourceCurr <= 1.0f - 0.5f * invFrame) ? 1.0f : 0.0f;
    float archWeight = 4.0f * Alpha * (1.0f - Alpha);
    // A disoccluding edge can disagree in both warps. Compare against the error
    // of the unwarped samples before blending back to them.
    float chromaMismatch = length(Chroma(prevSample.rgb - currSample.rgb));
    float warpRelief = 0.75f * staticDiff * (1.0f - smoothstep(0.03f, 0.12f, chromaMismatch));
    float warpResidual = max(0.0f, diff - warpRelief);
    float badPhoto = smoothstep(0.06f, 0.22f, warpResidual);
    float badFlow = (1.0f - occConf) * smoothstep(0.045f, 0.16f, warpResidual);
    float bad = max(badPhoto, badFlow);
    // An off-screen tap is no evidence against the visible one, as long as the motion there agrees.
    [branch] if (prevValid + currValid == 1.0f)
    {
        float2 seen = prevValid > 0.0f ? uvPrev : uvCurr;
        float2 change = MotionVectors.Load(int3(int2(seen * float2(flowSize)), 0)) - mvPx;
        if (dot(change, change) <= 4.0f) bad = 0.0f;
    }
    float4 unwarped = lerp(linearPrev, linearCurr, Alpha);
    // Translucent HUD pixels show moving scenery through the overlay: the crossfade keeps it on the
    // midpoint in time (Curr showed it a half frame late: 18.6 vs 22.3 dB on fg_quality hud_panel).
    // Exactly static pixels have Prev == Curr, so this is unchanged for opaque HUD.
    float4 hudTarget = unwarped;
    float4 nearestReal = lerp(linearPrev, linearCurr, smoothstep(0.0f, 1.0f, Alpha));
    float visibilityWeight = prevValid * (1.0f - Alpha) + currValid * Alpha;
    float4 baseWarped = visibilityWeight > 0.0f
        ? (prevSample * prevValid * (1.0f - Alpha) + currSample * currValid * Alpha) / visibilityWeight
        : nearestReal;
    float4 warped = lerp(baseWarped, nearestReal, bad * archWeight);
    bool canResolveSilhouette = !scrollActive && !layerFront && gridVariation > 4.0f
        && diff > 0.04f && (UiThreshold <= 0.0f || staticDiff >= 0.05f);

    // Prefer the warp that stays on the same side of a screen-stationary edge.
    [branch] if (UiThreshold > 0.0f && diff > 0.15f && occConf > 0.4f && dot(mvPx, mvPx) > 64.0f
        && staticDiff < diff * 0.8f && prevValid * currValid > 0.0f)
    {
        float2 prevBarrier = WarpBarrier(uv, uvPrev);
        float2 currBarrier = WarpBarrier(uv, uvCurr);
        float edge = prevBarrier.x - currBarrier.x;
        warped = lerp(warped, edge > 0.0f ? currSample : prevSample, abs(edge));
        float paired = min(prevBarrier.x, currBarrier.x)
            * (1.0f - smoothstep(0.15f, 0.40f, abs(prevBarrier.y - currBarrier.y)));
        float3 attenuated = lerp(prevSample.rgb * prevBarrier.y, currSample.rgb * currBarrier.y, Alpha);
        warped.rgb = lerp(warped.rgb, attenuated, paired);
        canResolveSilhouette = canResolveSilhouette && edge == 0.0f && paired == 0.0f;
    }
    // Resolve uncertain visibility without snapping between screen positions.
    float uncovered = smoothstep(2.0f, 3.0f, supportError);
    // Flow disagreement alone is not visibility evidence: on flat layers (aperture ambiguity) neighbouring
    // vectors disagree while both warped colours still agree, and snapping to one endpoint doubles edges.
    [branch] if (uncovered > 0.0f && diff > 0.025f)
    {
        int2 cell = clamp(int2(round(uvPrev * float2(flowSize) - 0.5f)), int2(0,0), maxFlow);
        float2 sourceMotion = MotionVectors.Load(int3(cell, 0));
        float useWarp = currValid * smoothstep(0.25f, 1.0f, dot(sourceMotion, sourceMotion));
        // Do not advect a stationary colored feature through a disocclusion.
        if (UiThreshold > 0.0f && useWarp > 0.0f)
        {
            float3 fixedCurrent = Chroma(linearCurr.rgb);
            float3 movingCurrent = Chroma(currSample.rgb);
            float center = StationaryChroma(fixedCurrent, Chroma(linearPrev.rgb));
            float passed = StationaryChroma(movingCurrent, Chroma(PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb));
            float chromaMove = smoothstep(0.05f, 0.16f, length(fixedCurrent - movingCurrent));
            useWarp *= 1.0f - chromaMove * max(center, passed);
        }
        warped = lerp(warped, lerp(linearCurr, currSample, useWarp), uncovered);
    }

    // A disagreeing endpoint can be occupied by a different projected motion layer.
    // A disocclusion already resolved to one endpoint's background; the HUD-tap veto must not undo it.
    bool occluderResolved = false;
    [branch] if (diff > 0.12f && alternateScore < 0.05f && prevValid * currValid > 0.0f
        && length(alternateMotion - mvPx) > 4.0f && dot(mvPx, mvPx) > 16.0f)
    {
        float2 alt = alternateMotion * invFrame;
        float2 prevMatchAt = uvCurr - alt;
        float2 currMatchAt = uvPrev + alt;
        bool currCovered = false;
        bool prevCovered = false;
        if (SourceFlowError(uvCurr - (1.0f - Alpha) * alt, alternateMotion, invFrame, flowSize) < 2.0f)
            currCovered = length(PrevFrame.SampleLevel(LinearClamp, prevMatchAt, 0).rgb - currSample.rgb) < 0.008f;
        if (SourceFlowError(uvPrev + Alpha * alt, alternateMotion, invFrame, flowSize) < 2.0f)
            prevCovered = length(CurrFrame.SampleLevel(LinearClamp, currMatchAt, 0).rgb - prevSample.rgb) < 0.008f;
        if (currCovered != prevCovered && (!currCovered || SourceFlowError(uv, mvPx, invFrame, flowSize) < 2.0f))
        {
            warped = currCovered ? prevSample : currSample;
            occluderResolved = true;
        }
    }

    // Gated 4-tap clamped high-frequency restore on confident moving non-HUD pixels with fractional sampling blur.
    [branch]
    if (uncovered < 0.05f && prevValid * currValid > 0.0f && staticMask < 0.25f && occConf > 0.60f && bad < 0.25f && archWeight > 0.10f && dot(mvPx, mvPx) > 0.25f)
    {
        float2 fp = frac(uvPrev * float2(FrameSize) - 0.5f);
        float2 fc2 = frac(uvCurr * float2(FrameSize) - 0.5f);
        float2 bp = 2.0f * min(fp, 1.0f - fp);
        float2 bc = 2.0f * min(fc2, 1.0f - fc2);
        float subBlur = max(max(bp.x, bp.y), max(bc.x, bc.y));
        [branch]
        if (subBlur > 0.28f)
        {
            float3 cR = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + float2(invFrame.x, 0.0f)), 0).rgb;
            float3 cL = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr - float2(invFrame.x, 0.0f)), 0).rgb;
            float3 cD = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + float2(0.0f, invFrame.y)), 0).rgb;
            float3 cU = CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr - float2(0.0f, invFrame.y)), 0).rgb;
            float3 nMin = min(min(cR, cL), min(cD, cU));
            float3 nMax = max(max(cR, cL), max(cD, cU));
            float3 detail = currSample.rgb - 0.25f * (cR + cL + cD + cU);
            float crispGain = 0.22f * subBlur * archWeight * (1.0f - bad)
                * smoothstep(0.60f, 0.85f, occConf)
                * (1.0f - smoothstep(0.0f, 0.25f, staticMask));
            warped.rgb = clamp(warped.rgb + detail * crispGain, min(warped.rgb, nMin), max(warped.rgb, nMax));
        }
    }

    // A tap explained by another trajectory belongs to the occluder. Use the other tap.
    [branch] if (projectedSize.x > 0 && diff > 0.08f && mvLen2 >= 144.0f && prevValid * currValid > 0.0f)
    {
        int2 prevCell = clamp(int2(uvPrev * float2(flowSize)), int2(0, 0), maxFlow);
        int2 currCell = clamp(int2(uvCurr * float2(flowSize)), int2(0, 0), maxFlow);
        float2 prevMotion = MotionVectors.Load(int3(prevCell, 0));
        float2 prevDelta = prevMotion - mvPx;
        uint packed = ProjectedFlow.Load(int3(currCell + int2(0, flowSize.y), 0));
        float2 currMotion = mvPx;
        if (packed != 0xffffffffu)
            currMotion = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
        float2 currDelta = currMotion - mvPx;
        bool prevCovered = false;
        bool currCovered = false;
        if (dot(prevDelta, prevDelta) > 100.0f)
        {
            float2 at = uvPrev + prevMotion * invFrame;
            prevCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb - prevSample.rgb) < 0.008f;
        }
        if (dot(currDelta, currDelta) > 100.0f)
        {
            float2 at = uvCurr - currMotion * invFrame;
            currCovered = all(at >= 0.5f * invFrame) && all(at <= 1.0f - 0.5f * invFrame)
                && length(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb - currSample.rgb) < 0.008f;
        }
        if (currCovered && !prevCovered)
            { warped = prevSample; occluderResolved = true; }
        else if (prevCovered && !currCovered)
        {
            float prevLen2 = dot(prevMotion, prevMotion);
            float along = dot(mvPx, prevMotion);
            if (uncovered < 0.05f)
                { warped = currSample; occluderResolved = true; }
            // Parallel, slower motion can carry the layer revealed behind the unsupported warp.
            else if (prevLen2 >= 100.0f && prevLen2 < mvLen2 && along > 0.0f && along * along > 0.9f * prevLen2 * mvLen2)
            {
                float2 tap = uv + (1.0f - Alpha) * prevMotion * invFrame;
                if (all(tap >= 0.5f * invFrame) && all(tap <= 1.0f - 0.5f * invFrame))
                {
                    float4 revealed = CurrFrame.SampleLevel(LinearClamp, tap, 0);
                    // A screen-fixed glyph can be visible at the tap in both frames.
                    float3 previousAtTap = PrevFrame.SampleLevel(LinearClamp, tap, 0).rgb;
                    if (UiThreshold <= 0.0f || length(previousAtTap - revealed.rgb) > 0.015f)
                        { warped = revealed; occluderResolved = true; }
                }
            }
        }
    }

    const float HudTapMotion2 = 144.0f; // Fast warps can cross a whole HUD edge or gap.
    const float HudTapStill = 0.25f; // Opposite-frame change at the tap, relative to its contrast (translucent HUD shows the backdrop).
    const float HudTapContrast = 0.22f; // Require strong separation from both local endpoints and any peer tap.
    const float HudTapShape = 0.03f; // A screen-fixed tap keeps its local shape; a moving texture overlapping itself does not.
    bool hudTapBlocked = false;
    [branch] if (UiThreshold > 0.0f && !layerFront && !occluderResolved && mvLen2 >= HudTapMotion2
        && (prevValid * currValid == 0.0f || diff > HudTapContrast))
    {
        bool blockPrev = false;
        bool blockCurr = false;
        float prevContrast = min(length(prevSample.rgb - linearPrev.rgb), length(prevSample.rgb - linearCurr.rgb));
        float currContrast = min(length(currSample.rgb - linearPrev.rgb), length(currSample.rgb - linearCurr.rgb));
        [branch] if (prevValid > 0.0f && prevContrast > HudTapContrast)
            blockPrev = length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < HudTapStill * prevContrast
                && InPlaceStructureError(uvPrev, invFrame).x < HudTapShape;
        [branch] if (currValid > 0.0f && currContrast > HudTapContrast)
            blockCurr = length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < HudTapStill * currContrast
                && InPlaceStructureError(uvCurr, invFrame).x < HudTapShape;

        // The clear tap must match its own endpoint; otherwise this is a disocclusion, not a HUD copy.
        bool prevClear = prevValid > 0.0f && !blockPrev && length(prevSample.rgb - linearPrev.rgb) < HudTapContrast;
        bool currClear = currValid > 0.0f && !blockCurr && length(currSample.rgb - linearCurr.rgb) < HudTapContrast;
        bool hudOneSided = prevValid * currValid == 0.0f;
        hudTapBlocked = (blockPrev || blockCurr) && (prevClear || currClear || hudOneSided);
        if (hudTapBlocked)
            warped = prevClear ? prevSample : currClear ? currSample : unwarped;
    }

    // The soft layer blend can mix a rejected source back in.
    [branch] if (UiThreshold > 0.0f && !coherentWarp && !layerFront)
    {
        // Estimate the common screen-space layer from paired samples at each warp tap.
        // Transport only the endpoint's deviation from that layer across a stationary edge.
        [branch] if (mvLen2 > 0.25f && prevValid * currValid > 0.0f && !hudTapBlocked)
        {
            float3 prevOther = CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb;
            float3 currOther = PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb;
            float3 prevLayer = lerp(prevSample.rgb, prevOther, Alpha);
            float3 currLayer = lerp(currOther, currSample.rgb, Alpha);
            float prevStill = 1.0f - smoothstep(0.002f, 0.012f, length(prevSample.rgb - prevOther));
            float currStill = 1.0f - smoothstep(0.002f, 0.012f, length(currSample.rgb - currOther));
            float centerStill = 1.0f - smoothstep(0.002f, 0.012f, staticDiff);
            float2 edge = smoothstep(0.18f, 0.38f, float2(length(prevLayer - unwarped.rgb),
                                                           length(currLayer - unwarped.rgb)));
            // An agreeing warp or resolved disocclusion needs a persistent color boundary as corroboration.
            if (diff <= 0.012f || uncovered > 0.0f)
            {
                float2 prevBoundary = float2(length(Chroma(prevSample.rgb - linearPrev.rgb)),
                                             length(Chroma(currOther - linearPrev.rgb)));
                float2 currBoundary = float2(length(Chroma(prevOther - linearCurr.rgb)),
                                             length(Chroma(currSample.rgb - linearCurr.rgb)));
                edge *= smoothstep(0.003f, 0.025f, min(prevBoundary, currBoundary));
            }
            float2 blocked = edge * float2(prevStill, currStill);
            float3 residual = lerp(prevSample.rgb - prevLayer, currSample.rgb - currLayer, Alpha);
            float3 separated = unwarped.rgb + residual * (1.0f - centerStill);
            // One uncovered tap can supply background hidden by a stationary glyph in the other.
            float preferCurr = blocked.x - blocked.y;
            float3 clear = preferCurr > 0.0f ? currSample.rgb : prevSample.rgb;
            separated = lerp(separated, clear, (preferCurr > 0.0f ? 1.0f - Alpha : Alpha) * abs(preferCurr) * (1.0f - centerStill));
            float evidence = max(max(blocked.x, blocked.y), centerStill * max(edge.x, edge.y));
            warped.rgb = lerp(warped.rgb, separated, evidence * archWeight);
            canResolveSilhouette = canResolveSilhouette && evidence == 0.0f;
        }

        float3 prevChroma = Chroma(linearPrev.rgb);
        float3 currChroma = Chroma(linearCurr.rgb);
        float3 warpedChroma = Chroma(warped.rgb);
        float changedHue = smoothstep(0.045f, 0.15f, length(warpedChroma - currChroma));
        float colorAnchor = StationaryChroma(prevChroma, currChroma) * changedHue;
        staticMask = max(staticMask, colorAnchor);
    }


    // Nearly identical direct samples are better evidence than an unreliable warp.
    if (projectedSize.x > 0 && staticDiff < 0.05f && (supportError > 2.0f || diff > staticDiff + 0.04f))
        staticMask = max(staticMask, 1.0f - smoothstep(0.008f, 0.05f, staticDiff));
    // A brief loss of dense-flow support should not pull a screen-fixed overlay to an endpoint.
    if (projectedSize.x > 0 && UiThreshold > 0.0f && all(flowSize == FrameSize / 4u))
    {
        float stable = 1.0f - smoothstep(0.16f, 0.50f, staticDiff);
        float unreliable = max(bad, uncovered) * smoothstep(0.04f, 0.20f, diff);
        staticMask = max(staticMask, 0.75f * stable * unreliable);
    }
    // A bright fixed HUD border can be sampled by both agreeing warp taps and carried into a translucent
    // interior; the chroma-gated layer separation rejects white/grey. Pin pixels whose warped colour is
    // near-white, differs from the unwarped pixel, and whose warp endpoints are unchanged across frames.
    if (UiThreshold > 0.0f && diff < 0.012f && min(baseWarped.r, min(baseWarped.g, baseWarped.b)) > 0.9f
        && staticDiff > 0.002f && length(baseWarped.rgb - unwarped.rgb) > 0.15f
        && length(prevSample.rgb - CurrFrame.SampleLevel(LinearClamp, uvPrev, 0).rgb) < 0.002f
        && length(currSample.rgb - PrevFrame.SampleLevel(LinearClamp, uvCurr, 0).rgb) < 0.002f)
        staticMask = 1.0f;
    float4 resolved = lerp(warped, hudTarget, layerFront ? 0.0f : staticMask);
    bool foregroundRecovered = false;
    canResolveSilhouette = canResolveSilhouette && !occluderResolved && !hudTapBlocked && staticMask == 0.0f;
    // The local background can agree in both frames even when a different layer passes over it at the midpoint.
    [branch] if (projectedSize.y == 3u * flowSize.y && !scrollActive
        && !(layer.x >= 1.85f && staticDiff < 0.002f))
    {
        uint projectedForeground = ProjectedFlow.Load(int3(nearestFlow + int2(0, 2u * flowSize.y), 0));
        bool fastForeground = projectedForeground != 0xffffffffu
            || (max(mvLen2, dot(mvNearest, mvNearest)) >= 576.0f
                && (diff > 0.03f || supportError > 2.0f || length(resolved.rgb - baseWarped.rgb) > 0.035f));
        float bestError = 0.11f;
        // Loop-invariant; evaluated lazily at most once each.
        bool stillShapeKnown = false, stillShapeBlocks = false;
        bool localShapeKnown = false;
        float localShapeY = 0.0f;
        [loop] for (uint i = 0u; fastForeground && i < 8u; ++i)
        {
            if (i == 1u && all(mvNearest == mvPx))
                continue;
            float2 foreground = i == 0u ? mvPx : mvNearest;
            if (i >= 2u)
            {
                if (i >= 4u && bestError < 0.03f)
                    break;
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                int2 cell = clamp(nearestFlow + offsets[max(i, 3u) - 3u], int2(0, 0), maxFlow);
                uint packed = i == 2u ? projectedForeground : ProjectedFlow.Load(int3(cell, 0));
                if (packed == 0xffffffffu)
                    continue;
                foreground = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
            }
            if (dot(foreground, foreground) < 576.0f)
                continue;
            float2 step = foreground * invFrame;
            float2 p = uv - step * Alpha;
            float2 q = uv + step * (1.0f - Alpha);
            float4 ps = PrevFrame.SampleLevel(LinearClamp, p, 0);
            float4 qs = CurrFrame.SampleLevel(LinearClamp, q, 0);
            float score = length(ps.rgb - qs.rgb);
            float4 candidate = lerp(ps, qs, Alpha);
            if (score >= bestError || length(candidate.rgb - resolved.rgb) < 0.075f)
                continue;
            float movement = min(length(ps.rgb - CurrFrame.SampleLevel(LinearClamp, p, 0).rgb),
                                 length(qs.rgb - PrevFrame.SampleLevel(LinearClamp, q, 0).rgb));
            if (movement <= 0.10f)
                continue;
            if (staticDiff <= 0.08f)
            {
                if (!stillShapeKnown)
                {
                    stillShapeBlocks = StructureError(uv, uv, invFrame).y >= 0.06f;
                    stillShapeKnown = true;
                }
                if (stillShapeBlocks)
                    continue;
            }
            if (PairError(p, q, invFrame) >= 0.11f)
                continue;
            // Flat clothing can match by color when the source cell confirms its trajectory.
            bool solidMatch = score < 0.01f && length(Chroma(candidate.rgb - resolved.rgb)) > 0.12f;
            if (!solidMatch)
            {
                float2 shape = StructureError(p, q, invFrame);
                float2 localDifference = foreground - mvPx;
                if (shape.y < 0.07f || shape.x > 0.02f + 0.3f * shape.y)
                    continue;
                if (dot(localDifference, localDifference) > 16.0f)
                {
                    if (!localShapeKnown)
                    {
                        localShapeY = StructureError(uvPrev, uvCurr, invFrame).y;
                        localShapeKnown = true;
                    }
                    if (shape.y < 1.4f * localShapeY)
                        continue;
                }
            }
            // The projected trajectory must still match the flow at the sampled source pixel.
            if (SourceFlowError(uv, foreground, invFrame, flowSize) >= 2.0f)
                continue;
            resolved = candidate;
            foregroundRecovered = true;
            bestError = score;
        }
        // A layer verified at only one endpoint can leak into the unwarped fallback after it leaves or arrives.
        // The mostly-still tint path already handles hover and pointer transitions.
        [branch] if (RecoverEndpoint != 0u && (layer.x == 0.0f || layer.x >= 1.25f)
            && bestError == 0.11f && staticDiff > 0.12f
            && (diff > 0.035f || length(resolved.rgb - baseWarped.rgb) > 0.035f))
        {
            float3 delta = linearCurr.rgb - linearPrev.rgb;
            float3 color = resolved.rgb - linearPrev.rgb;
            float phase = saturate(dot(color, delta) / dot(delta, delta));
            if (length(color - phase * delta) < 0.10f)
            {
                bool departureStroke = BrightStrokeOverFlatBackground(linearPrev.rgb, linearCurr.rgb, CurrFrame, uv, invFrame);
                bool arrivalStroke = BrightStrokeOverFlatBackground(linearCurr.rgb, linearPrev.rgb, PrevFrame, uv, invFrame);
                bool departed = departureStroke && dot(mvNearest, mvNearest) >= 576.0f
                    && MovingEndpointMatches(uv, uv + mvNearest * invFrame, invFrame);
                bool arrived = false;
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                [loop] for (uint i = 0u; arrivalStroke && !arrived && i < 5u; ++i)
                {
                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
                    uint packed = ProjectedFlow.Load(int3(cell + int2(0, flowSize.y), 0));
                    if (packed == 0xffffffffu)
                        continue;
                    float2 travel = MotionVectors.Load(int3(packed & 0xfffu, (packed >> 12) & 0xfffu, 0));
                    if (dot(travel, travel) >= 576.0f)
                        arrived = MovingEndpointMatches(uv - travel * invFrame, uv, invFrame);
                }
                if (arrived && !departed && phase > 0.12f)
                {
                    resolved = linearPrev;
                    canResolveSilhouette = false;
                }
                else if (departed && !arrived && phase < 0.88f)
                {
                    resolved = linearCurr;
                    canResolveSilhouette = false;
                }
            }
        }
    }
    // Agreeing fast taps can both miss the fringe of a translucent screen-fixed layer.
    const float HudFringeChangedShare = 0.50f;
    const float HudFringeFastMotion2 = 144.0f;
    const float HudFringeMaxTapDiff = 0.04f;
    const float HudFringeMinEndpointDiff = 0.004f;
    const float HudFringeMaxEndpointDiff = 0.08f;
    const float HudFringeMinContrast = 0.30f;
    const float HudFringeRelativeChange = 0.20f;
    // Exact endpoint agreement is also what a moving object sees over a still backdrop.
    [branch] if (UiThreshold > 0.0f && !scrollActive && !layerFront && !foregroundRecovered
        && layer.x >= 1.0f + HudFringeChangedShare && mvLen2 >= HudFringeFastMotion2
        && prevValid * currValid > 0.0f && diff < HudFringeMaxTapDiff
        && staticDiff > HudFringeMinEndpointDiff && staticDiff < HudFringeMaxEndpointDiff)
    {
        float contrast = min(length(resolved.rgb - linearPrev.rgb), length(resolved.rgb - linearCurr.rgb));
        [branch] if (contrast > HudFringeMinContrast && staticDiff < HudFringeRelativeChange * contrast)
        {
            bool stillNearby = cornerStill;
            [branch] if (!stillNearby)
            {
                // The immediate four cells can all straddle the edge.
                const int2 offsets[4] = { int2(-2, 0), int2(2, 0), int2(0, -2), int2(0, 2) };
                [unroll] for (int i = 0; i < 4; ++i)
                {
                    int2 cell = clamp(nearestFlow + offsets[i], int2(0, 0), maxFlow);
                    float2 nearby = MotionVectors.Load(int3(cell, 0));
                    stillNearby = stillNearby || dot(nearby, nearby) <= HudFringeStillMotion2;
                }
            }
            if (stillNearby)
            {
                resolved = hudTarget;
                canResolveSilhouette = false;
            }
        }
    }
    // Moving scenery seen through a screen-fixed translucent box: the dimmed copy exists only inside the
    // box, so a warp that leaves it brings undimmed scenery, and block matches inside it are incoherent
    // (the outline is in every block) or alias the interior. Neither endpoint holds the midpoint, so the
    // final colour is the crossfade. A coherent warp that stays inside (a list scrolling in its panel)
    // and slow content (< 8 px) keep the warp.
    float insideOutline = 0.0f;
    bool incoherentField = gridVariation > 16.0f || supportError > 2.0f;
    [branch] if (UiThreshold > 0.0f && !scrollActive && staticDiff > 0.02f
        && (incoherentField || dot(mvPx, mvPx) > 64.0f))
    {
#ifdef OUTLINE_AXIAL_FALLBACK
        float axial = 1.0f;
#else
        float axial = AxialEnclosure(tid.xy);
#endif
        [branch] if (axial != 0.0f)
            insideOutline = StaticOutline(uv, invFrame, incoherentField, -mvPx * Alpha, mvPx * (1.0f - Alpha), axial);
    }

    // The same for a panel too large for those walks, where the two warped samples disagree. What scrolls inside a
    // frame moves coherently and stays in it.
    [branch] if (panel > insideOutline && diff > 0.015f && (incoherentField
        || HudPanel.SampleLevel(LinearClamp, uv - mvPx * Alpha * invFrame, 0) < 1.0f
        || HudPanel.SampleLevel(LinearClamp, uv + mvPx * (1.0f - Alpha) * invFrame, 0) < 1.0f))
    {
        insideOutline = panel;
        layerFront = false;
    }

    canResolveSilhouette = canResolveSilhouette && !foregroundRecovered && insideOutline == 0.0f;
    [branch] if (canResolveSilhouette)
    {
        int2 i0 = int2(floor(uv * float2(flowSize) - 0.5f));
        resolved = ResolveSilhouetteBoundary(uv, invFrame, i0, flowSize, mvPx, diff, resolved);
    }

    OutputFrame[tid.xy] = lerp(resolved, unwarped, layerFront ? 0.0f : insideOutline);
}
