// Global camera-turn predictor for flicks beyond the local search range (cs_5_0).
// A turning camera scales the previous flow field and shifts it (pitch/pivot): v = s * v_prev + t.
// On periodic texture (stud grids) local matching only sees v modulo the texture period, but one
// model fitted over the whole frame does not alias: the period varies with depth.
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;
    uint CoarseStride;
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> PreviousMotion : register(t2);
Texture2D<float2> LumaPair : register(t3); // quarter-res (prev, curr) luma: cache-friendly coarse search
SamplerState LinearClamp : register(s0);
// Columns 0..3: coarse best, fine best, zero-motion cost, plain-history cost (camera).
// Scores use bits 15..31 for cost and 0..14 for index. In the scroll row (y=1), column 1
// uses bits 0..6 for the fine index and 7..14 for textured cost; column 3 holds the
// textured still cost (high bits) and displaced sample count (low bits).
// Scroll columns 4..6: changed share, displaced-texture share of changed, vertical-only coarse best.
RWTexture2D<uint> Votes : register(u0);
// (0, 0): camera (s, tx, ty, active). (1, 0): scroll layer (1 + changed share, tx, ty, w): w = 0 inactive,
// else 1 (tight), 2 (loose), or 3 (tight with sparse texture), plus the changed share.
// (2, 0), (3, 0): plane model h0..h7; (4, 0): (active, cost, standing-still cost, 0).
RWTexture2D<float4> Model : register(u1);
// Texel 5 stores the inactive streak, remaining skipped pairs, and current probe interval.
static const uint PLANE_BACKOFF = 64u; // MotionParams.pass_mode bit 6.
static const uint PLANE_DISABLED = 128u; // MotionParams.pass_mode bit 7: plane solver not dispatched.
static const uint PLANE_FAST = 256u; // bit 8: the 1-wave solver (plane_fit_fast, resolve_fast) runs instead.
static const uint NO_PLANE_INCUMBENT = 512u; // bit 9: Model (2..4, 0) is not this mode's last plane model.
static const uint MOTION_HISTORY = 4u;
static const uint PLANE_BACKOFF_HISTORY = PLANE_BACKOFF | MOTION_HISTORY;
bool SkipPlaneSearch()
{
    return (PassMode & PLANE_DISABLED) != 0u
        || ((PassMode & PLANE_BACKOFF_HISTORY) == PLANE_BACKOFF_HISTORY && Model[uint2(5, 0)].y > 0.0f);
}

groupshared uint SkipPlaneGroup;
bool SkipPlaneSearchForGroup(uint lane)
{
    if ((PassMode & PLANE_BACKOFF_HISTORY) != PLANE_BACKOFF_HISTORY) return false;
    if (lane == 0u)
        SkipPlaneGroup = SkipPlaneSearch() ? 1u : 0u;
    GroupMemoryBarrierWithGroupSync();
    bool skip = SkipPlaneGroup != 0u;
    GroupMemoryBarrierWithGroupSync();
    return skip;
}
// Plane model: (prev, curr) luma at 1/8, 1/16 and 1/32 resolution, and per-start candidates (h0..3, h4..7, cost);
// after the PLANE_STARTS rows: the last pair's map (HIST_LAST), then the scanned scales (HIST_SCAN).
Texture2D<float2> PlaneLuma8 : register(t4);
Texture2D<float2> PlaneLuma16 : register(t5);
RWTexture2D<float2> PlaneOut8 : register(u2);
RWTexture2D<float2> PlaneOut16 : register(u3);
RWTexture2D<float4> PlaneCandidates : register(u4);
Texture2D<float4> CoarseMotion : register(t6); // motion_est coarse pass: xy = best vector, zw = wide seed (px)
Texture2D<float2> PlaneLuma32 : register(t7);
RWTexture2D<float2> PlaneOut32 : register(u5);

#define SAMPLE_W 32u
#define SAMPLE_H 16u
#define SAMPLES (SAMPLE_W * SAMPLE_H)
#define COST_SCALE 131072.0f
// s in [0.30, 16] geometric (a frame's turn rate 0.3x..16x of the last: a mouse flick reaches its peak
// speed within 1-2 frames), t within +-24 px (pitch / pivot).
#define COARSE_S 72u
#define COARSE_T 13u
#define FINE_COUNT 891u
// Scroll: pure translation t within +-48 px (8 px grid), plus vertical-only +-56..536 px (a wheel flick).
#define SCROLL_GRID 169u
#define SCROLL_TALL 122u
#define SCROLL_FINE 98u // 9x9 around the coarse winner + 17 vertical (+-8: a whole 8 px coarse step) around the best vertical-only one

groupshared float4 SamplePosMv[SAMPLES]; // scroll reuses z for the displaced-texture flag
#define UNCHANGED -1e30f // scroll: an unchanged sample, not scored (FP16 scRGB luma can be negative)
groupshared float SamplePrev[SAMPLES];
groupshared uint ChangedCount;
groupshared uint ChangedTextured; // changed samples with displaced texture
groupshared uint StillCount; // unchanged samples with texture (flat ones are no evidence of standing still)

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

uint DisplacedTap(float2 contrast)
{
    float delta = abs(contrast.y - contrast.x);
    return delta > max(0.03f, 0.55f * max(abs(contrast.x), abs(contrast.y))) ? 1u : 0u;
}

// `luma`: quarter-res luma (coarse grid, 4 px steps); otherwise full-res colour (fine grid).
// `scroll`: each stratum keeps the most changed of 4 jittered positions (same choice in every pass) and
// unchanged samples are not scored: the fit follows the moving layer, not a still majority (a scrolling
// menu over a still scene).
void LoadSamples(uint lane, bool luma, bool scroll)
{
    if (scroll)
    {
        if (lane == 0u)
        {
            ChangedCount = 0u;
            ChangedTextured = 0u;
            StillCount = 0u;
        }
        GroupMemoryBarrierWithGroupSync();
    }
    uint2 history;
    PreviousMotion.GetDimensions(history.x, history.y);
    for (uint i = lane; i < SAMPLES; i += 256u)
    {
        uint2 p = uint2(0, 0);
        float change = -1.0f;
        float2 here = float2(0.0f, 0.0f);
        [unroll] for (uint k = 0; k < (scroll ? 4u : 1u); ++k)
        {
            // Jittered strata (fixed hash) so a regular sample grid cannot lock onto a texture period.
            uint h = (scroll ? i * 4u + k : i) * 747796405u + 2891336453u;
            h ^= h >> 16;
            h *= 2246822519u;
            h ^= h >> 13;
            float2 jitter = float2(h & 1023u, (h >> 10) & 1023u) / 1024.0f;
            uint2 at = min(uint2((float2(i % SAMPLE_W, i / SAMPLE_W) + jitter) * float2(FrameSize) / float2(SAMPLE_W, SAMPLE_H)), FrameSize - 1u);
            float2 pair = scroll ? LumaPair.SampleLevel(LinearClamp, (float2(at) + 0.5f) / float2(FrameSize), 0) : float2(0.0f, 0.0f);
            if (abs(pair.x - pair.y) > change)
            {
                change = abs(pair.x - pair.y);
                p = at;
                here = pair;
            }
        }
        uint2 cell = min(p * history / FrameSize, history - 1u);
        bool moved = !scroll || change > 0.02f;
        float2 uv = (float2(p) + 0.5f) / float2(FrameSize);
        SamplePrev[i] = !moved ? UNCHANGED : luma ? (scroll ? here.x : LumaPair.SampleLevel(LinearClamp, uv, 0).x)
            : Luma(PrevFrame.Load(int3(p, 0)).rgb);
        uint movingTex = 0u;
        if (scroll)
        {
            if (moved)
                InterlockedAdd(ChangedCount, 1u);
            if (!luma)
            {
                float2 step = 4.0f / float2(FrameSize);
                float2 dx = float2(step.x, 0.0f);
                float2 dy = float2(0.0f, step.y);
                float2 right = LumaPair.SampleLevel(LinearClamp, uv + dx, 0) - here;
                float2 down = LumaPair.SampleLevel(LinearClamp, uv + dy, 0) - here;
                if (moved)
                {
                    float2 left = LumaPair.SampleLevel(LinearClamp, uv - dx, 0) - here;
                    float2 up = LumaPair.SampleLevel(LinearClamp, uv - dy, 0) - here;
                    // Two taps must change contrast: a single crossing of a tint edge is not enough.
                    uint taps = DisplacedTap(right) + DisplacedTap(down) + DisplacedTap(left) + DisplacedTap(up);
                    if (taps >= 2u)
                    {
                        movingTex = 1u;
                        InterlockedAdd(ChangedTextured, 1u);
                    }
                }
                else if (abs(right.x) + abs(down.x) > 0.03f)
                    InterlockedAdd(StillCount, 1u);
            }
        }
        SamplePosMv[i] = float4(float2(p), scroll ? float2(float(movingTex), 0.0f) : PreviousMotion.Load(int3(cell, 0)));
    }
    GroupMemoryBarrierWithGroupSync();
}

// Each hypothesis is split across SPLIT lanes (strided samples) and summed in groupshared memory,
// so the long sample loop does not serialise one thread per hypothesis.
#define SPLIT 8u
groupshared float PartSum[256];
groupshared uint PartCount[256];
groupshared float PartTexSum[256];
groupshared uint PartTexCount[256];

float Cost(float s, float2 t, bool luma, uint lane, bool live, bool scroll, out float texCost)
{
    bool textured = scroll && !luma;
    float sum = 0.0f, texSum = 0.0f;
    uint count = 0u, texCount = 0u;
    float2 limit = float2(FrameSize) - 1.0f;
    [loop] for (uint i = lane % SPLIT; live && i < SAMPLES; i += SPLIT)
    {
        float4 pm = SamplePosMv[i];
        if (scroll && SamplePrev[i] == UNCHANGED)
            continue;
        float2 q = scroll ? pm.xy + t : pm.xy + s * pm.zw + t;
        if (any(q < 0.0f) || any(q > limit))
            continue;
        float2 uv = (q + 0.5f) / float2(FrameSize);
        float curr = luma ? LumaPair.SampleLevel(LinearClamp, uv, 0).y : Luma(CurrFrame.SampleLevel(LinearClamp, uv, 0).rgb);
        float residual = abs(curr - SamplePrev[i]);
        sum += residual;
        count += 1u;
        if (textured && pm.z != 0.0f)
        {
            texSum += residual;
            texCount += 1u;
        }
    }
    PartSum[lane] = sum;
    PartCount[lane] = count;
    if (textured)
    {
        PartTexSum[lane] = texSum;
        PartTexCount[lane] = texCount;
    }
    GroupMemoryBarrierWithGroupSync();
    uint first = lane - lane % SPLIT;
    sum = 0.0f;
    count = 0u;
    texSum = 0.0f;
    texCount = 0u;
    [unroll] for (uint k = 0; k < SPLIT; ++k)
    {
        sum += PartSum[first + k];
        count += PartCount[first + k];
        if (textured)
        {
            texSum += PartTexSum[first + k];
            texCount += PartTexCount[first + k];
        }
    }
    texCost = 1.0f;
    if (textured && texCount >= max(16u, ChangedTextured / 4u))
        texCost = texSum / float(texCount);
    return count >= (scroll ? max(32u, ChangedCount / 4u) : SAMPLES / 4u) ? sum / float(count) : 1.0f;
}

uint Pack(float cost, uint index)
{
    return (min((uint)(cost * COST_SCALE), 131071u) << 15) | index;
}

void CoarseHypothesis(uint i, bool scroll, out float s, out float2 t)
{
    if (scroll)
    {
        s = 0.0f;
        uint j = i - SCROLL_GRID;
        t = i < SCROLL_GRID ? (float2(i % COARSE_T, i / COARSE_T) - 6.0f) * 8.0f
            : float2(0.0f, ((j & 1u) != 0u ? 1.0f : -1.0f) * (56.0f + 8.0f * float(j >> 1)));
        return;
    }
    s = 0.30f * pow(16.0f / 0.30f, float(i / (COARSE_T * COARSE_T)) / float(COARSE_S - 1u)); // 5.8% steps
    uint r = i % (COARSE_T * COARSE_T);
    t = (float2(r % COARSE_T, r / COARSE_T) - 6.0f) * 4.0f;
}

void FineHypothesis(uint i, bool scroll, out float s, out float2 t)
{
    if (scroll && i >= 81u)
    {
        // Second seed: the best vertical-only scroll. Thin text vanishes at quarter resolution, so the
        // coarse winner can be a repeated-row alias while the true wheel step is the best vertical one.
        CoarseHypothesis(Votes[uint2(6, 1)] & 32767u, true, s, t);
        t.y += float(i - 81u) - 8.0f;
        return;
    }
    CoarseHypothesis(Votes[uint2(0, scroll ? 1u : 0u)] & 32767u, scroll, s, t);
    s *= 1.0f + 0.006f * (float(i / 81u) - 5.0f);
    uint r = i % 81u;
    t += float2(r % 9u, r / 9u) - 4.0f;
}

void Coarse(uint3 tid, uint lane, bool scroll)
{
    LoadSamples(lane, true, scroll);
    uint h = tid.x / SPLIT;
    bool live = h < (scroll ? SCROLL_GRID + SCROLL_TALL : COARSE_S * COARSE_T * COARSE_T);
    float s;
    float2 t;
    CoarseHypothesis(h, scroll, s, t);
    float unusedTexCost;
    float cost = Cost(s, t, true, lane, live, scroll, unusedTexCost);
    if (live && lane % SPLIT == 0u)
    {
        InterlockedMin(Votes[uint2(0, scroll ? 1u : 0u)], Pack(cost, h));
        if (scroll && t.x == 0.0f)
            InterlockedMin(Votes[uint2(6, 1)], Pack(cost, h));
    }
}

void Fine(uint3 tid, uint lane, bool scroll)
{
    LoadSamples(lane, false, scroll);
    // After the model grid: standing still and (camera) the plain history, scored on the same samples.
    uint h = tid.x / SPLIT;
    uint count = scroll ? SCROLL_FINE : FINE_COUNT;
    float s;
    float2 t;
    FineHypothesis(h, scroll, s, t);
    if (h >= count)
    {
        s = h == count ? 0.0f : 1.0f;
        t = float2(0.0f, 0.0f);
    }
    bool live = h < count + (scroll ? 1u : 2u);
    if (scroll && tid.x == 0u)
    {
        // Flat unchanged strata support stillness only when the textured evidence agrees.
        float pStill = float(StillCount) / float(max(1u, ChangedTextured + StillCount));
        float effStill = float(StillCount) + pStill * pStill * float(SAMPLES - ChangedCount - StillCount);
        uint changedShare = (uint)(float(ChangedCount * SAMPLES) / max(1.0f, float(ChangedCount) + effStill) + 0.5f);
        InterlockedMin(Votes[uint2(4, 1)], changedShare);
        InterlockedMin(Votes[uint2(5, 1)], ChangedTextured * SAMPLES / max(1u, ChangedCount));
    }
    float texCost;
    float cost = Cost(s, t, false, lane, live, scroll, texCost);
    uint slot = h < count ? 1u : h - count + 2u;
    if (live && lane % SPLIT == 0u)
    {
        uint index = h < count ? h : 0u;
        if (scroll && h < count) // 98 hypotheses fit in bits 0..6.
            index |= (uint)(saturate(texCost) * 255.0f + 0.5f) << 7;
        InterlockedMin(Votes[uint2(slot, scroll ? 1u : 0u)], Pack(cost, index));
        if (scroll && h == count)
            InterlockedMin(Votes[uint2(3, 1)], Pack(texCost, ChangedTextured));
    }
}

[numthreads(256, 1, 1)]
void coarse(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Coarse(tid, lane, false); }

[numthreads(256, 1, 1)]
void fine(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Fine(tid, lane, false); }

[numthreads(256, 1, 1)]
void scroll_coarse(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Coarse(tid, lane, true); }

[numthreads(256, 1, 1)]
void scroll_fine(uint3 tid : SV_DispatchThreadID, uint lane : SV_GroupIndex) { Fine(tid, lane, true); }

// Plane model: a homography q = H p fitted coarse to fine on
// box-filtered luma (1/16 -> 1/8 -> 1/4) with robust Gauss-Newton. Periodic texture (stud floors) aliases
// block matching even at moderate speeds; one perspective map of the whole ground plane does not.
// Parameters are in normalised coordinates n = (p - centre) / (width / 2):
// X = (1 + h0) n.x + h1 n.y + h2, Y = h3 n.x + (1 + h4) n.y + h5, Z = h6 n.x + h7 n.y + 1.
#define PLANE_STARTS 31u    // 3x3 translations (+-24 px), the coarse field's near and wide vectors on a 3x3 grid, 3 history starts, 1 from 1/32
#define HIST_FIRST 27u     // PlaneCandidates rows of the history starts (plane_history)
#define PLANE_PYR32 30u    // row of the standing-still start that descends from 1/32 (plane_fit)
#define HIST_LAST 31u      // row of the last pair's map (plane_history)
#define HIST_SCAN 32u      // rows of the scanned scales (plane_history_scan), one per lane of a group
#define PLANE_DELTA 0.06f   // Huber threshold (luma)
#ifdef FLOWSCALE_FAST_PLANE
#define PLANE_THREADS 256u  // one start per group, 18 groups: a single wave of the GPU
#define PLANE_RED_STRIDE 22u // 44 packed accumulators reduce in two batches of 22
#else
#define PLANE_THREADS 128u  // per start: 45 accumulators + the 8x8 solve need the register room of 128 lanes
#define PLANE_RED_STRIDE 9u
#endif
groupshared float PlaneH[8];
groupshared float PlaneRed[PLANE_RED_STRIDE * PLANE_THREADS];
groupshared float PlaneSum[45];

// Level 3 is used only by the 1/32 start.
float2 PlaneSample(uint level, float2 fullPos, bool pyr32)
{
    uint2 size;
    float2 value;
    [branch] if (level == 0u)
    {
        LumaPair.GetDimensions(size.x, size.y);
        value = LumaPair.SampleLevel(LinearClamp, fullPos / (4.0f * float2(size)), 0);
    }
    else if (level == 1u)
    {
        PlaneLuma8.GetDimensions(size.x, size.y);
        value = PlaneLuma8.SampleLevel(LinearClamp, fullPos / (8.0f * float2(size)), 0);
    }
    else if (!pyr32 || level == 2u)
    {
        PlaneLuma16.GetDimensions(size.x, size.y);
        value = PlaneLuma16.SampleLevel(LinearClamp, fullPos / (16.0f * float2(size)), 0);
    }
    else
    {
        PlaneLuma32.GetDimensions(size.x, size.y);
        value = PlaneLuma32.SampleLevel(LinearClamp, fullPos / (32.0f * float2(size)), 0);
    }
    return value;
}

// The residual and its gradient use six taps from the same luma level.
void PlaneTaps(Texture2D<float2> luma, float2 p, float2 q, float f, out float2 residualTaps, out float4 gradientTaps)
{
    uint2 size;
    luma.GetDimensions(size.x, size.y);
    float2 denom = f * float2(size);
    residualTaps = float2(luma.SampleLevel(LinearClamp, q / denom, 0).y, luma.SampleLevel(LinearClamp, p / denom, 0).x);
    gradientTaps = float4(
        luma.SampleLevel(LinearClamp, (q + float2(f, 0.0f)) / denom, 0).y,
        luma.SampleLevel(LinearClamp, (q - float2(f, 0.0f)) / denom, 0).y,
        luma.SampleLevel(LinearClamp, (q + float2(0.0f, f)) / denom, 0).y,
        luma.SampleLevel(LinearClamp, (q - float2(0.0f, f)) / denom, 0).y);
}

uint2 PlaneLevelSize(uint level, bool pyr32)
{
    uint2 size;
    if (level == 0u)
        LumaPair.GetDimensions(size.x, size.y);
    else if (level == 1u)
        PlaneLuma8.GetDimensions(size.x, size.y);
    else if (!pyr32 || level == 2u)
        PlaneLuma16.GetDimensions(size.x, size.y);
    else
        PlaneLuma32.GetDimensions(size.x, size.y);
    return size;
}

// 2x2 box of the next finer level: one bilinear tap at the shared corner.
[numthreads(8, 8, 1)]
void plane_pyramid8(uint3 tid : SV_DispatchThreadID)
{
    if (SkipPlaneSearch()) return;
    uint2 size, fine;
    PlaneOut8.GetDimensions(size.x, size.y);
    LumaPair.GetDimensions(fine.x, fine.y);
    if (all(tid.xy < size))
        PlaneOut8[tid.xy] = LumaPair.SampleLevel(LinearClamp, (float2(tid.xy) * 2.0f + 1.0f) / float2(fine), 0);
}

[numthreads(8, 8, 1)]
void plane_pyramid16(uint3 tid : SV_DispatchThreadID)
{
    if (SkipPlaneSearch()) return;
    uint2 size, fine;
    PlaneOut16.GetDimensions(size.x, size.y);
    PlaneLuma8.GetDimensions(fine.x, fine.y);
    if (all(tid.xy < size))
        PlaneOut16[tid.xy] = PlaneLuma8.SampleLevel(LinearClamp, (float2(tid.xy) * 2.0f + 1.0f) / float2(fine), 0);
}

[numthreads(8, 8, 1)]
void plane_pyramid32(uint3 tid : SV_DispatchThreadID)
{
    if (SkipPlaneSearch()) return;
    uint2 size, fine;
    PlaneOut32.GetDimensions(size.x, size.y);
    PlaneLuma16.GetDimensions(fine.x, fine.y);
    if (all(tid.xy < size))
        PlaneOut32[tid.xy] = PlaneLuma16.SampleLevel(LinearClamp, (float2(tid.xy) * 2.0f + 1.0f) / float2(fine), 0);
}

float3 PlaneWarp(float h[8], float2 n)
{
    return float3((1.0f + h[0]) * n.x + h[1] * n.y + h[2], h[3] * n.x + (1.0f + h[4]) * n.y + h[5], h[6] * n.x + h[7] * n.y + 1.0f);
}

// Mean absolute luma error of H on the 1/4 level (every 4th texel), over samples landing inside the frame.
float PlaneCost(float h[8], uint lane, float k, float2 centre)
{
    uint2 size = PlaneLevelSize(0u, false);
    uint2 grid = (size + 3u) / 4u;
    float2 limit = float2(FrameSize) - 2.0f;
    float sum = 0.0f;
    float count = 0.0f;
    [loop] for (uint s0 = 0u; s0 < grid.x * grid.y; s0 += PLANE_THREADS)
    {
        uint s = s0 + lane;
        float2 p = (float2(uint2(s % grid.x, s / grid.x) * 4u) + 0.5f) * 4.0f;
        float3 w = PlaneWarp(h, (p - centre) / k);
        float2 q = w.xy / w.z * k + centre;
        if (s < grid.x * grid.y && w.z > 0.0f && all(q > 2.0f) && all(q < limit))
        {
            sum += abs(PlaneSample(0u, q, false).y - PlaneSample(0u, p, false).x);
            count += 1.0f;
        }
    }
    PlaneRed[lane] = sum;
    PlaneRed[PLANE_THREADS + lane] = count;
    GroupMemoryBarrierWithGroupSync();
    [unroll] for (uint stride = PLANE_THREADS / 2u; stride > 0u; stride >>= 1)
    {
        if (lane < stride)
        {
            PlaneRed[lane] += PlaneRed[lane + stride];
            PlaneRed[PLANE_THREADS + lane] += PlaneRed[PLANE_THREADS + lane + stride];
        }
        GroupMemoryBarrierWithGroupSync();
    }
    float total = PlaneRed[0];
    float n = PlaneRed[PLANE_THREADS];
    GroupMemoryBarrierWithGroupSync();
    return n >= 0.25f * float(grid.x * grid.y) ? total / n : 1.0f;
}

// Group sums of 45 per-lane accumulators into PlaneSum, 9 values per round.
void PlaneReduce(float acc[45], uint lane)
{
    [unroll] for (uint rnd = 0u; rnd < 5u; ++rnd)
    {
        [unroll] for (uint j = 0u; j < 9u; ++j)
            PlaneRed[j * PLANE_THREADS + lane] = acc[rnd * 9u + j];
        GroupMemoryBarrierWithGroupSync();
        [loop] for (uint stride = PLANE_THREADS / 2u; stride > 0u; stride >>= 1)
        {
            if (lane < stride)
            {
                [unroll] for (uint j2 = 0u; j2 < 9u; ++j2)
                    PlaneRed[j2 * PLANE_THREADS + lane] += PlaneRed[j2 * PLANE_THREADS + lane + stride];
            }
            GroupMemoryBarrierWithGroupSync();
        }
        if (lane == 0u)
        {
            [unroll] for (uint j3 = 0u; j3 < 9u; ++j3)
                PlaneSum[rnd * 9u + j3] = PlaneRed[j3 * PLANE_THREADS];
        }
        GroupMemoryBarrierWithGroupSync();
    }
}

// Damped normal equations by Cholesky: `sums` holds the packed lower triangle of J^T J (36), then J^T r (8);
// solves (J^T J + damping) d = -J^T r. False when not positive definite or not finite.
bool PlaneSolve(float sums[45], out float d[8])
{
    float A[8][8];
    float rhs[8];
    uint idx2 = 0u;
    float trace = 0.0f;
    [unroll] for (uint a = 0u; a < 8u; ++a)
    {
        [unroll] for (uint b = 0u; b <= a; ++b)
        {
            A[a][b] = sums[idx2];
            A[b][a] = sums[idx2];
            idx2++;
        }
        rhs[a] = -sums[36u + a];
        trace += A[a][a];
    }
    float damp = 1e-3f * trace / 8.0f + 1e-9f;
    float L[8][8];
    bool ok = trace > 0.0f;
    [unroll] for (uint i2 = 0u; i2 < 8u; ++i2)
    {
        [unroll] for (uint j4 = 0u; j4 <= i2; ++j4)
        {
            float v = A[i2][j4] + (i2 == j4 ? damp : 0.0f);
            [unroll] for (uint m = 0u; m < j4; ++m)
                v -= L[i2][m] * L[j4][m];
            if (i2 == j4)
            {
                ok = ok && v > 0.0f;
                L[i2][j4] = sqrt(max(v, 1e-20f));
            }
            else
                L[i2][j4] = v / L[j4][j4];
        }
    }
    float y[8];
    [unroll] for (uint i3 = 0u; i3 < 8u; ++i3)
    {
        float v = rhs[i3];
        [unroll] for (uint m = 0u; m < i3; ++m)
            v -= L[i3][m] * y[m];
        y[i3] = v / L[i3][i3];
    }
    [unroll] for (int i4 = 7; i4 >= 0; --i4)
    {
        float v = y[i4];
        [unroll] for (int m = i4 + 1; m < 8; ++m)
            v -= L[m][i4] * d[m];
        d[i4] = v / L[i4][i4];
        ok = ok && !isnan(d[i4]) && !isinf(d[i4]);
    }
    return ok;
}

// Start from the last map: the turn part (h0, h1, h3, h6: shear and perspective of a yaw) scaled by s,
// pitch and pan kept; or the whole map scaled.
void HistStart(float last[8], float s, bool whole, out float h[8])
{
    [unroll] for (uint i = 0u; i < 8u; ++i)
        h[i] = (whole || i <= 1u || i == 3u || i == 6u) ? s * last[i] : last[i];
}

// Coarse scale grid: lanes 0-31 and 64-95 positive, 32-63 and 96-127 negative.
float HistScale(uint lane)
{
    return ((lane & 32u) != 0u ? -1.0f : 1.0f) * 0.3f * pow(10.0f / 0.3f, float(lane % 32u) / 31.0f);
}

float PlaneCostCutoff(float lowest)
{
    return 1.25f * lowest + 0.002f;
}

groupshared uint HistPick;
groupshared uint SkipUnusedNear;
groupshared uint ScanHasHistory;
// One group per start: Gauss-Newton (Huber IRLS, Levenberg damping) at 1/16, 1/8, then 1/4 resolution.
// `near`: a coarse-field start, already near the motion, refines at 1/4 only (a fine periodic texture,
// ~13 px studs, aliases at 1/8 and 1/16 and would drag it off).
// `scan`: group gid scans one scale of the last pair's map (plane_history_scan): six sparse steps at 1/4,
// cost only, into row HIST_SCAN + gid.
// `pyr32`: the standing-still start (gid 4) descends from 1/32 instead, into row PLANE_PYR32 (a steep pitch
// moves the floor's far edge further than 1/16 can lock onto).
void PlaneFit(uint3 gid, uint lane, bool near, bool scan, bool pyr32, bool refineHistory)
{
    if (SkipPlaneSearchForGroup(lane)) return;

    if (scan)
    {
        if (lane == 0u)
            ScanHasHistory = PlaneCandidates[uint2(2, HIST_LAST)].w >= 0.5f ? 1u : 0u;
        GroupMemoryBarrierWithGroupSync();
        if (ScanHasHistory == 0u)
        {
            // Keep the invalid costs used by the fallback ranking, without fitting 128 unusable maps.
            if (lane == 0u)
            {
                uint row = HIST_SCAN + gid.x;
                PlaneCandidates[uint2(0, row)] = 0.0f;
                PlaneCandidates[uint2(1, row)] = 0.0f;
                PlaneCandidates[uint2(2, row)] = float4(1.0f, 0.0f, 0.0f, 0.0f);
            }
            return;
        }
    }
    if (refineHistory)
    {
        if (lane == 0u)
        {
            float standingStart = PlaneCandidates[uint2(2, 4)].x;
            bool noHistory = PlaneCandidates[uint2(2, HIST_LAST)].w < 0.5f;
            // A missing history start costs 1. The cutoff based on any completed fit
            // bounds ResolvePlane's cutoff, which uses the lowest cost.
            SkipUnusedNear = noHistory && PlaneCostCutoff(standingStart) < 1.0f ? 1u : 0u;
        }
        GroupMemoryBarrierWithGroupSync();
        if (SkipUnusedNear != 0u)
        {
            if (lane == 0u)
                PlaneCandidates[uint2(2, gid.x)] = float4(1.0f, 0.0f, 0.0f, 0.0f);
            return;
        }
    }
    float k = 0.5f * float(FrameSize.x);
    float2 centre = 0.5f * float2(FrameSize);
    float2 limit = float2(FrameSize) - 2.0f;
    // Starts: small translations, then the coarse block-matching field (it reaches large pans the
    // descent cannot: a start past half a texture period converges on an alias).
    float2 start = (float2(gid.x % 3u, (gid.x / 3u) % 3u) - 1.0f) * 24.0f;
    if (gid.x >= 9u)
    {
        uint2 coarseDim;
        CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
        coarseDim = min(coarseDim, max(4u, FlowSize / 2u)); // dense-flow guides use the top-left
        uint2 cell = min(uint2((float2(gid.x % 3u, (gid.x / 3u) % 3u) + 0.5f) / 3.0f * float2(coarseDim)), coarseDim - 1u);
        float4 coarse = CoarseMotion.Load(int3(cell, 0));
        start = gid.x >= 18u ? coarse.zw : coarse.xy;
    }
    if (lane < 8u && !scan)
        PlaneH[lane] = lane == 2u ? start.x / k : lane == 5u ? start.y / k : 0.0f;
    // History starts: the last pair's map rescaled (scan), or the r-th best scanned scale refined in full.
    // Without a last map they fit standing still and are not used.
    bool unused = false;
    [branch] if (scan || gid.x >= HIST_FIRST)
        unused = PlaneCandidates[uint2(2, HIST_LAST)].w < 0.5f;
    uint row = scan ? HIST_SCAN + gid.x : pyr32 ? PLANE_PYR32 : gid.x;
    if (scan)
    {
        float4 lastA = PlaneCandidates[uint2(0, HIST_LAST)];
        float4 lastB = PlaneCandidates[uint2(1, HIST_LAST)];
        float last[8] = { lastA.x, lastA.y, lastA.z, lastA.w, lastB.x, lastB.y, lastB.z, lastB.w };
        float hs[8];
        HistStart(last, HistScale(gid.x), gid.x >= 64u, hs);
        if (lane == 0u)
        {
            [unroll] for (uint i1 = 0u; i1 < 8u; ++i1)
                PlaneH[i1] = unused ? 0.0f : hs[i1];
        }
    }
    else if (gid.x >= HIST_FIRST)
    {
        // Rank of this lane's scanned scale (one per lane): the group takes rank gid - HIST_FIRST.
        float mine = PlaneCandidates[uint2(2, HIST_SCAN + lane)].x;
        uint rank = 0u;
        [loop] for (uint j = 0u; j < PLANE_THREADS; ++j)
        {
            float other = PlaneCandidates[uint2(2, HIST_SCAN + j)].x;
            rank += other < mine || (other == mine && j < lane) ? 1u : 0u;
        }
        if (rank == gid.x - HIST_FIRST)
            HistPick = lane;
        GroupMemoryBarrierWithGroupSync();
        if (lane == 0u)
        {
            float4 pickA = PlaneCandidates[uint2(0, HIST_SCAN + HistPick)];
            float4 pickB = PlaneCandidates[uint2(1, HIST_SCAN + HistPick)];
            float pick[8] = { pickA.x, pickA.y, pickA.z, pickA.w, pickB.x, pickB.y, pickB.z, pickB.w };
            [unroll] for (uint i2 = 0u; i2 < 8u; ++i2)
                PlaneH[i2] = unused ? 0.0f : pick[i2];
        }
    }
    GroupMemoryBarrierWithGroupSync();

    // The first level stays a run-time value (FrameSize is never 0): fxc rejects a constant one-pass [loop].
    int firstLevel = near ? int(FrameSize.x == 0u) : pyr32 && all(PlaneLevelSize(3u, true) >= 8u) ? 3 : 2;
    [loop] for (int level = firstLevel; level >= 0; --level)
    {
        float f = level == 0 ? 4.0f : level == 1 ? 8.0f : level == 2 ? 16.0f : 32.0f;
        uint pitch = level == 0 ? (scan ? 8u : 2u) : level == 1 ? 2u : 1u;
        uint iterations = level == 0 ? (scan ? 6u : 10u) : level == 1 ? 8u : level == 2 ? 10u : 12u;
        uint2 grid = (PlaneLevelSize(uint(level), pyr32) + pitch - 1u) / pitch;
        [loop] for (uint it = 0u; it < iterations; ++it)
        {
            float h[8];
            [unroll] for (uint i = 0u; i < 8u; ++i)
                h[i] = PlaneH[i];
            float acc[45];
            [unroll] for (uint a0 = 0u; a0 < 45u; ++a0)
                acc[a0] = 0.0f;
            [loop] for (uint s0 = 0u; s0 < grid.x * grid.y; s0 += PLANE_THREADS)
            {
                uint s = s0 + lane;
                float2 p = (float2(uint2(s % grid.x, s / grid.x) * pitch) + 0.5f) * f;
                float2 n = (p - centre) / k;
                float3 w = PlaneWarp(h, n);
                float2 q = w.xy / w.z * k + centre;
                bool inside = s < grid.x * grid.y && w.z > 0.0f && all(q > 2.0f) && all(q < limit);
                float2 residualTaps;
                float4 gradientTaps;
                [branch] if (level == 0)
                    PlaneTaps(LumaPair, p, q, f, residualTaps, gradientTaps);
                else if (level == 1)
                    PlaneTaps(PlaneLuma8, p, q, f, residualTaps, gradientTaps);
                else if (!pyr32 || level == 2)
                    PlaneTaps(PlaneLuma16, p, q, f, residualTaps, gradientTaps);
                else
                    PlaneTaps(PlaneLuma32, p, q, f, residualTaps, gradientTaps);
                float r = residualTaps.x - residualTaps.y;
                float gx = (gradientTaps.x - gradientTaps.y) / (2.0f * f);
                float gy = (gradientTaps.z - gradientTaps.w) / (2.0f * f);
                float weight = !inside ? 0.0f : abs(r) < PLANE_DELTA ? 1.0f : PLANE_DELTA / abs(r);
                r = inside ? r : 0.0f;
                gx = inside ? gx : 0.0f;
                gy = inside ? gy : 0.0f;
                float iz = inside ? 1.0f / w.z : 0.0f;
                float J[8];
                J[0] = gx * n.x * iz * k;
                J[1] = gx * n.y * iz * k;
                J[2] = gx * iz * k;
                J[3] = gy * n.x * iz * k;
                J[4] = gy * n.y * iz * k;
                J[5] = gy * iz * k;
                J[6] = -(gx * w.x + gy * w.y) * n.x * iz * iz * k;
                J[7] = -(gx * w.x + gy * w.y) * n.y * iz * iz * k;
                uint idx = 0u;
                [unroll] for (uint a = 0u; a < 8u; ++a)
                {
                    [unroll] for (uint b = 0u; b <= a; ++b)
                        acc[idx++] += weight * J[a] * J[b];
                    acc[36u + a] += weight * J[a] * r;
                }
            }
            PlaneReduce(acc, lane);
            if (lane == 0u)
            {
                float sums[45];
                [unroll] for (uint i6 = 0u; i6 < 45u; ++i6)
                    sums[i6] = PlaneSum[i6];
                float d[8];
                if (PlaneSolve(sums, d))
                {
                    [unroll] for (uint i5 = 0u; i5 < 8u; ++i5)
                        PlaneH[i5] += clamp(d[i5], -0.2f, 0.2f);
                }
            }
            GroupMemoryBarrierWithGroupSync();
        }
    }

    float h[8];
    float still[8];
    [unroll] for (uint i = 0u; i < 8u; ++i)
    {
        h[i] = PlaneH[i];
        still[i] = 0.0f;
    }
    // The pan it implies at the frame centre: a plane model is only worth using where it explains
    // clearly more than one translation (an orbit or a turn in perspective, not a pan).
    float pan[8];
    [unroll] for (uint j = 0u; j < 8u; ++j)
        pan[j] = j == 2u ? h[2] : j == 5u ? h[5] : 0.0f;
    float cost = PlaneCost(h, lane, k, centre);
    float stillCost = scan ? 0.0f : PlaneCost(still, lane, k, centre);
    float panCost = scan ? 0.0f : PlaneCost(pan, lane, k, centre);
    if (lane == 0u)
    {
        cost = unused && (scan || gid.x >= HIST_FIRST) ? 1.0f : cost;
        PlaneCandidates[uint2(0, row)] = float4(h[0], h[1], h[2], h[3]);
        PlaneCandidates[uint2(1, row)] = float4(h[4], h[5], h[6], h[7]);
        PlaneCandidates[uint2(2, row)] = float4(cost, stillCost, panCost, 0.0f);
    }
}

[numthreads(PLANE_THREADS, 1, 1)]
void plane_fit(uint3 gid : SV_GroupID, uint lane : SV_GroupIndex)
{
    // The last group runs the 1/32 standing-still start alongside the 27 independent starts.
    bool pyr32 = gid.x == HIST_FIRST;
    bool near = gid.x >= 9u && !pyr32;
    PlaneFit(pyr32 ? uint3(4, 0, 0) : gid, lane, near, false, pyr32, false);
}

// Only the history-dependent starts run after the scale scan.
[numthreads(PLANE_THREADS, 1, 1)]
void plane_fit_near(uint3 gid : SV_GroupID, uint lane : SV_GroupIndex) { PlaneFit(gid + uint3(HIST_FIRST, 0, 0), lane, true, false, false, true); }

// History starts: one homography fitted to the last pair's motion field (4-point RANSAC, then least
// squares on its inliers), rescaled. A flick reaches its peak within a frame or two: the turn part of the
// last map grows or reverses by s while pitch stays (or the whole map scales: a diagonal flick). On a stud
// floor every block can alias at peak speed, but on the flick's first frame about a third of the field is
// exact and its aliases scatter, so the consensus is the true map. plane_history_scan descends briefly from
// each rescaled map; the three best refine in full (plane_fit_near, rows HIST_FIRST..) and compete in resolve.
#define HIST_CELLS 1024u   // 32x32 jittered strata of the last field
#define HIST_SCORED 256u   // hypotheses are counted on every 4th cell
#define HIST_HYPS 32u      // per lane: 4096 hypotheses, one cell per frame quadrant each
#define HIST_INLIER 1.5f   // px
groupshared float4 HistCell[HIST_CELLS]; // normalised position, normalised motion
groupshared uint HistBest;
groupshared uint HistConsensus;

// Rows (J, target) of the 8-parameter map for one correspondence, in deviation form (no identity bias):
// X - n.x = h0 n.x + h1 n.y + h2 - X (h6 n.x + h7 n.y), and the same for Y.
void HistRows(float4 c, out float jx[8], out float jy[8], out float2 target)
{
    float2 n = c.xy;
    float2 q = c.xy + c.zw;
    jx[0] = n.x; jx[1] = n.y; jx[2] = 1.0f; jx[3] = 0.0f; jx[4] = 0.0f; jx[5] = 0.0f; jx[6] = -q.x * n.x; jx[7] = -q.x * n.y;
    jy[0] = 0.0f; jy[1] = 0.0f; jy[2] = 0.0f; jy[3] = n.x; jy[4] = n.y; jy[5] = 1.0f; jy[6] = -q.y * n.x; jy[7] = -q.y * n.y;
    target = c.zw;
}

void HistAccumulate(inout float acc[45], float4 c)
{
    float jx[8];
    float jy[8];
    float2 target;
    HistRows(c, jx, jy, target);
    uint idx = 0u;
    [unroll] for (uint a = 0u; a < 8u; ++a)
    {
        [unroll] for (uint b = 0u; b <= a; ++b)
            acc[idx++] += jx[a] * jx[b] + jy[a] * jy[b];
        acc[36u + a] -= jx[a] * target.x + jy[a] * target.y; // PlaneSolve solves for -J^T r
    }
}

// Projective map of the unit square onto a quad (corners in order (0,0), (1,0), (1,1), (0,1)), closed form.
float3x3 SquareToQuad(float2 p0, float2 p1, float2 p2, float2 p3)
{
    float2 d1 = p1 - p2;
    float2 d2 = p3 - p2;
    float2 d3 = p0 - p1 + p2 - p3;
    float den = d1.x * d2.y - d2.x * d1.y;
    float g = (d3.x * d2.y - d2.x * d3.y) / den;
    float h = (d1.x * d3.y - d3.x * d1.y) / den;
    return float3x3(p1.x - p0.x + g * p1.x, p3.x - p0.x + h * p3.x, p0.x,
                    p1.y - p0.y + g * p1.y, p3.y - p0.y + h * p3.y, p0.y,
                    g, h, 1.0f);
}

// The map through 4 correspondences, one per frame quadrant (TL, TR, BL, BR): source square-to-quad
// inverted (adjugate), then the destination's. Closed form: an elimination inside the hypothesis loop
// takes fxc minutes to unroll.
bool HistSolve4(uint cells[4], out float h[8])
{
    float4 c0 = HistCell[cells[0]];
    float4 c1 = HistCell[cells[1]];
    float4 c2 = HistCell[cells[2]];
    float4 c3 = HistCell[cells[3]];
    float3x3 src = SquareToQuad(c0.xy, c1.xy, c3.xy, c2.xy);
    float3x3 dst = SquareToQuad(c0.xy + c0.zw, c1.xy + c1.zw, c3.xy + c3.zw, c2.xy + c2.zw);
    float3x3 adj = float3x3(cross(src[1], src[2]), cross(src[2], src[0]), cross(src[0], src[1]));
    float3x3 m = mul(dst, transpose(adj)); // adj(src) = transpose of the cofactor rows
    float scale = m[2][2];
    bool ok = abs(scale) > 1e-6f;
    m /= ok ? scale : 1.0f;
    h[0] = m[0][0] - 1.0f; h[1] = m[0][1]; h[2] = m[0][2];
    h[3] = m[1][0]; h[4] = m[1][1] - 1.0f; h[5] = m[1][2];
    h[6] = m[2][0]; h[7] = m[2][1];
    [unroll] for (uint i = 0u; i < 8u; ++i)
        ok = ok && !isnan(h[i]) && abs(h[i]) < 4.0f;
    return ok;
}

bool HistInlier(float h[8], float4 c, float tolerance)
{
    float3 w = PlaneWarp(h, c.xy);
    float2 d = w.xy / w.z - (c.xy + c.zw);
    return w.z > 0.1f && dot(d, d) < tolerance * tolerance;
}

[numthreads(PLANE_THREADS, 1, 1)]
void plane_history(uint lane : SV_GroupIndex)
{
    if (SkipPlaneSearchForGroup(lane)) return;
    float k = 0.5f * float(FrameSize.x);
    float2 centre = 0.5f * float2(FrameSize);
    float tolerance = HIST_INLIER / k;
    uint2 history;
    PreviousMotion.GetDimensions(history.x, history.y);
    for (uint i = lane; i < HIST_CELLS; i += PLANE_THREADS)
    {
        uint hash = i * 747796405u + 2891336453u;
        hash ^= hash >> 16;
        hash *= 2246822519u;
        hash ^= hash >> 13;
        float2 jitter = float2(hash & 1023u, (hash >> 10) & 1023u) / 1024.0f;
        uint2 cell = min(uint2((float2(i % 32u, i / 32u) + jitter) / 32.0f * float2(history)), history - 1u);
        float2 p = (float2(cell) + 0.5f) * float2(FrameSize) / float2(history); // flow cells are centre-anchored
        HistCell[i] = float4((p - centre) / k, PreviousMotion.Load(int3(cell, 0)) / k);
    }
    if (lane == 0u)
        HistBest = 0u;
    GroupMemoryBarrierWithGroupSync();

    // RANSAC: each hypothesis takes one cell per frame quadrant (well conditioned), solved exactly.
    float best[8] = { 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f };
    uint bestCount = 0u;
    uint rng = lane * 2654435761u + 12345u;
    [loop] for (uint it = 0u; it < HIST_HYPS; ++it)
    {
        uint cells[4];
        [unroll] for (uint q = 0u; q < 4u; ++q)
        {
            rng = rng * 1664525u + 1013904223u;
            uint gx = (q & 1u) * 16u + ((rng >> 12) & 15u);
            uint gy = (q >> 1) * 16u + ((rng >> 20) & 15u);
            cells[q] = gy * 32u + gx;
        }
        float d[8];
        if (!HistSolve4(cells, d))
            continue;
        uint count = 0u;
        [loop] for (uint c = it % 4u; c < HIST_CELLS; c += HIST_CELLS / HIST_SCORED)
            count += HistInlier(d, HistCell[c], tolerance) ? 1u : 0u;
        if (count > bestCount)
        {
            bestCount = count;
            best = d;
        }
    }
    InterlockedMax(HistBest, (bestCount << 8) | lane);
    GroupMemoryBarrierWithGroupSync();
    if ((HistBest & 255u) == lane)
    {
        HistConsensus = bestCount;
        [unroll] for (uint i0 = 0u; i0 < 8u; ++i0)
            PlaneH[i0] = best[i0];
    }
    GroupMemoryBarrierWithGroupSync();

    // Least squares on the inliers, twice (the second inlier set comes from the refined map).
    [loop] for (uint round = 0u; round < 2u; ++round)
    {
        float h[8];
        [unroll] for (uint i1 = 0u; i1 < 8u; ++i1)
            h[i1] = PlaneH[i1];
        float acc[45];
        [unroll] for (uint a1 = 0u; a1 < 45u; ++a1)
            acc[a1] = 0.0f;
        for (uint c = lane; c < HIST_CELLS; c += PLANE_THREADS)
        {
            if (HistInlier(h, HistCell[c], 2.0f * tolerance))
                HistAccumulate(acc, HistCell[c]);
        }
        PlaneReduce(acc, lane);
        if (lane == 0u)
        {
            float sums[45];
            [unroll] for (uint i2 = 0u; i2 < 45u; ++i2)
                sums[i2] = PlaneSum[i2];
            float d[8];
            if (PlaneSolve(sums, d) && all(abs(float4(d[0], d[1], d[2], d[3])) < 4.0f) && all(abs(float4(d[4], d[5], d[6], d[7])) < 4.0f))
            {
                [unroll] for (uint i3 = 0u; i3 < 8u; ++i3)
                    PlaneH[i3] = d[i3];
            }
        }
        GroupMemoryBarrierWithGroupSync();
    }

    // Used only with a motion history (the camera fit's) and a consensus of at least 1/16 of the cells.
    if (lane == 0u)
    {
        bool valid = (PassMode & 16u) != 0u && HistConsensus >= HIST_SCORED / 16u;
        PlaneCandidates[uint2(0, HIST_LAST)] = float4(PlaneH[0], PlaneH[1], PlaneH[2], PlaneH[3]);
        PlaneCandidates[uint2(1, HIST_LAST)] = float4(PlaneH[4], PlaneH[5], PlaneH[6], PlaneH[7]);
        PlaneCandidates[uint2(2, HIST_LAST)] = float4(float(HistConsensus), 0.0f, 0.0f, valid ? 1.0f : 0.0f);
    }
}

// One group per scale (HistScale): a short sparse descent from the rescaled last map. Start costs alone
// cannot tell the true scale (its basin is a narrow dip in a noise floor); after the descent it stands out.
[numthreads(PLANE_THREADS, 1, 1)]
void plane_history_scan(uint3 gid : SV_GroupID, uint lane : SV_GroupIndex) { PlaneFit(gid, lane, true, true, false, false); }

float4 ResolvePlane()
{
    // Plane model: the best start, active when it clearly beats standing still. On an evenly studded floor a
    // whole-floor shift by one stud is itself a perspective map and fits about as well as the true motion:
    // among near ties (within 25% + 0.002 luma: descent stops a little short) the motion closest to the last
    // pair's model wins (a steady pan keeps its direction when +-1 stud tie), else the smallest motion.
    float lowest = PlaneCandidates[uint2(2, 0)].x;
    [loop] for (uint g0 = 1u; g0 < PLANE_STARTS; ++g0)
        lowest = min(lowest, PlaneCandidates[uint2(2, g0)].x);
    uint bestStart = 0u;
    float bestTravel = 1e30f;
    float k = 0.5f * float(FrameSize.x);
    float2 centre = 0.5f * float2(FrameSize);
    bool lastActive = (PassMode & NO_PLANE_INCUMBENT) == 0u && Model[uint2(4, 0)].x > 0.5f;
    float4 lastA = Model[uint2(2, 0)];
    float4 lastB = Model[uint2(3, 0)];
    float last[8] = { lastA.x, lastA.y, lastA.z, lastA.w, lastB.x, lastB.y, lastB.z, lastB.w };
    [loop] for (uint g = 0u; g < PLANE_STARTS; ++g)
    {
        if (PlaneCandidates[uint2(2, g)].x > PlaneCostCutoff(lowest))
            continue;
        float4 a = PlaneCandidates[uint2(0, g)];
        float4 b = PlaneCandidates[uint2(1, g)];
        float h[8] = { a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w };
        float travel = 0.0f;
        [unroll] for (uint i = 0u; i < 9u; ++i)
        {
            float2 p = float2(0.2f + 0.3f * float(i % 3u), 0.2f + 0.3f * float(i / 3u)) * float2(FrameSize);
            float3 w = PlaneWarp(h, (p - centre) / k);
            float3 v = PlaneWarp(last, (p - centre) / k);
            float2 expected = lastActive && v.z > 0.0f ? v.xy / v.z * k + centre : p;
            travel += w.z > 0.0f ? length(w.xy / w.z * k + centre - expected) : 1e6f;
        }
        if (travel < bestTravel)
        {
            bestTravel = travel;
            bestStart = g;
        }
    }
    float4 planeCost = PlaneCandidates[uint2(2, bestStart)];
    float4 planeA = PlaneCandidates[uint2(0, bestStart)];
    float4 planeB = PlaneCandidates[uint2(1, bestStart)];
    // Only for motion that varies over the frame (an orbit, a turn in perspective) and that one pan does not
    // explain: a pan of a periodic texture is ambiguous to any frame-wide fit (half a period either way, or a
    // slightly scaled alias), and the history-seeded block search already follows it.
    float h[8] = { planeA.x, planeA.y, planeA.z, planeA.w, planeB.x, planeB.y, planeB.z, planeB.w };
    float2 flowMin = 1e30f;
    float2 flowMax = -1e30f;
    [unroll] for (uint i = 0u; i < 9u; ++i)
    {
        float2 p = float2(0.1f + 0.4f * float(i % 3u), 0.1f + 0.4f * float(i / 3u)) * float2(FrameSize);
        float3 w = PlaneWarp(h, (p - centre) / k);
        float2 flow = w.z > 0.0f ? w.xy / w.z * k + centre - p : 0.0f;
        flowMin = min(flowMin, flow);
        flowMax = max(flowMax, flow);
    }
    bool varies = any(flowMax - flowMin >= 2.0f) && planeCost.x < 0.75f * planeCost.z;
    bool planeActive = varies && planeCost.x < 0.8f * planeCost.y && planeCost.x < 1.0f
        && all(abs(planeA) < 4.0f) && all(abs(planeB) < 4.0f);
    Model[uint2(2, 0)] = planeA;
    Model[uint2(3, 0)] = planeB;
    return float4(planeActive ? 1.0f : 0.0f, planeCost.x, planeCost.y, 0.0f);
}

// Camera (0, 0), scroll layer (1, 0) and the plane state + pure-tint flag (4, 0); shared by both resolvers.
void FinalizeNonPlaneModels(float4 plane)
{
    float s;
    float2 t;
    Model[uint2(0, 0)] = 0.0f;
    if ((PassMode & 16u) != 0u)
    {
        uint bestCamera = Votes[uint2(1, 0)];
        FineHypothesis(bestCamera & 32767u, false, s, t);
        // A changing turn must beat standing still and the plain history predictor.
        float cameraCost = float(bestCamera >> 15);
        bool active = cameraCost < 0.8f * float(Votes[uint2(2, 0)] >> 15)
            && cameraCost < 0.9f * float(Votes[uint2(3, 0)] >> 15);
        Model[uint2(0, 0)] = float4(s, t, active ? 1.0f : 0.0f);
    }
    // Scroll layer: tight = exact (scroll 0.1-0.2 of standing still). A fast scroll fits loosely (rows
    // entering under the chrome and samples landing on it are outliers) but is still the layer's vector.
    uint best = Votes[uint2(1, 1)];
    FineHypothesis(best & 127u, true, s, t);
    float cost = float(best >> 15);
    float still = float(Votes[uint2(2, 1)] >> 15);
    float texCost = float((best >> 7) & 255u) / 255.0f;
    uint texVote = Votes[uint2(3, 1)];
    float texStill = float(texVote >> 15) / COST_SCALE;
    uint texCount = texVote & 32767u;
    // Scrolling content is textured where it changed; a highlight toggling between rows changes flat tint.
    bool tight = cost < 0.3f * still;
    // Large translucent panels leave many changed samples on smooth row fill even when the text aligns.
    // A dark settings list scrolled 90-100 px/frame has about 30% textured changed samples and still fits
    // a translation clearly (0.1-0.4 of standing still), over most of the frame (75% changed); a hover
    // highlight moving between rows also fits one, but changes only a row or two.
    uint textured = Votes[uint2(5, 1)];
    bool sparse = textured < SAMPLES / 2u;
    bool wholeList = Votes[uint2(4, 1)] >= SAMPLES * 2u / 5u;
    bool content = !sparse || (tight && textured >= SAMPLES * 3u / 8u)
        || (wholeList && textured >= SAMPLES / 4u && cost < (tight ? 0.3f : 0.5f) * still);
    bool texFit = texCount >= 24u && texStill > 0.02f && texCost < (tight ? 0.5f : 0.65f) * texStill;
    // x: 1 + changed share (with flat still strata weighted by textured evidence); 0 = not measured.
    float changedShare = min(0.98f, float(Votes[uint2(4, 1)]) / float(SAMPLES));
    float scrollWeight = cost >= 0.8f * still || !content || !texFit ? 0.0f
        : (tight ? (sparse ? 3.0f : 1.0f) : 2.0f) + changedShare;
    Model[uint2(1, 0)] = float4(1.0f + changedShare, t, scrollWeight);
    // Pure-tint frame (a hover highlight over a still menu): no scroll, a row or two changed (1.5-25% of
    // the strata) and almost none of the change is displaced texture. Model texel 4 .w (unused before).
    bool pureTint = scrollWeight == 0.0f && Votes[uint2(4, 1)] >= 8u && Votes[uint2(4, 1)] < SAMPLES / 4u
        && texCount < 16u && textured < SAMPLES * 3u / 20u;
    Model[uint2(4, 0)] = float4(plane.xyz, pureTint ? 1.0f : 0.0f);
}

[numthreads(1, 1, 1)]
void resolve()
{
    bool skipped = SkipPlaneSearch();
    float4 plane = 0.0f;
    [branch] if (skipped)
    {
        Model[uint2(2, 0)] = 0.0f;
        Model[uint2(3, 0)] = 0.0f;
    }
    else
    {
        plane = ResolvePlane();
    }
    if ((PassMode & (PLANE_BACKOFF | PLANE_DISABLED)) == PLANE_BACKOFF)
    {
        float3 probe = (PassMode & MOTION_HISTORY) != 0u ? Model[uint2(5, 0)].xyz : 0.0f;
        if (skipped)
            probe.y -= 1.0f;
        else if (plane.x > 0.5f)
            probe = 0.0f;
        else
        {
            probe.x = min(probe.x + 1.0f, 8.0f);
            if (probe.x >= 8.0f)
            {
                probe.z = probe.z < 24.0f ? 24.0f : probe.z < 64.0f ? 64.0f : probe.z < 160.0f ? 160.0f : 300.0f;
                probe.y = probe.z - 1.0f;
            }
        }
        Model[uint2(5, 0)] = float4(probe, 0.0f);
    }
    FinalizeNonPlaneModels(plane);
}

#ifdef FLOWSCALE_FAST_PLANE
// Fast plane solver (Performance): 18 starts, one 256-lane group each, in a single dispatch (one wave on
// 24 SMs); the standing-still and pan comparisons run once on the winner in resolve_fast instead of per start.
// Rows 0..8: the 3x3 translation starts (+-24 px) from 1/16; row PLANE_PYR32: standing still from 1/32;
// rows 20..27: the last Fast map rescaled (warm starts), refined at 1/4 only.
#define FAST_STARTS 18u
#define FAST_WARM_GID 10u
#define FAST_WARM_ROW 20u
static const uint FastRows[FAST_STARTS] = { 0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, PLANE_PYR32,
    20u, 21u, 22u, 23u, 24u, 25u, 26u, 27u };
// Warm-start scales: the first six scale the whole map (a flick decelerating, steady or accelerating),
// the last two the turn part only (yaw speeding up while pitch and pan stay).
static const float FastWarmScale[8] = { 0.45f, 0.72f, 1.0f, 1.35f, 1.85f, 2.60f, 1.50f, 2.25f };

groupshared uint FastSkipGroup;
groupshared uint FastConverged;

// Packed normal equations: lower triangle (a, b), b <= a, at a (a + 1) / 2 + b (36), then J^T r at 36 + a,
// held in 11 named float4 (acc0 = 0..3, ..., acc10 = 40..43): an array would be indexable scratch memory.
void PlaneRed4(uint j, float4 v, uint lane)
{
    PlaneRed[j * PLANE_THREADS + lane] = v.x;
    PlaneRed[(j + 1u) * PLANE_THREADS + lane] = v.y;
    PlaneRed[(j + 2u) * PLANE_THREADS + lane] = v.z;
    PlaneRed[(j + 3u) * PLANE_THREADS + lane] = v.w;
}

// Sums each of the PLANE_RED_STRIDE rows of PlaneRed into its columns 0 and 1; the caller adds the two.
void PlaneTreeFast(uint lane)
{
    GroupMemoryBarrierWithGroupSync();
    [unroll] for (uint stride = PLANE_THREADS / 2u; stride > 1u; stride >>= 1)
    {
        if (lane < stride)
        {
            [unroll] for (uint j = 0u; j < PLANE_RED_STRIDE; ++j)
                PlaneRed[j * PLANE_THREADS + lane] += PlaneRed[j * PLANE_THREADS + lane + stride];
        }
        GroupMemoryBarrierWithGroupSync();
    }
}

[numthreads(PLANE_THREADS, 1, 1)]
void plane_fit_fast(uint3 gid : SV_GroupID, uint lane : SV_GroupIndex)
{
    bool pyr32 = gid.x == 9u;
    bool warm = gid.x >= FAST_WARM_GID;
    uint row = pyr32 ? PLANE_PYR32 : warm ? gid.x - FAST_WARM_GID + FAST_WARM_ROW : gid.x;
    float k = 0.5f * float(FrameSize.x);
    float2 centre = 0.5f * float2(FrameSize);
    float2 limit = float2(FrameSize) - 2.0f;
    float2 start = gid.x < 9u ? (float2(gid.x % 3u, gid.x / 3u) - 1.0f) * 24.0f : 0.0f;
    if (lane < 8u && !warm)
        PlaneH[lane] = lane == 2u ? start.x / k : lane == 5u ? start.y / k : 0.0f;
    [branch] if (warm)
    {
        // Only from this mode's last map, when it was active and usable; otherwise the row is unused.
        if (lane == 0u)
        {
            float4 lastA = Model[uint2(2, 0)];
            float4 lastB = Model[uint2(3, 0)];
            float last[8] = { lastA.x, lastA.y, lastA.z, lastA.w, lastB.x, lastB.y, lastB.z, lastB.w };
            bool usable = (PassMode & NO_PLANE_INCUMBENT) == 0u && Model[uint2(4, 0)].x > 0.5f;
            [unroll] for (uint i0 = 0u; i0 < 8u; ++i0)
                usable = usable && abs(last[i0]) < 4.0f; // false for NaN and +-inf too
            uint scale = gid.x - FAST_WARM_GID;
            float hs[8];
            HistStart(last, FastWarmScale[scale], scale < 6u, hs);
            [unroll] for (uint i1 = 0u; i1 < 8u; ++i1)
                PlaneH[i1] = hs[i1];
            FastSkipGroup = usable ? 0u : 1u;
            if (!usable)
            {
                PlaneCandidates[uint2(0, row)] = 0.0f;
                PlaneCandidates[uint2(1, row)] = 0.0f;
                PlaneCandidates[uint2(2, row)] = float4(1.0f, 0.0f, 0.0f, 0.0f);
            }
        }
        GroupMemoryBarrierWithGroupSync();
        if (FastSkipGroup != 0u)
            return;
    }
    GroupMemoryBarrierWithGroupSync();

    // Warm starts refine at 1/4 only: already near the motion, 1/8 and 1/16 alias on ~13 px studs (as near).
    int firstLevel = warm ? 0 : pyr32 && all(PlaneLevelSize(3u, true) >= 8u) ? 3 : 2;
    [loop] for (int level = firstLevel; level >= 0; --level)
    {
        float f = level == 0 ? 4.0f : level == 1 ? 8.0f : level == 2 ? 16.0f : 32.0f;
        // Level 0 trains on texels 2, 6, 10, ... so PlaneCost's 0, 4, 8, ... grid measures unseen samples.
        uint pitch = level == 0 ? 4u : level == 1 ? 2u : 1u;
        uint phase = level == 0 ? 2u : 0u;
        uint iterations = level == 0 ? (warm ? 8u : 6u) : level == 1 ? 6u : 10u;
        uint2 size = PlaneLevelSize(uint(level), pyr32);
        uint2 grid = size > phase ? (size - phase + pitch - 1u) / pitch : 0u;
        if (grid.x == 0u || grid.y == 0u)
            continue;
        [loop] for (uint it = 0u; it < iterations; ++it)
        {
            float h[8];
            [unroll] for (uint i = 0u; i < 8u; ++i)
                h[i] = PlaneH[i];
            float4 acc0 = 0.0f, acc1 = 0.0f, acc2 = 0.0f, acc3 = 0.0f, acc4 = 0.0f, acc5 = 0.0f;
            float4 acc6 = 0.0f, acc7 = 0.0f, acc8 = 0.0f, acc9 = 0.0f, acc10 = 0.0f;
            [loop] for (uint s0 = 0u; s0 < grid.x * grid.y; s0 += PLANE_THREADS)
            {
                uint s = s0 + lane;
                float2 p = (float2(uint2(s % grid.x, s / grid.x) * pitch + phase) + 0.5f) * f;
                float2 n = (p - centre) / k;
                float3 w = PlaneWarp(h, n);
                float2 q = w.xy / w.z * k + centre;
                bool inside = s < grid.x * grid.y && w.z > 0.0f && all(q > 2.0f) && all(q < limit);
                float2 residualTaps;
                float4 gradientTaps;
                [branch] if (level == 0)
                    PlaneTaps(LumaPair, p, q, f, residualTaps, gradientTaps);
                else if (level == 1)
                    PlaneTaps(PlaneLuma8, p, q, f, residualTaps, gradientTaps);
                else if (!pyr32 || level == 2)
                    PlaneTaps(PlaneLuma16, p, q, f, residualTaps, gradientTaps);
                else
                    PlaneTaps(PlaneLuma32, p, q, f, residualTaps, gradientTaps);
                float r = residualTaps.x - residualTaps.y;
                float gx = (gradientTaps.x - gradientTaps.y) / (2.0f * f);
                float gy = (gradientTaps.z - gradientTaps.w) / (2.0f * f);
                float weight = !inside ? 0.0f : abs(r) < PLANE_DELTA ? 1.0f : PLANE_DELTA / abs(r);
                r = inside ? r : 0.0f;
                gx = inside ? gx : 0.0f;
                gy = inside ? gy : 0.0f;
                float iz = inside ? 1.0f / w.z : 0.0f;
                float J[8];
                J[0] = gx * n.x * iz * k;
                J[1] = gx * n.y * iz * k;
                J[2] = gx * iz * k;
                J[3] = gy * n.x * iz * k;
                J[4] = gy * n.y * iz * k;
                J[5] = gy * iz * k;
                J[6] = -(gx * w.x + gy * w.y) * n.x * iz * iz * k;
                J[7] = -(gx * w.x + gy * w.y) * n.y * iz * iz * k;
                float w0 = weight * J[0], w1 = weight * J[1], w2 = weight * J[2], w3 = weight * J[3];
                float w4 = weight * J[4], w5 = weight * J[5], w6 = weight * J[6], w7 = weight * J[7];
                acc0 += float4(w0 * J[0], w1 * J[0], w1 * J[1], w2 * J[0]);
                acc1 += float4(w2 * J[1], w2 * J[2], w3 * J[0], w3 * J[1]);
                acc2 += float4(w3 * J[2], w3 * J[3], w4 * J[0], w4 * J[1]);
                acc3 += float4(w4 * J[2], w4 * J[3], w4 * J[4], w5 * J[0]);
                acc4 += float4(w5 * J[1], w5 * J[2], w5 * J[3], w5 * J[4]);
                acc5 += float4(w5 * J[5], w6 * J[0], w6 * J[1], w6 * J[2]);
                acc6 += float4(w6 * J[3], w6 * J[4], w6 * J[5], w6 * J[6]);
                acc7 += float4(w7 * J[0], w7 * J[1], w7 * J[2], w7 * J[3]);
                acc8 += float4(w7 * J[4], w7 * J[5], w7 * J[6], w7 * J[7]);
                acc9 += float4(w0, w1, w2, w3) * r;
                acc10 += float4(w4, w5, w6, w7) * r;
            }
            // Group sums in two batches of 22: packed 0..21 into PlaneSum, then 22..43 straight into lane 0's solve.
            PlaneRed4(0u, acc0, lane);
            PlaneRed4(4u, acc1, lane);
            PlaneRed4(8u, acc2, lane);
            PlaneRed4(12u, acc3, lane);
            PlaneRed4(16u, acc4, lane);
            PlaneRed[20u * PLANE_THREADS + lane] = acc5.x;
            PlaneRed[21u * PLANE_THREADS + lane] = acc5.y;
            PlaneTreeFast(lane);
            if (lane < PLANE_RED_STRIDE)
                PlaneSum[lane] = PlaneRed[lane * PLANE_THREADS] + PlaneRed[lane * PLANE_THREADS + 1u];
            GroupMemoryBarrierWithGroupSync();
            PlaneRed[lane] = acc5.z;
            PlaneRed[PLANE_THREADS + lane] = acc5.w;
            PlaneRed4(2u, acc6, lane);
            PlaneRed4(6u, acc7, lane);
            PlaneRed4(10u, acc8, lane);
            PlaneRed4(14u, acc9, lane);
            PlaneRed4(18u, acc10, lane);
            PlaneTreeFast(lane);
            if (lane == 0u)
            {
                float sums[45];
                [unroll] for (uint i6 = 0u; i6 < PLANE_RED_STRIDE; ++i6)
                {
                    sums[i6] = PlaneSum[i6];
                    sums[PLANE_RED_STRIDE + i6] = PlaneRed[i6 * PLANE_THREADS] + PlaneRed[i6 * PLANE_THREADS + 1u];
                }
                sums[44] = 0.0f;
                float d[8];
                bool solved = PlaneSolve(sums, d);
                float moved = 0.0f;
                if (solved)
                {
                    float hn[8];
                    [unroll] for (uint i5 = 0u; i5 < 8u; ++i5)
                    {
                        hn[i5] = h[i5] + clamp(d[i5], -0.2f, 0.2f);
                        PlaneH[i5] = hn[i5];
                    }
                    // The step's largest move of an image corner, in full-resolution px.
                    [unroll] for (uint c = 0u; c < 4u; ++c)
                    {
                        float2 corner = float2((c & 1u) != 0u ? float(FrameSize.x) : 0.0f, (c & 2u) != 0u ? float(FrameSize.y) : 0.0f);
                        float3 before = PlaneWarp(h, (corner - centre) / k);
                        float3 after = PlaneWarp(hn, (corner - centre) / k);
                        moved = max(moved, before.z > 0.0f && after.z > 0.0f
                            ? k * length(after.xy / after.z - before.xy / before.z) : 1e30f);
                    }
                }
                // A failed solve leaves H, and so every later solve of this level, unchanged.
                float tol = level == 0 ? 0.05f : 0.15f;
                FastConverged = !solved || (it >= 3u && moved < tol) ? 1u : 0u;
            }
            GroupMemoryBarrierWithGroupSync();
            if (FastConverged != 0u)
                break;
        }
    }

    float h[8];
    [unroll] for (uint i = 0u; i < 8u; ++i)
        h[i] = PlaneH[i];
    float cost = PlaneCost(h, lane, k, centre);
    if (lane == 0u)
    {
        // A usable map: finite and bounded, in front of the camera at every image corner, orientation kept.
        bool valid = !isnan(cost) && !isinf(cost) && cost < 1.0f;
        [unroll] for (uint i1 = 0u; i1 < 8u; ++i1)
            valid = valid && abs(h[i1]) < 4.0f; // false for NaN and +-inf too
        float minZ = 1e30f;
        [unroll] for (uint c = 0u; c < 4u; ++c)
        {
            float2 corner = float2((c & 1u) != 0u ? float(FrameSize.x) : 0.0f, (c & 2u) != 0u ? float(FrameSize.y) : 0.0f);
            minZ = min(minZ, PlaneWarp(h, (corner - centre) / k).z);
        }
        valid = valid && minZ > 1e-3f
            && determinant(float3x3(1.0f + h[0], h[1], h[2], h[3], 1.0f + h[4], h[5], h[6], h[7], 1.0f)) > 0.0f;
        PlaneCandidates[uint2(0, row)] = float4(h[0], h[1], h[2], h[3]);
        PlaneCandidates[uint2(1, row)] = float4(h[4], h[5], h[6], h[7]);
        PlaneCandidates[uint2(2, row)] = float4(valid ? cost : 1.0f, 0.0f, 0.0f, valid ? 1.0f : 0.0f);
    }
}

groupshared uint FastHasWinner;
groupshared float FastWinnerCost;

// ResolvePlane over the 18 Fast rows only (rows 9..19 and 28..29 hold stale Full-mode or unwritten data), then the
// standing-still and pan costs of the winner alone, on all 256 lanes.
[numthreads(PLANE_THREADS, 1, 1)]
void resolve_fast(uint lane : SV_GroupIndex)
{
    float k = 0.5f * float(FrameSize.x);
    float2 centre = 0.5f * float2(FrameSize);
    if (lane == 0u)
    {
        bool found = false;
        float lowest = 1.0f;
        [loop] for (uint r0 = 0u; r0 < FAST_STARTS; ++r0)
        {
            float4 c = PlaneCandidates[uint2(2, FastRows[r0])];
            if (c.w > 0.5f && c.x < 1.0f)
            {
                lowest = found ? min(lowest, c.x) : c.x;
                found = true;
            }
        }
        uint bestRow = 0u;
        if (found)
        {
            float bestTravel = 1e30f;
            bool lastActive = (PassMode & NO_PLANE_INCUMBENT) == 0u && Model[uint2(4, 0)].x > 0.5f;
            float4 lastA = Model[uint2(2, 0)];
            float4 lastB = Model[uint2(3, 0)];
            float last[8] = { lastA.x, lastA.y, lastA.z, lastA.w, lastB.x, lastB.y, lastB.z, lastB.w };
            bestRow = FastRows[0];
            [loop] for (uint r = 0u; r < FAST_STARTS; ++r)
            {
                uint g = FastRows[r];
                float4 c = PlaneCandidates[uint2(2, g)];
                // Warm starts already favor the incumbent in the travel tie-breaker.
                float cutoff = r < FAST_WARM_GID ? PlaneCostCutoff(lowest) : 1.02f * lowest + 0.0005f;
                if (!(c.w > 0.5f && c.x < 1.0f) || c.x > cutoff)
                    continue;
                float4 a = PlaneCandidates[uint2(0, g)];
                float4 b = PlaneCandidates[uint2(1, g)];
                float h[8] = { a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w };
                float travel = 0.0f;
                [unroll] for (uint i = 0u; i < 9u; ++i)
                {
                    float2 p = float2(0.2f + 0.3f * float(i % 3u), 0.2f + 0.3f * float(i / 3u)) * float2(FrameSize);
                    float3 w = PlaneWarp(h, (p - centre) / k);
                    float3 v = PlaneWarp(last, (p - centre) / k);
                    float2 expected = lastActive && v.z > 0.0f ? v.xy / v.z * k + centre : p;
                    travel += w.z > 0.0f ? length(w.xy / w.z * k + centre - expected) : 1e6f;
                }
                if (travel < bestTravel)
                {
                    bestTravel = travel;
                    bestRow = g;
                }
            }
        }
        float4 winA = PlaneCandidates[uint2(0, bestRow)];
        float4 winB = PlaneCandidates[uint2(1, bestRow)];
        float win[8] = { winA.x, winA.y, winA.z, winA.w, winB.x, winB.y, winB.z, winB.w };
        [unroll] for (uint i0 = 0u; i0 < 8u; ++i0)
            PlaneH[i0] = found ? win[i0] : 0.0f;
        FastHasWinner = found ? 1u : 0u;
        FastWinnerCost = found ? PlaneCandidates[uint2(2, bestRow)].x : 1.0f;
    }
    GroupMemoryBarrierWithGroupSync();

    float h[8];
    float still[8];
    float pan[8];
    [unroll] for (uint j = 0u; j < 8u; ++j)
    {
        h[j] = PlaneH[j];
        still[j] = 0.0f;
        pan[j] = j == 2u ? h[2] : j == 5u ? h[5] : 0.0f;
    }
    float stillCost = 1.0f;
    float panCost = 1.0f;
    [branch] if (FastHasWinner != 0u)
    {
        stillCost = PlaneCost(still, lane, k, centre);
        panCost = PlaneCost(pan, lane, k, centre);
    }
    if (lane == 0u)
    {
        float4 plane = 0.0f;
        float4 planeA = 0.0f;
        float4 planeB = 0.0f;
        if (FastHasWinner != 0u)
        {
            float winnerCost = FastWinnerCost;
            planeA = float4(h[0], h[1], h[2], h[3]);
            planeB = float4(h[4], h[5], h[6], h[7]);
            float2 flowMin = 1e30f;
            float2 flowMax = -1e30f;
            [unroll] for (uint i = 0u; i < 9u; ++i)
            {
                float2 p = float2(0.1f + 0.4f * float(i % 3u), 0.1f + 0.4f * float(i / 3u)) * float2(FrameSize);
                float3 w = PlaneWarp(h, (p - centre) / k);
                float2 flow = w.z > 0.0f ? w.xy / w.z * k + centre - p : 0.0f;
                flowMin = min(flowMin, flow);
                flowMax = max(flowMax, flow);
            }
            bool varies = any(flowMax - flowMin >= 2.0f) && winnerCost < 0.75f * panCost;
            bool planeActive = varies && winnerCost < 0.8f * stillCost && winnerCost < 1.0f
                && all(abs(planeA) < 4.0f) && all(abs(planeB) < 4.0f);
            plane = float4(planeActive ? 1.0f : 0.0f, winnerCost, stillCost, 0.0f);
        }
        Model[uint2(2, 0)] = planeA;
        Model[uint2(3, 0)] = planeB;
        FinalizeNonPlaneModels(plane);
    }
}
#endif

