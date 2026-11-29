// One group per 16x16 source tile; each bit marks a possible directed arrival.
cbuffer InterpParams : register(b0)
{
    uint2 FrameSize;
};

Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
RWTexture2D<uint> TileFlags : register(u0);

groupshared float2 Luma[400]; // 16x16 plus a two-pixel halo
groupshared uint Flags;

[numthreads(16, 16, 1)]
void main(uint3 tile : SV_GroupID, uint3 local : SV_GroupThreadID, uint lane : SV_GroupIndex)
{
    const float3 weights = float3(0.2126f, 0.7152f, 0.0722f);
    const int2 origin = int2(tile.xy * 16u);
    const int2 lastPixel = int2(FrameSize) - int2(1, 1);
    if (lane == 0u)
    {
        // Keep both axis bits on each border: a clamped walk can take a partial step.
        uint2 lastTile = (FrameSize - 1u) / 16u;
        Flags = (tile.x == 0u || tile.x == lastTile.x ? 3u : 0u)
              | (tile.y == 0u || tile.y == lastTile.y ? 12u : 0u);
    }
    for (uint i = lane; i < 400u; i += 256u)
    {
        int2 pixel = clamp(origin + int2(int(i % 20u), int(i / 20u)) - int2(2, 2),
                           int2(0, 0), lastPixel);
        Luma[i] = float2(dot(PrevFrame.Load(int3(pixel, 0)).rgb, weights),
                         dot(CurrFrame.Load(int3(pixel, 0)).rgb, weights));
    }
    GroupMemoryBarrierWithGroupSync();

    if (all(tile.xy * 16u + local.xy < FrameSize))
    {
        int centre = int((local.y + 2u) * 20u + local.x + 2u);
        float2 arrival = Luma[centre];
        // Bound Load vs. LinearClamp at an axial walk tap for the eligible UNORM8 inputs.
        const float uncertainty = 2.0f * 0.03f;
        if (abs(arrival.x - arrival.y) <= 0.02f + uncertainty)
        {
            // Bits, in walk order: +X, -X, +Y, -Y. Offsets go back to the departure.
            const int offsets[4] = { -2, 2, -40, 40 };
            uint bits = 0u;
            [unroll] for (int d = 0; d < 4; ++d)
            {
                float2 gradient = arrival - Luma[centre + offsets[d]];
                if (all(gradient >= 0.08f - uncertainty) || all(gradient <= -0.08f + uncertainty))
                    bits |= 1u << uint(d);
            }
            if (bits != 0u)
                InterlockedOr(Flags, bits);
        }
    }
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0u)
        TileFlags[tile.xy] = Flags;
}
