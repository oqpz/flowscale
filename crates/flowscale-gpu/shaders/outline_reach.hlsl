Texture2D<uint> TileFlags : register(t0);
RWTexture2D<uint> OutlineMask : register(u0);

[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    uint2 size;
    TileFlags.GetDimensions(size.x, size.y);
    if (any(tid.xy >= size))
        return;

    const int2 dirs[4] = { int2(1, 0), int2(-1, 0), int2(0, 1), int2(0, -1) };
    uint flags = TileFlags.Load(int3(int2(tid.xy), 0));
    // A 48-pixel walk crosses at most three tile boundaries in its direction.
    [unroll] for (int d = 0; d < 4; ++d)
    {
        uint bit = 1u << uint(d);
        [unroll] for (int i = 1; i <= 3; ++i)
        {
            int2 at = int2(tid.xy) + i * dirs[d];
            if (all(at >= 0) && all(at < int2(size)))
                flags |= TileFlags.Load(int3(at, 0)) & bit;
        }
    }
    OutlineMask[tid.xy] = flags == 15u ? 1u : 0u;
}
