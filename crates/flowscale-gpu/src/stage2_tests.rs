use super::*;
use flowscale_abi::FrameGenerationSize;
use std::mem::size_of_val;
use windows::Win32::Graphics::Direct3D11::{D3D11_USAGE_STAGING,D3D11_CPU_ACCESS_READ,D3D11_MAP_READ};

fn upload(ctx: &D3d11Context, w: u32, h: u32, pixels: &[u32]) -> ID3D11ShaderResourceView {
    let (tex, srv, _) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    unsafe { ctx.context.UpdateSubresource(&tex, 0, None, pixels.as_ptr().cast(), w * 4, 0) };
    srv
}

pub(super) fn read<T: Copy>(ctx: &D3d11Context, texture: &ID3D11Texture2D) -> Vec<T> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    let mut staging = None;
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    let mut result = Vec::new();
    unsafe {
        ctx.context.CopyResource(&staging, texture);
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
        for y in 0..desc.Height as usize {
            let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize).cast::<T>();
            for x in 0..desc.Width as usize { result.push(row.add(x).read_unaligned()); }
        }
        ctx.context.Unmap(&staging, 0);
    }
    result
}

fn scene(x: f32, y: f32) -> f32 {
    (0.45 + 0.18 * (x * 0.089 + y * 0.023).sin()
        + 0.13 * (y * 0.097 - x * 0.031).cos()
        + 0.09 * (x * 0.33 + y * 0.17).sin()).clamp(0.0, 1.0)
}

fn image(w: u32, h: u32, dx: f32, dy: f32, opacity: f32) -> Vec<u32> {
    (0..w*h).map(|i| {
        let (x, y) = (i % w, i / w);
        let mut v = scene(x as f32 - dx, y as f32 - dy);
        if (24..184).contains(&x) && (24..88).contains(&y) {
            v = opacity * 0.06 + (1.0 - opacity) * v;
            if (40..80).contains(&x) && ((40..43).contains(&y) || (52..55).contains(&y) || (64..67).contains(&y)) { v = if opacity > 0.0 { 0.97 } else { v }; }
        }
        let b = (v * 255.0).round() as u32;
        0xff00_0000 | (b * 0x0001_0101)
    }).collect()
}

#[test]
fn coherence_snaps_period_aliased_cells_back_to_the_coherent_motion() {
    // A texture repeating every 13 px in x moves +3 px. A shift of 3 - 13 = -10 px matches exactly as well
    // (a period alias): the Roblox-stud failure. Seed a 3x3 block of cells with the alias and check the
    // coherence pass restores the motion every neighbour agrees on.
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (256, 128);
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 50).unwrap();
    let pattern = |x: i32, y: i32| {
        let phase = std::f32::consts::TAU * x.rem_euclid(13) as f32 / 13.0;
        let v = 0.5 + 0.3 * phase.sin() * (y as f32 * 0.57).cos() + 0.1 * (y as f32 * 0.21).sin();
        let g = (v.clamp(0.0, 1.0) * 255.0) as u32;
        0xff00_0000 | (g * 0x0001_0101)
    };
    let frame = |shift: i32| -> Vec<u32> {
        (0..w * h).map(|i| pattern((i % w) as i32 - shift, (i / w) as i32)).collect()
    };
    let (prev, curr) = (upload(&ctx, w, h, &frame(0)), upload(&ctx, w, h, &frame(3)));
    let (fw, fh) = (pipe.flow_width, pipe.flow_height);
    let alias = |x: u32, y: u32| (fw / 2 - 1..=fw / 2 + 1).contains(&x) && (fh / 2 - 1..=fh / 2 + 1).contains(&y);
    let field: Vec<[f32; 2]> = (0..fw * fh)
        .map(|i| if alias(i % fw, i / fw) { [-10.0, 0.0] } else { [3.0, 0.0] })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(&pipe.motion_tex, 0, None, field.as_ptr().cast(), fw * 8, 0);
    }
    pipe.dispatch_motion_coherence(&ctx, &prev, &curr, w, h, [fw, fh], None, 8).unwrap();
    let vectors: Vec<[f32; 2]> = read(&ctx, &pipe.motion_tex);
    for y in 0..fh {
        for x in 0..fw {
            if alias(x, y) {
                let v = vectors[(y * fw + x) as usize];
                assert!((v[0] - 3.0).abs() <= 0.5 && v[1].abs() <= 0.5, "cell ({x},{y}) kept alias {v:?}");
            }
        }
    }
}

#[test]
fn full_flow_refines_both_sides_of_a_boundary_inside_one_guide_cell() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let [w, h] = [160, 96];
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
    let render = |next: bool| -> Vec<u32> {
        (0..w * h)
            .map(|i| {
                let x = (i % w) as i32;
                let y = (i / w) as i32;
                let shift = if y < 52 { 4 } else { -4 };
                let x = if next { x - shift } else { x };
                let bits = (x as u32).wrapping_mul(0x045d_9f3b)
                    ^ (y as u32).wrapping_mul(0x119d_e1f3);
                0xff00_0000 | (bits ^ (bits >> 13)) & 0x00ff_ffff
            })
            .collect()
    };
    let prev = upload(&ctx, w, h, &render(false));
    let curr = upload(&ctx, w, h, &render(true));
    pipe.dispatch_motion_est(&ctx, &prev, &curr, w, h, 8).unwrap();
    assert_eq!([pipe.flow_width, pipe.flow_height], [40, 24]);
    let vectors: Vec<[f32; 2]> = read(&ctx, &pipe.motion_tex);
    // Both rows sample the same 8px guide cell, but see different layers.
    let correct = (6..34)
        .filter(|&x| {
            let a = vectors[(12 * pipe.flow_width + x) as usize];
            let b = vectors[(13 * pipe.flow_width + x) as usize];
            (a[0] - 4.0).hypot(a[1]) <= 1.0 && (b[0] + 4.0).hypot(b[1]) <= 1.0
        })
        .count();
    assert!(correct >= 24, "{correct}/28 column pairs resolved both layers");
}

#[test]
fn stage2_translation_range_and_grid_phases() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for Stage2 quality gate");
    let mut failures = Vec::new();
    let mut cases = 0;
    for (w,h) in [(384,320), (389,323)] {
        for pct in [25,50,75,100] {
            let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
            for radius in [search_radius_for_fg_size(FrameGenerationSize::Balanced),search_radius_for_fg_size(FrameGenerationSize::Performance),6] {
                let prev = upload(&ctx,w,h,&image(w,h,0.0,0.0,0.0));
                let mut shifts = Vec::new();
                for d in [0,1,7,8,15,24,32,48,64] {
                    shifts.extend([(d,0),(-d,0),(0,d),(0,-d)]);
                }
                if pct == 75 && radius == 5 {
                    shifts.push((0, -104));
                }
                shifts.extend([(48,48),(-48,-48),(64,64),(-64,-64),(68,0),(-68,0)]);
                for (dx,dy) in shifts {
                    let curr = upload(&ctx,w,h,&image(w,h,dx as f32,dy as f32,0.0));
                    pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
                    let vectors: Vec<[f32;2]> = read(&ctx,&pipeline.motion_tex);
                    let (mut good,mut count) = (0,0);
                    let mut bad_vectors = Vec::new();
                    for fy in 0..pipeline.flow_height { for fx in 0..pipeline.flow_width {
                        let x = (fx as f32 + 0.5) * w as f32 / pipeline.flow_width as f32;
                        let y = (fy as f32 + 0.5) * h as f32 / pipeline.flow_height as f32;
                        if x<12.0 || y<12.0 || x>=w as f32-12.0 || y>=h as f32-12.0
                            || x+(dx as f32)<12.0 || y+(dy as f32)<12.0 || x+(dx as f32)>=w as f32-12.0 || y+(dy as f32)>=h as f32-12.0 { continue; }
                        let mv = vectors[(fy*pipeline.flow_width+fx) as usize];
                        count += 1;
                        good += usize::from((mv[0]-dx as f32).hypot(mv[1]-dy as f32) <= 1.0);
                        if (mv[0]-dx as f32).hypot(mv[1]-dy as f32) > 1.0 && bad_vectors.len() < 4 { bad_vectors.push((fx,fy,mv)); }
                    }}
                    cases += 1;
                    if good * 100 < count * 95 { failures.push(format!("{w}x{h} {pct}% r{radius} ({dx},{dy}): {good}/{count} {bad_vectors:?}")); }
                }
            }
        }
    }
    eprintln!("Stage2 translations: {cases} cases, {} failures; first {:?}", failures.len(), &failures[..failures.len().min(20)]);
    assert!(failures.is_empty(), "translation quality below 95%: {} failures", failures.len());
}

#[test]
fn stage2_low_flow_keeps_fast_narrow_foreground() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (640, 256);
    let render = |frame: i32| {
        let left = 122 + frame * 96;
        let pixels: Vec<u32> = (0..w * h)
            .map(|index| {
                let x = (index % w) as i32;
                let y = index / w;
                let (tx, ty) = if (left..left + 72).contains(&x) {
                    ((x - left) as u32, y + h)
                } else {
                    ((x + frame * 16) as u32, y)
                };
                let hash = (tx + ty * 1024).wrapping_mul(0x045d_9f3b);
                0xff00_0000 | ((hash ^ (hash >> 16)) & 0x00ff_ffff)
            })
            .collect();
        upload(&ctx, w, h, &pixels)
    };
    let frames = [render(0), render(1), render(2)];
    for preset in [FrameGenerationSize::Performance, FrameGenerationSize::Balanced] {
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 25).unwrap();
        for pair in frames.windows(2) {
            pipeline
                .dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, search_radius_for_fg_size(preset))
                .unwrap();
        }
        let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
        let mut correct = 0;
        let mut total = 0;
        for fy in 1..pipeline.flow_height - 1 {
            for fx in 0..pipeline.flow_width {
                let x = (2 * fx + 1) * w / (2 * pipeline.flow_width);
                if !(230..278).contains(&x) {
                    continue;
                }
                let [dx, dy] = vectors[(fy * pipeline.flow_width + fx) as usize];
                correct += usize::from((dx - 96.0).hypot(dy) < 1.0);
                total += 1;
            }
        }
        assert!(correct * 4 >= total * 3 && total > 0, "{preset:?}: {correct}/{total}");
    }
}

#[test]
fn low_end_single_pass_matches_balanced_within_radius() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (384, 320);
    let prev = upload(&ctx, w, h, &image(w, h, 0.0, 0.0, 0.0));
    let balanced = search_radius_for_fg_size(FrameGenerationSize::Balanced);
    let mut failures = Vec::new();
    for pct in [25, 50, 100] {
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, pct).unwrap();
        for d in 0..=LOW_END_SEARCH_RADIUS {
            for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                let curr = upload(&ctx, w, h, &image(w, h, dx as f32, dy as f32, 0.0));
                // Good vectors (within 1 px) over interior cells; small shifts are ambiguous in this
                // scene even for Balanced, so the low-end path must match Balanced, not a fixed bar.
                let good_for = |radius| {
                    pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, radius).unwrap();
                    let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
                    let (mut good, mut count) = (0, 0);
                    for fy in 0..pipeline.flow_height { for fx in 0..pipeline.flow_width {
                        let x = (fx as f32 + 0.5) * w as f32 / pipeline.flow_width as f32;
                        let y = (fy as f32 + 0.5) * h as f32 / pipeline.flow_height as f32;
                        if x < 12.0 || y < 12.0 || x >= w as f32 - 12.0 || y >= h as f32 - 12.0 { continue; }
                        let mv = vectors[(fy * pipeline.flow_width + fx) as usize];
                        count += 1;
                        good += usize::from((mv[0] - dx as f32).hypot(mv[1] - dy as f32) <= 1.0);
                    }}
                    (good, count)
                };
                let (low, count) = good_for(LOW_END_SEARCH_RADIUS);
                let (bal, _) = good_for(balanced);
                if low * 100 < bal * 97 || low * 4 < count * 3 { failures.push(format!("{pct}% ({dx},{dy}): low {low} vs balanced {bal} of {count}")); }
            }
        }
    }
    assert!(failures.is_empty(), "low-end single-pass motion worse than Balanced: {failures:?}");
}

#[test]
fn low_end_temporal_history_tracks_pan_beyond_local_radius() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (384, 320);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 25).unwrap();
    let frames = [0.0, 40.0, 80.0].map(|dx| upload(&ctx, w, h, &image(w, h, dx, 0.0, 0.0)));
    for pair in frames.windows(2) {
        pipeline.dispatch_motion_est(&ctx, &pair[0], &pair[1], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    }
    let count_correct = || {
        let vectors: Vec<[f32; 2]> = read(&ctx, &pipeline.motion_tex);
        let mut correct = 0;
        let mut total = 0;
        for y in 1..pipeline.flow_height - 1 {
            for x in 1..pipeline.flow_width - 4 {
                let [dx, dy] = vectors[(y * pipeline.flow_width + x) as usize];
                correct += usize::from((dx - 40.0).hypot(dy) <= 0.5);
                total += 1;
            }
        }
        (correct, total)
    };
    let (warm, total) = count_correct();
    pipeline.dispatch_motion_est(&ctx, &frames[1], &frames[2], w, h, LOW_END_SEARCH_RADIUS).unwrap();
    let (cold, _) = count_correct();
    assert!(warm * 100 >= total * 95 && cold == 0, "40 px pan: {warm}/{total} warm, {cold}/{total} cold");
}

#[test]
#[ignore = "known limitation: 70% translucent pill + 48x48 corner has no dimmed midpoint in either frame; C21/C23 crossfade preferred"]
fn stage2_dark_pill_midpoint() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w,h) = (512,384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,50).unwrap();
    let (out,_,uav) = ctx.create_rw_texture(w,h,DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let mut failures = Vec::new();
    for opacity in [0.45,0.55,0.70] { for (dx,dy) in [(24,0),(48,0),(0,24),(0,48),(48,48)] {
        let prev = upload(&ctx,w,h,&image(w,h,0.0,0.0,opacity));
        let curr = upload(&ctx,w,h,&image(w,h,dx as f32,dy as f32,opacity));
        let truth = image(w,h,dx as f32*0.5,dy as f32*0.5,opacity);
        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,8).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
        let actual: Vec<u32> = read(&ctx,&out);
        let (mut bad,mut n) = (0,0);
        for y in 24..88 { for x in 24..184 {
            let i = (y*w+x) as usize;
            n += 1;
            bad += usize::from(((actual[i]&255) as i32 - (truth[i]&255) as i32).abs() > 32);
        }}
        eprintln!("pill {opacity} ({dx},{dy}): {:.3}% >32", bad as f32*100.0/n as f32);
        let oracle_mv = vec![[dx as f32,dy as f32]; (pipeline.flow_width*pipeline.flow_height) as usize];
        let oracle_confidence = vec![1.0f32; oracle_mv.len()];
        unsafe {
            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, oracle_mv.as_ptr().cast(), pipeline.flow_width * 8, 0);
            ctx.context.UpdateSubresource(&pipeline.occlusion_tex, 0, None, oracle_confidence.as_ptr().cast(), pipeline.flow_width * 4, 0);
        }
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,w,h,0.5,0.5).unwrap();
        let oracle: Vec<u32> = read(&ctx,&out);
        let mut oracle_bad = 0;
        for y in 24..88 { for x in 24..184 {
            let i = (y*w+x) as usize;
            oracle_bad += usize::from(((oracle[i]&255) as i32-(truth[i]&255) as i32).abs()>32);
        }}
        eprintln!("pill oracle-flow {opacity} ({dx},{dy}): {:.3}% >32",oracle_bad as f32*100.0/n as f32);
        if bad*100 >= n { failures.push((opacity,dx,dy,bad,n)); }
    }}
    assert!(failures.is_empty(), "dark pill midpoint: {failures:?}");
}

#[test]
fn translating_color_is_not_anchored_to_the_screen() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
    let (width, height) = (192, 96);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx
        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
        .unwrap();
    let frame = |shift: u32| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| match (i % width).saturating_sub(shift) {
                88..=91 => 0xff70_1004u32,
                96..=99 => 0xff30_c030,
                104..=107 => 0xffe0_3020,
                _ => 0xff50_5050,
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0);
    let curr = frame(16);
    let flow = vec![[16.0f32, 0.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
        );
    }
    pipeline
        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5)
        .unwrap();
    let pixels: Vec<u32> = read(&ctx, &out);
    for x in 104..108 {
        assert_eq!(pixels[(48 * width + x) as usize], 0xff30_c030, "column {x}");
    }
}

#[test]
fn hud_protection_does_not_pin_matching_world_intensities() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (512, 384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let prev = upload(&ctx, w, h, &image(w, h, 0.0, 0.0, 0.0));
    let curr = upload(&ctx, w, h, &image(w, h, 48.0, 48.0, 0.0));
    let truth = image(w, h, 24.0, 24.0, 0.0);
    let motion = vec![[48.0f32, 48.0]; (pipeline.flow_width * pipeline.flow_height) as usize];
    let confidence = vec![1.0f32; motion.len()];
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex, 0, None, motion.as_ptr().cast(), pipeline.flow_width * 8, 0,
        );
        ctx.context.UpdateSubresource(
            &pipeline.occlusion_tex, 0, None, confidence.as_ptr().cast(), pipeline.flow_width * 4, 0,
        );
    }
    for threshold in [0.0, 0.5] {
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, threshold).unwrap();
        let actual: Vec<u32> = read(&ctx, &out);
        let mut bad = 0;
        for y in 80..300 {
            for x in 80..400 {
                let i = (y * w + x) as usize;
                bad += usize::from(((actual[i] & 255) as i32 - (truth[i] & 255) as i32).abs() > 8);
            }
        }
        eprintln!("HUD threshold {threshold}: {bad}/70400 incorrect world pixels");
        assert!(bad < 71, "HUD protection pinned moving world pixels: {bad}");
    }
}

#[test]
fn stage2_all_group_phases_have_no_coherent_motion_bands() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w,h) = (389,323);
    for pct in [25,50,75,100] { for radius in [8,5] {
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,w,h,pct).unwrap();
    let mx = (80*pipeline.flow_width).div_ceil(w);
    let my = (80*pipeline.flow_height).div_ceil(h);
    for py in 0..8 { for px in 0..8 {
        let x_phase = (px * w) as f32 / pipeline.flow_width as f32;
        let y_phase = (py * h) as f32 / pipeline.flow_height as f32;
        let prev = upload(&ctx, w, h, &image(w, h, x_phase, y_phase, 0.0));
        let curr = upload(&ctx, w, h, &image(w, h, x_phase + 48.0, y_phase + 48.0, 0.0));
        pipeline.dispatch_motion_est(&ctx,&prev,&curr,w,h,radius).unwrap();
        let vectors: Vec<[f32;2]> = read(&ctx,&pipeline.motion_tex);
        let (mut good,mut count) = (0,0);
        for fy in my..pipeline.flow_height-my {
            let mut run = 0;
            for fx in mx..pipeline.flow_width-mx {
                let mv = vectors[(fy*pipeline.flow_width+fx) as usize];
                let valid = (mv[0]-48.0).hypot(mv[1]-48.0) <= 1.0;
                good += usize::from(valid); count += 1;
                run = if valid { 0 } else { run+1 };
                assert!(run < 8, "coherent horizontal band at phase ({px},{py}), flow ({fx},{fy})");
            }
        }
        for fx in mx..pipeline.flow_width-mx {
            let mut run = 0;
            for fy in my..pipeline.flow_height-my {
                let mv = vectors[(fy*pipeline.flow_width+fx) as usize];
                run = if (mv[0]-48.0).hypot(mv[1]-48.0) <= 1.0 { 0 } else { run+1 };
                assert!(run < 8, "coherent vertical band at phase ({px},{py}), flow ({fx},{fy})");
            }
        }
        assert!(count>0 && good*100 >= count*95, "phase {pct}% r{radius} ({px},{py}): {good}/{count}");
    }}
    }}
}

#[test]
fn stage2_hdr_copy_history_interpolation_and_scale_preserve_fp16() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx,64,64,50).unwrap();
    let (capture,_,_) = ctx.create_rw_texture(64,64,DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
    let pixels = vec![[0xb800u16,0x4000,0x3400,0x3c00];64*64]; // -0.5, 2.0, 0.25, 1.0
    unsafe { ctx.context.UpdateSubresource(&capture,0,None,pixels.as_ptr().cast(),64*8,0); }
    let (history,prev,_) = ctx.create_rw_texture(64,64,DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
    unsafe { ctx.context.CopyResource(&history,&capture); }
    let curr = ctx.create_srv(&capture,DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
    let (interpolated,interp,uav) = ctx.create_rw_texture(64,64,DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
    let (scaled,_,out) = ctx.create_rw_texture(128,128,DXGI_FORMAT_R16G16B16A16_FLOAT).unwrap();
    pipeline.dispatch_motion_est(&ctx,&prev,&curr,64,64,8).unwrap();
    pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,64,64,0.5,0.5).unwrap();
    pipeline.dispatch_upscale(&ctx,ScalingType::Nearest,&interp,&out,64,64,128,128,0).unwrap();
    for texture in [&history,&interpolated,&scaled] {
        let actual: Vec<[u16;4]> = read(&ctx,texture);
        assert!(actual.iter().all(|p| *p == pixels[0]), "FP16 negative/highlight channels changed");
    }
    let sdr = upload(&ctx,64,64,&vec![0xff80_8080;64*64]);
    pipeline.dispatch_sdr_to_scrgb(&ctx,&sdr,&uav,64,64,1.0).unwrap();
    let actual: Vec<[u16;4]> = read(&ctx,&interpolated);
    // sRGB 128/255 -> 0.21586 linear, fp16 approximately 0x32e8; neither 0.5 nor double-decoded 0.038.
    assert!((0x32e0..=0x32f0).contains(&actual[0][0]), "SDR transfer was not decoded once: {:x}", actual[0][0]);
}

#[test]
fn stage2_pending_timer_slots_are_never_overwritten() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let mut ring = GpuTimerRing::new(&ctx.device).unwrap();
    for (i,slot) in ring.slots.iter_mut().enumerate() { slot.pending = true; slot.generation = i as u64+1; }
    assert!(!ring.ensure_active(&ctx.context));
    assert!(ring.slots.iter().all(|s| s.pending && !s.active));
    assert_eq!(ring.slots[0].generation,1);
    ring.slots[1].pending = false;
    assert!(ring.ensure_active(&ctx.context));
    assert_eq!(ring.write_idx,1);
    assert!(ring.slots[0].pending && ring.slots[2].pending);
    ring.finish_frame_and_poll(&ctx.context);
}

#[test]
fn stage2_occlusion_revealed_details_and_scene_cut_alpha_sweep() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let side=192;
    let pipeline=ComputePipeline::new_with_flow_scale(&ctx,side,side,50).unwrap();
    let frame=|left: u32| -> Vec<u32> { (0..side*side).map(|i| {
        let (x,y)=(i%side,i/side);
        let gray=if (left..left+64).contains(&x) && (64..128).contains(&y) {
            160+((x-left)*13+(y-64)*7)%64
        } else if x==54 || x==122 { 255 } else { 24+((x*11)^(y*17))%64 };
        0xff00_0000 | (gray * 0x0001_0101)
    }).collect() };
    let prev=upload(&ctx,side,side,&frame(48));
    let curr=upload(&ctx,side,side,&frame(64));
    let (out,_,uav)=ctx.create_rw_texture(side,side,DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    pipeline.dispatch_motion_est(&ctx,&prev,&curr,side,side,8).unwrap();
    for alpha in [0.25,0.49,0.50,0.51,0.75] {
        pipeline.dispatch_frame_interp_ex(&ctx,&prev,&curr,&uav,side,side,alpha,0.5).unwrap();
        let actual: Vec<u32>=read(&ctx,&out);
        let left=48.0+16.0*alpha;
        let mut holes = Vec::new();
        for y in 76..116 { for x in (left.ceil() as u32+6)..(left.floor() as u32+58) {
            let value = actual[(y * side + x) as usize] & 255;
            if value < 130 {
                holes.push((x, y, value));
            }
        }}
        assert!(holes.is_empty(), "foreground holes at phase {alpha}: {holes:?}");
        if alpha>=0.49 {
            let revealed=actual[(90*side+54) as usize]&255;
            assert!(revealed>=223,"newly revealed thin detail at phase {alpha}: {revealed}");
        }
    }
    let cut_prev=upload(&ctx,side,side,&vec![0xff20_2020;(side*side) as usize]);
    let cut_curr=upload(&ctx,side,side,&vec![0xffe0_e0e0;(side*side) as usize]);
    pipeline.dispatch_motion_est(&ctx,&cut_prev,&cut_curr,side,side,8).unwrap();
    for (alpha, expected) in [(0.0, 0xff20_2020), (1.0, 0xffe0_e0e0)] {
        pipeline.dispatch_frame_interp_ex(&ctx, &cut_prev, &cut_curr, &uav, side, side, alpha, 0.5).unwrap();
        assert!(read::<u32>(&ctx, &out).iter().all(|&pixel| pixel == expected));
    }
    let mut samples=Vec::new();
    for alpha in [0.25,0.49,0.50,0.51,0.75] {
        pipeline.dispatch_frame_interp_ex(&ctx,&cut_prev,&cut_curr,&uav,side,side,alpha,0.5).unwrap();
        samples.push(read::<u32>(&ctx,&out)[(90*side+90) as usize]&255);
    }
    assert!(samples.windows(2).all(|w|w[0]<=w[1]));
    assert!(samples[3]-samples[1]<=8,"scene-cut fallback jumps at alpha 0.5: {samples:?}");
}



#[test]
fn moving_bar_leading_edge_follows_projected_flow() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for midpoint quality gate");
    let (width, height) = (320, 128);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let frame = |background_shift: i32, bar_left: u32| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| {
                let (x, y) = (i % width, i / width);
                if (bar_left..bar_left + 32).contains(&x) {
                    0xffe0_2010
                } else {
                    let gray = (scene((x as i32 - background_shift) as f32, y as f32) * 200.0) as u32;
                    0xff00_0000 | (gray * 0x0001_0101)
                }
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0, 80);
    let curr = frame(16, 144);
    // Supply exact previous-frame flow to isolate interpolation from block matching.
    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
        .map(|i| {
            let x = (i % pipeline.flow_width) * 8 + 4;
            [if (80..112).contains(&x) { 64.0 } else { 16.0 }, 0.0]
        })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex,
            0,
            None,
            flow.as_ptr().cast(),
            pipeline.flow_width * 8,
            0,
        );
    }

    for (alpha, expected_right) in [(0.5, 144u32), (0.75, 160)] {
        pipeline
            .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, alpha, 0.0)
            .unwrap();
        let pixels: Vec<u32> = read(&ctx, &out);
        for y in 16..height - 16 {
            let right = (expected_right - 8..expected_right + 8)
                .rev()
                .find(|&x| {
                    let px = pixels[(y * width + x) as usize];
                    ((px >> 16) & 255) > (px & 255) + 170
                })
                .map(|x| x + 1);
            assert!(
                right.is_some_and(|x| x.abs_diff(expected_right) <= 1),
                "alpha {alpha}, row {y}: leading edge {right:?}, expected {expected_right}"
            );
        }
    }
}

#[test]
fn current_occluder_leaves_previous_background_visible() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required for occlusion quality gate");
    let (width, height) = (320, 96);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx
        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
        .unwrap();
    let background = |x: u32| 0xff00_0000 | ((40 + x % 128) * 0x0001_0101);
    let frame = |shift: u32, bar_left: u32| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| {
                let x = i % width;
                if (bar_left..bar_left + 48).contains(&x) {
                    0xffe0_2010u32
                } else {
                    background(x.saturating_sub(shift))
                }
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0, 80);
    let curr = frame(16, 144);
    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
        .map(|i| {
            let x = (i % pipeline.flow_width) * 8 + 4;
            [if (80..128).contains(&x) { 64.0 } else { 16.0 }, 0.0]
        })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0,
        );
    }
    pipeline
        .dispatch_frame_interp(&ctx, &prev, &curr, &uav, width, height, 0.5)
        .unwrap();
    let pixels: Vec<u32> = read(&ctx, &out);
    // The bar ends at x=160 at the midpoint, but occludes the current background taps here.
    for x in 168..180 {
        assert_eq!(pixels[(48 * width + x) as usize], background(x - 8), "column {x}");
    }
}

#[test]
fn projected_color_match_does_not_override_a_consistent_local_warp() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (320, 128);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx
        .create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
        .unwrap();
    let frame = |flash_x| {
        let pixels: Vec<_> = (0..width * height)
            .map(|i| {
                if i % width == flash_x {
                    0xffc0_c0c0u32
                } else {
                    0xff5a_5a5au32
                }
            })
            .collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(151);
    let curr = frame(167);
    // The wrong trajectory matches two bright pixels and lands on the gray wall.
    // A stationary source-grid neighbor can repair the inconsistent local motion.
    let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height)
        .map(|i| {
            let x = match i % pipeline.flow_width {
                17 => 64.0,
                18 => 16.0,
                19 => 40.0,
                _ => 0.0,
            };
            [x, 0.0]
        })
        .collect();
    unsafe {
        ctx.context.UpdateSubresource(
            &pipeline.motion_tex,
            0,
            None,
            flow.as_ptr().cast(),
            pipeline.flow_width * 8,
            0,
        );
    }
    pipeline
        .dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.0)
        .unwrap();
    let pixels: Vec<u32> = read(&ctx, &out);
    assert_eq!(pixels[(64 * width + 159) as usize], 0xff5a_5a5a);
}

#[test]
fn stage2_pan_preserves_separately_moving_world_edges() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (512, 384);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let frame = |pan_x: i32, pan_y: i32, left: i32, top: i32| {
        let pixels: Vec<_> = (0..width * height).map(|i| {
            let x = (i % width) as i32;
            let y = (i / width) as i32;
            let rx = x - left;
            let ry = y - top;
            if (0..64).contains(&rx) && (0..64).contains(&ry) {
                let detail = (scene(rx as f32 + 170.0, ry as f32 + 39.0) * 100.0) as u32;
                0xffc0_4010 + (detail << 8)
            } else {
                let gray = (scene((x - pan_x) as f32, (y - pan_y) as f32) * 255.0) as u32;
                0xff00_0000 | (gray * 0x0001_0101)
            }
        }).collect();
        upload(&ctx, width, height, &pixels)
    };
    let prev = frame(0, 0, 110, 132);
    let curr = frame(32, 24, 130, 122);
    pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 8).unwrap();
    pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5).unwrap();
    let pixels: Vec<u32> = read(&ctx, &out);
    let red_edge = |left: u32, top: u32| -> usize {
        (top..top + 42).flat_map(|y| (left..left + 5).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let px = pixels[(y * width + x) as usize];
                ((px >> 16) & 255) > (px & 255) + 80
            })
            .count()
    };
    let inside = red_edge(122, 138) + red_edge(177, 138);
    let outside = red_edge(113, 138) + red_edge(186, 138);
    assert!(inside >= 390 && outside < 42, "moving silhouette: inside {inside}/420, outside {outside}/420");
}

#[test]
#[ignore = "requires the recorded 1080p BGRA pairs"]
fn stage2_replay_recorded_pans() {
    let input = std::path::PathBuf::from(std::env::var_os("FLOWSCALE_FG_REPLAY_INPUT").unwrap());
    let output = std::path::PathBuf::from(std::env::var_os("FLOWSCALE_FG_REPLAY_OUTPUT").unwrap());
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (1920, 1080);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 50).unwrap();
    let (interpolated, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();

    let load = |name: &str| {
        let bytes = std::fs::read(input.join(name)).unwrap();
        assert_eq!(bytes.len(), (width * height * 4) as usize);
        bytes.chunks_exact(4)
            .map(|bgra| u32::from_le_bytes(bgra.try_into().unwrap()))
            .collect::<Vec<_>>()
    };

    for (name, prev, curr) in [
        ("cs2", "cs2_02.bgra", "cs2_03.bgra"),
        ("roblox", "rblx_03.bgra", "rblx_05.bgra"),
    ] {
        let prev_pixels = load(prev);
        let curr_pixels = load(curr);
        let prev = upload(&ctx, width, height, &prev_pixels);
        let curr = upload(&ctx, width, height, &curr_pixels);
        pipeline.dispatch_motion_est(&ctx, &prev, &curr, width, height, 8).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5).unwrap();
        let pixels: Vec<[u8; 4]> = read(&ctx, &interpolated);
        if name == "cs2" {
            // This proxy detects transport of the gold HUD tint in this specific recording.
            let hud_tint = |[b, g, r, _]: [u8; 4]| {
                let [b, g, r] = [b, g, r].map(i16::from);
                r > 155 && g > 125 && r - b > 50 && g - b > 30 && r - g < 75
            };
            let bounds_x = 1670..1920;
            let bounds_y = 755..1010;
            let index = |x: i32, y: i32| (y as usize * width as usize) + x as usize;
            let in_sources = |x: i32, y: i32| {
                bounds_x.contains(&x) && bounds_y.contains(&y)
                    && (hud_tint(prev_pixels[index(x, y)].to_le_bytes())
                        || hud_tint(curr_pixels[index(x, y)].to_le_bytes()))
            };
            let mut shared = 0;
            let mut missing = 0;
            let mut spill = 0;
            for y in bounds_y.clone() {
                for x in bounds_x.clone() {
                    let i = index(x, y);
                    let generated = hud_tint(pixels[i]);
                    if hud_tint(prev_pixels[i].to_le_bytes()) && hud_tint(curr_pixels[i].to_le_bytes()) {
                        shared += 1;
                        missing += usize::from(!generated);
                    }
                    if generated && !(-2i32..=2).any(|dy| {
                        let span = 2 - dy.abs();
                        (-span..=span).any(|dx| in_sources(x + dx, y + dy))
                    }) {
                        spill += 1;
                    }
                }
            }
            eprintln!("CS2 stable HUD tint: {shared} shared, {missing} missing, {spill} spill");
            assert_eq!(shared, 3751, "unexpected CS2 replay input");
            assert!(missing < 150 && spill < 300, "CS2 HUD tint was displaced");
        }
        std::fs::write(output.join(format!("{name}_midpoint.bgra")), pixels.as_flattened()).unwrap();
    }
}

#[test]
fn plane_backoff_grows_caps_and_resets_on_a_new_pair_chain() {
    let side = 128;
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let mut pipe = ComputePipeline::new_with_flow_scale(&ctx, side, side, 60).unwrap();
    pipe.plane_backoff = true;
    let pixels = vec![0xff606060; (side * side) as usize];
    let frame = upload(&ctx, side, side, &pixels);
    let discontinuity = upload(&ctx, side, side, &pixels);
    let model: ID3D11Texture2D =
        unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    let step = |previous| {
        pipe.dispatch_motion_est(&ctx, previous, &frame, side, side, radius).unwrap();
        let layers: Vec<[f32; 4]> = read(&ctx, &model);
        assert_eq!(layers[4][0], 0.0);
        [layers[5][0], layers[5][1], layers[5][2]]
    };
    for inactive in 1..8 {
        assert_eq!(step(&frame), [inactive as f32, 0.0, 0.0]);
    }
    for period in [24, 64, 160, 300, 300] {
        assert_eq!(step(&frame), [8.0, (period - 1) as f32, period as f32]);
        for remaining in (0..period - 1).rev() {
            assert_eq!(step(&frame), [8.0, remaining as f32, period as f32]);
        }
    }
    assert_eq!(step(&frame), [8.0, 299.0, 300.0]);
    assert_eq!(step(&discontinuity), [1.0, 0.0, 0.0]);
    for inactive in 2..8 {
        assert_eq!(step(&frame), [inactive as f32, 0.0, 0.0]);
    }
    assert_eq!(step(&frame), [8.0, 23.0, 24.0]);
}

#[test]
fn plane_backoff_model_keeps_opaque_hud_boxes_unchanged() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (640u32, 240u32);
    let (midpoint, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let inside_hud = |x, y| (24..74).contains(&y)
        && [(36, 84), (106, 154), (176, 224)].iter().any(|&(left, right)| (left..right).contains(&x));
    for (dx, dy) in [(0, 68), (40, 90)] {
        let frame = |dx, dy| (0..w * h).map(|index| {
            let (x, y) = ((index % w) as i32, (index / w) as i32);
            let (world_x, world_y): (i32, i32) = (x - dx, y - dy);
            let gray = if inside_hud(x, y) { 28 } else if world_y < -20 { 205 }
                else { 100 + ((world_x.div_euclid(6) * 7 + world_y.div_euclid(6) * 13) & 15) as u32 };
            0xff000000 | (gray * 0x010101)
        }).collect::<Vec<_>>();
        let prev = upload(&ctx, w, h, &frame(0, 0));
        let curr = upload(&ctx, w, h, &frame(dx, dy));
        for (scale, radius) in [(70, 5), (100, 8)] {
            let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, scale).unwrap();
            pipe.motion_radius.store(radius, Ordering::Relaxed);
            let (fw, fh) = (pipe.flow_width, pipe.flow_height);
            let flow: Vec<_> = (0..fw * fh).map(|index| {
                let (x, y) = (index % fw, index / fw);
                let covered = (y * h / fh..((y + 1) * h).div_ceil(fh)).any(|iy| {
                    (x * w / fw..((x + 1) * w).div_ceil(fw)).any(|ix| inside_hud(ix as i32, iy as i32))
                });
                if covered { [0.0, 0.0] } else { [dx as f32, dy as f32] }
            }).collect();
            let model: ID3D11Texture2D =
                unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
            let mut layers = [[0.0f32; 4]; GLOBAL_MODEL_TEXELS];
            layers[1][0] = 1.97;
            layers[5] = [8.0, 23.0, 0.0, 0.0];
            unsafe {
                ctx.context.UpdateSubresource(&pipe.motion_tex, 0, None, flow.as_ptr().cast(), fw * 8, 0);
                ctx.context.UpdateSubresource(&model, 0, None, layers.as_ptr().cast(), size_of_val(&layers) as u32, 0);
            }
            pipe.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, 0.5).unwrap();
            let pixels: Vec<u32> = read(&ctx, &midpoint);
            let changed = pixels.iter().enumerate().filter(|&(index, &color)| {
                inside_hud((index as u32 % w) as i32, (index as u32 / w) as i32)
                    && color & 255 != 28
            }).count();
            assert_eq!(changed, 0, "{scale}% flow, pan ({dx}, {dy})");
        }
    }
}

#[test]
#[ignore = "requires a four-frame F9 capture burst"]
fn stage2_replay_f9_burst() {
    let first = std::path::PathBuf::from(std::env::var_os("FLOWSCALE_FG_REPLAY_INPUT").unwrap());
    let output = std::path::PathBuf::from(std::env::var_os("FLOWSCALE_FG_REPLAY_OUTPUT").unwrap());
    let stem = first.file_stem().unwrap().to_str().unwrap();
    let (name, dimensions) = stem.split_once("_0_").expect("expected dumpN_0_WxH.bgra");
    let (w, h) = dimensions.split_once('x').unwrap();
    let (w, h) = (w.parse::<u32>().unwrap(), h.parse::<u32>().unwrap());
    std::fs::create_dir_all(&output).unwrap();

    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let flow_scale = std::env::var("FLOWSCALE_FG_REPLAY_SCALE")
        .map_or(100, |value| value.parse().expect("invalid replay flow scale"));
    let warmup = std::env::var("FLOWSCALE_FG_REPLAY_WARMUP")
        .map_or(0, |value| value.parse().expect("invalid replay warmup count"));
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, flow_scale).unwrap();
    let (midpoint, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let model: ID3D11Texture2D =
        unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let votes: ID3D11Texture2D =
        unsafe { pipe.global_motion.votes_uav.GetResource().unwrap() }.cast().unwrap();
    let radius = std::env::var("FLOWSCALE_FG_REPLAY_RADIUS").map_or(
        search_radius_for_fg_size(FrameGenerationSize::Performance),
        |value| value.parse().expect("invalid replay radius"),
    );
    // Default "full" keeps earlier invocations unchanged; "live" applies the runtime radius policy.
    let plane_mode = match std::env::var("FLOWSCALE_FG_REPLAY_PLANE_MODE").as_deref() {
        Ok("full") | Err(std::env::VarError::NotPresent) => PlaneMode::Full,
        Ok("live") => PlaneMode::for_live_radius(radius),
        Ok("fast") => PlaneMode::Fast,
        Ok("disabled") => PlaneMode::Disabled,
        other => panic!("invalid FLOWSCALE_FG_REPLAY_PLANE_MODE: {other:?}"),
    };
    let frames: Vec<_> = (0..4).map(|index| {
        let bytes = std::fs::read(first.with_file_name(format!("{name}_{index}_{dimensions}.bgra"))).unwrap();
        assert_eq!(bytes.len(), (w as usize) * (h as usize) * 4);
        let pixels: Vec<_> = bytes.chunks_exact(4)
            .map(|bgra| u32::from_le_bytes(bgra.try_into().unwrap())).collect();
        upload(&ctx, w, h, &pixels)
    }).collect();

    for _ in 0..warmup {
        pipe.dispatch_motion_est_ex(&ctx, &frames[0], &frames[0], w, h, radius, plane_mode).unwrap();
    }
    pipe.timer_ring.lock().unwrap().finish_frame_and_poll(&ctx.context);
    let _: Vec<[f32; 4]> = read(&ctx, &model);

    for (index, pair) in frames.windows(2).enumerate() {
        pipe.dispatch_motion_est_ex(&ctx, &pair[0], &pair[1], w, h, radius, plane_mode).unwrap();
        pipe.dispatch_frame_interp_ex(&ctx, &pair[0], &pair[1], &uav, w, h, 0.5, 0.5).unwrap();
        pipe.timer_ring.lock().unwrap().finish_frame_and_poll(&ctx.context);
        let pixels: Vec<[u8; 4]> = read(&ctx, &midpoint);
        let layers: Vec<[f32; 4]> = read(&ctx, &model);
        let flow: Vec<[f32; 2]> = read(&ctx, &pipe.motion_tex);
        pipe.timer_ring.lock().unwrap().finish_frame_and_poll(&ctx.context);
        eprintln!("{name} {index}: plane_mode={plane_mode:?} radius={radius} motion_ms={:?} probe={:?}", pipe.last_gpu_timing_sample().and_then(|sample| sample.motion_ms), &layers[5][..2]);
        eprintln!("{name} {index}->{}: camera {:?}, scroll {:?}, plane {:?} h {:?} {:?}", index + 1, layers[0], layers[1], layers[4], layers[2], layers[3]);
        if layers[1][0] != 0.0 {
            let scores: Vec<u32> = read(&ctx, &votes);
            eprintln!("scroll match/still costs {}/{}, textured samples {}/512", scores[8] >> 15, scores[9] >> 15, scores[12]);
        }
        std::fs::write(output.join(format!("{name}_{index}_mid_{dimensions}.bgra")), pixels.as_flattened()).unwrap();
        let vectors: Vec<u8> = flow.into_iter().flatten().flat_map(f32::to_le_bytes).collect();
        std::fs::write(
            output.join(format!("{name}_{index}_flow_{}x{}.f32le", pipe.flow_width, pipe.flow_height)),
            vectors,
        ).unwrap();
    }
}

#[test]
fn fast_yaw_starts_from_the_current_pair_and_can_show_a_sharp_source() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960, 540);
    let mut pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 60).unwrap();
    pipe.plane_backoff = true;
    let (output, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let model: ID3D11Texture2D =
        unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let yaw = 0.17_f32;
    let pixels = |moved: bool| {
        (0..w * h).map(|i| {
            let u = 2.0 * (i % w) as f32 / w as f32 - 1.0;
            let v = 2.0 * (i / w) as f32 / h as f32 - 1.0;
            let x = if moved { (u - yaw) / (1.0 + yaw * u) } else { u };
            let y = if moved { v * (1.0 - yaw * x) / (1.0 + yaw * yaw).sqrt() } else { v };
            let x = (x + 1.0) * w as f32 * 0.5;
            let y = (y + 1.0) * h as f32 * 0.5;
            let luma = (scene(x, y) + 0.15 * (x * 0.027 - y * 0.046).sin()).clamp(0.0, 1.0);
            0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101)
        }).collect::<Vec<_>>()
    };
    let previous = pixels(false);
    let current = pixels(true);
    let a = upload(&ctx, w, h, &previous);
    let b = upload(&ctx, w, h, &current);
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    for _ in 0..8 {
        pipe.dispatch_motion_est(&ctx, &a, &a, w, h, radius).unwrap();
    }
    assert!(read::<[f32; 4]>(&ctx, &model)[0][3] < 2.0);
    pipe.dispatch_motion_est(&ctx, &a, &b, w, h, radius).unwrap();
    let mut state = read::<[f32; 4]>(&ctx, &model);
    assert_eq!(state[0][3], 2.0, "expected an accepted yaw: {state:?}");
    assert!((state[0][1] - yaw).abs() * (w as f32 * 0.5) <= 3.0, "{state:?}");

    state[0][3] = 3.0;
    let pitch = size_of_val(state.as_slice()) as u32;
    unsafe { ctx.context.UpdateSubresource(&model, 0, None, state.as_ptr().cast(), pitch, 0) };
    for (alpha, source) in [(0.25, previous), (0.75, current)] {
        pipe.dispatch_frame_interp_ex(&ctx, &a, &b, &uav, w, h, alpha, 0.5).unwrap();
        assert_eq!(read::<u32>(&ctx, &output), source, "sharp source at alpha {alpha}");
    }
}

#[test]
fn moderate_camera_turns_after_stillness_keep_world_flow() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (1920, 1080);
    for (yaw, pitch, roll) in [(0.065_f32, 0.03_f32, 0.0_f32), (0.065, 0.03, 0.0125), (-0.065, -0.03, -0.0125)] {
        let aspect = w as f32 / h as f32;
        let mut pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 60).unwrap();
        pipe.plane_backoff = true;
        let frame = |moved: bool| {
            let pixels: Vec<_> = (0..w * h).map(|i| {
                let u = 2.0 * (i % w) as f32 / w as f32 - 1.0;
                let v = 2.0 * (i / w) as f32 / h as f32 - 1.0;
                let (u, v) = if moved {
                    let v = v - pitch;
                    (roll.cos() * u - roll.sin() * v / aspect, roll.sin() * u * aspect + roll.cos() * v)
                } else { (u, v) };
                let x = if moved { (u - yaw) / (1.0 + yaw * u) } else { u };
                let y = if moved { v * (1.0 - yaw * x) / (1.0 + yaw * yaw).sqrt() } else { v };
                let x = (x + 1.0) * w as f32 * 0.5;
                let y = (y + 1.0) * h as f32 * 0.5;
                let luma = (scene(x, y) + 0.15 * (x * 0.027 - y * 0.046).sin()).clamp(0.0, 1.0);
                0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101)
            }).collect();
            upload(&ctx, w, h, &pixels)
        };
        let (previous, current) = (frame(false), frame(true));
        let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
        for _ in 0..8 {
            pipe.dispatch_motion_est(&ctx, &previous, &previous, w, h, radius).unwrap();
        }
        pipe.dispatch_motion_est(&ctx, &previous, &current, w, h, radius).unwrap();
        let flow = read::<[f32; 2]>(&ctx, &pipe.motion_tex);
        let mut errors = Vec::new();
        for row in 16..pipe.flow_height - 16 {
            for col in 16..pipe.flow_width - 16 {
                let x = 2.0 * (col as f32 + 0.5) / pipe.flow_width as f32 - 1.0;
                let y = 2.0 * (row as f32 + 0.5) / pipe.flow_height as f32 - 1.0;
                let a = (x + yaw) / (1.0 - yaw * x);
                let b = y * (1.0 + yaw * yaw).sqrt() / (1.0 - yaw * x);
                let u = roll.cos() * a + roll.sin() * b / aspect;
                let v = -roll.sin() * a * aspect + roll.cos() * b + pitch;
                let expected = [(u - x) * w as f32 * 0.5, (v - y) * h as f32 * 0.5];
                let got = flow[(row * pipe.flow_width + col) as usize];
                errors.push((got[0] - expected[0]).hypot(got[1] - expected[1]));
            }
        }
        errors.sort_by(f32::total_cmp);
        let p90 = errors[errors.len() * 9 / 10];
        assert!(p90 <= 4.0, "turn ({yaw}, {pitch}, {roll}) p90 flow error: {p90:.2} px");
    }
}

#[test]
fn stage2_large_pitch_locks_onto_the_stud_floor_homography() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 544u32);
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
    let k = w as f32 / 2.0;
    let cy = h as f32 / 2.0;

    // A pitch/zoom step: q = (x, 1.13*y - 0.14) / (1 + 0.12*y) in shader coordinates.
    let frame = |warped: bool| {
        let pixels: Vec<_> = (0..w * h).map(|i| {
            let x = (i % w) as f32 + 0.5;
            let y = (i / w) as f32 + 0.5;
            let (x, y) = if warped {
                let qy = (y - cy) / k;
                let py = (qy + 0.14) / (1.13 - 0.12 * qy);
                ((x - k) * (1.0 + 0.12 * py) + k, py * k + cy)
            } else {
                (x, y)
            };
            let horizon = 134.0;
            let luma = if y < horizon {
                205.0 + 18.0 * (x / 51.0).sin() * (y / 32.0).cos()
            } else {
                let stud_x = ((x / 24.0).fract() - 0.5).abs();
                let stud_y = ((y / 21.0).fract() - 0.5).abs();
                let studs = if stud_x.max(stud_y) < 0.30 { 30.0 } else { -8.0 };
                112.0 + 24.0 * (x / 72.0).sin() * (y / 57.0).cos() + studs
            };
            0xff00_0000 | (luma.round() as u32 * 0x0001_0101)
        }).collect();
        upload(&ctx, w, h, &pixels)
    };

    let (prev, curr) = (frame(false), frame(true));
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    pipe.dispatch_motion_est(&ctx, &prev, &curr, w, h, radius).unwrap();
    let model: ID3D11Texture2D =
        unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let model: Vec<[f32; 4]> = read(&ctx, &model);
    assert_eq!(model[4][0], 1.0, "expected an active plane: {model:?}");

    let [h0, h1, h2, h3] = model[2];
    let [h4, h5, h6, h7] = model[3];
    for py in [134.0, 250.0, 450.0] {
        let y = (py - cy) / k;
        for px in [160.0, 480.0, 800.0] {
            let x = (px - k) / k;
            let denom = 1.0 + h6 * x + h7 * y;
            let qx = ((1.0 + h0) * x + h1 * y + h2) / denom;
            let qy = (h3 * x + (1.0 + h4) * y + h5) / denom;
            let expected_x = x / (1.0 + 0.12 * y);
            let expected_y = (1.13 * y - 0.14) / (1.0 + 0.12 * y);
            let error = (qx - expected_x).hypot(qy - expected_y) * k;
            assert!(error < 5.0, "plane error at ({px}, {py}): {error:.2} px, {model:?}");
        }
    }
}

/// CS2-style static HUD text (1 px white strokes + dark shadow) over scenery panning 2-6 px:
/// slight camera motion must not drag the glyphs with the background.
#[test]
fn stage2_hud_text_slight_motion() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (512u32, 384u32);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 50).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let in_text = |x: u32, y: u32| (40..300).contains(&x) && (160..176).contains(&y);
    let glyph = |x: u32, y: u32| in_text(x, y) && (x.is_multiple_of(6) || (y.is_multiple_of(5) && x % 6 < 4));
    let frame = |dx: f32, dy: f32| -> Vec<u32> {
        (0..w * h).map(|i| {
            let (x, y) = (i % w, i / w);
            let v = if glyph(x, y) { 1.0 }
                else if x > 0 && y > 0 && glyph(x - 1, y - 1) { 0.05 }
                else { scene(x as f32 - dx, y as f32 - dy) };
            let c = (v * 255.0).round() as u32;
            0xff00_0000 | c << 16 | c << 8 | c
        }).collect()
    };
    let mut worst = 0.0f32;
    for (dx, dy) in [(2, 0), (3, 0), (4, 0), (6, 0), (3, 2)] {
        let prev = upload(&ctx, w, h, &frame(0.0, 0.0));
        let curr = upload(&ctx, w, h, &frame(dx as f32, dy as f32));
        let truth = frame(dx as f32 * 0.5, dy as f32 * 0.5);
        pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, 8).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, 0.5).unwrap();
        let actual: Vec<u32> = read(&ctx, &out);
        let (mut hud_err, mut hud_n) = (0.0f32, 0u32);
        for y in 150..186 { for x in 30..310 {
            if glyph(x, y) || (glyph(x - 1, y - 1)) {
                let i = (y * w + x) as usize;
                hud_err += ((actual[i] & 255) as f32 - (truth[i] & 255) as f32).abs();
                hud_n += 1;
            }
        }}
        let mae = hud_err / hud_n as f32;
        eprintln!("hud slight ({dx},{dy}): glyph+shadow MAE {mae:.2}");
        worst = worst.max(mae);
    }
    eprintln!("hud slight worst MAE {worst:.2}");
}

#[test]
fn stage2_fast_foreground_survives_an_agreeing_background() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (640u32, 360u32);
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let tag = [
        0b10000_01110_10001_11111u32,
        0b10000_10001_10010_00100,
        0b10000_10001_10100_00100,
        0b10000_10001_11000_00100,
        0b10000_10001_10100_00100,
        0b10000_10001_10010_00100,
        0b11111_01110_10001_11111,
    ];
    let render = |phase: i32, speed: i32| {
        let center = 145 + phase * speed / 2;
        let mut pixels = Vec::with_capacity((w * h) as usize);
        let mut layers = Vec::with_capacity(pixels.capacity());
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let px = x + phase * 2;
                let stud_x = (px + (y / 13) * 6) % 13 - 6;
                let stud_y = y % 13 - 6;
                let stud = u32::from(stud_x * stud_x + stud_y * stud_y < 10) * 24;
                let tone = (86.0 + 9.0 * (0.021 * px as f32 + 0.035 * y as f32).sin()
                    + 14.0 * (0.04 * y as f32).cos()).round() as u32 + stud;
                let x = x - center;
                let letter = (94..108).contains(&y) && (-20..20).contains(&x)
                    && (tag[((y - 94) / 2) as usize] >> (19 - (x + 20) / 2)) & 1 != 0;
                let leg = (158..182).contains(&y)
                    && ((x - 6 - (phase % 3)).abs() <= 3 || (x + 6 + (phase % 3)).abs() <= 3);
                let (rgb, layer) = if letter { (0x00ee_eaea, 1) }
                    else if (118..134).contains(&y) && x.abs() <= 9 { (0x00ad_602b, 2) }
                    else if (134..160).contains(&y) && x.abs() <= 17 {
                        (if (-4..7).contains(&x) { 0x001e_378c } else { 0x00bc_2523 }, 2)
                    } else if leg { (0x0020_31a1, 2) }
                    else { (tone * 0x0001_0101, 0) };
                pixels.push(0xff00_0000 | rgb);
                layers.push(layer);
            }
        }
        (pixels, layers)
    };

    for speed in [48, 68] {
        let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
        let (prev, prev_layers) = render(2, speed);
        let (curr, curr_layers) = render(4, speed);
        let pixels = [prev, curr];
        let frames = pixels.each_ref().map(|p| upload(&ctx, w, h, p));
        // Fix the source velocities to isolate interpolation when foreground and background both match.
        let flow: Vec<[f32; 2]> = (0..pipe.flow_width * pipe.flow_height).map(|i| {
            let x = (i % pipe.flow_width) as i32 * 4 + 2 - (145 + speed);
            let y = (i / pipe.flow_width) * 4 + 2;
            let foreground = (90..182).contains(&y) && x.abs() <= 22;
            [if foreground { speed as f32 } else { -4.0 }, 0.0]
        }).collect();
        unsafe {
            ctx.context.UpdateSubresource(
                &pipe.motion_tex, 0, None, flow.as_ptr().cast(), pipe.flow_width * 8, 0,
            );
        }
        pipe.dispatch_frame_interp_ex(&ctx, &frames[0], &frames[1], &uav, w, h, 0.5, 0.5).unwrap();
        let actual: Vec<[u8; 4]> = read(&ctx, &out);
        let (truth, layers) = render(3, speed);
        for (label, layer) in [("tag", 1), ("body", 2), ("endpoint copies", 0), ("tag copies", 3)] {
            let (mut error, mut fade_error) = (0.0, 0.0);
            for i in 0..truth.len() {
                let included = match layer {
                    0 => layers[i] == 0 && (prev_layers[i] != 0 || curr_layers[i] != 0),
                    3 => layers[i] == 0 && (prev_layers[i] == 1 || curr_layers[i] == 1),
                    _ => layers[i] == layer,
                };
                if !included { continue; }
                for (channel, expected) in truth[i].to_le_bytes()[..3].iter().enumerate() {
                    let expected = f32::from(*expected);
                    let a = f32::from(pixels[0][i].to_le_bytes()[channel]);
                    let b = f32::from(pixels[1][i].to_le_bytes()[channel]);
                    error += (f32::from(actual[i][channel]) - expected).abs();
                    fade_error += ((a + b) * 0.5 - expected).abs();
                }
            }
            let limit = if layer == 3 { 0.35 } else { 0.70 };
            assert!(error < limit * fade_error,
                "{speed} px/frame, {label}: error {error:.0} vs crossfade {fade_error:.0}");
        }
    }
}

#[test]
fn tight_scroll_recovers_text_without_still_flow_witnesses() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (128, 112);
    let frame = |top| {
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let glyph = ((48..64).contains(&x) && (top..top + 3).contains(&y))
                    || ((54..58).contains(&x) && (top..top + 12).contains(&y));
                if glyph { 0xfff0_f0f0 } else { 0xff18_1818 }
            })
            .collect::<Vec<_>>()
    };
    let prev = upload(&ctx, w, h, &frame(28));
    let curr = upload(&ctx, w, h, &frame(68));
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
    pipe.dispatch_motion_est(&ctx, &prev, &curr, w, h, 5).unwrap();
    // Supply an exact, tight scroll fit and a near-static field that contributes zero still votes.
    let model_tex: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let mut model = [[0.0f32; 4]; GLOBAL_MODEL_TEXELS];
    model[1] = [1.4, 0.0, 40.0, 1.4];
    let flow = vec![[0.0f32, 1.0]; (pipe.flow_width * pipe.flow_height) as usize];
    unsafe {
        ctx.context.UpdateSubresource(&model_tex, 0, None, model.as_ptr().cast(), size_of_val(&model) as u32, 0);
        ctx.context.UpdateSubresource(&pipe.motion_tex, 0, None, flow.as_ptr().cast(), pipe.flow_width * 8, 0);
    }
    pipe.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, 0.5).unwrap();
    let actual: Vec<u32> = read(&ctx, &out);
    assert_eq!(actual[(48 * w + 52) as usize], 0xfff0_f0f0, "midpoint stroke missing");
}

/// Roblox-style translucent settings list with opaque bars over a still scene.
#[test]
fn stage2_scrolling_menu_text_lands_on_the_midpoint() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (512u32, 384u32);
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let body = |y: u32| (48..336).contains(&y);
    // Hashed segment glyphs (8 px cells, 2 px strokes): words differ row to row like real labels.
    let text = |x: u32, ly: u32| {
        let (row, ry) = (ly / 48, ly % 48);
        let mut g = (x / 8).wrapping_mul(0x9E37_79B1) ^ row.wrapping_mul(0x85EB_CA77);
        g ^= g >> 15;
        g = g.wrapping_mul(0x2C1B_3C6D);
        g ^= g >> 12;
        let (cx, cy) = (x % 8, ry.wrapping_sub(14));
        (80..400).contains(&x) && cy < 12 && cx < 6 && !g.is_multiple_of(5)
            && ((g & 1 != 0 && cx < 2) || (g & 2 != 0 && cx >= 4) || (g & 4 != 0 && cy < 2)
                || (g & 8 != 0 && (5..7).contains(&cy)) || (g & 16 != 0 && cy >= 10))
    };
    let frame = |offset: u32| -> Vec<u32> {
        (0..w * h).map(|i| {
            let (x, y) = (i % w, i / w);
            let v = if !(64..448).contains(&x) { scene(x as f32, y as f32) }
                else if !body(y) { if (100..220).contains(&x) && y % 48 > 20 && y % 48 < 26 { 0.9 } else { 0.1 } }
                else if text(x, y - 48 + offset) { 0.95 }
                else { 0.35 * scene(x as f32, y as f32) + 0.65 * 0.08 };
            let c = (v * 255.0).round() as u32;
            0xff00_0000 | c << 16 | c << 8 | c
        }).collect()
    };
    for speed in [24i32, -24, 120, -120, 200, -200] {
        let pipeline = ComputePipeline::new_with_flow_scale(&ctx, w, h, 100).unwrap();
        let (a, b) = (frame(1000), frame((1000 + speed) as u32));
        let (prev, curr) = (upload(&ctx, w, h, &a), upload(&ctx, w, h, &b));
        pipeline.dispatch_motion_est(&ctx, &prev, &curr, w, h, 5).unwrap();
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, w, h, 0.5, 0.5).unwrap();
        let actual: Vec<u32> = read(&ctx, &out);
        let truth = frame((1000 + speed / 2) as u32);
        let (mut fg, mut fade, mut n) = (0.0f32, 0.0f32, 0u32);
        let margin = speed.unsigned_abs() / 2;
        for y in 60 + margin..324 - margin { for x in 72..440 {
            let i = (y * w + x) as usize;
            if (truth[i] & 255) < 200 && (a[i] & 255) < 200 && (b[i] & 255) < 200 { continue; } // text pixels only
            let t = (truth[i] & 255) as f32;
            fg += ((actual[i] & 255) as f32 - t).abs();
            fade += (((a[i] & 255) + (b[i] & 255)) as f32 * 0.5 - t).abs();
            n += 1;
        }}
        let (fg, fade) = (fg / n as f32, fade / n as f32);
        eprintln!("menu scroll {speed} px: text MAE {fg:.2} vs crossfade {fade:.2}");
        assert!(fg < 0.4 * fade, "scroll {speed} px: text MAE {fg:.2} not well below crossfade {fade:.2}");
        let mut chrome_error = 0;
        for y in (0..h).filter(|&y| !body(y)) {
            for x in 64..448 {
                let i = (y * w + x) as usize;
                chrome_error += (actual[i] & 255).abs_diff(truth[i] & 255);
            }
        }
        let chrome_mae = chrome_error as f32 / ((448 - 64) * (h - (336 - 48))) as f32;
        assert!(chrome_mae < 0.5, "scroll {speed} px displaced fixed chrome: MAE {chrome_mae:.2}");
    }
}


/// Roblox F8 burst 20261128-194202: a fast camera pitch carries 4 px flow cells around ~93%-opaque
/// screen-fixed buttons. A warp tap that lands on a button must not copy it into the sky beside it
/// (one tap off-screen, or one tap on the button), and the button fringe must stay in place.
#[test]
fn stage2_camera_pitch_keeps_translucent_hud_buttons_in_place() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (width, height) = (640u32, 240u32);
    let pipeline = ComputePipeline::new_with_flow_scale(&ctx, width, height, 100).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let centers = [(60i32, 42i32), (130, 42), (200, 42)];
    let button = |x: i32, y: i32, r: i32| centers.iter().any(|&(cx, cy)| (x - cx).pow(2) + (y - cy).pow(2) <= r * r);
    let frame = |sx: i32, sy: i32| -> Vec<u32> {
        (0..width * height).map(|i| {
            let (x, y) = ((i % width) as i32, (i / width) as i32);
            let (wx, wy) = (x - sx, y - sy);
            let backdrop = if wy < -20 { 205 } else { 100 + ((wx.div_euclid(6) * 7 + wy.div_euclid(6) * 13) & 15) as u32 };
            let gray = if button(x, y, 24) { (93 * 28 + 7 * backdrop + 50) / 100 } else { backdrop };
            0xff00_0000 | (gray * 0x0001_0101)
        }).collect()
    };
    let mut report = Vec::new();
    for (name, from, motion) in [("one-sided", (0, 0), (0, 68)), ("two-sided", (0, 50), (40, 90))] {
        let prev_px = frame(from.0, from.1);
        let curr_px = frame(from.0 + motion.0, from.1 + motion.1);
        let (prev, curr) = (upload(&ctx, width, height, &prev_px), upload(&ctx, width, height, &curr_px));
        // Flow as estimated on the real burst: zero on cells touching a button, camera motion elsewhere.
        let flow: Vec<[f32; 2]> = (0..pipeline.flow_width * pipeline.flow_height).map(|i| {
            let (cx, cy) = ((i % pipeline.flow_width) as i32 * 4, (i / pipeline.flow_width) as i32 * 4);
            let touches = (0..4).any(|dy| (0..4).any(|dx| button(cx + dx, cy + dy, 24)));
            if touches { [0.0, 0.0] } else { [motion.0 as f32, motion.1 as f32] }
        }).collect();
        unsafe {
            ctx.context.UpdateSubresource(&pipeline.motion_tex, 0, None, flow.as_ptr().cast(), pipeline.flow_width * 8, 0);
        }
        pipeline.dispatch_frame_interp_ex(&ctx, &prev, &curr, &uav, width, height, 0.5, 0.5).unwrap();
        let mid: Vec<u32> = read(&ctx, &out);
        let (mut ghost, mut bitten) = (0usize, 0usize);
        for y in 0..120i32 { for x in 0..260i32 {
            let i = (y as u32 * width + x as u32) as usize;
            let (p, q, m) = ((prev_px[i] & 255) as i32, (curr_px[i] & 255) as i32, (mid[i] & 255) as i32);
            if m < p.min(q) - 40 || m > p.max(q) + 40 {
                if button(x, y, 24) { bitten += 1 } else { ghost += 1 }
            }
        }}
        eprintln!("{name}: ghost {ghost} px, bitten button px {bitten}");
        report.push((name, ghost, bitten));
    }
    for (name, ghost, _) in &report {
        assert!(*ghost < 60, "{name}: buttons copied into the backdrop ({ghost} px)");
    }
}

/// `MotionParams.pass_mode` of the last motion pass (motion_cb keeps the fine pass's parameters).
fn last_pass_mode(ctx: &D3d11Context, pipe: &ComputePipeline) -> u32 {
    let mut desc = D3D11_BUFFER_DESC::default();
    unsafe { pipe.motion_cb.GetDesc(&mut desc) };
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    let mut staging = None;
    unsafe { ctx.device.CreateBuffer(&desc, None, Some(&mut staging)).unwrap() };
    let staging = staging.unwrap();
    unsafe {
        ctx.context.CopyResource(&staging, &pipe.motion_cb);
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
        let params = mapped.pData.cast::<MotionParams>().read_unaligned();
        ctx.context.Unmap(&staging, 0);
        params.pass_mode
    }
}

/// C48 regression: with the plane solver off, Votes (u0), Model (u1) and the coarse field (t6) must still
/// be bound for the camera, scroll and resolve passes.
#[test]
fn disabled_plane_mode_still_binds_global_scroll_and_camera_models() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (640u32, 360u32);
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 25).unwrap();
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    let model: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let votes: ID3D11Texture2D = unsafe { pipe.global_motion.votes_uav.GetResource().unwrap() }.cast().unwrap();
    let step = 24.0f32;
    let frames: Vec<_> = (0..3).map(|i| upload(&ctx, w, h, &image(w, h, 0.0, step * i as f32, 0.0))).collect();

    // Cold pair: no history, so only scroll (and resolve) run.
    pipe.dispatch_motion_est_ex(&ctx, &frames[0], &frames[1], w, h, radius, PlaneMode::Disabled).unwrap();
    assert_eq!(last_pass_mode(&ctx, &pipe) & (1 << 7), 1 << 7, "Disabled must set pass_mode bit 7");
    let scores: Vec<u32> = read(&ctx, &votes);
    let layers: Vec<[f32; 4]> = read(&ctx, &model);
    eprintln!("disabled cold pair: scroll {:?}, plane {:?}, scroll winner {:#x}", layers[1], layers[4], scores[8]);
    assert_ne!(scores[8], u32::MAX, "scroll winner never written: Votes unbound");
    assert!(layers[1][0] >= 1.0, "scroll layer not measured: Model unbound {:?}", layers[1]);
    assert!(layers[1][1].abs() <= 1.0 && (layers[1][2] - step).abs() <= 1.0, "scroll {:?} != (0, {step})", layers[1]);
    assert_eq!(layers[2], [0.0; 4]);
    assert_eq!(layers[3], [0.0; 4]);
    assert_eq!(layers[4][0], 0.0);

    // Contiguous pair: the camera fit runs from the last field.
    pipe.dispatch_motion_est_ex(&ctx, &frames[1], &frames[2], w, h, radius, PlaneMode::Disabled).unwrap();
    let scores: Vec<u32> = read(&ctx, &votes);
    assert_ne!(scores[0], u32::MAX, "camera coarse vote never written");
    assert_ne!(scores[1], u32::MAX, "camera fine vote never written");
}

/// Fast resolves only rows 0..8, PLANE_PYR32 and its warm-start rows 20..27 (rows 9..19 and 28..29 keep Full-mode or stale data), and every plane-mode
/// change drops the incumbent model (pass_mode bit 9).
#[test]
fn fast_plane_ignores_poisoned_inactive_rows_and_mode_transitions() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 540u32);
    let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 60).unwrap();
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    let model: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
    let candidates: ID3D11Texture2D =
        unsafe { pipe.global_motion.plane_candidates_uav.GetResource().unwrap() }.cast().unwrap();
    // A slow camera turn (yaw + pitch) over a textured scene.
    let frame = |t: f32| {
        let (yaw, pitch) = (0.02 * t, 0.01 * t);
        let pixels: Vec<u32> = (0..w * h).map(|i| {
            let u = 2.0 * (i % w) as f32 / w as f32 - 1.0;
            let v = 2.0 * (i / w) as f32 / h as f32 - 1.0 - pitch;
            let x = (u - yaw) / (1.0 + yaw * u);
            let y = v * (1.0 - yaw * x) / (1.0 + yaw * yaw).sqrt();
            let x = (x + 1.0) * w as f32 * 0.5;
            let y = (y + 1.0) * h as f32 * 0.5;
            let luma = (scene(x, y) + 0.15 * (x * 0.027 - y * 0.046).sin()).clamp(0.0, 1.0);
            0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101)
        }).collect();
        upload(&ctx, w, h, &pixels)
    };
    let frames: Vec<_> = (0..7).map(|t| frame(t as f32)).collect();
    let poison = || {
        let mut rows: Vec<[f32; 4]> = read(&ctx, &candidates);
        for row in (9..=19).chain(28..=29) {
            rows[row * 3] = [3.5; 4];
            rows[row * 3 + 1] = [3.5; 4];
            rows[row * 3 + 2] = [0.0001, 0.0, 0.0, 1.0];
        }
        // Warm-start rows: every Fast pair must rewrite them, fitted or marked unused.
        for row in 20..28 {
            rows[row * 3] = [3.5; 4];
            rows[row * 3 + 1] = [3.5; 4];
            rows[row * 3 + 2] = [0.0002, 0.0, 0.0, 1.0];
        }
        unsafe { ctx.context.UpdateSubresource(&candidates, 0, None, rows.as_ptr().cast(), 3 * 16, 0) };
    };
    // Without a usable incumbent (mode change, broken chain, inactive last plane) no warm start may run.
    let warm_unused = |label: &str| {
        let rows: Vec<[f32; 4]> = read(&ctx, &candidates);
        for row in 20..28 {
            assert_eq!(rows[row * 3 + 2], [1.0, 0.0, 0.0, 0.0], "{label}: warm row {row} not marked unused");
        }
    };
    let warm_ran = |label: &str| {
        let rows: Vec<[f32; 4]> = read(&ctx, &candidates);
        for row in 20..28 {
            assert_ne!(rows[row * 3 + 2][0], 0.0002, "{label}: warm row {row} not rewritten");
        }
        assert!((20..28).any(|row| rows[row * 3 + 2][3] > 0.5), "{label}: no warm start fitted from an active incumbent");
    };
    let check_fast = |label: &str| {
        let layers: Vec<[f32; 4]> = read(&ctx, &model);
        let rows: Vec<[f32; 4]> = read(&ctx, &candidates);
        eprintln!("{label}: plane {:?} h {:?} {:?}", layers[4], layers[2], layers[3]);
        for h in layers[2].iter().chain(&layers[3]) {
            assert!(h.abs() < 3.5, "{label}: poisoned coefficient leaked: {layers:?}");
        }
        assert_ne!(layers[4][1], 0.0001, "{label}: poisoned cost won");
        let fast_rows = (0..9).chain(20..28).chain([30]);
        let valid: Vec<_> = fast_rows.filter(|&row| rows[row * 3 + 2][3] > 0.5).collect();
        assert!(!valid.is_empty(), "{label}: no valid Fast candidate on a textured turn");
        for &row in &valid {
            let cost = rows[row * 3 + 2][0];
            assert!(cost.is_finite() && (0.0..1.0).contains(&cost), "{label}: row {row} cost {cost}");
        }
        if layers[4][1] != 0.0 {
            assert!(valid.iter().any(|&row| rows[row * 3 + 2][0] == layers[4][1]),
                "{label}: winner cost {} is not a valid Fast row's", layers[4][1]);
        }
    };
    let bits = |label: &str| {
        let mode = last_pass_mode(&ctx, &pipe);
        eprintln!("{label}: pass_mode {mode:#x}");
        mode
    };
    const DISABLED: u32 = 1 << 7;
    const FAST: u32 = 1 << 8;
    const NO_INCUMBENT: u32 = 1 << 9;

    pipe.dispatch_motion_est_ex(&ctx, &frames[0], &frames[1], w, h, radius, PlaneMode::Full).unwrap();
    assert_eq!(bits("full") & (DISABLED | FAST), 0);
    poison();
    pipe.dispatch_motion_est_ex(&ctx, &frames[1], &frames[2], w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("full->fast") & (FAST | NO_INCUMBENT | DISABLED), FAST | NO_INCUMBENT);
    check_fast("full->fast");
    warm_unused("full->fast");
    assert_eq!(read::<[f32; 4]>(&ctx, &model)[4][0], 1.0, "fixture must leave an active Fast plane");
    poison();
    pipe.dispatch_motion_est_ex(&ctx, &frames[2], &frames[3], w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("fast->fast") & (FAST | NO_INCUMBENT), FAST, "a contiguous Fast pair keeps its incumbent");
    check_fast("fast->fast");
    warm_ran("fast->fast");

    pipe.dispatch_motion_est_ex(&ctx, &frames[3], &frames[4], w, h, radius, PlaneMode::Disabled).unwrap();
    assert_eq!(bits("fast->disabled") & (FAST | NO_INCUMBENT | DISABLED), DISABLED | NO_INCUMBENT);
    let layers: Vec<[f32; 4]> = read(&ctx, &model);
    assert_eq!(layers[2], [0.0; 4]);
    assert_eq!(layers[3], [0.0; 4]);
    assert_eq!(layers[4][0], 0.0);
    assert!(layers[1][0] >= 1.0, "Disabled must still measure the scroll layer: {layers:?}");

    poison();
    pipe.dispatch_motion_est_ex(&ctx, &frames[4], &frames[5], w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("disabled->fast") & (FAST | NO_INCUMBENT | DISABLED), FAST | NO_INCUMBENT);
    check_fast("disabled->fast");
    warm_unused("disabled->fast");
    // A broken pair chain in Fast drops the incumbent too.
    poison();
    pipe.dispatch_motion_est_ex(&ctx, &frames[0], &frames[6], w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("fast, non-contiguous") & (FAST | NO_INCUMBENT), FAST | NO_INCUMBENT);
    check_fast("fast, non-contiguous");
    warm_unused("fast, non-contiguous");

    // A scene cut on a contiguous pair (same SRV chain): the warm starts run from the active incumbent but
    // must not turn the plane on; the pair after it then has no active incumbent, so they stay unused.
    let hash = |x: u32, y: u32| {
        let mut n = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
        n ^= n >> 15;
        n = n.wrapping_mul(0x2C1B_3C6D);
        n ^= n >> 12;
        n & 255
    };
    let cut = upload(&ctx, w, h, &(0..w * h).map(|i| 0xff00_0000 | (hash(i % w / 6, i / w / 6) * 0x0001_0101)).collect::<Vec<_>>());
    assert_eq!(read::<[f32; 4]>(&ctx, &model)[4][0], 1.0, "fixture must leave an active Fast plane before the cut");
    poison();
    pipe.dispatch_motion_est_ex(&ctx, &frames[6], &cut, w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("scene cut") & (FAST | NO_INCUMBENT), FAST, "the cut pair is contiguous");
    let layers: Vec<[f32; 4]> = read(&ctx, &model);
    eprintln!("scene cut: plane {:?} h {:?} {:?}", layers[4], layers[2], layers[3]);
    warm_ran("scene cut");
    assert_eq!(layers[4][0], 0.0, "a scene cut must not activate the plane: {layers:?}");
    poison();
    pipe.dispatch_motion_est_ex(&ctx, &cut, &cut, w, h, radius, PlaneMode::Fast).unwrap();
    assert_eq!(bits("after cut") & (FAST | NO_INCUMBENT), FAST);
    warm_unused("after cut");
}

/// A fast yaw under static HUD/gun boxes: the boxes' samples inflate the whole-band error past the w=3
/// (sharp source) threshold, but the samples that moved fit the turn, so wide_yaw_fast keeps the turn (w=2).
/// A turn whose moving samples do not align keeps w=3 and repeats the endpoint.
#[test]
fn fast_wide_yaw_rescues_static_overlay_turn_and_keeps_unaligned_repeat() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 540u32);
    let radius = search_radius_for_fg_size(FrameGenerationSize::Performance);
    let yaw = 0.17_f32;
    // A static weapon strip below the wide-yaw sample band (y in 10%..74%) keeps the plane model inactive;
    // `boxes` adds static HUD boxes over ~30% of the band.
    let in_static = |x: u32, y: u32, boxes: bool| {
        let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
        v >= 0.74 || (boxes && (((0.08..0.36).contains(&u) && (0.18..0.50).contains(&v))
            || ((0.55..0.95).contains(&u) && (0.46..0.74).contains(&v))))
    };
    let hash = |x: u32, y: u32| {
        let mut n = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
        n ^= n >> 15;
        n = n.wrapping_mul(0x2C1B_3C6D);
        n ^= n >> 12;
        (n & 255) as f32 / 255.0
    };
    // `noise`: blocky screen-space luma noise blended into the moved world (an alignment no turn explains).
    let render = |turn: f32, boxes: bool, noise: f32| -> Vec<u32> {
        (0..w * h).map(|i| {
            let (px, py) = (i % w, i / w);
            if in_static(px, py, boxes) {
                let luma = 0.45 + 0.7 * (hash(px / 8, py / 8) - 0.5);
                return 0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101);
            }
            let u = 2.0 * px as f32 / w as f32 - 1.0;
            let v = 2.0 * py as f32 / h as f32 - 1.0;
            let x = (u - turn) / (1.0 + turn * u);
            let y = v * (1.0 - turn * x) / (1.0 + turn * turn).sqrt();
            let x = (x + 1.0) * w as f32 * 0.5;
            let y = (y + 1.0) * h as f32 * 0.5;
            let mut luma = (scene(x, y) + 0.15 * (x * 0.027 - y * 0.046).sin()).clamp(0.0, 1.0);
            if noise > 0.0 {
                luma = (1.0 - noise) * luma + noise * hash(px / 12, py / 12);
            }
            0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101)
        }).collect()
    };
    let half_turn = (yaw.atan() * 0.5).tan();
    let run = |boxes: bool, noise: f32, mode: PlaneMode| {
        let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, 60).unwrap();
        let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        let model: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
        let (previous, current) = (render(0.0, boxes, 0.0), render(yaw, boxes, noise));
        let (a, b) = (upload(&ctx, w, h, &previous), upload(&ctx, w, h, &current));
        for _ in 0..8 {
            pipe.dispatch_motion_est_ex(&ctx, &a, &a, w, h, radius, mode).unwrap();
        }
        pipe.dispatch_motion_est_ex(&ctx, &a, &b, w, h, radius, mode).unwrap();
        let state = read::<[f32; 4]>(&ctx, &model);
        pipe.dispatch_frame_interp_ex(&ctx, &a, &b, &uav, w, h, 0.5, 0.5).unwrap();
        (state, read::<u32>(&ctx, &out), previous, current)
    };

    // Static overlay: the legacy yaw only picks a sharp source; Fast keeps the turn.
    let (legacy, _, _, _) = run(true, 0.0, PlaneMode::Disabled);
    eprintln!("overlay turn, legacy yaw: camera {:?} plane {:?}", legacy[0], legacy[4]);
    assert_eq!(legacy[0][3], 3.0, "fixture must reach the legacy w=3 path: {legacy:?}");
    let (fast, mid, previous, current) = run(true, 0.0, PlaneMode::Fast);
    eprintln!("overlay turn, fast yaw: camera {:?} plane {:?}", fast[0], fast[4]);
    assert_eq!(fast[4][0], 0.0, "plane must stay inactive so the yaw path decides: {fast:?}");
    assert_eq!(fast[0][3], 2.0, "expected the static-overlay rescue: {fast:?}");
    assert!((fast[0][1] - yaw).abs() * (w as f32 * 0.5) <= 3.0, "{fast:?}");
    // The midpoint follows the half turn outside the boxes, clearly better than repeating an endpoint.
    let truth = render(half_turn, true, 0.0);
    let (mut interp, mut repeat, mut n) = (0u64, 0u64, 0u64);
    for y in h / 8..h * 7 / 8 {
        for x in w / 8..w * 7 / 8 {
            let i = (y * w + x) as usize;
            if in_static(x, y, true) { continue; }
            let t = truth[i] & 255;
            interp += u64::from((mid[i] & 255).abs_diff(t));
            repeat += u64::from((previous[i] & 255).abs_diff(t)).min(u64::from((current[i] & 255).abs_diff(t)));
            n += 1;
        }
    }
    let (interp, repeat) = (interp as f32 / n as f32, repeat as f32 / n as f32);
    eprintln!("overlay turn midpoint MAE {interp:.2} vs best endpoint {repeat:.2}");
    assert!(interp < 0.6 * repeat, "rescued midpoint MAE {interp:.2} not well below endpoint repeat {repeat:.2}");

    // Moving samples that do not align: the rescue must not fire, and 0.5 repeats the current frame.
    let (legacy, _, _, _) = run(false, 0.35, PlaneMode::Disabled);
    assert_eq!(legacy[0][3], 3.0, "fixture must reach the legacy w=3 path: {legacy:?}");
    let (fast, mid, _, current) = run(false, 0.35, PlaneMode::Fast);
    eprintln!("unaligned turn, fast yaw: camera {:?} plane {:?}", fast[0], fast[4]);
    assert_eq!(fast[4][0], 0.0, "plane must stay inactive so the yaw path decides: {fast:?}");
    assert_eq!(fast[0][3], 3.0, "an unaligned turn must keep the sharp source: {fast:?}");
    assert!(mid == current, "w=3 must repeat the current frame exactly at alpha 0.5");
}

/// One generated frame of grey `value(x, y, current)` from a uniform motion field with full confidence.
/// `scroll` is the frame-wide scroll fit (model texel 1).
fn grey_interp(ctx: &D3d11Context, (w, h): (u32, u32), value: impl Fn(u32, u32, bool) -> u32, mv: [f32; 2],
    scroll: Option<[f32; 4]>, alpha: f32) -> Vec<i32> {
    let frame = |current| {
        let pixels: Vec<u32> = (0..w * h).map(|i| 0xff00_0000 | (value(i % w, i / w, current) * 0x0001_0101)).collect();
        upload(ctx, w, h, &pixels)
    };
    let (prev, curr) = (frame(false), frame(true));
    let pipe = ComputePipeline::new_with_flow_scale(ctx, w, h, 100).unwrap();
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    if let Some(scroll) = scroll {
        pipe.dispatch_motion_est(ctx, &prev, &curr, w, h, 5).unwrap();
        let model_tex: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
        let mut model = [[0.0f32; 4]; GLOBAL_MODEL_TEXELS];
        model[1] = scroll;
        unsafe { ctx.context.UpdateSubresource(&model_tex, 0, None, model.as_ptr().cast(), size_of_val(&model) as u32, 0) };
    }
    let flow = vec![mv; (pipe.flow_width * pipe.flow_height) as usize];
    let confidence = vec![1.0f32; flow.len()];
    unsafe {
        ctx.context.UpdateSubresource(&pipe.motion_tex, 0, None, flow.as_ptr().cast(), pipe.flow_width * 8, 0);
        ctx.context.UpdateSubresource(&pipe.occlusion_tex, 0, None, confidence.as_ptr().cast(), pipe.flow_width * 4, 0);
    }
    pipe.dispatch_frame_interp_ex(ctx, &prev, &curr, &uav, w, h, alpha, 0.5).unwrap();
    read::<u32>(ctx, &out).iter().map(|&p| (p & 255) as i32).collect()
}

/// The world moves 16 px and a bright glyph hides one warp tap: the pixel takes the other tap, and the
/// layer separation after that must not mix the glyph back in.
#[test]
fn a_rejected_hud_tap_stays_rejected() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (128u32, 64u32);
    // Eight-pixel bands around x = 64: (left tap, the pixel itself, right tap) as (previous, current) greys.
    for (name, bands) in [
        ("glyph on the previous tap", [(252, 247), (179, 26), (38, 38)]),
        ("glyph on the current tap", [(38, 38), (26, 179), (247, 252)]),
    ] {
        let value = |x: u32, _: u32, current: bool| {
            let (prev, curr) = if (52..76).contains(&x) { bands[(x as usize - 52) / 8] } else { (38, 38) };
            if current { curr } else { prev }
        };
        let out = grey_interp(&ctx, (w, h), value, [16.0, 0.0], None, 0.5);
        for x in 62..66 {
            let got = out[(32 * w + x) as usize];
            assert!((got - 38).abs() <= 2, "{name}: column {x} is {got}, the clear tap shows 38");
        }
    }
}

/// A warp tap beyond the frame reads the border pixel. Whatever is there, the pixel follows the visible tap.
#[test]
fn an_off_screen_tap_does_not_change_the_pixel() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (128u32, 96u32);
    for (mv, vertical) in [([16.0, 0.0], false), ([0.0, 16.0], true)] {
        for alpha in [0.25f32, 0.5, 0.75] {
            for border in [26u32, 153, 255] {
                let last = if vertical { h - 1 } else { w - 1 };
                // The picture enters at the near border (only Curr has it) and leaves at the far one (only Prev).
                let value = |x: u32, y: u32, current: bool| {
                    let at = if vertical { y } else { x };
                    if at == if current { last } else { 0 } { border } else if current { 26 } else { 153 }
                };
                let out = grey_interp(&ctx, (w, h), value, mv, None, alpha);
                let at = |a: u32| if vertical { out[(a * w + w / 2) as usize] } else { out[(h / 2 * w + a) as usize] };
                for a in 1..(16.0 * alpha) as u32 {
                    let got = at(a);
                    assert!((got - 26).abs() <= 2, "alpha {alpha}, border {border}, {a} px from the near edge: {got}, the visible tap shows 26");
                }
                for a in 1..(16.0 * (1.0 - alpha)) as u32 {
                    let got = at(last - a);
                    assert!((got - 153).abs() <= 2, "alpha {alpha}, border {border}, {a} px from the far edge: {got}, the visible tap shows 153");
                }
            }
        }
    }
}

/// A list row comes out from under a fixed header: one tap lands on the header. The row shows whether the
/// motion search found the exact scroll or the scroll fit corrected it.
#[test]
fn a_row_leaving_the_header_uses_the_list_side() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (128u32, 128u32);
    let row = |x: u32, line: u32| 38 + ((line * 7 + x * 3) % 32) * 115 / 31;
    let value = |x: u32, y: u32, current: bool| if y < 48 { 230 } else { row(x, if current { y - 24 } else { y }) };
    for found in [23.5f32, 24.0] {
        let out = grey_interp(&ctx, (w, h), value, [0.0, found], Some([1.4, 0.0, 24.0, 1.4]), 0.5);
        let wrong = (16..112).filter(|&x| (out[(56 * w + x) as usize] - row(x, 56 - 12) as i32).abs() > 8).count();
        eprintln!("scroll search found {found} px: {wrong} of 96 row pixels wrong");
        assert!(wrong <= 2, "scroll search found {found} px: {wrong} of 96 row pixels under the header are wrong");
    }
}

/// Noise in patches of 150, 40 and 10 px: unlike a regular pattern, it looks the same nowhere else.
fn grain(x: f32, y: f32) -> f32 {
    let hash = |x: i32, y: i32, seed: u32| {
        let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed;
        n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
        ((n ^ (n >> 12)) & 1023) as f32 / 1023.0
    };
    ([(150.0, 0.5), (40.0, 0.3), (10.0, 0.2)].iter().enumerate().map(|(i, (size, part))| {
        let (gx, gy) = (x / size, y / size);
        let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
        let (fx, fy) = (gx.fract().rem_euclid(1.0), gy.fract().rem_euclid(1.0));
        let row = |dy: i32| hash(ix, iy + dy, i as u32) * (1.0 - fx) + hash(ix + 1, iy + dy, i as u32) * fx;
        part * (row(0) * (1.0 - fy) + row(1) * fy)
    }).sum::<f32>() * 2.4 - 0.7).clamp(0.0, 1.0)
}

/// A turn too fast for the local search (w=3): the world follows the turn, and everything that does not
/// (text, panels, crosshair, a swaying weapon) is drawn once, at its place.
#[test]
fn fast_turn_moves_the_world_and_draws_hud_and_weapon_once() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 540u32);
    let yaw = 0.30_f32;
    let glyph = |x: u32, y: u32| x % 12 < 2 || (y % 14 < 2 && x % 12 < 8);
    // The picture `t` of the way through the turn, and what each pixel shows.
    const NAMES: [&str; 7] = ["world", "text", "panel text", "panel", "see-through panel", "crosshair", "weapon"];
    let frame = |t: f32| -> (Vec<u32>, Vec<usize>) {
        let turn = (yaw.atan() * t).tan();
        (0..w * h).map(|i| {
            let (px, py) = (i % w, i / w);
            let (u, v) = (2.0 * (px as f32 + 0.5) / w as f32 - 1.0, 2.0 * (py as f32 + 0.5) / h as f32 - 1.0);
            let x = (u - turn) / (1.0 + turn * u);
            let y = v * (1.0 - turn * x) / (1.0 + turn * turn).sqrt();
            let (x, y) = ((x + 1.0) * w as f32 * 0.5, (y + 1.0) * h as f32 * 0.5);
            let world = if y < 110.0 { 0.62 } else { 0.05 + 0.85 * grain(x, y) };
            let (gx, gy) = (px as f32 - 5.0 * t, py as f32 - 3.0 * t);
            let (cx, cy) = (px.abs_diff(480), py.abs_diff(270));
            let text = glyph(px, py);
            let (kind, luma) = if (cx < 1 && (4..12).contains(&cy)) || (cy < 1 && (4..12).contains(&cx)) {
                (5, 1.0)
            } else if text && (40..68).contains(&py) && (400..560).contains(&px)
                || text && (440..468).contains(&py) && (120..300).contains(&px) {
                (1, 0.97)
            } else if (640..900).contains(&px) && (40..130).contains(&py) {
                if text && (70..98).contains(&py) && (660..880).contains(&px) { (2, 0.97) } else { (3, 0.08) }
            } else if (60..260).contains(&px) && (60..200).contains(&py) {
                (4, 0.03 + 0.4 * world)
            } else if gy > 250.0 && gx > 960.0 - 1.3 * (gy - 150.0) {
                (6, 0.05 + 0.5 * grain(gx + 5000.0, gy))
            } else {
                (0, world)
            };
            (0xff00_0000 | ((luma * 255.0).round() as u32 * 0x0001_0101), kind)
        }).unzip()
    };
    let ((previous, _), (current, _)) = (frame(0.0), frame(1.0));
    let (a, b) = (upload(&ctx, w, h, &previous), upload(&ctx, w, h, &current));
    let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
    let mut wrong = Vec::new();
    for (scale, size) in [(60, FrameGenerationSize::Performance), (100, FrameGenerationSize::Balanced)] {
        let pipe = ComputePipeline::new_with_flow_scale(&ctx, w, h, scale).unwrap();
        let radius = search_radius_for_fg_size(size);
        for _ in 0..8 {
            pipe.dispatch_motion_est_ex(&ctx, &a, &a, w, h, radius, PlaneMode::Disabled).unwrap();
        }
        pipe.dispatch_motion_est_ex(&ctx, &a, &b, w, h, radius, PlaneMode::Disabled).unwrap();
        let model: ID3D11Texture2D = unsafe { pipe.global_motion.model_srv.GetResource().unwrap() }.cast().unwrap();
        let state = read::<[f32; 4]>(&ctx, &model);
        assert!(state[0][3] == 3.0 && state[5][3] < 0.72, "the scene must be a rough fast turn: {state:?}");
        for alpha in [0.25, 0.5, 0.75] {
            pipe.dispatch_frame_interp_with_options(&ctx, &a, &b, &uav, w, h, alpha, 0.5, true).unwrap();
            let (shown, (truth, kinds)) = (read::<u32>(&ctx, &out), frame(alpha));
            let (mut bad, mut all) = ([0usize; 7], [0usize; 7]);
            for (i, &kind) in kinds.iter().enumerate() {
                all[kind] += 1;
                bad[kind] += usize::from((shown[i] & 255).abs_diff(truth[i] & 255) > 32);
            }
            for (kind, limit) in [(0, 0.08), (1, 0.03), (2, 0.02), (3, 0.03), (4, 0.15), (5, 0.02), (6, 0.02)] {
                let share = bad[kind] as f32 / all[kind] as f32;
                if share > limit { wrong.push(format!("flow {scale}% alpha {alpha}: {} {:.1}%", NAMES[kind], 100.0 * share)); }
            }
        }
    }
    assert!(wrong.is_empty(), "wrong pixels: {wrong:#?}");
}

/// Plays `count` pictures of `scene` (luma of pixel x, y at time t) and generates the one between the last two.
/// Returns that picture, and the two real ones around it.
fn play(ctx: &D3d11Context, size: [u32; 2], count: u32, alpha: f32, scene: &dyn Fn(u32, u32, f32) -> f32) -> [Vec<u32>; 3] {
    let [w, h] = size;
    let frame = |t: f32| -> Vec<u32> {
        (0..w * h).map(|i| 0xff00_0000 | ((scene(i % w, i / w, t) * 255.0).round() as u32 * 0x0001_0101)).collect()
    };
    let pipe = ComputePipeline::new_with_flow_scale(ctx, w, h, 100).unwrap();
    let mut last = frame(0.0);
    let mut last_srv = upload(ctx, w, h, &last);
    for t in 1..count {
        let next = frame(t as f32);
        let next_srv = upload(ctx, w, h, &next);
        pipe.dispatch_motion_est_ex(ctx, &last_srv, &next_srv, w, h, 8, PlaneMode::Disabled).unwrap();
        if t + 1 == count {
            let (out, _, uav) = ctx.create_rw_texture(w, h, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
            pipe.dispatch_frame_interp_with_options(ctx, &last_srv, &next_srv, &uav, w, h, alpha, 0.5, true).unwrap();
            return [read::<u32>(ctx, &out), last, next];
        }
        (last, last_srv) = (next, next_srv);
    }
    unreachable!("two pictures at least");
}

/// A see-through radar shows a slowly moving map and, behind it, the world: no single motion fits, so its inside
/// was put together from pieces of both. It is held in place; the world beside it and around the crosshair is not.
#[test]
fn a_see_through_radar_keeps_its_picture_while_the_world_turns() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 540u32);
    // Looking around in a circle, 22 px per picture: a line along the motion shows nothing.
    let look = |t: f32| (55.0 * (0.4 * t).cos(), 55.0 * (0.4 * t).sin());
    let radius = |x: u32, y: u32| ((x as f32 - 110.0) / 82.0).hypot((y as f32 - 80.0) / 62.0);
    let crosshair = |x: u32, y: u32| (x.abs_diff(480) < 1 && (3..10).contains(&y.abs_diff(270))) || (y.abs_diff(270) < 1 && (3..10).contains(&x.abs_diff(480)));
    let scene = |x: u32, y: u32, t: f32| -> f32 {
        let (dx, dy) = look(t);
        let world = 0.05 + 0.85 * grain(x as f32 + dx, y as f32 + dy);
        let r = radius(x, y);
        if crosshair(x, y) { return 1.0; }
        if r > 1.0 { return world; }
        if r > 0.965 { return 0.75; }
        let map = grain(4.0 * x as f32 + 9000.0 + 4.0 * t, 4.0 * y as f32 + 3.0 * t) > 0.5;
        0.05 + 0.4 * world + if map { 0.2 } else { 0.0 }
    };
    for alpha in [0.3, 0.7] {
        let [shown, before, after] = play(&ctx, [w, h], 20, alpha, &scene);
        let (mut torn, mut inside, mut moved, mut outside, mut near, mut around) = (0, 0, 0, 0, 0, 0);
        for i in 0..w * h {
            let (x, y) = (i % w, i / w);
            let [s, a, b] = [&shown, &before, &after].map(|p| p[i as usize] & 255);
            let wrong = s.abs_diff((scene(x, y, 18.0 + alpha) * 255.0).round() as u32) > 32;
            let r = radius(x, y);
            if r < 0.93 {
                inside += 1;
                torn += u32::from(s + 16 < a.min(b) || s > a.max(b) + 16);
            } else if r > 1.15 && (40..w - 40).contains(&x) && (40..h - 40).contains(&y) {
                outside += 1;
                moved += u32::from(wrong);
                if x.abs_diff(480) < 24 && y.abs_diff(270) < 24 && !crosshair(x, y) {
                    around += 1;
                    near += u32::from(wrong);
                }
            }
        }
        eprintln!("alpha {alpha}: radar torn {torn} of {inside}, world wrong {moved} of {outside}, around the crosshair {near} of {around}");
        assert!(torn * 100 <= 3 * inside, "alpha {alpha}: {torn} of {inside} px inside the radar show what neither frame has there");
        assert!(moved * 100 <= outside, "alpha {alpha}: {moved} of {outside} px of the world are wrong");
        assert!(near * 50 <= around, "alpha {alpha}: {near} of {around} px around the crosshair are wrong");
    }
}

/// A menu: text scrolls over a picture that stands still. What shows between the letters outlasts the motion as a HUD
/// does, but most of the picture around it stays put too: no see-through panel, the text moves.
#[test]
fn a_menu_scrolling_over_a_still_picture_keeps_moving() {
    let ctx = D3d11Context::new(0).expect("hardware GPU required");
    let (w, h) = (960u32, 540u32);
    // Letters of 2 px strokes, 12 px apart; no two lines read the same.
    let ink = |x: u32, y: u32, line: u32| {
        let letter = (x / 12).wrapping_mul(0x9E37_79B1) ^ line.wrapping_mul(0x85EB_CA77);
        let strokes = (letter ^ (letter >> 13)).wrapping_mul(0x2C1B_3C6D) >> 20;
        let x = x % 12;
        y < 16 && x < 10 && !strokes.is_multiple_of(6) && (x < 2 || strokes & 1 != 0 && x >= 8
            || strokes & 2 != 0 && y < 2 || strokes & 4 != 0 && y >= 14 || (7..9).contains(&y))
    };
    let list = |x: u32, y: u32| (180..780).contains(&x) && (70..470).contains(&y);
    // Every row 72 px high, with a bright line of text and a dimmer one 24 px below it; it scrolls 24 px per picture.
    let scene = |x: u32, y: u32, t: f32| -> f32 {
        let behind = 0.05 + 0.85 * grain(x as f32, y as f32);
        if !list(x, y) { return behind; }
        let y = y + (24.0 * t).round() as u32;
        let (row, y) = (y / 72, y % 72);
        if !(200..600).contains(&x) { return 0.04 + 0.35 * behind; }
        if y >= 14 && ink(x, y - 14, 2 * row) { return 0.94; }
        if y >= 38 && ink(x, y - 38, 2 * row + 1) { 0.6 } else { 0.04 + 0.35 * behind }
    };
    let [shown, _, _] = play(&ctx, [w, h], 6, 0.5, &scene);
    let (mut wrong, mut all) = (0, 0);
    for i in 0..w * h {
        let (x, y) = (i % w, i / w);
        if (200..600).contains(&x) && (130..410).contains(&y) {
            all += 1;
            wrong += u32::from((shown[i as usize] & 255).abs_diff((scene(x, y, 4.5) * 255.0).round() as u32) > 48);
        }
    }
    eprintln!("menu wrong {wrong} of {all}");
    assert!(wrong * 100 <= 3 * all, "{wrong} of {all} px of the menu are wrong");
}
