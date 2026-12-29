Texture2D<float4> current : register(t0);
Texture2D<float4> previous : register(t1);
RWTexture2D<uint> changed : register(u0);

cbuffer Params : register(b0) {
    uint2 size;
    uint2 padding;
    uint4 skip;
};

[numthreads(16, 16, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    // A stale zero only does extra work; the flag never goes back to zero during dispatch.
    if (changed[uint2(0, 0)] != 0) return;
    if (any(id.xy >= size)) return;
    if (id.x >= skip.x && id.x < skip.y && id.y >= skip.z && id.y < skip.w) return;
    if (any(current.Load(int3(id.xy, 0)).rgb != previous.Load(int3(id.xy, 0)).rgb))
        InterlockedOr(changed[uint2(0, 0)], 1);
}
