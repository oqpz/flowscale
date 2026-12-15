// For each row/column of a tile, pack possible arrivals by direction and pixel parity.
cbuffer InterpParams : register(b0) { uint2 FrameSize; };
Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
RWTexture2D<uint2> Edges : register(u0);
groupshared float2 Luma[400];
groupshared uint Rows[32], Cols[32];

uint Arrival(float2 to, float2 from)
{
    float2 d = to - from;
    return d.x * d.y > 0.0f && min(abs(d.x), abs(d.y)) > 0.08f;
}

[numthreads(16, 16, 1)]
void main(uint3 tile : SV_GroupID, uint3 local : SV_GroupThreadID, uint lane : SV_GroupIndex)
{
    if (lane < 32) { Rows[lane] = 0; Cols[lane] = 0; }
    const float3 weights = float3(0.2126f, 0.7152f, 0.0722f);
    // Padded coordinates include the partial clamped steps at -1 and FrameSize.
    for (uint i = lane; i < 400; i += 256)
    {
        int2 p = clamp(int2(tile.xy * 16 + uint2(i % 20, i / 20)) - 3, 0, int2(FrameSize) - 1);
        Luma[i] = float2(dot(PrevFrame.Load(int3(p,0)).rgb, weights), dot(CurrFrame.Load(int3(p,0)).rgb, weights));
    }
    GroupMemoryBarrierWithGroupSync();
    uint at = (local.y + 2) * 20 + local.x + 2;
    float2 to = Luma[at];
    if (abs(to.x - to.y) < 0.02f)
    {
        uint x = Arrival(to, Luma[at-2]) | (Arrival(to, Luma[at+2]) << 8);
        uint y = Arrival(to, Luma[at-40]) | (Arrival(to, Luma[at+40]) << 8);
        if (x) InterlockedOr(Rows[local.y * 2 + (local.x & 1)], x << (local.x / 2));
        if (y) InterlockedOr(Cols[local.x * 2 + (local.y & 1)], y << (local.y / 2));
    }
    GroupMemoryBarrierWithGroupSync();
    if (lane < 32)
        Edges[uint2(tile.x * 32 + lane, tile.y)] = uint2(Rows[lane], Cols[lane]);
}
