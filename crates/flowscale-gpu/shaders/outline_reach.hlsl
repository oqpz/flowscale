// Four 16-pixel tiles cover every 48-pixel ray starting in the first (or last) tile.
Texture2D<uint2> Edges : register(t0);
RWTexture2D<uint4> Rays : register(u0);
[numthreads(32, 4, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    uint2 size;
    Edges.GetDimensions(size.x, size.y);
    if (any(tid.xy >= size)) return;
    int2 p = int2(tid.xy);
    uint2 xy = Edges.Load(int3(p,0));
    uint4 rays = uint4(xy.x & 255, (xy.x >> 8) << 24, xy.y & 255, (xy.y >> 8) << 24);
    [unroll] for (int i = 1; i <= 3; ++i)
    {
        uint px = Edges.Load(int3(p + int2(i*32,0),0)).x;
        uint nx = Edges.Load(int3(p - int2(i*32,0),0)).x;
        uint py = Edges.Load(int3(p + int2(0,i),0)).y;
        uint ny = Edges.Load(int3(p - int2(0,i),0)).y;
        rays.xz |= (uint2(px, py) & 255) << (8*i);
        rays.yw |= (uint2(nx, ny) >> 8) << (8*(3-i));
    }
    Rays[p] = rays;
}
