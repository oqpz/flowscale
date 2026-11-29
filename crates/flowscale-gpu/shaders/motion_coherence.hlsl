// Coherence propagation for optical flow on periodic texture (cs_5_0).
// On repeating texture (e.g. 13 px stud grids under perspective) a cell's best match and a +-1-period alias
// cost nearly the same, so independently estimated cells pick different periods; synthesis then mixes the
// two warps and the texture cancels to flat grey. Each pass lets every cell adopt a vector held by a cell
// `Jump` cells away when that vector explains the cell's own (wider) patch about as well while agreeing with
// the robust neighbourhood: cost = SAD25 + Lambda * |v - medoid|. Unique strong matches (fast motion, edges)
// still win on SAD. Run with Jump = 8, 4, 2, 1 to carry reliable vectors across wide ambiguous regions.
cbuffer CoherenceParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    uint Jump;
    float Lambda;
    uint Radius; // estimator search radius (4 = single-pass low path)
    uint Pad;
};

Texture2D<float2> InMotion : register(t0);
Texture2D<float> InConfidence : register(t1);
Texture2D<float4> PrevFrame : register(t2);
Texture2D<float4> CurrFrame : register(t3);
SamplerState LinearClamp : register(s0);
RWTexture2D<float2> OutMotion : register(u0);
RWTexture2D<float> OutConfidence : register(u1);

// Disagreement below max(2 px, 15% of the cell's motion) is ordinary perspective/rotation variation between
// cells (it grows with speed), not a period alias (a whole texture period, independent of speed).
float AliasGap2(float2 own)
{
    float gap = max(2.0f, 0.15f * length(own));
    return gap * gap;
}

// Disagreement with the medoid only has to outweigh near-ties between period aliases; capping it lets a
// clearly better unique match win (a fast thin object, a real motion boundary). Static HUD structure is
// handled separately by the stationary-edge veto.
float Disagreement(float2 v, float2 medoid)
{
    return min(length(v - medoid), 6.0f);
}

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

// x: SAD over 25 taps on a 2 px grid (9x9 span), wider support than the estimator's 9-tap 5x5 patch.
// y: SAD over the central 9 of those taps (the estimator's 5x5 span), from the same fetches.
float2 SadPair(float prevTaps[25], int2 center, float2 mv, float2 invFrame)
{
    float2 base = (float2(center) + 0.5f + mv) * invFrame;
    float2 sad = 0.0f;
    [unroll] for (int j = 0; j < 5; ++j)
        [unroll] for (int i = 0; i < 5; ++i)
        {
            float e = abs(prevTaps[j * 5 + i]
                - Luma(CurrFrame.SampleLevel(LinearClamp, base + float2(i * 2 - 4, j * 2 - 4) * invFrame, 0).rgb));
            sad.x += e;
            if (i >= 1 && i <= 3 && j >= 1 && j <= 3)
                sad.y += e;
        }
    return sad;
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (tid.x >= FlowSize.x || tid.y >= FlowSize.y)
        return;

    int2 cell = int2(tid.xy);
    int2 center = int2((float2(cell) + 0.5f) * float2(FrameSize) / float2(FlowSize));
    float2 invFrame = 1.0f / float2(FrameSize);

    float2 cands[9];
    float confs[9];
    int k = 0;
    [unroll] for (int dy = -1; dy <= 1; ++dy)
        [unroll] for (int dx = -1; dx <= 1; ++dx)
        {
            int2 p = clamp(cell + int2(dx, dy) * int(Jump), int2(0, 0), int2(FlowSize) - 1);
            cands[k] = InMotion.Load(int3(p, 0));
            confs[k] = InConfidence.Load(int3(p, 0));
            ++k;
        }

    // Keep the incoming vector when there is nothing to arbitrate or no fair comparison:
    //  - no alias-level disagreement: periodic aliases differ by about a texture period (>= 4 px), while
    //    neighbouring cells legitimately differ by a pixel or two under perspective/rotation;
    //  - the jump stencil leaves the flow grid (clamping would duplicate edge cells as extra medoid votes);
    //  - a candidate's 9x9 patch (+1 px refine) would leave the frame (clamped samples score
    //    correspondences that do not exist, e.g. beating an exact SAD = 0 match at a screen border);
    //  - near the grid border, the nearest interior cell's motion leaves the frame: the true match is
    //    off-screen and an in-frame alias would only look supported.
    float spread = 0.0f;
    [unroll] for (int e = 0; e < 9; ++e)
        spread = max(spread, dot(cands[e] - cands[4], cands[e] - cands[4]));
    bool supported = all(cell >= int(Jump)) && all(cell + int(Jump) < int2(FlowSize))
        && all(center >= 5) && all(center <= int2(FrameSize) - 6);
    [unroll] for (int t = 0; t < 9; ++t)
    {
        float2 q = float2(center) + cands[t];
        supported = supported && all(q >= 5.0f) && all(q <= float2(FrameSize) - 6.0f);
    }
    int2 inset = int2(min(uint2(8, 8), (FlowSize - 1u) >> 1));
    int2 interior = clamp(cell, inset, int2(FlowSize) - 1 - inset);
    float2 interiorMatch = float2(center) + InMotion.Load(int3(interior, 0));
    supported = supported && all(interiorMatch >= 5.0f) && all(interiorMatch <= float2(FrameSize) - 6.0f);
    float aliasGap2 = AliasGap2(cands[4]);
    if (spread <= aliasGap2 || !supported)
    {
        OutMotion[tid.xy] = cands[4];
        OutConfidence[tid.xy] = confs[4];
        return;
    }

    // Medoid: the candidate with the smallest summed distance to the others (robust, an actual vector).
    float2 medoid = cands[4];
    float medoidCost = 1e30f;
    [unroll] for (int a = 0; a < 9; ++a)
    {
        float c = 0.0f;
        [unroll] for (int b = 0; b < 9; ++b)
            c += length(cands[a] - cands[b]);
        if (c < medoidCost)
        {
            medoidCost = c;
            medoid = cands[a];
        }
    }
    // Already in the consensus basin: nothing to snap to.
    if (dot(medoid - cands[4], medoid - cands[4]) <= aliasGap2)
    {
        OutMotion[tid.xy] = cands[4];
        OutConfidence[tid.xy] = confs[4];
        return;
    }

    float prevTaps[25];
    float stillTaps[25];
    [unroll] for (int j = 0; j < 5; ++j)
        [unroll] for (int i = 0; i < 5; ++i)
        {
            int2 q = center + int2(i * 2 - 4, j * 2 - 4);
            prevTaps[j * 5 + i] = Luma(PrevFrame.Load(int3(q, 0)).rgb);
            stillTaps[j * 5 + i] = Luma(CurrFrame.Load(int3(q, 0)).rgb);
        }

    // A 9x9 patch can span a static HUD glyph and the moving world behind it; the medoid then pulls the
    // glyph's cell onto the world layer. Stationary high-contrast structure (an edge present unchanged in
    // both frames at zero motion) vetoes coherence and keeps the cell's own vector.
    bool stationaryEdge = false;
    [unroll] for (int et = 0; et < 25; ++et)
        [unroll] for (int axis = 0; axis < 2; ++axis)
        {
            bool inPatch = axis == 0 ? (et % 5) < 4 : et < 20;
            int next = min(et + (axis == 0 ? 1 : 5), 24);
            float dp = prevTaps[next] - prevTaps[et];
            float dq = stillTaps[next] - stillTaps[et];
            stationaryEdge = stationaryEdge || (inPatch && abs(prevTaps[et] - stillTaps[et]) < 0.002f
                && min(abs(dp), abs(dq)) > 0.1f && dp * dq > 0.0f
                && abs(dp - dq) < 0.5f * max(abs(dp), abs(dq)));
        }
    if (stationaryEdge)
    {
        OutMotion[tid.xy] = cands[4];
        OutConfidence[tid.xy] = confs[4];
        return;
    }

    // Index 4 is the cell's own vector; ties keep it.
    float2 best = cands[4];
    float2 ownFit = SadPair(prevTaps, center, best, invFrame);
    // The low path's single-pass search has no pyramid seeds to recover from a wrong vote: keep an exact
    // match (the medoid penalty can otherwise prefer an alias with nonzero SAD).
    if (Radius == 4u && ownFit.x < 1e-6f)
    {
        OutMotion[tid.xy] = cands[4];
        OutConfidence[tid.xy] = confs[4];
        return;
    }
    // The 9x9 patch fits much worse than its centre: it spans two visibility layers (e.g. a pillar edge).
    // A candidate may then only win on the outer layer if it keeps the centre matched as well as own does.
    bool layerEdge = ownFit.x > ownFit.y * (25.0f / 9.0f) + 0.5f;
    float bestCost = ownFit.x + Lambda * Disagreement(best, medoid);
    float ownDisagreement = length(cands[4] - medoid);
    [unroll] for (int c = 0; c < 9; ++c)
    {
        // Only alias-level alternatives that move the cell towards the neighbourhood consensus, each
        // evaluated once. Without the consensus condition the wider patch alone would decide, and at layer
        // boundaries (a translucent panel over moving background) it prefers outliers whose patch stays
        // within one layer and spreads them across the panel.
        bool repeat = dot(cands[c] - cands[4], cands[c] - cands[4]) <= aliasGap2
            || length(cands[c] - medoid) >= ownDisagreement;
        [unroll] for (int r = 0; r < c; ++r)
            repeat = repeat || dot(cands[c] - cands[r], cands[c] - cands[r]) < 0.25f;
        if (c == 4 || repeat)
            continue;
        float2 fit = SadPair(prevTaps, center, cands[c], invFrame);
        float cost = fit.x + Lambda * Disagreement(cands[c], medoid);
        if (cost < bestCost && !(layerEdge && fit.y > ownFit.y + 0.01f))
        {
            bestCost = cost;
            best = cands[c];
        }
    }

    // An adopted vector came from another cell: one-pixel refinement keeps it locally exact (perspective
    // changes motion across cells). The cell's own vector was already refined by the estimator.
    if (any(best != cands[4]))
    {
        float2 seed = best;
        [unroll] for (int ry = -1; ry <= 1; ++ry)
            [unroll] for (int rx = -1; rx <= 1; ++rx)
            {
                if (rx == 0 && ry == 0)
                    continue;
                float2 v = seed + float2(rx, ry);
                float2 fit = SadPair(prevTaps, center, v, invFrame);
                float cost = fit.x + Lambda * Disagreement(v, medoid);
                if (cost < bestCost && !(layerEdge && fit.y > ownFit.y + 0.01f))
                {
                    bestCost = cost;
                    best = v;
                }
            }
    }
    OutMotion[tid.xy] = best;
    // Keep the cell's own confidence: synthesis gates HUD/occlusion protection on it.
    OutConfidence[tid.xy] = confs[4];
}
