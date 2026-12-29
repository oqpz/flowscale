// Spatial 3x3 outlier suppression & coherence filtering for optical flow (cs_5_0).
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;
    uint CoarseStride;
};

Texture2D<float2> RawMotion : register(t0);
Texture2D<float> RawOcclusion : register(t1);
Texture2D<float4> PrevFrame : register(t2);
Texture2D<float4> CurrFrame : register(t3);
Texture2D<float4> GlobalModel : register(t4); // texel 0: a turn (roll, yaw, vertical shift); w 3 when the local search cannot follow it
RWTexture2D<float2> OutMotion : register(u0);
RWTexture2D<float> OutOcclusion : register(u1);
SamplerState LinearClamp : register(s0);

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

float ForwardSad5(float2 uv, float2 mvPx, float2 invFrame)
{
    float2 uvCurr = uv + mvPx * invFrame;
    const float2 taps[5] = {
        float2(0.0f, 0.0f),
        float2(-2.0f, 0.0f),
        float2(2.0f, 0.0f),
        float2(0.0f, -2.0f),
        float2(0.0f, 2.0f)
    };
    float sad = 0.0f;
    [unroll] for (int i = 0; i < 5; ++i)
    {
        float2 d = taps[i] * invFrame;
        float lp = Luma(PrevFrame.SampleLevel(LinearClamp, saturate(uv + d), 0).rgb);
        float lc = Luma(CurrFrame.SampleLevel(LinearClamp, saturate(uvCurr + d), 0).rgb);
        sad += abs(lp - lc);
    }
    return sad;
}

bool PatchAgrees(float2 uv, float2 motion, float2 texel)
{
    float2 q = uv + motion * texel;
    if (any(q < 2.5f * texel) || any(q > 1.0f - 2.5f * texel))
        return false;
    const float2 taps[4] = { float2(-2,0), float2(2,0), float2(0,-2), float2(0,2) };
    float p0 = Luma(PrevFrame.SampleLevel(LinearClamp, uv, 0).rgb);
    float q0 = Luma(CurrFrame.SampleLevel(LinearClamp, q, 0).rgb);
    float dotPQ = 0.0f, dotPP = 0.0f, dotQQ = 0.0f;
    [unroll] for (int i = 0; i < 4; ++i)
    {
        float p = Luma(PrevFrame.SampleLevel(LinearClamp, uv + taps[i] * texel, 0).rgb) - p0;
        float c = Luma(CurrFrame.SampleLevel(LinearClamp, q + taps[i] * texel, 0).rgb) - q0;
        dotPQ += p * c;
        dotPP += p * p;
        dotQQ += c * c;
    }
    return dotPP > 0.00005f && dotQQ > 0.00005f && dotPQ > 0.0f
        && dotPQ * dotPQ > 0.90f * dotPP * dotQQ
        && max(dotPP, dotQQ) <= 9.0f * min(dotPP, dotQQ);
}

// The turn's motion of a cell in pixels (roll, yaw, vertical shift, see wide_yaw.hlsl).
float2 TurnMotion(int2 cell, float3 turn)
{
    float2 p = 2.0f * (float2(cell) + 0.5f) / float2(FlowSize) - 1.0f;
    float2 q = float2(p.x + turn.y, p.y * sqrt(1.0f + turn.y * turn.y)) / max(1.0f - turn.y * p.x, 0.1f);
    float rollSin, rollCos;
    sincos(turn.x, rollSin, rollCos);
    float aspect = float(FrameSize.x) / float(FrameSize.y);
    q = float2(rollCos * q.x + rollSin * q.y / aspect, -rollSin * q.x * aspect + rollCos * q.y + turn.z);
    return 0.5f * (q - p) * float2(FrameSize);
}

static const float2 Ring[16] = { // cells at 135 rows: 24 and 56 px at 1080p
    float2(3, 0), float2(-3, 0), float2(0, 3), float2(0, -3), float2(2, 2), float2(-2, 2), float2(2, -2), float2(-2, -2),
    float2(7, 0), float2(-7, 0), float2(0, 7), float2(0, -7), float2(5, 5), float2(-5, 5), float2(5, -5), float2(-5, -5)
};

int2 RingCell(int2 cell, int i)
{
    return cell + int2(round(Ring[i] * float(FlowSize.y) / 135.0f));
}

bool Inside(int2 cell)
{
    return all(cell >= 0) && all(cell < int2(FlowSize));
}

// How many cells of the ring hold this motion too: what the search found by chance does not repeat.
uint Votes(int2 cell, float2 motion)
{
    uint votes = 0u;
    [unroll] for (int i = 0; i < 16; ++i)
    {
        int2 p = RingCell(cell, i);
        float2 d = RawMotion.Load(int3(p, 0)) - motion;
        votes += Inside(p) && dot(d, d) < 9.0f ? 1u : 0u;
    }
    return votes;
}

// The same shape at the same place in both frames whatever shines through: HUD, also translucent.
bool ShapeStays(float2 uv, float2 texel)
{
    float2 mean = 0.0f;
    float3 square = 0.0f;
    [unroll] for (int i = 0; i < 9; ++i)
    {
        float2 at = uv + 3.0f * float2(i % 3 - 1, i / 3 - 1) * texel;
        float2 v = float2(Luma(PrevFrame.SampleLevel(LinearClamp, at, 0).rgb), Luma(CurrFrame.SampleLevel(LinearClamp, at, 0).rgb));
        mean += v / 9.0f;
        square += float3(v.x * v.x, v.y * v.y, v.x * v.y) / 9.0f;
    }
    float3 spread = square - float3(mean.x * mean.x, mean.y * mean.y, mean.x * mean.y);
    return min(spread.x, spread.y) > 0.0004f && spread.z > 0.0f && spread.z * spread.z > 0.81f * spread.x * spread.y;
}

// Fast turn, and the search found nothing here that repeats around: the cell belongs to a tracked layer beside it
// (a weapon), stands still (HUD) or turns with the world.
float2 LayerOrTurn(int2 cell, float2 own, float2 world, float3 turn, bool leaves)
{
    float2 around[16];
    bool layer[16];
    uint turning = 0u;
    [unroll] for (int i = 0; i < 16; ++i)
    {
        int2 p = RingCell(cell, i);
        around[i] = RawMotion.Load(int3(p, 0));
        bool turns = length(around[i] - TurnMotion(p, turn)) < 10.0f;
        layer[i] = Inside(p) && !turns;
        turning += Inside(p) && turns ? 1u : 0u;
    }
    uint most = 0u;
    float2 other = own;
    [unroll] for (int j = 0; j < 16; ++j)
    {
        uint votes = 0u;
        [unroll] for (int k = 0; k < 16; ++k)
        {
            float2 d = around[k] - around[j];
            votes += layer[k] && dot(d, d) < 9.0f ? 1u : 0u;
        }
        if (layer[j] && votes > most) { most = votes; other = around[j]; }
    }
    float2 invFrame = 1.0f / float2(FrameSize);
    float2 uv = (float2(cell) + 0.5f) / float2(FlowSize);
    float ownSad = ForwardSad5(uv, own, invFrame);
    float otherSad = ForwardSad5(uv, other, invFrame);
    float worldSad = leaves ? 1e3f : ForwardSad5(uv, world, invFrame);
    if (most >= 4u && otherSad <= min(2.0f * ownSad + 0.06f, ownSad + 0.14f)
        && (most > turning ? leaves || otherSad < worldSad : !leaves && otherSad < 0.7f * worldSad))
        return other;
    float stillSad = ForwardSad5(uv, 0.0f, invFrame);
    if (stillSad < worldSad && (ShapeStays(uv, invFrame) || (stillSad < 0.05f && worldSad > 0.4f && !leaves)))
        return 0.0f;
    // The turn carries it behind a tracked layer: nothing there to compare with.
    int2 there = int2((uv + world * invFrame) * float2(FlowSize));
    float2 cover = RawMotion.Load(int3(there, 0));
    if (leaves || (length(cover - TurnMotion(there, turn)) >= 10.0f && Votes(there, cover) >= 4u))
        return world;
    // A blade or a panel: the turn shows something else there.
    return worldSad > ownSad + 0.7f ? own : world;
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (tid.x >= FlowSize.x || tid.y >= FlowSize.y)
        return;

    float2 mvs[9];
    bool valid[9];
    int validCount = 0;
    [unroll] for (int dy = -1; dy <= 1; ++dy)
    {
        [unroll] for (int dx = -1; dx <= 1; ++dx)
        {
            int idx = (dy + 1) * 3 + (dx + 1);
            int2 p = int2(tid.xy) + int2(dx, dy);
            bool inBounds = (p.x >= 0 && p.y >= 0 && p.x < (int)FlowSize.x && p.y < (int)FlowSize.y);
            valid[idx] = inBounds;
            mvs[idx] = inBounds ? RawMotion.Load(int3(p, 0)) : float2(0.0f, 0.0f);
            validCount += inBounds ? 1 : 0;
        }
    }

    float2 centerMv = mvs[4];
    int centerSupport = 0;
    [unroll] for (int j = 0; j < 9; ++j)
    {
        if (valid[j])
        {
            float2 diff = mvs[j] - centerMv;
            if (dot(diff, diff) <= 4.0f)
                centerSupport += 1;
        }
    }

    float2 candMv = centerMv;
    int candSupport = centerSupport;
    [unroll] for (int i = 0; i < 9; ++i)
    {
        if (i == 4 || !valid[i])
            continue;
        float2 candidate = mvs[i];
        int sup = 0;
        [unroll] for (int k = 0; k < 9; ++k)
        {
            if (valid[k])
            {
                float2 diff = mvs[k] - candidate;
                if (dot(diff, diff) <= 4.0f)
                    sup += 1;
            }
        }
        if (sup > candSupport)
        {
            candSupport = sup;
            candMv = candidate;
        }
    }

    float2 chosenMv = centerMv;
    int chosenSupport = centerSupport;
    float2 delta = centerMv - candMv;
    bool isOutlier = (centerSupport < candSupport)
        && (candSupport * 9 >= 5 * validCount)
        && (dot(delta, delta) > 6.25f);
    if (isOutlier)
    {
        float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
        float2 invFrame = 1.0f / float2(FrameSize);
        float centerSad = ForwardSad5(uv, centerMv, invFrame);
        float candSad = ForwardSad5(uv, candMv, invFrame);
        if (candSad < centerSad * 0.85f + 0.002f)
        {
            chosenMv = candMv;
            chosenSupport = candSupport;
        }
    }

    float scaledSupport = (validCount > 0) ? (float(chosenSupport) * 9.0f / float(validCount)) : float(chosenSupport);
    float coherence = saturate((scaledSupport - 2.0f) / 5.0f);
    // A strong camera translation can rescue isolated vectors on translucent
    // regions, where contrast changes but the background texture still aligns.
    if (scaledSupport < 6.0f)
    {
        uint2 mid = FlowSize / 2;
        float2 pan = RawMotion.Load(int3(mid, 0));
        if (dot(pan, pan) >= 400.0f && length(pan - chosenMv) > 2.0f)
        {
            const float2 positions[4] = { float2(0.25f,0.5f), float2(0.75f,0.5f), float2(0.5f,0.25f), float2(0.5f,0.75f) };
            bool agrees = true;
            [unroll] for (int k = 0; k < 4; ++k)
            {
                float2 offset = RawMotion.Load(int3(int2(float2(FlowSize) * positions[k]), 0)) - pan;
                agrees = agrees && dot(offset, offset) <= 1.0f;
            }
            float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
            if (agrees && PatchAgrees(uv, pan, 1.0f / float2(FrameSize)))
            {
                chosenMv = pan;
                coherence = 1.0f;
            }
        }
    }
#ifndef __spirv__ // flowscale-vulkan compiles this too and has no camera model to bind
    float4 turn = GlobalModel.Load(int3(0, 0, 0));
    [branch] if (turn.w == 3.0f)
    {
        float2 world = TurnMotion(int2(tid.xy), turn.xyz);
        float2 target = (float2(tid.xy) + 0.5f) / float2(FlowSize) + world / float2(FrameSize);
        bool leaves = any(target < 0.0f) || any(target > 1.0f);
        [branch] if ((leaves || length(chosenMv - world) >= 10.0f) && Votes(int2(tid.xy), RawMotion.Load(int3(tid.xy, 0))) < 4u)
        {
            chosenMv = LayerOrTurn(int2(tid.xy), chosenMv, world, turn.xyz, leaves);
            coherence = 1.0f;
        }
    }
#endif
    OutMotion[tid.xy] = chosenMv;
    OutOcclusion[tid.xy] = saturate(RawOcclusion.Load(int3(tid.xy, 0))) * lerp(0.88f, 1.0f, coherence);
}
