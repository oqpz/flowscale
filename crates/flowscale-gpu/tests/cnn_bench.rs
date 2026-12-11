#![cfg(windows)]
//! Real-GPU upscaler benchmark driven by raw frames (run manually, see `jobs.txt` format below).
//!
//! `FLOWSCALE_CNN_BENCH_DIR=<dir> cargo test -p flowscale-gpu --test cnn_bench -- --ignored --nocapture`
//! `<dir>/jobs.txt` lines: `in.rgba8 in_w in_h out_w out_h scaling_type subtype sharpness out.rgba16f`
//! (raw RGBA8 in, raw RGBA16F out). Writes `out median_ms min_ms cnn_vram_bytes` rows to `<dir>/results.txt`.

use std::fmt::Write as _;
use std::path::PathBuf;

use flowscale_abi::ScalingType;
use flowscale_gpu::{ComputePipeline, D3d11Context};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Query, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_QUERY, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT, D3D11_QUERY_DESC, D3D11_QUERY_TIMESTAMP,
    D3D11_QUERY_TIMESTAMP_DISJOINT, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R8G8B8A8_UNORM};

const RUNS: usize = 25;

fn query(ctx: &D3d11Context, kind: D3D11_QUERY) -> ID3D11Query {
    let mut q = None;
    unsafe { ctx.device.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut q)).unwrap() };
    q.unwrap()
}

fn wait<T: Copy>(ctx: &D3d11Context, q: &ID3D11Query, mut value: T, ready: impl Fn(&T) -> bool) -> T {
    // GetData returns S_FALSE (Ok) until ready, so poll on the value itself.
    while !ready(&value) {
        unsafe {
            let _ = ctx.context.GetData(q, Some((&mut value as *mut T).cast()), size_of::<T>() as u32, 0);
        }
    }
    value
}

#[test]
#[ignore = "manual real-GPU benchmark; needs FLOWSCALE_CNN_BENCH_DIR"]
fn cnn_upscaler_bench() {
    let dir = PathBuf::from(std::env::var("FLOWSCALE_CNN_BENCH_DIR").expect("FLOWSCALE_CNN_BENCH_DIR"));
    let ctx = D3d11Context::new(0).expect("D3D11 adapter");
    let mut report = String::new();
    for line in std::fs::read_to_string(dir.join("jobs.txt")).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| f[i].parse::<u32>().unwrap();
        let (in_w, in_h, out_w, out_h) = (n(1), n(2), n(3), n(4));
        let scaling_type = ScalingType::try_from(f[5].parse::<i32>().unwrap()).unwrap();
        let (subtype, sharpness) = (n(6), f[7].parse::<i32>().unwrap());
        let pixels = std::fs::read(dir.join(f[0])).unwrap();
        assert_eq!(pixels.len(), (in_w * in_h * 4) as usize, "{}", f[0]);

        let pipeline = ComputePipeline::new(&ctx, in_w, in_h).unwrap();
        let (in_tex, in_srv, _) = ctx.create_rw_texture(in_w, in_h, DXGI_FORMAT_R8G8B8A8_UNORM).unwrap();
        let (out_tex, _, out_uav) = ctx.create_rw_texture(out_w, out_h, DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
        unsafe { ctx.context.UpdateSubresource(&in_tex, 0, None, pixels.as_ptr().cast(), in_w * 4, 0) };
        let dispatch = || {
            pipeline
                .dispatch_upscale_ex(&ctx, scaling_type, &in_srv, &out_uav, in_w, in_h, out_w, out_h,
                    [0, 0, out_w, out_h], sharpness, subtype, false)
                .unwrap()
        };
        let (disjoint, t0, t1) = (query(&ctx, D3D11_QUERY_TIMESTAMP_DISJOINT), query(&ctx, D3D11_QUERY_TIMESTAMP), query(&ctx, D3D11_QUERY_TIMESTAMP));
        let mut ms = Vec::new();
        for run in 0..RUNS + 3 {
            unsafe {
                ctx.context.Begin(&disjoint);
                ctx.context.End(&t0);
            }
            dispatch();
            unsafe {
                ctx.context.End(&t1);
                ctx.context.End(&disjoint);
                ctx.context.Flush();
            }
            let freq = wait(&ctx, &disjoint, D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default(), |d| d.Frequency != 0);
            let a = wait(&ctx, &t0, u64::MAX, |v| *v != u64::MAX);
            let b = wait(&ctx, &t1, u64::MAX, |v| *v != u64::MAX);
            if run >= 3 && !freq.Disjoint.as_bool() {
                ms.push((b - a) as f64 * 1000.0 / freq.Frequency as f64);
            }
        }
        ms.sort_by(f64::total_cmp);
        assert!(ms.len() >= RUNS - 2, "too many disjoint samples");

        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { out_tex.GetDesc(&mut desc) };
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
        let staging = staging.unwrap();
        let mut out = Vec::with_capacity((out_w * out_h * 8) as usize);
        unsafe {
            ctx.context.CopyResource(&staging, &out_tex);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
            for y in 0..out_h as usize {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                out.extend_from_slice(std::slice::from_raw_parts(row, (out_w * 8) as usize));
            }
            ctx.context.Unmap(&staging, 0);
        }
        std::fs::write(dir.join(f[8]), out).unwrap();
        let row = format!("{} {:.4} {:.4} {}", f[8], ms[ms.len() / 2], ms[0], pipeline.cnn_texture_bytes());
        println!("{row}");
        writeln!(report, "{row}").unwrap();
    }
    std::fs::write(dir.join("results.txt"), report).unwrap();
}
