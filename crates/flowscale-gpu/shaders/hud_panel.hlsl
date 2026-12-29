// Finds see-through HUD panels (a radar). The world moves behind a picture of its own there, so no single motion
// fits, and frame_interp holds the inside in place. The outline gives a panel away: pixels that stay put although
// the motion around them would have changed them. One pair cannot tell those from a wall that happens to match,
// several can.
cbuffer MotionParams : register(b0)
{
    uint2 FrameSize;
    uint2 FlowSize;
};
Texture2D<float4> PrevFrame : register(t0);
Texture2D<float4> CurrFrame : register(t1);
Texture2D<float2> MotionVectors : register(t2);
Texture2D<float> Outline : register(t3);
RWTexture2D<uint> Outlasted : register(u0); // every second pixel: how much motion it outlasted, at most 8
RWTexture2D<unorm float> Cells : register(u1); // Rows rows; hud_outline: 1 at known HUD pixels, main: 1 inside a panel

static const uint Rows = 135u;
groupshared int SumX, SumY;
groupshared uint Moving;
groupshared int Changed; // taps that changed in place, less those that did not

float Change(float3 a, float3 b)
{
    float3 d = abs(a - b);
    return max(d.r, max(d.g, d.b));
}

// Once per pair, as it counts. A group covers 16x16 pixels.
[numthreads(8, 8, 1)]
void hud_outline(uint3 tid : SV_DispatchThreadID, uint3 group : SV_GroupID, uint3 local : SV_GroupThreadID, uint lane : SV_GroupIndex)
{
    if (lane == 0u) { SumX = 0; SumY = 0; Moving = 0u; Changed = 0; }
    GroupMemoryBarrierWithGroupSync();
    // The motion around: mean of the moving cells among 8x8 taps, spread wide enough to see past a HUD block.
    float2 at = float2(group.xy * 16u + 8u) + (float2(local.xy) - 3.5f) * float(FrameSize.y) / 27.0f;
    int2 cell = int2(floor(at / float2(FrameSize) * float2(FlowSize)));
    if (all(cell >= 0) && all(cell < int2(FlowSize)))
    {
        float2 mv = MotionVectors.Load(int3(cell, 0));
        if (dot(mv, mv) >= 4.0f)
        {
            InterlockedAdd(SumX, int(mv.x * 16.0f));
            InterlockedAdd(SumY, int(mv.y * 16.0f));
            InterlockedAdd(Moving, 1u);
        }
        InterlockedAdd(Changed, Change(PrevFrame.Load(int3(at, 0)).rgb, CurrFrame.Load(int3(at, 0)).rgb) > 0.012f ? 1 : -1);
    }
    GroupMemoryBarrierWithGroupSync();

    int2 p = int2(tid.xy * 2u);
    if (any(p >= int2(FrameSize)))
        return;
    float3 a = PrevFrame.Load(int3(p, 0)).rgb;
    float3 b = CurrFrame.Load(int3(p, 0)).rgb;
    // How much that motion would have changed the pixel, seen from either frame. Off-screen says nothing, and where
    // most of the picture stays put it is the background: between the letters of a scrolling text it outlasts them.
    float expected = 0.0f;
    [branch] if (Moving >= 16u && Changed >= 0)
    {
        int2 step = int2(float2(SumX, SumY) / (16.0f * float(Moving)));
        int2 from = p - step, to = p + step;
        bool2 seen = bool2(all(from >= 0) && all(from < int2(FrameSize)), all(to >= 0) && all(to < int2(FrameSize)));
        float2 change = float2(Change(PrevFrame.Load(int3(from, 0)).rgb, b), Change(CurrFrame.Load(int3(to, 0)).rgb, a));
        expected = all(seen) ? min(change.x, change.y) : seen.x ? change.x : seen.y ? change.y : 0.0f;
    }
    float change = Change(a, b);
    uint count = Outlasted[tid.xy];
    if (change > 0.25f)
        count = 0u;
    else if (change > max(0.012f, 0.35f * expected))
        count -= min(count, 2u); // the world shines through a thin line: one such pair is only a point against it
    else if (expected > 0.08f)
        count = min(count + 1u, 8u);
    Outlasted[tid.xy] = count;
    if (count >= 3u)
    {
        // The cells beside it too: a gap in a thin line does not open the panel.
        int2 c = int2(tid.xy * 2u * Rows / FrameSize.y);
        Cells[c] = 1.0f;
        Cells[c + int2(1, 0)] = 1.0f;
        Cells[c - int2(1, 0)] = 1.0f;
        Cells[c + int2(0, 1)] = 1.0f;
        Cells[c - int2(0, 1)] = 1.0f;
    }
}

// A cell lies in a panel when known HUD pixels surround it. Not only close by: between the strokes of a crosshair or
// a letter it is the world that shows.
[numthreads(8, 8, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    static const int2 Ways[8] = { int2(1, 0), int2(-1, 0), int2(0, 1), int2(0, -1), int2(1, 1), int2(-1, -1), int2(1, -1), int2(-1, 1) };
    bool inside = true;
    [loop] for (uint i = 0u; i < 8u && inside; ++i)
    {
        int farthest = 0; // diagonally the nearest will do
        [loop] for (int step = 1; step < 56 && (i < 4u || farthest == 0); ++step)
        {
            if (Outline.Load(int3(int2(tid.xy) + Ways[i] * step, 0)) > 0.0f)
                farthest = step;
        }
        inside = farthest >= (i < 4u ? 3 : 1);
    }
    Cells[tid.xy] = inside ? 1.0f : 0.0f;
}
