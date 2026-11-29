//! Deterministic benchmark scene (BGRA u32): panning textured background, parallax foreground
//! pillars (2x speed, occlusion/disocclusion), and a HUD: opaque text box, translucent panel with
//! text, crosshair. `render(f, speed)` at frame `f` (60 Hz units) with background `speed` px/frame;
//! integer motion at half frames when `speed` is even, so `render(f + 0.5)` is exact ground truth.

pub const W: u32 = 1920;
pub const H: u32 = 1080;
const TW: usize = 4096;
const TH: usize = 2048;

#[derive(Clone, Copy)]
pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }
pub const HUD_OPAQUE: Rect = Rect { x: 40, y: H - 130, w: 360, h: 90 };
pub const HUD_PANEL: Rect = Rect { x: W - 460, y: 40, w: 420, h: 160 };
pub const CROSSHAIR: Rect = Rect { x: W / 2 - 16, y: H / 2 - 16, w: 32, h: 32 };
pub const HUD_SLIGHT: Rect = Rect { x: 40, y: 40, w: 136, h: 38 };

fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

pub struct Scene { tex: Vec<u32>, pub layers: bool }

impl Scene {
    pub fn new() -> Self {
        let mut tex = vec![0u32; TW * TH];
        for y in 0..TH {
            for x in 0..TW {
                let c = hash(x as u32 / 24, y as u32 / 24);
                // Smooth value noise (bilinear over a 7 px lattice): game-like detail, no flat cells.
                let (gx, gy) = (x as u32 / 7, y as u32 / 7);
                let (fx, fy) = ((x % 7) as f32 / 7.0, (y % 7) as f32 / 7.0);
                let n = |a: u32, b: u32| (hash(a + 9999, b) & 0x3f) as f32;
                let top = n(gx, gy) * (1.0 - fx) + n(gx + 1, gy) * fx;
                let bot = n(gx, gy + 1) * (1.0 - fx) + n(gx + 1, gy + 1) * fx;
                let fine = (top * (1.0 - fy) + bot * fy) as u32;
                let grad = ((x as f32 * 0.003).sin() * 40.0 + 60.0) as u32;
                let line = if x % 96 < 2 || y % 72 < 2 { 90 } else { 0 };
                let ch = |s: u32| (((c >> s) & 0x7f) + grad / 2 + fine + line).min(255);
                tex[y * TW + x] = 0xff00_0000 | (ch(0) << 16) | (ch(8) << 8) | ch(16);
            }
        }
        Self { tex, layers: std::env::var_os("SCENE_PLAIN").is_none() }
    }

    /// Renders frame `f` with background pan `speed` px/frame (diagonal 4:1).
    pub fn render(&self, f: f64, speed: f64, out: &mut [u32]) {
        let bx = (speed * f).round() as i64;
        let by = (speed * f * 0.25).round() as i64;
        for y in 0..H as i64 {
            let ty = (y + by).rem_euclid(TH as i64) as usize;
            let row = &self.tex[ty * TW..ty * TW + TW];
            let orow = &mut out[y as usize * W as usize..(y as usize + 1) * W as usize];
            let start = bx.rem_euclid(TW as i64) as usize;
            let first = (TW - start).min(W as usize);
            orow[..first].copy_from_slice(&row[start..start + first]);
            if first < W as usize {
                orow[first..].copy_from_slice(&row[..W as usize - first]);
            }
        }
        if !self.layers {
            return;
        }
        // Foreground pillars: 2x speed, 72 px wide, own (non-periodic) warm-tinted texture with dark
        // edges; moving over the background they cover/uncover it (occlusion + disocclusion).
        let fx = (2.0 * speed * f).round() as i64;
        let period = 360i64;
        for y in 0..H as usize {
            for x in 0..W as usize {
                let wx = x as i64 + fx;
                let px = wx.rem_euclid(period);
                if px < 72 {
                    let t = self.tex[(y + 700) % TH * TW + (wx.rem_euclid(TW as i64) as usize + 1500) % TW];
                    let edge = !(3..=68).contains(&px);
                    out[y * W as usize + x] = if edge { 0xff10_1010 } else { 0xff00_0000 | (t & 0x00ff_ffff) | 0x0060_0000 };
                }
            }
        }
        // HUD: opaque box with text bars.
        let text = |x: u32, y: u32| !(x / 6 + (y / 10) * 7).is_multiple_of(5) && (x / 6) % 7 != 6 && (y % 20) < 12;
        fill(out, HUD_OPAQUE, |x, y, _| if text(x - HUD_OPAQUE.x, y - HUD_OPAQUE.y) && y > HUD_OPAQUE.y + 10 && y < HUD_OPAQUE.y + 80 && x > HUD_OPAQUE.x + 10 { 0xffe8_e8e8 } else { 0xff20_2028 });
        // Translucent panel: 50% navy over the moving scene, white text on top.
        fill(out, HUD_PANEL, |x, y, under| {
            if text(x - HUD_PANEL.x, y - HUD_PANEL.y) && y > HUD_PANEL.y + 14 && y < HUD_PANEL.y + 146 && x > HUD_PANEL.x + 14 && x < HUD_PANEL.x + HUD_PANEL.w - 14 {
                0xffff_ffff
            } else {
                let mix = |s: u32, n: u32| (((under >> s) & 0xff) + n) / 2;
                0xff00_0000 | (mix(16, 0x10) << 16) | (mix(8, 0x20) << 8) | mix(0, 0x50)
            }
        });
        // Crosshair.
        fill(out, CROSSHAIR, |x, y, under| {
            let (cx, cy) = (W / 2, H / 2);
            if (x.abs_diff(cx) < 2 && y.abs_diff(cy) > 4) || (y.abs_diff(cy) < 2 && x.abs_diff(cx) > 4) { 0xff40_ff40 } else { under }
        });
    }

    /// Renders horizontal background pan (`speed` px/frame, subpixel-sampled for exact midpoint
    /// truth) with static thin anti-aliased white HUD text + 1px dark drop shadow (`HUD_SLIGHT`).
    pub fn render_hud_slight(&self, f: f64, speed: f64, out: &mut [u32]) {
        let bx = speed * f;
        let bx0 = bx.floor() as i64;
        let frac = (bx - bx0 as f64) as f32;
        for y in 0..H as usize {
            let row = &self.tex[(y % TH) * TW..(y % TH + 1) * TW];
            let orow = &mut out[y * W as usize..(y + 1) * W as usize];
            for (x, pixel) in orow.iter_mut().enumerate() {
                let x0 = (x as i64 + bx0).rem_euclid(TW as i64) as usize;
                let p0 = row[x0];
                *pixel = if frac == 0.0 {
                    p0
                } else {
                    let p1 = row[(x0 + 1) % TW];
                    let mix = |sh: u32| -> u32 {
                        let c0 = ((p0 >> sh) & 0xff) as f32;
                        let c1 = ((p1 >> sh) & 0xff) as f32;
                        ((c0 + (c1 - c0) * frac).round() as u32).min(255) << sh
                    };
                    0xff00_0000 | mix(0) | mix(8) | mix(16)
                };
            }
        }
        Self::draw_hud_slight(out);
    }

    pub fn draw_hud_slight(out: &mut [u32]) {
        fill(out, HUD_SLIGHT, |x, y, under| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let fg = hud_slight_cov(px, py);
            let sh = hud_slight_cov(px - 1.0, py - 1.0);
            if fg <= 0.0 && sh <= 0.0 {
                return under;
            }
            let comp = |s: u32| -> u32 {
                let bg = ((under >> s) & 0xff) as f32 * (1.0 - 0.85 * sh);
                let c = bg * (1.0 - fg) + 255.0 * fg;
                (c.round().clamp(0.0, 255.0) as u32) << s
            };
            0xff00_0000 | comp(0) | comp(8) | comp(16)
        });
    }
}

fn dist_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}

fn hud_slight_cov(px: f32, py: f32) -> f32 {
    const GLYPHS: [&[(f32, f32, f32, f32)]; 7] = [
        &[(5., 0., 5., 18.), (9., 4., 7., 2.), (7., 2., 3., 2.), (3., 2., 1., 4.), (1., 4., 1., 7.), (1., 7., 3., 9.), (3., 9., 7., 9.), (7., 9., 9., 11.), (9., 11., 9., 14.), (9., 14., 7., 16.), (7., 16., 3., 16.), (3., 16., 1., 14.)], // $
        &[(3., 3., 5., 1.), (5., 1., 5., 17.), (2., 17., 8., 17.)], // 1
        &[(1., 4., 3., 1.), (3., 1., 7., 1.), (7., 1., 9., 4.), (9., 4., 9., 7.), (9., 7., 1., 17.), (1., 17., 9., 17.)], // 2
        &[(5., 15., 4., 19.)], // ,
        &[(8., 17., 8., 1.), (8., 1., 1., 12.), (1., 12., 9., 12.)], // 4
        &[(9., 1., 2., 1.), (2., 1., 2., 8.), (2., 8., 7., 8.), (7., 8., 9., 10.), (9., 10., 9., 15.), (9., 15., 7., 17.), (7., 17., 3., 17.), (3., 17., 1., 15.)], // 5
        &[(3., 1., 7., 1.), (7., 1., 9., 4.), (9., 4., 9., 14.), (9., 14., 7., 17.), (7., 17., 3., 17.), (3., 17., 1., 14.), (1., 14., 1., 4.), (1., 4., 3., 1.)], // 0
    ];
    let (ox, oy) = (px - (HUD_SLIGHT.x as f32 + 12.0), py - (HUD_SLIGHT.y as f32 + 10.0));
    if !(-2.0..=21.0).contains(&oy) || !(-2.0..=96.0).contains(&ox) {
        return 0.0;
    }
    let mut d = 1e9f32;
    for (i, segs) in GLYPHS.iter().enumerate() {
        let gx = ox - i as f32 * 14.0;
        if !(-2.5..=12.5).contains(&gx) {
            continue;
        }
        for &(ax, ay, bx, by) in *segs {
            d = d.min(dist_seg(gx, oy, ax, ay, bx, by));
        }
    }
    (1.35 - d).clamp(0.0, 1.0)
}

fn fill(out: &mut [u32], r: Rect, mut px: impl FnMut(u32, u32, u32) -> u32) {
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let i = (y * W + x) as usize;
            out[i] = px(x, y, out[i]);
        }
    }
}
