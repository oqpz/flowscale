// Clean-room multi-scale coarse-to-fine optical flow with occlusion confidence (cs_5_0).
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
    int SearchRadius;
    uint BlockRadius;
    uint PassMode;     // Low two bits: coarse, pyramid fine, or low fine. Bits 2/3: history/low seed.
    uint CoarseStride; // pixel stride for coarse pass
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float4> CoarseMotion : register(t2);
Texture2D<float2> LumaPair : register(t3);
Texture2D<float2> PreviousMotion : register(t4);
Texture2D<float> PreviousOcclusion : register(t5);
Texture2D<float4> GlobalModel : register(t6); // texel 0: history (w=1), roll/yaw/vertical shift (w=2), sharp source (w=3)
SamplerState LinearClamp : register(s0);
RWTexture2D<float2> MotionVectors : register(u0);
RWTexture2D<float> OcclusionMask : register(u1);
RWTexture2D<float4> CoarseOutput : register(u2);

#define MAX_SEARCH_RADIUS 16
#define MAX_BLOCK_RADIUS 2
#define CACHE_MAX_DIM 96
#define FLOW_GROUP_SIZE 8

// Pack 2x fp16 luma values per uint (~18.4 KB for 96x96) for higher SM occupancy while still caching 50/75/100% flow scales.
groupshared uint CurrentTile[(CACHE_MAX_DIM * CACHE_MAX_DIM + 1) / 2];
groupshared int2 WideSeeds[4];
groupshared int2 WideOffsets[FLOW_GROUP_SIZE * FLOW_GROUP_SIZE];
groupshared float WideCosts[FLOW_GROUP_SIZE * FLOW_GROUP_SIZE];
groupshared int2 GroupIntMv[FLOW_GROUP_SIZE][FLOW_GROUP_SIZE];

struct CoarseRef
{
    float4 row0; // r00, r10, r20, r01
    float4 row1; // r11, r21, r02, r12
    float r22;
};

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126f, 0.7152f, 0.0722f));
}

float PrevAt(int2 position, bool isCoarse)
{
    float value = 0.0f;
    if (isCoarse)
    {
        float2 uv = (float2(position) + 1.0f) / float2(FrameSize);
        value = LumaPair.SampleLevel(LinearClamp, saturate(uv), 0).x; // precomputed 1/4-res luma
    }
    else
    {
        position = clamp(position, int2(0, 0), int2(FrameSize) - 1);
        value = Luma(PrevFrame.Load(int3(position, 0)).rgb);
    }
    return value;
}

float CurrentAtFine(int2 position, bool cached, int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered)
{
    float value = 0.0f;
    bool hit = false;
    if (cached)
    {
        int2 local = position - tileMin;
        if (tileCovered || (local.x >= 0 && local.y >= 0 && (uint)local.x < tileWidth && (uint)local.y < tileHeight))
        {
            uint idx = (uint)local.y * tileWidth + (uint)local.x;
            uint packed = CurrentTile[idx >> 1];
            value = f16tof32((packed >> ((idx & 1u) * 16u)) & 0xFFFFu);
            hit = true;
        }
    }
    if (!hit)
    {
        position = clamp(position, int2(0, 0), int2(FrameSize) - 1);
        value = Luma(CurrFrame.Load(int3(position, 0)).rgb);
    }
    return value;
}

float CurrentAtCoarse(int2 position)
{
    float2 uv = (float2(position) + 1.0f) / float2(FrameSize);
    return LumaPair.SampleLevel(LinearClamp, saturate(uv), 0).y;
}

CoarseRef LoadCoarseRef(int2 center, int blockRadius, int patchStep, bool isCoarse)
{
    CoarseRef ref;
    int step = blockRadius * patchStep;
    ref.row0.x = PrevAt(center + int2(-step, -step), isCoarse);
    ref.row0.y = PrevAt(center + int2(0, -step), isCoarse);
    ref.row0.z = PrevAt(center + int2(step, -step), isCoarse);
    ref.row0.w = PrevAt(center + int2(-step, 0), isCoarse);
    ref.row1.x = PrevAt(center, isCoarse);
    ref.row1.y = PrevAt(center + int2(step, 0), isCoarse);
    ref.row1.z = PrevAt(center + int2(-step, step), isCoarse);
    ref.row1.w = PrevAt(center + int2(0, step), isCoarse);
    ref.r22 = PrevAt(center + int2(step, step), isCoarse);
    return ref;
}

float CoarseSad(CoarseRef ref, int2 center, int2 offset, int blockRadius, int patchStep, bool isCoarse, bool cached, int2 tileMin, uint tileWidth, uint tileHeight, bool tileCovered = false)
{
    int step = blockRadius * patchStep;
    int2 c = center + offset;
    float sad = 0.0f;
    if (isCoarse)
    {
        sad += abs(ref.row0.x - CurrentAtCoarse(c + int2(-step, -step)));
        sad += abs(ref.row0.y - CurrentAtCoarse(c + int2(0, -step)));
        sad += abs(ref.row0.z - CurrentAtCoarse(c + int2(step, -step)));
        sad += abs(ref.row0.w - CurrentAtCoarse(c + int2(-step, 0)));
        sad += abs(ref.row1.x - CurrentAtCoarse(c));
        sad += abs(ref.row1.y - CurrentAtCoarse(c + int2(step, 0)));
        sad += abs(ref.row1.z - CurrentAtCoarse(c + int2(-step, step)));
        sad += abs(ref.row1.w - CurrentAtCoarse(c + int2(0, step)));
        sad += abs(ref.r22 - CurrentAtCoarse(c + int2(step, step)));
    }
    else
    {
        sad += abs(ref.row0.x - CurrentAtFine(c + int2(-step, -step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row0.y - CurrentAtFine(c + int2(0, -step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row0.z - CurrentAtFine(c + int2(step, -step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row0.w - CurrentAtFine(c + int2(-step, 0), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.x - CurrentAtFine(c, cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.y - CurrentAtFine(c + int2(step, 0), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.z - CurrentAtFine(c + int2(-step, step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.row1.w - CurrentAtFine(c + int2(0, step), cached, tileMin, tileWidth, tileHeight, tileCovered));
        sad += abs(ref.r22 - CurrentAtFine(c + int2(step, step), cached, tileMin, tileWidth, tileHeight, tileCovered));
    }
    return sad;
}

void PushCandidate(
    int2 offset,
    float sad,
    inout int2 cand0,
    inout float sad0,
    inout int2 cand1,
    inout float sad1)
{
    int2 d0 = offset - cand0;
    bool distinct0 = (dot(d0, d0) >= 4);
    if (sad < sad0 || (sad == sad0 && dot(offset, offset) < dot(cand0, cand0)))
    {
        if (distinct0)
        {
            cand1 = cand0;
            sad1 = sad0;
        }
        cand0 = offset;
        sad0 = sad;
    }
    else if (distinct0)
    {
        if (sad < sad1 || (sad == sad1 && dot(offset, offset) < dot(cand1, cand1)))
        {
            cand1 = offset;
            sad1 = sad;
        }
    }
}

float WideSad(int2 base, int2 offset, int2 dim, float prevTaps[9], float bestSad)
{
    float sad = 0.0f;
    int validTaps = 0;
    [unroll] for (int y = -1; y <= 1; ++y)
    {
        [unroll] for (int x = -1; x <= 1; ++x)
        {
            int2 p = base + int2(x, y) * 2;
            int2 q = p + offset;
            if (any(p < 0) || any(q < 0) || any(p >= dim) || any(q >= dim)) continue;
            sad += abs(prevTaps[(y + 1) * 3 + x + 1] - LumaPair.Load(int3(q, 0)).y);
            validTaps += 1;
        }
        // Edge normalization only raises the partial SAD.
        if (y < 1 && sad > bestSad) return 1e30f;
    }
    return validTaps >= 4 ? sad * (9.0f / float(validTaps)) : 1e30f;
}

void Estimate(uint3 tid, uint3 groupId, uint3 groupThreadId, uint mode, bool allowLayerSeed, bool fullLow)
{
    int radius = clamp(SearchRadius, 1, MAX_SEARCH_RADIUS);
    int blockRadius = clamp((int)BlockRadius, 1, MAX_BLOCK_RADIUS);
    uint blockWidth = (uint)(blockRadius * 2 + 1);
    uint lane = groupThreadId.y * FLOW_GROUP_SIZE + groupThreadId.x;
    bool valid = tid.x < FlowSize.x && tid.y < FlowSize.y;

    bool isCoarse = (mode == 0u);
    bool usePyramidSeed = ((mode & 3u) == 1u);
    bool useHistory = ((mode & 4u) != 0u);
    bool useLowSeed = ((mode & 8u) != 0u);
    int stride = isCoarse ? max(1, (int)CoarseStride) : 1;
    int patchStep = isCoarse ? max(1, stride >> 1) : 1;
    int searchRad = usePyramidSeed ? min(radius, 8) : radius;

    uint2 firstFlow = groupId.xy * FLOW_GROUP_SIZE;
    uint2 lastFlow = min(firstFlow + FLOW_GROUP_SIZE - 1, FlowSize - 1);
    int2 firstCenter = int2((float2(firstFlow) + 0.5f) * float2(FrameSize) / float2(FlowSize));
    int2 lastCenter = int2((float2(lastFlow) + 0.5f) * float2(FrameSize) / float2(FlowSize));
    int margin = searchRad + blockRadius + 1;
    int2 tileMin = firstCenter - margin;
    int2 tileMax = lastCenter + margin;
    uint tileWidth = (uint)(tileMax.x - tileMin.x + 1);
    uint tileHeight = (uint)(tileMax.y - tileMin.y + 1);
    bool cached = (!isCoarse) && tileWidth <= CACHE_MAX_DIM && tileHeight <= CACHE_MAX_DIM;

    if (cached)
    {
        uint tileCount = tileWidth * tileHeight;
        uint packedCount = (tileCount + 1u) >> 1;
        for (uint p = lane; p < packedCount; p += FLOW_GROUP_SIZE * FLOW_GROUP_SIZE)
        {
            uint i0 = p << 1;
            int2 pos0 = clamp(tileMin + int2(i0 % tileWidth, i0 / tileWidth), int2(0, 0), int2(FrameSize) - 1);
            float l0 = Luma(CurrFrame.Load(int3(pos0, 0)).rgb);
            float l1 = l0;
            uint i1 = i0 + 1u;
            if (i1 < tileCount)
            {
                int2 pos1 = clamp(tileMin + int2(i1 % tileWidth, i1 / tileWidth), int2(0, 0), int2(FrameSize) - 1);
                l1 = Luma(CurrFrame.Load(int3(pos1, 0)).rgb);
            }
            CurrentTile[p] = f32tof16(l0) | (f32tof16(l1) << 16);
        }
    }

    if (isCoarse)
    {
        // A four-by-four lane tile searches one wide seed. Split the exhaustive grid
        // across its lanes and preserve row-major ties when reducing their winners.
        uint2 local = groupThreadId.xy & 3u;
        uint2 seedThread = groupThreadId.xy - local;
        uint2 seedCell = firstFlow + seedThread;
        uint seedLane = seedThread.y * FLOW_GROUP_SIZE + seedThread.x;
        uint laneInSeed = local.y * 4u + local.x;
        int2 wideBase = int2(min(float2(seedCell) + 2.0f, float2(FlowSize) - 0.5f)
            * float2(FrameSize) / float2(FlowSize)) >> 2;
        uint2 lumaSize;
        LumaPair.GetDimensions(lumaSize.x, lumaSize.y);
        float prevTaps[9];
        [unroll] for (int y = -1; y <= 1; ++y)
            [unroll] for (int x = -1; x <= 1; ++x)
            {
                int2 tap = clamp(wideBase + int2(x, y) * 2, int2(0, 0), int2(lumaSize) - 1);
                prevTaps[(y + 1) * 3 + x + 1] = LumaPair.Load(int3(tap, 0)).x;
            }
        int2 wideBest = int2(0, 0);
        float wideBestSad = 1e30f;
        if (all(seedCell < FlowSize))
        {
            const uint squareCount = 35u * 35u;
            // Sparse axial extensions reach fast layers without growing the dense search.
            // PassMode bit 8 (Fast plane, coarse dispatch only): keep the extensions at the 25% flow scale.
            uint candidateCount = squareCount + (radius >= 5 && (FrameSize.x <= 18u * FlowSize.x
                || ((PassMode & 256u) != 0u && FrameSize.x / 32u <= FlowSize.x)) ? 144u : 0u);
            [loop] for (uint candidate = laneInSeed; candidate < candidateCount; candidate += 16u)
            {
                int2 offset;
                if (candidate < squareCount)
                    offset = int2(candidate % 35u, candidate / 35u) - 17;
                else
                {
                    uint extra = candidate - squareCount;
                    int2 axial = int2(18 + int(extra % 9u), int((extra / 9u) % 4u) - 1);
                    axial.x *= extra < 72u ? -1 : 1;
                    offset = (extra / 36u) % 2u == 0u ? axial : axial.yx;
                }
                float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
                if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideBest, wideBest)))
                {
                    wideBestSad = sad;
                    wideBest = offset;
                }
            }
        }
        WideOffsets[lane] = wideBest;
        WideCosts[lane] = wideBestSad;
        GroupMemoryBarrierWithGroupSync();

        if (laneInSeed == 0 && valid)
        {
            [loop] for (uint i = 1; i < 16; ++i)
            {
                uint other = seedLane + (i / 4u) * FLOW_GROUP_SIZE + (i % 4u);
                int2 offset = WideOffsets[other];
                float sad = WideCosts[other];
                int distance = dot(offset, offset);
                int bestDistance = dot(wideBest, wideBest);
                bool earlier = offset.y < wideBest.y || (offset.y == wideBest.y && offset.x < wideBest.x);
                if (sad < wideBestSad || (sad == wideBestSad
                    && (distance < bestDistance || (distance == bestDistance && earlier))))
                {
                    wideBestSad = sad;
                    wideBest = offset;
                }
            }
            int2 wideRefined = wideBest;
            if (any(abs(wideBest) == 17))
            {
                for (int ry = -1; ry <= 1; ++ry)
                    for (int rx = -1; rx <= 1; ++rx)
                    {
                        int2 offset = wideBest + int2(rx, ry);
                        if (all(abs(offset) <= 17))
                            continue;
                        float sad = WideSad(wideBase, offset, int2(lumaSize), prevTaps, wideBestSad);
                        if (sad < wideBestSad || (sad == wideBestSad && dot(offset, offset) < dot(wideRefined, wideRefined)))
                        {
                            wideBestSad = sad;
                            wideRefined = offset;
                        }
                    }
            }
            WideSeeds[(seedThread.y >> 2) * 2 + (seedThread.x >> 2)] = wideRefined * 4;
        }
    }
    GroupMemoryBarrierWithGroupSync();

    if (isCoarse)
    {
        if (!valid)
            return;

        int2 wideRefined = WideSeeds[(groupThreadId.y >> 2) * 2 + (groupThreadId.x >> 2)];
        if (radius < 5)
        {
            CoarseOutput[tid.xy] = float4(wideRefined, wideRefined);
            return;
        }
        int2 center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
        // A shared wide seed spans four coarse cells per axis and can miss a narrow moving layer.
        if (allowLayerSeed)
        {
            uint2 lumaSize;
            LumaPair.GetDimensions(lumaSize.x, lumaSize.y);
            int2 base = center >> 2;
            float taps[9];
            [unroll] for (int y = -1; y <= 1; ++y)
                [unroll] for (int x = -1; x <= 1; ++x)
                    taps[(y + 1) * 3 + x + 1] =
                        LumaPair.Load(int3(clamp(base + int2(x, y) * 2, int2(0, 0), int2(lumaSize) - 1), 0)).x;
            const float maxLayerSad = 0.002f;
            float bestSad = min(maxLayerSad, WideSad(base, int2(0, 0), int2(lumaSize), taps, maxLayerSad));
            bestSad = min(bestSad, WideSad(base, wideRefined >> 2, int2(lumaSize), taps, bestSad));
            int2 layer = int2(0, 0);
            [loop] for (int distance = 6; distance <= 26 && bestSad > 0.0f; ++distance)
            {
                [unroll] for (int axis = 0; axis < 4; ++axis)
                {
                    int2 offset = axis < 2 ? int2(distance, 0) : int2(0, distance);
                    offset *= (axis & 1) == 0 ? 1 : -1;
                    int2 target = base + offset;
                    if (any(target < 0) || any(target >= int2(lumaSize))
                        || abs(taps[4] - LumaPair.Load(int3(target, 0)).y) >= bestSad)
                        continue;
                    float sad = WideSad(base, offset, int2(lumaSize), taps, bestSad);
                    if (sad < bestSad)
                    {
                        bestSad = sad;
                        layer = offset;
                    }
                }
            }
            if (any(layer != 0))
            {
                CoarseOutput[tid.xy] = float4(layer * 4, wideRefined);
                return;
            }
        }
        CoarseRef ref = LoadCoarseRef(center, blockRadius, patchStep, true);
        float bestCoarseSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, true, false, tileMin, tileWidth, tileHeight);
        int2 bestOffset = int2(0, 0);
        for (int cy = -3; cy <= 3; ++cy)
            for (int cx = -3; cx <= 3; ++cx)
            {
                int2 offset = int2(cx, cy) * 7;
                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, tileWidth, tileHeight);
                if (sad < bestCoarseSad) { bestCoarseSad = sad; bestOffset = offset; }
            }
        int2 coarseBest = bestOffset;
        float bestSubSad = bestCoarseSad;
        for (int dy = -1; dy <= 1; ++dy)
            for (int dx = -1; dx <= 1; ++dx)
            {
                int2 offset = bestOffset + int2(dx, dy) * 2;
                float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, true, false, tileMin, tileWidth, tileHeight);
                if (sad < bestSubSad) { bestSubSad = sad; coarseBest = offset; }
            }
        CoarseOutput[tid.xy] = float4(coarseBest, wideRefined);
    }
    else
    {
        int2 center = int2(0, 0);
        int2 fineOffset = int2(0, 0);
        float bestFineSad = 1e30f;
        CoarseRef ref;
        ref.row0 = float4(0.0f, 0.0f, 0.0f, 0.0f);
        ref.row1 = float4(0.0f, 0.0f, 0.0f, 0.0f);
        ref.r22 = 0.0f;

        if (valid)
        {
            center = int2((float2(tid.xy) + 0.5f) * float2(FrameSize) / float2(FlowSize));
            ref = LoadCoarseRef(center, blockRadius, patchStep, false);

            float zeroSad = CoarseSad(ref, center, int2(0, 0), blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
            int2 cand0 = int2(0, 0);
            float sad0 = zeroSad;
            int2 cand1 = int2(0, 0);
            float sad1 = 1e30f;

            // The local search and its patch taps fit inside the group's padded tile.
            [loop] for (int y = -searchRad; y <= searchRad; y += 2)
            {
                [loop] for (int x = -searchRad; x <= searchRad; x += 2)
                {
                    int2 offset = int2(x, y);
                    float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight, true);
                    PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                }
            }

            if (usePyramidSeed)
            {
                uint2 coarseDim;
                CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
                // Dense-flow guides use the top-left of the shared coarse texture.
                coarseDim = min(coarseDim, max(4u, FlowSize / 2u));
                int2 coarseCoord = int2(min(tid.xy >> 1, coarseDim - 1u));
                float4 coarseMv = CoarseMotion.Load(int3(coarseCoord, 0));
                int2 coarseSeed = int2(round(coarseMv.xy));
                int2 wideSeed = int2(round(coarseMv.zw));
                int farGate = max(0, searchRad - 2);

                if (any(abs(coarseSeed) > farGate))
                {
                    for (int sy = -1; sy <= 1; ++sy)
                    {
                        for (int sx = -1; sx <= 1; ++sx)
                        {
                            int2 offset = coarseSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }

                if (any(abs(wideSeed) > farGate))
                {
                    bool sameAsCoarse = all(wideSeed == coarseSeed) && any(abs(coarseSeed) > farGate);
                    for (int sy = -2; sy <= 2; ++sy)
                    {
                        for (int sx = -2; sx <= 2; ++sx)
                        {
                            if (sameAsCoarse && abs(sx) <= 1 && abs(sy) <= 1)
                                continue;
                            int2 offset = wideSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }

                // Probe 4 cardinal neighbor CoarseMotion cells to recover from isolated superblock outliers.
                int2 nBestSeed = int2(0, 0);
                float nBestSad = 1e30f;
                float sadBeforeNeighbor = sad0;
                const int2 nDirs[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                [unroll] for (int ni = 0; ni < 4; ++ni)
                {
                    int2 nCoord = clamp(coarseCoord + nDirs[ni], int2(0, 0), int2(coarseDim) - 1);
                    float4 nMv = CoarseMotion.Load(int3(nCoord, 0));
                    int2 nCoarse = int2(round(nMv.xy));
                    int2 nWide = int2(round(nMv.zw));
                    if (any(nCoarse != coarseSeed) && any(nCoarse != wideSeed) && any(abs(nCoarse) > farGate))
                    {
                        float sad = CoarseSad(ref, center, nCoarse, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
                        PushCandidate(nCoarse, sad, cand0, sad0, cand1, sad1);
                        if (sad < nBestSad)
                        {
                            nBestSad = sad;
                            nBestSeed = nCoarse;
                        }
                    }
                    if (any(nWide != wideSeed) && any(nWide != coarseSeed) && any(nWide != nCoarse) && any(abs(nWide) > farGate))
                    {
                        float sad = CoarseSad(ref, center, nWide, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
                        PushCandidate(nWide, sad, cand0, sad0, cand1, sad1);
                        if (sad < nBestSad)
                        {
                            nBestSad = sad;
                            nBestSeed = nWide;
                        }
                    }
                }
                if (nBestSad < sadBeforeNeighbor)
                {
                    for (int sy = -1; sy <= 1; ++sy)
                    {
                        for (int sx = -1; sx <= 1; ++sx)
                        {
                            int2 offset = nBestSeed + int2(sx, sy) * 2;
                            float sad = CoarseSad(ref, center, offset, blockRadius, patchStep, false, cached, tileMin, tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }
            }

            if (useLowSeed && sad0 > 0.005f)
            {
                uint2 coarseDim;
                CoarseMotion.GetDimensions(coarseDim.x, coarseDim.y);
                int2 seed = int2(CoarseMotion.Load(int3(min(tid.xy >> 1, coarseDim - 1u), 0)).zw);
                [loop] for (int y = -2; y <= 2; y += 2)
                {
                    [loop] for (int x = -2; x <= 2; x += 2)
                    {
                        int2 offset = seed + int2(x, y);
                        if (any(abs(offset) > searchRad))
                        {
                            float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                            PushCandidate(offset, sad, cand0, sad0, cand1, sad1);
                        }
                    }
                }
            }

            // Refine cand0 (and competitive cand1 in Balanced) with 5x5-span CoarseSad reusing register-cached Prev.
            fineOffset = cand0;
            for (int dy = -1; dy <= 1; ++dy)
            {
                for (int dx = -1; dx <= 1; ++dx)
                {
                    int2 offset = cand0 + int2(dx, dy);
                    float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                    if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, fineOffset)))
                    {
                        bestFineSad = sad;
                        fineOffset = offset;
                    }
                }
            }
            if (radius > 5 && sad1 < sad0 * 1.15f + 0.05f)
            {
                for (int dy = -1; dy <= 1; ++dy)
                {
                    for (int dx = -1; dx <= 1; ++dx)
                    {
                        int2 offset = cand1 + int2(dx, dy);
                        if (all(abs(offset - cand0) <= 1))
                            continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
                }
            }
            // Step-two candidates can both follow the aperture ambiguity past an odd-pixel match.
            int2 anchors[3] = { int2(0, 0), int2(0, 0), int2(0, 0) };
            if (usePyramidSeed)
            {
                uint2 cd;
                CoarseMotion.GetDimensions(cd.x, cd.y);
                cd = min(cd, max(4u, FlowSize / 2u));
                float4 seeds = CoarseMotion.Load(int3(min(tid.xy >> 1, cd - 1u), 0));
                anchors[0] = int2(round(seeds.xy));
                anchors[1] = int2(round(seeds.zw));
            }
            [loop] for (int ai = 0; ai < 3; ++ai)
            {
                if ((ai == 1 && all(anchors[1] == anchors[0])) || (ai == 2 && (all(anchors[0] == 0) || all(anchors[1] == 0)))) continue;
                [unroll] for (int ay = -1; ay <= 1; ++ay)
                    [unroll] for (int ax = -1; ax <= 1; ++ax)
                    {
                        int2 offset = anchors[ai] + int2(ax, ay);
                        if (all(abs(offset - cand0) <= 1) || (radius > 5 && sad1 < sad0 * 1.15f + 0.05f && all(abs(offset - cand1) <= 1))) continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset,offset) < dot(fineOffset,fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
            }

            // The even-grid shortlist can miss odd-pixel translations on ambiguous texture.
            // Uncached (25% flow: a group spans more than the shared tile) every tap is a full-resolution
            // fetch, so only the ring the step-two grid can skip around cand0 is scanned there.
            if (fullLow && bestFineSad > 0.005f)
            {
                int2 scanMin = cached ? -searchRad : max(cand0 - 2, -searchRad);
                int2 scanMax = cached ? searchRad : min(cand0 + 2, searchRad);
                [loop] for (int y = scanMin.y; y <= scanMax.y && bestFineSad > 0.005f; ++y)
                {
                    [loop] for (int x = scanMin.x; x <= scanMax.x; ++x)
                    {
                        int2 offset = int2(x, y);
                        if ((((x + searchRad) | (y + searchRad)) & 1) == 0 || all(abs(offset - cand0) <= 1))
                            continue;
                        float sad = CoarseSad(ref, center, offset, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight, true);
                        if (sad < bestFineSad || (sad == bestFineSad && dot(offset, offset) < dot(fineOffset, fineOffset)))
                        {
                            bestFineSad = sad;
                            fineOffset = offset;
                        }
                    }
                }
            }

            if (useHistory && bestFineSad > 0.005f)
            {
                const int2 offsets[5] = { int2(0, 0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
                int2 seed = fineOffset;
                float seedSad = bestFineSad * 0.90f;
                [loop] for (int i = 0; i < 5; ++i)
                {
                    int2 p = int2(tid.xy) + offsets[i];
                    // Previous-pair occlusion rejects unreliable vectors, including across cuts.
                    if (any(p < 0) || any(p >= int2(FlowSize)) || PreviousOcclusion.Load(int3(p, 0)) < 0.5f)
                        continue;
                    int2 candidate = int2(round(PreviousMotion.Load(int3(p, 0))));
                    if (all(candidate == fineOffset) || all(candidate == seed))
                        continue;
                    float sad = CoarseSad(ref, center, candidate, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                    if (sad < seedSad)
                    {
                        seed = candidate;
                        seedSad = sad;
                        if (seedSad <= 0.005f)
                            break;
                    }
                }
                if (any(seed != fineOffset))
                {
                    fineOffset = seed;
                    bestFineSad = seedSad;
                    // Near-exact history already has an integer match.
                    [loop] for (int y = -1; y <= 1 && seedSad > 0.005f; ++y)
                    {
                        [loop] for (int x = -1; x <= 1; ++x)
                        {
                            int2 candidate = seed + int2(x, y);
                            if (x == 0 && y == 0)
                                continue;
                            float sad = CoarseSad(ref, center, candidate, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                            if (sad < bestFineSad)
                            {
                                fineOffset = candidate;
                                bestFineSad = sad;
                            }
                        }
                    }
                }
            }

            // Plane model (global_motion.hlsl, fitted without history): on periodic texture (stud floors)
            // every stud-period alias matches about as well as the true vector, even at moderate speeds; the
            // one perspective map of the whole ground plane picks the true one. Same acceptance as below.
            float4 planeState = (mode & 32u) != 0u ? GlobalModel.Load(int3(4, 0, 0)) : float4(0.0f, 0.0f, 0.0f, 0.0f);
            [branch] if (planeState.x > 0.5f)
            {
                float4 ha = GlobalModel.Load(int3(2, 0, 0));
                float4 hb = GlobalModel.Load(int3(3, 0, 0));
                float k = 0.5f * float(FrameSize.x);
                float2 c = 0.5f * float2(FrameSize);
                float2 p = float2(center) + 0.5f;
                float2 n = (p - c) / k;
                float3 w = float3((1.0f + ha.x) * n.x + ha.y * n.y + ha.z, ha.w * n.x + (1.0f + hb.x) * n.y + hb.y,
                                  hb.z * n.x + hb.w * n.y + 1.0f);
                int2 planeSeed = int2(round(w.xy / max(w.z, 0.1f) * k + c - p));
                if (w.z > 0.1f && any(planeSeed != fineOffset) && all(abs(planeSeed) <= 512))
                {
                    // One 3x3 step around the seed: the model is accurate to about a pixel, well inside half
                    // the shortest resolvable stud period, so the step stays on the true alias.
                    int2 planeOffset = planeSeed;
                    float planeSad = CoarseSad(ref, center, planeSeed, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                    {
                        int2 base = planeOffset;
                        [unroll] for (int py = -1; py <= 1; ++py)
                        {
                            [unroll] for (int px = -1; px <= 1; ++px)
                            {
                                if (px == 0 && py == 0)
                                    continue;
                                float sad = CoarseSad(ref, center, base + int2(px, py), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                                if (sad < planeSad) { planeSad = sad; planeOffset = base + int2(px, py); }
                            }
                        }
                    }
                    // The model is verified over the whole frame; a stud-period alias (standing still included)
                    // can match this one block slightly better (perspective), while a differently moving or
                    // static object (avatar, HUD) matches its own vector far better.
                    // It picks between aliases (a stud period or more apart), not the last pixel: within 2 px the
                    // local match is the more exact one.
                    int2 apart = planeOffset - fineOffset;
                    // Not on what the model does not move: a block that standing still matches twice as well
                    // (static UI), or whose own vector matches clearly better in absolute terms (avatar).
                    if (dot(apart, apart) > 4 && planeSad <= min(bestFineSad * 2.0f + 0.1f, bestFineSad + 0.25f)
                        && zeroSad * 2.0f > planeSad)
                    {
                        fineOffset = planeOffset;
                        bestFineSad = planeSad;
                    }
                }
            }

            // Camera-turn model: a flick past the local search leaves only near-zero aliases on periodic
            // texture. The model vector wins when it matches about as well (the aliases match too). Not over an
            // active plane model: that one is fitted to this pair over the whole frame, while s * v_prev
            // scales the last field's sub-pixel errors by s (4.5x on a flick's peak frame).
            float4 model = (mode & 32u) != 0u ? GlobalModel.Load(int3(0, 0, 0)) : 0.0f;
            float2 seed = 0.0f;
            if (model.w == 1.0f && (mode & 16u) != 0u)
                seed = model.x * PreviousMotion.Load(int3(tid.xy, 0)) + model.yz;
            else if (model.w == 2.0f)
            {
                float2 halfSize = 0.5f * float2(FrameSize);
                float2 p = (float2(center) + 0.5f) / halfSize - 1.0f;
                float2 q = float2(p.x + model.y, p.y * sqrt(1.0f + model.y * model.y))
                    / (1.0f - model.y * p.x);
                float s, c;
                sincos(model.x, s, c);
                float aspect = float(FrameSize.x) / float(FrameSize.y);
                q = float2(c * q.x + s * q.y / aspect, -s * q.x * aspect + c * q.y) + float2(0.0f, model.z);
                seed = (q - p) * halfSize;
            }
            int2 globalSeed = int2(round(seed));
            if (dot(globalSeed, globalSeed) > 576 && planeState.x < 0.5f)
            {
                int2 globalOffset = globalSeed;
                float globalSad = 1e30f;
                [loop] for (int gy = -4; gy <= 4; gy += 2)
                {
                    [loop] for (int gx = -4; gx <= 4; gx += 2)
                    {
                        float sad = CoarseSad(ref, center, globalSeed + int2(gx, gy), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                        if (sad < globalSad) { globalSad = sad; globalOffset = globalSeed + int2(gx, gy); }
                    }
                }
                int2 globalStep = globalOffset;
                [unroll] for (int ry = -1; ry <= 1; ++ry)
                {
                    [unroll] for (int rx = -1; rx <= 1; ++rx)
                    {
                        if (rx == 0 && ry == 0)
                            continue;
                        float sad = CoarseSad(ref, center, globalStep + int2(rx, ry), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
                        if (sad < globalSad) { globalSad = sad; globalOffset = globalStep + int2(rx, ry); }
                    }
                }
                // A cell that also matches standing still (HUD, text) is static, not an alias.
                if (globalSad <= bestFineSad * 1.1f + 0.01f && zeroSad > globalSad * 1.1f + 0.01f)
                {
                    fineOffset = globalOffset;
                    bestFineSad = globalSad;
                }
            }
        }

        GroupIntMv[groupThreadId.y][groupThreadId.x] = fineOffset;
        GroupMemoryBarrierWithGroupSync();

        if (!valid)
            return;

        // In-group 4-neighbor spatial MV consensus before subpixel fit to suppress isolated outliers.
        const int2 gDirs[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
        int2 gMvs[4];
        bool gValid[4];
        [unroll] for (int gi = 0; gi < 4; ++gi)
        {
            int2 gp = int2(groupThreadId.xy) + gDirs[gi];
            int2 tp = int2(tid.xy) + gDirs[gi];
            gValid[gi] = (gp.x >= 0 && gp.y >= 0 && gp.x < FLOW_GROUP_SIZE && gp.y < FLOW_GROUP_SIZE
                && tp.x >= 0 && tp.y >= 0 && tp.x < (int)FlowSize.x && tp.y < (int)FlowSize.y);
            gMvs[gi] = gValid[gi] ? GroupIntMv[gp.y][gp.x] : fineOffset;
        }

        int2 consensusMv = fineOffset;
        float consensusSad = bestFineSad;
        [loop] for (int ci = 0; ci < 4; ++ci)
        {
            if (!gValid[ci])
                continue;
            int2 candMv = gMvs[ci];
            if (all(candMv == fineOffset))
                continue;

            bool seen = false;
            [unroll] for (int pj = 0; pj < 4; ++pj)
            {
                if (pj < ci && gValid[pj] && all(gMvs[pj] == candMv))
                    seen = true;
            }
            if (seen)
                continue;

            int agreeCount = 0;
            [unroll] for (int aj = 0; aj < 4; ++aj)
            {
                if (gValid[aj])
                {
                    int2 diffMv = abs(gMvs[aj] - candMv);
                    if (diffMv.x <= 1 && diffMv.y <= 1)
                        agreeCount += 1;
                }
            }

            float nSad = CoarseSad(ref, center, candMv, blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
            bool better = (nSad < consensusSad);
            bool tieBreakConsensus = (bestFineSad > 0.005f && agreeCount >= 2 && nSad <= bestFineSad * 1.03f + 0.02f && nSad <= consensusSad);
            if (better || tieBreakConsensus)
            {
                consensusSad = nSad;
                consensusMv = candMv;
            }
        }
        fineOffset = consensusMv;
        bestFineSad = consensusSad;

        float centerSubSad = bestFineSad;
        float leftSad = CoarseSad(ref, center, fineOffset + int2(-1, 0), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
        float rightSad = CoarseSad(ref, center, fineOffset + int2(1, 0), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
        float upSad = CoarseSad(ref, center, fineOffset + int2(0, -1), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
        float downSad = CoarseSad(ref, center, fineOffset + int2(0, 1), blockRadius, 1, false, cached, tileMin, tileWidth, tileHeight);
        float denomX = leftSad - 2.0f * centerSubSad + rightSad;
        float denomY = upSad - 2.0f * centerSubSad + downSad;
        float subX = (denomX > 1e-5f) ? clamp(0.5f * (leftSad - rightSad) / denomX, -0.5f, 0.5f) : 0.0f;
        float subY = (denomY > 1e-5f) ? clamp(0.5f * (upSad - downSad) / denomY, -0.5f, 0.5f) : 0.0f;
        float2 subOffset = (centerSubSad < 0.025f) ? float2(0.0f, 0.0f) : float2(subX, subY);
        float2 finalMv = float2(fineOffset) + subOffset;

        float normSad = centerSubSad / 9.0f;
        float sadConf = 1.0f - smoothstep(0.10f, 0.35f, normSad);
        MotionVectors[tid.xy] = finalMv;
        OcclusionMask[tid.xy] = sadConf;
    }
}


[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void main(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, PassMode, false, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void full_low(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, PassMode, false, true);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void coarse(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, 0u, false, false);
}

[numthreads(FLOW_GROUP_SIZE, FLOW_GROUP_SIZE, 1)]
void coarse_layer(uint3 tid : SV_DispatchThreadID, uint3 groupId : SV_GroupID, uint3 groupThreadId : SV_GroupThreadID)
{
    Estimate(tid, groupId, groupThreadId, 0u, true, false);
}
