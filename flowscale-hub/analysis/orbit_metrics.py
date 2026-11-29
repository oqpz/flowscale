import os
import re
import numpy as np
from PIL import Image, ImageDraw

BASE = r"D:\flowscale-ab\orbitdump"
OUT_DIR = r"D:\flowscale\flowscale-hub\research"
CASES = [
    "slow-b100", "slow-perf25",
    "medium-b100", "medium-perf25",
    "fast-b100", "fast-perf25",
]

def load_meta(case):
    path = os.path.join(BASE, case, "meta.txt")
    txt = open(path, "r").read()
    m = {}
    for k, v in re.findall(r"(\w+)=([0-9.\-x]+)", txt):
        if ".." in v:
            m[k] = tuple(float(p) for p in v.split(".."))
        elif "x" in v:
            m[k] = tuple(int(p) for p in v.split("x"))
        elif "." in v:
            m[k] = float(v)
        else:
            m[k] = int(v)
    return m

def load_bgra(path, w=1920, h=1080):
    arr = np.fromfile(path, dtype=np.uint8).reshape(h, w, 4)
    return arr[:, :, [2, 1, 0]].astype(np.float32)

def load_mv(path, fw, fh):
    return np.fromfile(path, dtype=np.float32).reshape(fh, fw, 2)

def cam_basis(t, deg_per_frame, yaw0_deg=20.0, D=14.0, H=6.5):
    yaw = np.deg2rad(yaw0_deg + deg_per_frame * t)
    s, c = np.sin(yaw), np.cos(yaw)
    cam = np.array([s * D, H, c * D], dtype=np.float64)
    fwd = np.array([-s * D, -H + 1.0, -c * D], dtype=np.float64)
    fwd /= np.linalg.norm(fwd)
    right = np.array([fwd[2], 0.0, -fwd[0]], dtype=np.float64)
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    return cam, fwd, right, up

def analytic_flow(xs, ys, t0, t1, meta):
    D, H, F = meta["CAM_DIST"], meta["CAM_HEIGHT"], meta["FOCAL"]
    deg, yaw0 = meta["deg_per_frame"], meta["yaw0_deg"]
    cam0, fwd0, right0, up0 = cam_basis(t0, deg, yaw0, D, H)
    cam1, fwd1, right1, up1 = cam_basis(t1, deg, yaw0, D, H)

    dx = (xs - 960.0) / F
    dy = -(ys - 540.0) / F
    d0 = fwd0[None, None, :] + dx[:, :, None] * right0[None, None, :] + dy[:, :, None] * up0[None, None, :]

    is_ground = d0[:, :, 1] < -1e-6
    s = np.where(is_ground, -cam0[1] / np.where(is_ground, d0[:, :, 1], -1.0), 1e9)
    p_world = cam0[None, None, :] + s[:, :, None] * d0
    p_rel1 = np.where(is_ground[:, :, None], p_world - cam1[None, None, :], d0)

    z1 = np.sum(p_rel1 * fwd1[None, None, :], axis=-1)
    x1 = np.sum(p_rel1 * right1[None, None, :], axis=-1) / z1 * F + 960.0
    y1 = -np.sum(p_rel1 * up1[None, None, :], axis=-1) / z1 * F + 540.0
    return x1 - xs, y1 - ys, is_ground, s

def bilinear_sample(img, x, y):
    h, w = img.shape[:2]
    x = np.clip(x, 0, w - 1.0001)
    y = np.clip(y, 0, h - 1.0001)
    x0 = np.floor(x).astype(np.int32)
    y0 = np.floor(y).astype(np.int32)
    fx = x - x0
    fy = y - y0
    if img.ndim == 3:
        fx = fx[:, :, None]
        fy = fy[:, :, None]
    return ((img[y0, x0] * (1 - fx) + img[y0, x0 + 1] * fx) * (1 - fy) +
            (img[y0 + 1, x0] * (1 - fx) + img[y0 + 1, x0 + 1] * fx) * fy)

def psnr(mse):
    return 99.9 if mse <= 1e-12 else 10.0 * np.log10((255.0 ** 2) / mse)

def compute_dist_outside(mask, max_r=64):
    h, w = mask.shape
    ys, xs = np.where(mask)
    y0, y1 = max(0, ys.min() - max_r), min(h, ys.max() + max_r + 1)
    x0, x1 = max(0, xs.min() - max_r), min(w, xs.max() + max_r + 1)
    dist = np.full((h, w), 999.0, dtype=np.float32)
    sub = mask[y0:y1, x0:x1]
    sh, sw = sub.shape
    g = np.where(sub, 0.0, 1e9).astype(np.float32)
    for r in range(1, sh):
        g[r] = np.minimum(g[r], g[r - 1] + 1.0)
    for r in range(sh - 2, -1, -1):
        g[r] = np.minimum(g[r], g[r + 1] + 1.0)
    g2 = g * g
    best = g2.copy()
    for dx in range(1, max_r + 1):
        d2 = float(dx * dx)
        best[:, dx:] = np.minimum(best[:, dx:], g2[:, :-dx] + d2)
        best[:, :-dx] = np.minimum(best[:, :-dx], g2[:, dx:] + d2)
    dist[y0:y1, x0:x1] = np.sqrt(best)
    return dist

def get_avatar_mask(img):
    # Ground chroma <= 8 everywhere; avatar in [350:780, 800:1120] has chroma > 15
    mask = np.zeros((1080, 1920), dtype=bool)
    sub = img[350:780, 800:1120]
    mask[350:780, 800:1120] = (sub.max(axis=-1) - sub.min(axis=-1)) > 15.0
    return mask

def get_hud_mask(xx, yy):
    return ((xx < 230) & (yy < 90)) | ((xx >= 1560) & (xx <= 1860) & (yy >= 960) & (yy <= 990))

def luma(img):
    return 0.299 * img[:, :, 0] + 0.587 * img[:, :, 1] + 0.114 * img[:, :, 2]

# First check empirical stud period cleanly (first peak after first trough)
a0 = load_bgra(os.path.join(BASE, "slow-b100", "a.bgra"))
L0 = luma(a0)
print("=== EMPIRICAL STUD PERIOD (horizontal FFT/autocorr of ground a.bgra) ===")
for y in [100, 200, 300, 400, 500, 600, 700, 800]:
    # Average autocorr across 20 rows centered at y
    lags = np.arange(1, 60)
    acs = np.zeros(len(lags))
    for rr in range(y - 10, y + 10):
        row = L0[rr, 250:750] - L0[rr, 250:750].mean()
        v = np.sum(row * row)
        if v < 1e-6:
            continue
        for k, lag in enumerate(lags):
            acs[k] += np.sum(row[:-lag] * row[lag:]) / v
    acs /= 20.0
    # Find local maxima for lag >= 6
    peaks = [lags[k] for k in range(5, len(lags) - 1) if acs[k] > acs[k - 1] and acs[k] > acs[k + 1] and acs[k] > 0.1]
    peak_str = ", ".join(f"{p}px(r={acs[p-1]:.2f})" for p in peaks[:3])
    print(f"  y={y:3d}: peaks = {peak_str}")

# Precompute pixel grid
yy_px, xx_px = np.mgrid[0:1080, 0:1920].astype(np.float64)
r_px = np.hypot((xx_px - 960.0) / 960.0, (yy_px - 540.0) / 540.0)
hud_px = get_hud_mask(xx_px, yy_px)

# =====================================================================
# MAIN LOOP OVER ALL 6 CASES
# =====================================================================
print("\n=== Q1: VECTOR ACCURACY BY CASE & REGION (GROUND + TEXTURED FOG s<130, EXCL HUD) ===")
# Also check sky/full-fog separately
q1_summary = []

for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    a = load_bgra(os.path.join(BASE, case, "a.bgra"))
    b = load_bgra(os.path.join(BASE, case, "b.bgra"))
    truth = load_bgra(os.path.join(BASE, case, "truth.bgra"))
    out = load_bgra(os.path.join(BASE, case, "out.bgra"))
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    mix = 0.5 * (a + b)

    # Avatar masks (union of a, truth, b for conservative silhouette, plus a-anchored for mv!)
    av_a = get_avatar_mask(a)
    av_t = get_avatar_mask(truth)
    av_b = get_avatar_mask(b)
    av_union = av_a | av_t | av_b
    dist_a = compute_dist_outside(av_a, max_r=64)
    dist_t = compute_dist_outside(av_t, max_r=64)
    dist_in_a = compute_dist_outside(~av_a, max_r=64)

    # Cell centers
    ci = np.arange(fw, dtype=np.float64)
    cj = np.arange(fh, dtype=np.float64)
    cx = (ci + 0.5) * 1920.0 / fw
    cy = (cj + 0.5) * 1080.0 / fh
    c_xx, c_yy = np.meshgrid(cx, cy)
    c_r = np.hypot((c_xx - 960.0) / 960.0, (c_yy - 540.0) / 540.0)

    # Analytic true flow at cell centers (prev->curr: f -> f+1)
    tfx, tfy, c_isg, c_s = analytic_flow(c_xx, c_yy, meta["f"], meta["f"] + 1.0, meta)
    tmag = np.hypot(tfx, tfy)
    mvmag = np.hypot(mv[:, :, 0], mv[:, :, 1])
    err = np.hypot(mv[:, :, 0] - tfx, mv[:, :, 1] - tfy)

    # Sample masks at cell centers (nearest pixel)
    px_i = np.clip(np.floor(c_xx).astype(int), 0, 1919)
    px_j = np.clip(np.floor(c_yy).astype(int), 0, 1079)
    c_hud = hud_px[px_j, px_i]
    c_av = av_a[px_j, px_i]
    c_dist_av = dist_a[px_j, px_i]
    # Textured ground: ground & s < 120 (before full fog at 130) & not HUD & not avatar
    c_tex_g = c_isg & (c_s < 120.0) & (~c_hud) & (~c_av)
    c_all_g = c_isg & (~c_hud) & (~c_av)

    regions = {
        "all_tex_g": c_tex_g,
        "ctr_r<0.55": c_tex_g & (c_r < 0.55) & (c_dist_av > 16.0),
        "outer_r>=0.55": c_tex_g & (c_r >= 0.55),
        "near_av_4-32": c_tex_g & (c_dist_av >= 4.0) & (c_dist_av <= 32.0),
        "near_av_4-16": c_tex_g & (c_dist_av >= 4.0) & (c_dist_av <= 16.0),
        "fog_sky": (~c_tex_g) & (~c_hud) & (~c_av),
    }

    print(f"\n--- {case} (flow={fw}x{fh}, deg={meta['deg_per_frame']}, true |v| med={np.median(tmag[c_tex_g]):.2f} px, p10..p90={np.percentile(tmag[c_tex_g], [10,90]).round(2)}) ---")
    print(f"{'Region':15s} | {'N':6s} | {'<=0.5':6s} | {'<=1.0':6s} | {'11-15':6s} | {'>15px':6s} | {'mv~0':6s} | {'medErr':6s} | {'p90Err':6s} | {'med|mv|':7s} | {'med|tr|':7s}")
    for rname, rmask in regions.items():
        n = int(rmask.sum())
        if n == 0:
            continue
        e = err[rmask]
        tm = tmag[rmask]
        mm = mvmag[rmask]
        p05 = 100.0 * np.mean(e <= 0.5)
        p10 = 100.0 * np.mean(e <= 1.0)
        p_stud = 100.0 * np.mean((e >= 11.0) & (e <= 15.0))
        p_gt15 = 100.0 * np.mean(e > 15.0)
        # Near zero while truth is not (|mv|<0.5 and |true|>=1.0)
        nz_denom = tm >= 1.0
        p_zero = 100.0 * np.mean((mm < 0.5) & nz_denom)
        print(f"{rname:15s} | {n:6d} | {p05:5.1f}% | {p10:5.1f}% | {p_stud:5.1f}% | {p_gt15:5.1f}% | {p_zero:5.1f}% | {np.median(e):6.2f} | {np.percentile(e,90):6.2f} | {np.median(mm):7.2f} | {np.median(tm):7.2f}")

    # Error distribution percentiles & histogram on textured ground
    e_tg = err[c_tex_g]
    bins = [0, 0.5, 1, 2, 5, 11, 15, 25, 50, 9999]
    hist, _ = np.histogram(e_tg, bins=bins)
    hist_pct = 100.0 * hist / len(e_tg)
    print("  err hist [0-.5, .5-1, 1-2, 2-5, 5-11, 11-15, 15-25, 25-50, 50+]:",
          " ".join(f"{v:4.1f}%" for v in hist_pct))

    # Signed error check: is mv systematically too small, too big, wrong sign, or noisy?
    # Project mv onto true flow unit vector!
    tx_tg, ty_tg = tfx[c_tex_g], tfy[c_tex_g]
    mx_tg, my_tg = mv[:, :, 0][c_tex_g], mv[:, :, 1][c_tex_g]
    tmag_tg = np.maximum(tmag[c_tex_g], 1e-6)
    proj_ratio = (mx_tg * tx_tg + my_tg * ty_tg) / (tmag_tg ** 2)
    perp_err = np.abs(mx_tg * (-ty_tg) + my_tg * tx_tg) / tmag_tg
    print(f"  mv projection ratio (mv·true/|true|^2) p10/p25/p50/p75/p90: {np.percentile(proj_ratio, [10,25,50,75,90]).round(2)}, med |perp|={np.median(perp_err):.2f}px")

    # Screen map of wrong-period (11-15px) and large (>5px) errors on 4x4 grid (y bands x x cols)
    if case in ("slow-b100", "slow-perf25", "medium-b100", "fast-b100"):
        print(f"  Screen map (4 rows x 4 cols) %err in [11,15]px / %err>5px / %mv<0.5 (textured ground):")
        for gy in range(4):
            y0, y1 = gy * 270, (gy + 1) * 270
            row_s = f"    y={y0:3d}-{y1:4d}: "
            for gx in range(4):
                x0, x1 = gx * 480, (gx + 1) * 480
                m = c_tex_g & (c_xx >= x0) & (c_xx < x1) & (c_yy >= y0) & (c_yy < y1)
                if m.sum() == 0:
                    row_s += "   n/a          | "
                else:
                    p11 = 100.0 * np.mean((err[m] >= 11.0) & (err[m] <= 15.0))
                    p5 = 100.0 * np.mean(err[m] > 5.0)
                    pz = 100.0 * np.mean((mvmag[m] < 0.5) & (tmag[m] >= 1.0))
                    row_s += f"{p11:4.1f}/{p5:4.1f}/{pz:4.1f}% | "
            print(row_s)

# =====================================================================
# Q2, Q3, Q4 DETAILED ANALYSIS FOR ALL 6 CASES
# =====================================================================
print("\n=== Q2: SYNTHESIS ERROR DECOMPOSITION (RIGHT vs WRONG VECTORS + ORACLE WARP) ===")
for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    a = load_bgra(os.path.join(BASE, case, "a.bgra"))
    b = load_bgra(os.path.join(BASE, case, "b.bgra"))
    truth = load_bgra(os.path.join(BASE, case, "truth.bgra"))
    out = load_bgra(os.path.join(BASE, case, "out.bgra"))
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    mix = 0.5 * (a + b)

    # Full-res analytic flow (prev->curr at f -> f+1) and exact midpoint warps (f+0.5 -> f and f+0.5 -> f+1)
    tfx_px, tfy_px, isg_px, s_px = analytic_flow(xx_px + 0.5, yy_px + 0.5, meta["f"], meta["f"] + 1.0, meta)
    # Bilinear upsample mv to full-res using cell-center mapping: fi = x*fw/W - 0.5, fj = y*fh/H - 0.5
    u_x = (xx_px + 0.5) * fw / 1920.0 - 0.5
    u_y = (yy_px + 0.5) * fh / 1080.0 - 0.5
    mv_up_x = bilinear_sample(mv[:, :, 0], u_x, u_y)
    mv_up_y = bilinear_sample(mv[:, :, 1], u_x, u_y)
    # Also nearest flow cell error and 3x3 max neighbor error
    ni = np.clip(np.floor((xx_px + 0.5) * fw / 1920.0).astype(int), 0, fw - 1)
    nj = np.clip(np.floor((yy_px + 0.5) * fh / 1080.0).astype(int), 0, fh - 1)

    # Cell-level error
    ci = np.arange(fw, dtype=np.float64)
    cj = np.arange(fh, dtype=np.float64)
    c_xx, c_yy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
    c_tfx, c_tfy, _, _ = analytic_flow(c_xx, c_yy, meta["f"], meta["f"] + 1.0, meta)
    c_err = np.hypot(mv[:, :, 0] - c_tfx, mv[:, :, 1] - c_tfy)
    # 3x3 max error around cell
    c_err_pad = np.pad(c_err, 1, mode='edge')
    c_err_3x3max = np.maximum.reduce([
        c_err_pad[dy:dy+fh, dx:dx+fw] for dy in range(3) for dx in range(3)
    ])
    err_px_bilin = np.hypot(mv_up_x - tfx_px, mv_up_y - tfy_px)
    err_px_near = c_err[nj, ni]
    err_px_3x3 = c_err_3x3max[nj, ni]

    # Simple symmetric warp using mv_up vs using analytic true flow
    # Midpoint synthesis: 0.5*(a(x - 0.5*v) + b(x + 0.5*v))
    warp_mv = 0.5 * (bilinear_sample(a, xx_px - 0.5 * mv_up_x, yy_px - 0.5 * mv_up_y) +
                     bilinear_sample(b, xx_px + 0.5 * mv_up_x, yy_px + 0.5 * mv_up_y))
    warp_true = 0.5 * (bilinear_sample(a, xx_px - 0.5 * tfx_px, yy_px - 0.5 * tfy_px) +
                       bilinear_sample(b, xx_px + 0.5 * tfx_px, yy_px + 0.5 * tfy_px))

    av_t = get_avatar_mask(truth)
    av_a = get_avatar_mask(a)
    av_b = get_avatar_mask(b)
    av_u = av_t | av_a | av_b
    dist_u = compute_dist_outside(av_u, max_r=64)

    sq_out = np.mean((out - truth) ** 2, axis=-1)
    sq_mix = np.mean((mix - truth) ** 2, axis=-1)
    sq_wmv = np.mean((warp_mv - truth) ** 2, axis=-1)
    sq_wtr = np.mean((warp_true - truth) ** 2, axis=-1)
    tot_se = np.sum(sq_out)

    # Non-avatar, non-HUD ground+sky mask vs textured ground mask
    g_clean = isg_px & (s_px < 120.0) & (~hud_px) & (~av_u) & (dist_u > 16.0)
    m_right = g_clean & (err_px_bilin <= 1.0)
    m_right_strict = g_clean & (err_px_3x3 <= 1.0)
    m_wrong = g_clean & (err_px_bilin > 1.0)
    m_wrong_stud = g_clean & (err_px_bilin >= 11.0) & (err_px_bilin <= 15.0)
    m_wrong_zero = g_clean & (np.hypot(mv_up_x, mv_up_y) < 0.5) & (np.hypot(tfx_px, tfy_px) >= 1.0)
    m_av_halo = (~av_u) & (dist_u <= 16.0)
    m_av_in = av_u

    print(f"\n--- {case} (ALL PSNR: out={psnr(np.mean(sq_out)):.2f}, mix={psnr(np.mean(sq_mix)):.2f}, simpleWarp(mv)={psnr(np.mean(sq_wmv)):.2f}, simpleWarp(true)={psnr(np.mean(sq_wtr)):.2f}) ---")
    for name, m in [
        ("g_clean ALL", g_clean),
        ("  vec<=1px", m_right),
        ("  vec<=1(3x3)", m_right_strict),
        ("  vec>1px", m_wrong),
        ("  vec 11-15px", m_wrong_stud),
        ("  vec ~0", m_wrong_zero),
        ("avatar inside", m_av_in),
        ("avatar halo<=16", m_av_halo),
        ("HUD", hud_px),
        ("fog/sky", (~isg_px | (s_px >= 120.0)) & (~hud_px) & (~av_u)),
    ]:
        cnt = int(m.sum())
        if cnt == 0:
            continue
        se_share = 100.0 * np.sum(sq_out[m]) / tot_se
        pix_share = 100.0 * cnt / (1920 * 1080)
        print(f"  {name:16s}: {pix_share:5.1f}%px | {se_share:5.1f}%MSE | out={psnr(sq_out[m].mean()):5.2f} mix={psnr(sq_mix[m].mean()):5.2f} wMV={psnr(sq_wmv[m].mean()):5.2f} wTR={psnr(sq_wtr[m].mean()):5.2f} | MAE={np.mean(np.abs(out-truth)[m]):5.2f}")

# =====================================================================
# Q3: GREY MUSH (8x8 LOCAL CONTRAST)
# =====================================================================
print("\n=== Q3: GREY MUSH (8x8 LOCAL LUMA STD RATIO out/truth < 0.7) ===")
for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    a = load_bgra(os.path.join(BASE, case, "a.bgra"))
    b = load_bgra(os.path.join(BASE, case, "b.bgra"))
    truth = load_bgra(os.path.join(BASE, case, "truth.bgra"))
    out = load_bgra(os.path.join(BASE, case, "out.bgra"))
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    mix = 0.5 * (a + b)

    # Reshape into 8x8 blocks: (135, 240, 8, 8)
    def blk8_std(img):
        L = luma(img).reshape(135, 8, 240, 8).transpose(0, 2, 1, 3)
        return L.std(axis=(2, 3))

    st_tr = blk8_std(truth)
    st_out = blk8_std(out)
    st_mix = blk8_std(mix)

    # Block centers
    bx = (np.arange(240) + 0.5) * 8.0
    by = (np.arange(135) + 0.5) * 8.0
    b_xx, b_yy = np.meshgrid(bx, by)
    b_r = np.hypot((b_xx - 960.0) / 960.0, (b_yy - 540.0) / 540.0)
    b_tfx, b_tfy, b_isg, b_s = analytic_flow(b_xx, b_yy, meta["f"], meta["f"] + 1.0, meta)
    b_tmag = np.hypot(b_tfx, b_tfy)

    # Textured ground blocks (not avatar, not HUD, st_tr >= 3.0)
    av_u = get_avatar_mask(a) | get_avatar_mask(truth) | get_avatar_mask(b)
    b_av = av_u.reshape(135, 8, 240, 8).any(axis=(1, 3))
    b_hud = hud_px.reshape(135, 8, 240, 8).any(axis=(1, 3))
    b_tex = b_isg & (b_s < 120.0) & (~b_av) & (~b_hud) & (st_tr >= 3.0)

    ratio = st_out / np.maximum(st_tr, 1e-6)
    ratio_mix = st_mix / np.maximum(st_tr, 1e-6)
    mush = b_tex & (ratio < 0.7)

    # Map flow cells covering each 8x8 block (for b100: 2x2 cells per 8x8 block; for perf25: nearest + 3x3 cells)
    # Compute at cell centers first
    ci = np.arange(fw, dtype=np.float64)
    cj = np.arange(fh, dtype=np.float64)
    c_xx, c_yy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
    c_tfx, c_tfy, _, _ = analytic_flow(c_xx, c_yy, meta["f"], meta["f"] + 1.0, meta)
    c_err = np.hypot(mv[:, :, 0] - c_tfx, mv[:, :, 1] - c_tfy)
    c_mvmag = np.hypot(mv[:, :, 0], mv[:, :, 1])
    # Local MV spread (3x3 std of mv_x and mv_y)
    mvx_pad = np.pad(mv[:, :, 0], 1, mode='edge')
    mvy_pad = np.pad(mv[:, :, 1], 1, mode='edge')
    nb_x = np.stack([mvx_pad[dy:dy+fh, dx:dx+fw] for dy in range(3) for dx in range(3)], axis=0)
    nb_y = np.stack([mvy_pad[dy:dy+fh, dx:dx+fw] for dy in range(3) for dx in range(3)], axis=0)
    c_spread = np.hypot(nb_x.std(axis=0), nb_y.std(axis=0))

    bi = np.clip(np.floor(b_xx * fw / 1920.0).astype(int), 0, fw - 1)
    bj = np.clip(np.floor(b_yy * fh / 1080.0).astype(int), 0, fh - 1)
    b_err = c_err[bj, bi]
    b_mvmag = c_mvmag[bj, bi]
    b_spread = c_spread[bj, bi]

    # Compare out to mix=(a+b)/2 and truth per 8x8 block
    rmse_out_tr = np.sqrt(np.mean((out - truth).reshape(135, 8, 240, 8, 3) ** 2, axis=(1, 3, 4)))
    rmse_out_mix = np.sqrt(np.mean((out - mix).reshape(135, 8, 240, 8, 3) ** 2, axis=(1, 3, 4)))
    rmse_mix_tr = np.sqrt(np.mean((mix - truth).reshape(135, 8, 240, 8, 3) ** 2, axis=(1, 3, 4)))

    n_tex = int(b_tex.sum())
    n_mush = int(mush.sum())
    pct_mush = 100.0 * n_mush / max(n_tex, 1)
    pct_mush_mix = 100.0 * (b_tex & (ratio_mix < 0.7)).sum() / max(n_tex, 1)
    if n_mush > 0:
        m_right = 100.0 * np.mean(b_err[mush] <= 1.0)
        m_stud = 100.0 * np.mean((b_err[mush] >= 11.0) & (b_err[mush] <= 15.0))
        m_gt2 = 100.0 * np.mean(b_err[mush] > 2.0)
        m_zero = 100.0 * np.mean((b_mvmag[mush] < 0.5) & (b_tmag[mush] >= 1.0))
        m_mixed = 100.0 * np.mean(b_spread[mush] > 1.5)
        m_ctr = 100.0 * np.mean(b_r[mush] < 0.55)
        print(f"{case:14s}: mush={pct_mush:5.1f}% (mix={pct_mush_mix:5.1f}%), med_ratio={np.median(ratio[b_tex]):.3f} | in mush: <=1px={m_right:4.1f}% >2px={m_gt2:4.1f}% 11-15px={m_stud:4.1f}% ~0={m_zero:4.1f}% mixed3x3={m_mixed:4.1f}% ctr={m_ctr:4.1f}% | RMSE(out,mix)={rmse_out_mix[mush].mean():.2f} vs RMSE(out,tr)={rmse_out_tr[mush].mean():.2f} vs RMSE(mix,tr)={rmse_mix_tr[mush].mean():.2f} | std_out/std_mix={np.median(st_out[mush]/np.maximum(st_mix[mush],1e-4)):.2f}")

# =====================================================================
# Q4: AVATAR HALO (4-16 px RING + BLEED DIRECTION)
# =====================================================================
print("\n=== Q4: AVATAR HALO (4-16 px RING OUTSIDE + INSIDE BLEED) ===")
for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    a = load_bgra(os.path.join(BASE, case, "a.bgra"))
    b = load_bgra(os.path.join(BASE, case, "b.bgra"))
    truth = load_bgra(os.path.join(BASE, case, "truth.bgra"))
    out = load_bgra(os.path.join(BASE, case, "out.bgra"))
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    mix = 0.5 * (a + b)

    av_t = get_avatar_mask(truth)
    av_a = get_avatar_mask(a)
    av_b = get_avatar_mask(b)
    # Static avatar interior (unchanged between a and b)
    av_static = av_a & av_b & (np.abs(a - b).mean(axis=-1) < 2.0)
    dist_out = compute_dist_outside(av_t, max_r=64)
    dist_in = compute_dist_outside(~av_t, max_r=64)

    ring_4_16 = (~av_t) & (dist_out >= 4.0) & (dist_out <= 16.0)
    ring_0_4 = (~av_t) & (dist_out > 0.0) & (dist_out < 4.0)
    ring_16_32 = (~av_t) & (dist_out > 16.0) & (dist_out <= 32.0)

    sq_out = np.mean((out - truth) ** 2, axis=-1)
    sq_mix = np.mean((mix - truth) ** 2, axis=-1)

    # Cell centers
    ci = np.arange(fw, dtype=np.float64)
    cj = np.arange(fh, dtype=np.float64)
    c_xx, c_yy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
    c_tfx, c_tfy, _, _ = analytic_flow(c_xx, c_yy, meta["f"], meta["f"] + 1.0, meta)
    c_tmag = np.hypot(c_tfx, c_tfy)
    c_mvmag = np.hypot(mv[:, :, 0], mv[:, :, 1])
    c_err = np.hypot(mv[:, :, 0] - c_tfx, mv[:, :, 1] - c_tfy)

    px_i = np.clip(np.floor(c_xx).astype(int), 0, 1919)
    px_j = np.clip(np.floor(c_yy).astype(int), 0, 1079)
    c_dist_out = dist_out[px_j, px_i]
    c_dist_in = dist_in[px_j, px_i]
    c_av_static = av_static[px_j, px_i]

    c_ring = (~av_t[px_j, px_i]) & (c_dist_out >= 4.0) & (c_dist_out <= 16.0)
    c_in_edge = c_av_static & (c_dist_in <= 16.0)
    c_in_core = c_av_static & (c_dist_in > 16.0)

    # Left vs right half of ring (x < 960 vs x >= 960)
    c_ring_L = c_ring & (c_xx < 960.0)
    c_ring_R = c_ring & (c_xx >= 960.0)
    ring_L = ring_4_16 & (xx_px < 960.0)
    ring_R = ring_4_16 & (xx_px >= 960.0)

    # Background bleed into avatar: inside static avatar edge (<=16px), % with |mv| > 1.0px or >0.5*|bg_true|
    bg_bleed_in = 100.0 * np.mean(c_mvmag[c_in_edge] > 1.0) if c_in_edge.sum() else 0.0
    bg_bleed_core = 100.0 * np.mean(c_mvmag[c_in_core] > 1.0) if c_in_core.sum() else 0.0
    # Avatar zero bleed into bg: in 4-16px ring, % with |mv| < 0.5px (when true >= 1px) and % <=1px accurate
    av_bleed_out = 100.0 * np.mean((c_mvmag[c_ring] < 0.5) & (c_tmag[c_ring] >= 1.0)) if c_ring.sum() else 0.0
    ring_acc1 = 100.0 * np.mean(c_err[c_ring] <= 1.0) if c_ring.sum() else 0.0
    ring_err_med = np.median(c_err[c_ring]) if c_ring.sum() else 0.0
    ring_mv_med = np.median(c_mvmag[c_ring]) if c_ring.sum() else 0.0
    ring_tr_med = np.median(c_tmag[c_ring]) if c_ring.sum() else 0.0

    print(f"{case:14s}: ring(4-16) out={psnr(sq_out[ring_4_16].mean()):5.2f} mix={psnr(sq_mix[ring_4_16].mean()):5.2f} (L={psnr(sq_out[ring_L].mean()):5.2f} R={psnr(sq_out[ring_R].mean()):5.2f}) | 0-4={psnr(sq_out[ring_0_4].mean()):5.2f} 16-32={psnr(sq_out[ring_16_32].mean()):5.2f} | ring vec<=1={ring_acc1:4.1f}% medErr={ring_err_med:5.2f} med|mv|={ring_mv_med:5.2f}/|tr|={ring_tr_med:5.2f} | av->bg(|mv|<0.5)={av_bleed_out:4.1f}% (L={100*np.mean(c_mvmag[c_ring_L]<0.5):4.1f}% R={100*np.mean(c_mvmag[c_ring_R]<0.5):4.1f}%) | bg->av_edge(|mv|>1)={bg_bleed_in:4.1f}% core={bg_bleed_core:4.1f}%")
