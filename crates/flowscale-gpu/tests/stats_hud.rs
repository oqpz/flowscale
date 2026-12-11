#![cfg(windows)]
//! Renders the stats HUD on the real GPU. `stats_hud_darkens_backdrop` is a synthetic gate;
//! `stats_hud_preview` (ignored) draws over a real frame and dumps a PNG:
//! `FLOWSCALE_HUD_BG=<in.png> FLOWSCALE_HUD_OUT=<out.png> cargo test -p flowscale-gpu --test stats_hud -- --ignored`

use flowscale_config::FpsCounterConfig;
use flowscale_gpu::{D3d11Context, FpsOverlay, StatsHudSnapshot};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;

const SNAP: StatsHudSnapshot = StatsHudSnapshot {
    captured_fps: 60, presented_fps: 144, low_1pct_fps: 118, gpu_ms: 4.26,
    vram_mb: 3120, ram_mb: 842, cpu_percent: 7.34, dropped_outputs: 2,
};

/// Draws the HUD (twice, exercising the cache) over `rgba` and returns the composited RGBA8 pixels.
fn render(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    let ctx = D3d11Context::new(0).expect("D3D11 adapter");
    let (tex, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_R8G8B8A8_UNORM).unwrap();
    unsafe { ctx.context.UpdateSubresource(&tex, 0, None, rgba.as_ptr().cast(), w * 4, 0) };
    let hud = FpsOverlay::from_config(&FpsCounterConfig { scale: 1.0, show_captured: true, ..Default::default() }).unwrap();
    for _ in 0..2 {
        hud.draw_overlays_to_uav_with_stats(&uav, [w, h], DXGI_FORMAT_R8G8B8A8_UNORM, None, None, Some((&SNAP, 24.0, 24.0)), 1.0)
            .expect("stats HUD draw failed");
    }
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { tex.GetDesc(&mut desc) };
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    desc.MiscFlags = 0;
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    unsafe {
        ctx.context.CopyResource(&staging, &tex);
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        for y in 0..h as usize {
            out.extend_from_slice(std::slice::from_raw_parts(m.pData.cast::<u8>().add(y * m.RowPitch as usize), (w * 4) as usize));
        }
        ctx.context.Unmap(&staging, 0);
    }
    out
}

#[test]
fn stats_hud_darkens_backdrop() {
    let (w, h) = (640u32, 360u32);
    let out = render(&[255u8; 640 * 360 * 4], w, h);
    let px = |x: usize, y: usize| out[(y * w as usize + x) * 4];
    assert_eq!(px(600, 340), 255, "pixels away from the HUD must be untouched");
    assert!(px(26, 40) < 120, "HUD backing box must darken a white backdrop, got {}", px(26, 40));
    let text_rows = (24..140).filter(|&y| (24..300).any(|x| px(x, y) < 255 && px(x, y) > 120)).count();
    assert!(text_rows > 0, "no text pixels drawn");
}

#[test]
#[ignore = "manual: writes a preview PNG over a real frame"]
fn stats_hud_preview() {
    let bg = std::env::var("FLOWSCALE_HUD_BG").expect("FLOWSCALE_HUD_BG");
    let out_path = std::env::var("FLOWSCALE_HUD_OUT").expect("FLOWSCALE_HUD_OUT");
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(bg).unwrap()));
    dec.set_transformations(png::Transformations::ALPHA | png::Transformations::EXPAND);
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba, "background PNG must decode to RGBA");
    let out = render(&buf[..info.buffer_size()], info.width, info.height);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out_path).unwrap()), info.width, info.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&out).unwrap();
}
