cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> GuideMotion : register(t2);
Texture2D<float> GuideConfidence : register(t3);
RWTexture2D<float2> OutMotion : register(u0);
RWTexture2D<float> OutConfidence : register(u1);

float3 ColorAt(Texture2D<float4> frame, int2 p)
{
    return frame.Load(int3(clamp(p, int2(0, 0), int2(FrameSize) - 1), 0)).rgb;
}

float PatchSad(int2 center, int2 motion, float3 reference[9])
{
    float sad = 0.0f;
    // Cap the influence of a tap occluded by a different layer.
    [unroll] for (int y = -1; y <= 1; ++y)
        [unroll] for (int x = -1; x <= 1; ++x)
            sad += min(0.15f, dot(abs(reference[(y + 1) * 3 + x + 1]
                - ColorAt(CurrFrame, center + motion + 2 * int2(x, y))), float3(0.25f, 0.5f, 0.25f)));
    return sad;
}

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    if (any(tid.xy >= FlowSize))
        return;
    uint2 guideSize;
    GuideMotion.GetDimensions(guideSize.x, guideSize.y);
    float2 uv = (float2(tid.xy) + 0.5f) / float2(FlowSize);
    float2 guidePos = uv * float2(guideSize);
    int2 cell = int2(guidePos);
    float2 motion = GuideMotion.Load(int3(cell, 0));
    float confidence = GuideConfidence.Load(int3(cell, 0));
    int2 center = int2(uv * float2(FrameSize));
    int2 direction = int2(frac(guidePos) >= 0.5f) * 2 - 1;
    const int2 offsets[7] = {
        int2(1, 0), int2(0, 1), int2(1, 1), int2(2, 0), int2(-2, 0), int2(0, 2), int2(0, -2)
    };
    float3 reference[9];
    [unroll] for (int y = -1; y <= 1; ++y)
        [unroll] for (int x = -1; x <= 1; ++x)
            reference[(y + 1) * 3 + x + 1] = ColorAt(PrevFrame, center + 2 * int2(x, y));
    float sad = PatchSad(center, int2(round(motion)), reference);
    [branch] if (sad > 0.015f)
    {
        // Look beyond the immediate neighbors while none explain the patch.
        [loop] for (int i = 0; i < (sad > 0.15f ? 7 : 3); ++i)
        {
            int2 p = clamp(cell + offsets[i] * direction, int2(0, 0), int2(guideSize) - 1);
            float2 candidate = GuideMotion.Load(int3(p, 0));
            if (all(round(candidate) == round(motion)))
                continue;
            float cost = PatchSad(center, int2(round(candidate)), reference);
            if (cost + 0.025f < 0.85f * sad)
            {
                sad = cost;
                motion = candidate;
                confidence = GuideConfidence.Load(int3(p, 0));
            }
        }
    }
    OutMotion[tid.xy] = motion;
    OutConfidence[tid.xy] = confidence;
}
