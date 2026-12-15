cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;
    uint CoarseStride;
};

Texture2D<float2> LumaPair : register(t3);
Texture2D<float4> CoarseMotion : register(t6);
SamplerState LinearClamp : register(s0);
RWTexture2D<float4> Model : register(u1);

static const uint SampleCount = 128u;
static const uint CoarseCount = 205u;
static const uint StillIndex = 102u;
groupshared float3 Samples[SampleCount];
groupshared float Costs[256];
groupshared uint Best;
groupshared uint Search;
groupshared float Still;
groupshared float2 Centre;
groupshared float2 FinalShift;
groupshared float YawError;
groupshared float FinalRoll;
groupshared float2 PanCentre;
#ifdef FLOWSCALE_FAST_YAW
// Fast rescue: per-sample endpoint difference, and (moving, moving in frame, moving error, moving still) sums.
groupshared float SampleDiffs[SampleCount];
groupshared float4 RescueRed[SampleCount];
groupshared uint RescueNeeded;
#endif

float2 PanSeed(uint i)
{
    uint2 size;
    CoarseMotion.GetDimensions(size.x, size.y);
    size = min(size, max(4u, FlowSize / 2u));
    uint index = i % 9u;
    uint2 cell = min(uint2((float2(index % 3u, index / 3u) + 0.5f) / 3.0f * float2(size)), size - 1u);
    float4 motion = CoarseMotion.Load(int3(cell, 0));
    return (i < 9u ? motion.xy : motion.zw) / (0.5f * float2(FrameSize));
}

float2 CoarseShift(uint i)
{
    return (float2(i % 41u, i / 41u) - float2(20.0f, 2.0f)) / float2(60.0f, 33.75f);
}

float2 FineShift(uint i)
{
    return Centre + (float2(i % 17u, i / 17u) - float2(8.0f, 6.0f)) / float2(480.0f, 270.0f);
}

float YawCost(float2 shift, bool perspective, float roll = 0.0f)
{
    float error = 0.0f;
    uint count = 0u;
    float yScale = sqrt(1.0f + shift.x * shift.x);
    float s, c;
    sincos(roll, s, c);
    float aspect = float(FrameSize.x) / float(FrameSize.y);
    [loop] for (uint i = 0u; i < SampleCount; ++i)
    {
        float3 p = Samples[i];
        float inv = perspective ? rcp(1.0f - shift.x * p.x) : 1.0f;
        float2 q = float2(p.x + shift.x, p.y * (perspective ? yScale : 1.0f)) * inv;
        if (perspective)
            q = float2(c * q.x + s * q.y / aspect, -s * q.x * aspect + c * q.y);
        q += float2(0.0f, shift.y);
        if (any(abs(q) >= 1.0f))
            continue;
        float luma = LumaPair.SampleLevel(LinearClamp, q * 0.5f + 0.5f, 0).y;
        error += min(0.2f, abs(luma - p.z));
        ++count;
    }
    return count >= 90u ? error / float(count) : 1.0f;
}

// Fast yaw needs a current-pair seed when the preceding field is still and the
// block search cannot see the new displacement. Keep the plane fit authoritative.
[numthreads(256, 1, 1)]
void main(uint lane : SV_GroupIndex)
{
    if (lane == 0u)
        Search = Model[uint2(4, 0)].x < 0.5f ? 1u : 0u;
    GroupMemoryBarrierWithGroupSync();
    if (Search == 0u)
        return;
    GroupMemoryBarrierWithGroupSync();

    if (lane < SampleCount)
    {
        uint hash = lane * 747796405u + 2891336453u;
        hash ^= hash >> 16u;
        hash *= 2246822519u;
        hash ^= hash >> 13u;
        float2 jitter = float2(hash & 1023u, (hash >> 10u) & 1023u) / 1024.0f;
        float2 uv = (float2(lane % 16u, lane / 16u) + jitter) / float2(16.0f, 8.0f);
        // Use world evidence across the view above the weapon and lower HUD.
        uv.y = 0.10f + 0.64f * uv.y;
        float2 pair = LumaPair.SampleLevel(LinearClamp, uv, 0);
        Samples[lane] = float3(uv * 2.0f - 1.0f, pair.x);
#ifdef FLOWSCALE_FAST_YAW
        float diff = min(0.2f, abs(pair.x - pair.y));
        SampleDiffs[lane] = diff;
        Costs[lane] = diff;
#else
        Costs[lane] = min(0.2f, abs(pair.x - pair.y));
#endif
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint stride = 64u; stride > 0u; stride >>= 1u)
    {
        if (lane < stride)
            Costs[lane] += Costs[lane + stride];
        GroupMemoryBarrierWithGroupSync();
    }
    if (lane == 0u)
        Still = Costs[0] / float(SampleCount);
    GroupMemoryBarrierWithGroupSync();
    if (Still < 0.035f)
        return;
    GroupMemoryBarrierWithGroupSync();

    Costs[lane] = lane < CoarseCount ? YawCost(CoarseShift(lane), true) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        Best = StillIndex;
        for (uint i = 0u; i < CoarseCount; ++i)
            if (Costs[i] < Costs[Best])
                Best = i;
        Centre = CoarseShift(Best);
        float rival = 1.0f;
        for (uint j = 0u; j < CoarseCount; ++j)
            if (abs(CoarseShift(j).x - Centre.x) > 0.05f)
                rival = min(rival, Costs[j]);
        // The local pyramid can lose a turn before its horizontal shift reaches 0.10.
        Search = abs(Centre.x) >= 0.05f && Costs[Best] < 0.80f * Still && Costs[Best] < 0.85f * rival ? 1u : 0u;
    }
    GroupMemoryBarrierWithGroupSync();
    if (Search == 0u)
        return;
    GroupMemoryBarrierWithGroupSync();

    Costs[lane] = lane < 221u ? YawCost(FineShift(lane), true) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        Best = 110u;
        for (uint k = 0u; k < 221u; ++k)
            if (Costs[k] < Costs[Best])
                Best = k;
        FinalShift = FineShift(Best);
        YawError = Costs[Best];
    }
    GroupMemoryBarrierWithGroupSync();
    // A small camera roll can put the correct vector beyond the fine pass's local search.
    Costs[lane] = lane < 9u ? YawCost(FinalShift, true, (float(lane) - 4.0f) * 0.005f) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        Best = 4u;
        for (uint r = 0u; r < 9u; ++r)
            if (Costs[r] < Costs[Best]) Best = r;
        FinalRoll = (float(Best) - 4.0f) * 0.005f;
    }
    GroupMemoryBarrierWithGroupSync();
    float2 shiftOffset = (float2(lane % 3u, (lane / 3u) % 3u) - 1.0f) / float2(480.0f, 270.0f);
    float rollOffset = (float(lane / 9u) - 1.0f) * 0.0025f;
    Costs[lane] = lane < 27u ? YawCost(FinalShift + shiftOffset, true, FinalRoll + rollOffset) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        Best = 13u;
        for (uint r = 0u; r < 27u; ++r)
            if (Costs[r] < Costs[Best]) Best = r;
        FinalShift += (float2(Best % 3u, (Best / 3u) % 3u) - 1.0f) / float2(480.0f, 270.0f);
        FinalRoll += (float(Best / 9u) - 1.0f) * 0.0025f;
        YawError = Costs[Best];
    }
    GroupMemoryBarrierWithGroupSync();
    Costs[lane] = lane < 18u ? YawCost(PanSeed(lane), false) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        Best = 0u;
        for (uint p = 1u; p < 18u; ++p)
            if (Costs[p] < Costs[Best])
                Best = p;
        PanCentre = PanSeed(Best);
    }
    GroupMemoryBarrierWithGroupSync();
    Costs[lane] = lane < 221u ? YawCost(PanCentre + FineShift(lane) - Centre, false) : 1.0f;
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
    {
        float pan = 1.0f;
        for (uint j = 0u; j < 221u; ++j)
            pan = min(pan, Costs[j]);
        // A pan already has a local translation model. The yaw path must explain
        // perspective variation before it may change that model or select a source.
#ifdef FLOWSCALE_FAST_YAW
        // No early return here: every lane must reach the barrier below.
        RescueNeeded = 0u;
        if (pan > 1.1f * YawError)
        {
            float fitRatio = YawError / Still;
            if (fitRatio < 0.45f)
                Model[uint2(0, 0)] = float4(FinalRoll, FinalShift, 2.0f);
            else
            {
                Model[uint2(0, 0)] = float4(FinalRoll, FinalShift, 3.0f);
                Model[uint2(5, 0)] = float4(Model[uint2(5, 0)].xyz, fitRatio);
                RescueNeeded = 1u;
            }
        }
#else
        if (pan <= 1.1f * YawError)
            return;
        // 2 stores roll in x and yaw/vertical shift in yz. 3 selects a sharp source when
        // the coarse turn is distinct but the refined alignment is still poor.
        float fitRatio = YawError / Still;
        if (fitRatio < 0.45f)
            Model[uint2(0, 0)] = float4(FinalRoll, FinalShift, 2.0f);
        else
        {
            Model[uint2(0, 0)] = float4(FinalRoll, FinalShift, 3.0f);
            Model[uint2(5, 0)] = float4(Model[uint2(5, 0)].xyz, fitRatio);
        }
#endif
    }
#ifdef FLOWSCALE_FAST_YAW
    GroupMemoryBarrierWithGroupSync();
    if (RescueNeeded == 0u)
        return;
    // Static overlays (HUD, weapon) inflate the turn's error over the whole band. Score only the
    // samples that changed: when nearly all of them stay in frame and the turn explains them, keep it.
    if (lane < SampleCount)
    {
        float3 p = Samples[lane];
        float2 shift = FinalShift;
        float yScale = sqrt(1.0f + shift.x * shift.x);
        float s, c;
        sincos(FinalRoll, s, c);
        float aspect = float(FrameSize.x) / float(FrameSize.y);
        float inv = rcp(1.0f - shift.x * p.x);
        float2 q = float2(p.x + shift.x, p.y * yScale) * inv;
        q = float2(c * q.x + s * q.y / aspect, -s * q.x * aspect + c * q.y);
        q += float2(0.0f, shift.y);
        float d = SampleDiffs[lane];
        bool moving = d >= 0.015f;
        bool inFrame = all(abs(q) < 1.0f);
        float r = inFrame ? min(0.2f, abs(LumaPair.SampleLevel(LinearClamp, q * 0.5f + 0.5f, 0).y - p.z)) : 0.0f;
        bool counted = moving && inFrame;
        RescueRed[lane] = float4(moving ? 1.0f : 0.0f, counted ? 1.0f : 0.0f, counted ? r : 0.0f, counted ? d : 0.0f);
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint rescueStride = 64u; rescueStride > 0u; rescueStride >>= 1u)
    {
        if (lane < rescueStride)
            RescueRed[lane] += RescueRed[lane + rescueStride];
        GroupMemoryBarrierWithGroupSync();
    }
    if (lane == 0u)
    {
        float4 sums = RescueRed[0];
        uint moving = uint(sums.x); // counts <= 128: exact in float
        uint counted = uint(sums.y);
        if (moving >= 60u && 128u * counted >= 90u * moving && sums.z < 0.45f * sums.w)
            Model[uint2(0, 0)] = float4(FinalRoll, FinalShift, 2.0f);
    }
#endif
}
