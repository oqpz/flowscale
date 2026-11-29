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
    txt = open(os.path.join(BASE, case, "meta.txt"), "r").read()
    m = {}
    for k, v in re.findall(r"(\w+)=([0-9.\-x]+)", txt):
        if ".." in v: m[k] = tuple(float(p) for p in v.split(".."))
        elif "x" in v: m[k] = tuple(int(p) for p in v.split("x"))
        elif "." in v: m[k] = float(v)
        else: m[k] = int(v)
    return m

def load_bgra(path):
    arr = np.fromfile(path, dtype=np.uint8).reshape(1080, 1920, 4)
    return arr[:, :, [2, 1, 0]].astype(np.float32)

def load_mv(path, fw, fh):
    return np.fromfile(path, dtype=np.float32).reshape(fh, fw, 2)

def cam_basis(t, deg, yaw0=20.0, D=14.0, H=6.5):
    yaw = np.deg2rad(yaw0 + deg * t)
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
    is_g = d0[:, :, 1] < -1e-6
    s = np.where(is_g, -cam0[1] / np.where(is_g, d0[:, :, 1], -1.0), 1e9)
    pw = cam0[None, None, :] + s[:, :, None] * d0
    pr = np.where(is_g[:, :, None], pw - cam1[None, None, :], d0)
    z1 = np.sum(pr * fwd1[None, None, :], axis=-1)
    x1 = np.sum(pr * right1[None, None, :], axis=-1) / z1 * F + 960.0
    y1 = -np.sum(pr * up1[None, None, :], axis=-1) / z1 * F + 540.0
    return x1 - xs, y1 - ys, is_g, s

def unproject_ground(xs, ys, t, meta):
    D, H, F = meta["CAM_DIST"], meta["CAM_HEIGHT"], meta["FOCAL"]
    cam, fwd, right, up = cam_basis(t, meta["deg_per_frame"], meta["yaw0_deg"], D, H)
    dx = (xs - 960.0) / F
    dy = -(ys - 540.0) / F
    d = fwd[None, None, :] + dx[:, :, None] * right[None, None, :] + dy[:, :, None] * up[None, None, :]
    is_g = d[:, :, 1] < -1e-6
    s = np.where(is_g, -cam[1] / np.where(is_g, d[:, :, 1], -1.0), np.nan)
    pw = cam[None, None, :] + s[:, :, None] * d
    return pw[:, :, 0], pw[:, :, 2], is_g, s

def project_world(X, Z, t, meta):
    cam, fwd, right, up = cam_basis(t, meta["deg_per_frame"], meta["yaw0_deg"], meta["CAM_DIST"], meta["CAM_HEIGHT"])
    p = np.stack([X, np.zeros_like(X), Z], axis=-1) - cam[None, None, :]
    z = np.sum(p * fwd[None, None, :], axis=-1)
    u = np.sum(p * right[None, None, :], axis=-1) / z * meta["FOCAL"] + 960.0
    v = -np.sum(p * up[None, None, :], axis=-1) / z * meta["FOCAL"] + 540.0
    return u, v

def bilinear_sample(img, x, y):
    h, w = img.shape[:2]
    x = np.clip(x, 0, w - 1.0001)
    y = np.clip(y, 0, h - 1.0001)
    x0, y0 = np.floor(x).astype(np.int32), np.floor(y).astype(np.int32)
    fx, fy = x - x0, y - y0
    if img.ndim == 3:
        fx, fy = fx[:, :, None], fy[:, :, None]
    return ((img[y0, x0] * (1 - fx) + img[y0, x0 + 1] * fx) * (1 - fy) +
            (img[y0 + 1, x0] * (1 - fx) + img[y0 + 1, x0 + 1] * fx) * fy)

def psnr(mse):
    return 99.9 if mse <= 1e-12 else 10.0 * np.log10((255.0 ** 2) / mse)

def get_avatar_mask(img):
    m = np.zeros((1080, 1920), dtype=bool)
    sub = img[350:780, 800:1120]
    m[350:780, 800:1120] = (sub.max(axis=-1) - sub.min(axis=-1)) > 15.0
    return m

def get_hud_mask(xx, yy):
    return ((xx < 230) & (yy < 90)) | ((xx >= 1560) & (xx <= 1860) & (yy >= 960) & (yy <= 990))

def luma(img):
    return 0.299 * img[:, :, 0] + 0.587 * img[:, :, 1] + 0.114 * img[:, :, 2]

# ---------------------------------------------------------------------
# 1. Exact 2D world texture autocorrelation to confirm the stud/checkerboard lattice!
# ---------------------------------------------------------------------
meta_s = load_meta("slow-b100")
a_s = load_bgra(os.path.join(BASE, "slow-b100", "a.bgra"))
b_s = load_bgra(os.path.join(BASE, "slow-b100", "b.bgra"))
t_s = load_bgra(os.path.join(BASE, "slow-b100", "truth.bgra"))
o_s = load_bgra(os.path.join(BASE, "slow-b100", "out.bgra"))
mv_s = load_mv(os.path.join(BASE, "slow-b100", "mv.f32"), *meta_s["flow"])
mix_s = 0.5 * (a_s + b_s)

# Resample world ground on [-6, -2] x [-2, 2] at 0.02 world unit resolution (200x200)
gx = np.linspace(-6.0, -2.0, 201)
gz = np.linspace(-2.0, 2.0, 201)
GX, GZ = np.meshgrid(gx, gz)
pu, pv = project_world(GX, GZ, meta_s["f"], meta_s)
pw = bilinear_sample(luma(a_s), pu, pv)
pw0 = pw - pw.mean()
var0 = np.mean(pw0 ** 2)
print("=== 2D WORLD AUTOCORRELATION OF GROUND TEXTURE AT HALF-INTEGER SHIFTS ===")
# step = 0.02 -> 0.5 units = 25 samples, 1.0 units = 50 samples
for dx_u in [0.0, 0.25, 0.5, 0.75, 1.0]:
    vals = []
    for dz_u in [0.0, 0.25, 0.5, 0.75, 1.0]:
        kx, kz = int(round(dx_u / 0.02)), int(round(dz_u / 0.02))
        s1 = pw0[:201-kz, :201-kx]
        s2 = pw0[kz:, kx:]
        r = np.mean(s1 * s2) / var0
        vals.append(f"({dx_u:.2f},{dz_u:.2f}):{r:+.2f}")
    print("  " + "  ".join(vals))

# ---------------------------------------------------------------------
# 2. Check checkerboard lattice (2*dwx, 2*dwz both int, same parity) AND square 0.5 lattice!
#    For checkerboard lattice: transform u = dwx + dwz, v = dwx - dwz -> BOTH u and v are integers!!
#    Area of fundamental cell of checkerboard lattice is 0.5 sq units (vs 1.0 for integer lattice).
#    So within Euclidean radius R in (dwx, dwz) around nearest checkerboard lattice point:
#    random uniform probability = pi * R^2 / 0.5 = 2 * pi * R^2!
#    For R=0.15: 14.1%; R=0.20: 25.1%!
# ---------------------------------------------------------------------
yy, xx = np.mgrid[0:1080, 0:1920].astype(np.float64)
av_u = get_avatar_mask(a_s) | get_avatar_mask(t_s) | get_avatar_mask(b_s)
hud_px = get_hud_mask(xx, yy)

print("\n=== CHECKERBOARD LATTICE ALIASING TEST (u=dwx+dwz, v=dwx-dwz in Z^2 \\ {(0,0)}) ===")
print("(Random uniform baseline: R<0.10 -> 6.3%, R<0.15 -> 14.1%, R<0.20 -> 25.1%)")
for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    ci, cj = np.arange(fw, dtype=np.float64), np.arange(fh, dtype=np.float64)
    cxx, cyy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
    tfx, tfy, isg_c, sc = analytic_flow(cxx, cyy, meta["f"], meta["f"] + 1.0, meta)
    err = np.hypot(mv[:, :, 0] - tfx, mv[:, :, 1] - tfy)
    wx1, wz1, _, _ = unproject_ground(cxx + tfx, cyy + tfy, meta["f"] + 1.0, meta)
    wx2, wz2, isg2, _ = unproject_ground(cxx + mv[:, :, 0], cyy + mv[:, :, 1], meta["f"] + 1.0, meta)
    dwx, dwz = wx2 - wx1, wz2 - wz1
    # Nearest checkerboard lattice point: u = dwx+dwz, v = dwx-dwz -> round(u), round(v)
    u_r, v_r = np.round(dwx + dwz), np.round(dwx - dwz)
    # Back to (dwx, dwz) lattice center:
    cx_lat, cz_lat = 0.5 * (u_r + v_r), 0.5 * (u_r - v_r)
    d_chk = np.hypot(dwx - cx_lat, dwz - cz_lat)
    is_nz_chk = (np.abs(u_r) + np.abs(v_r)) >= 1
    is_1step = (np.abs(u_r) <= 1) & (np.abs(v_r) <= 1) & is_nz_chk # (±0.5,±0.5), (±1,0), (0,±1)

    pi = np.clip(np.floor(cxx).astype(int), 0, 1919)
    pj = np.clip(np.floor(cyy).astype(int), 0, 1079)
    clean = isg_c & (sc < 120.0) & (~av_u[pj, pi]) & (~hud_px[pj, pi])
    wrong5 = clean & (err > 5.0) & isg2
    # Also check specifically y=540..810 (main failure zone)
    wrong5_mid = wrong5 & (cyy >= 540) & (cyy < 810)
    print(f"  {case:14s}: ALL err>5 (N={wrong5.sum():5d}): R<0.10={100*np.mean((d_chk[wrong5]<0.10)&is_nz_chk[wrong5]):4.1f}% R<0.15={100*np.mean((d_chk[wrong5]<0.15)&is_nz_chk[wrong5]):4.1f}% R<0.20={100*np.mean((d_chk[wrong5]<0.20)&is_nz_chk[wrong5]):4.1f}% (1-ring={100*np.mean((d_chk[wrong5]<0.20)&is_1step[wrong5]):4.1f}%) | y=540..810 R<0.20={100*np.mean((d_chk[wrong5_mid]<0.20)&is_nz_chk[wrong5_mid]):4.1f}%")

# Also check how many cells in slow-b100 have error near LOCAL screen stud period (±25% of P_local)!
fw, fh = meta_s["flow"]
ci, cj = np.arange(fw, dtype=np.float64), np.arange(fh, dtype=np.float64)
cxx, cyy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
tfx, tfy, isg_c, sc = analytic_flow(cxx, cyy, meta_s["f"], meta_s["f"] + 1.0, meta_s)
err_s = np.hypot(mv_s[:, :, 0] - tfx, mv_s[:, :, 1] - tfy)
wx1, wz1, _, _ = unproject_ground(cxx + tfx, cyy + tfy, meta_s["f"] + 1.0, meta_s)
# Compute screen length of the 4 nearest lattice jumps: (±0.5,±0.5), (1,0), (0,1)
u0, v0 = project_world(wx1, wz1, meta_s["f"] + 1.0, meta_s)
p_diag1 = np.hypot(*(np.array(project_world(wx1 + 0.5, wz1 + 0.5, meta_s["f"] + 1.0, meta_s)) - np.array([u0, v0])))
p_diag2 = np.hypot(*(np.array(project_world(wx1 + 0.5, wz1 - 0.5, meta_s["f"] + 1.0, meta_s)) - np.array([u0, v0])))
p_x1 = np.hypot(*(np.array(project_world(wx1 + 1.0, wz1, meta_s["f"] + 1.0, meta_s)) - np.array([u0, v0])))
p_z1 = np.hypot(*(np.array(project_world(wx1, wz1 + 1.0, meta_s["f"] + 1.0, meta_s)) - np.array([u0, v0])))
print("\n=== SCREEN-SPACE PERIODS OF NEAREST IDENTICAL-TILE LATTICE JUMPS (slow-b100, x=960) ===")
for y_val in [100, 250, 400, 500, 580, 650, 720, 800, 860]:
    j = int(y_val * fh / 1080)
    i = fw // 2
    print(f"  y={y_val:3d}: (+0.5,+0.5)={p_diag1[j,i]:5.1f}px, (+0.5,-0.5)={p_diag2[j,i]:5.1f}px, (1,0)={p_x1[j,i]:5.1f}px, (0,1)={p_z1[j,i]:5.1f}px | min={min(p_diag1[j,i],p_diag2[j,i],p_x1[j,i],p_z1[j,i]):5.1f}px")

# ---------------------------------------------------------------------
# 3. Check FlowScale synthesis: why is simpleWarp(mv) slightly worse than out on slow-b100 (31.33 vs 33.35)
#    yet on vec<=1px out=47.21 vs wMV=50.46? And check perf25 vs b100 by Y band!
# ---------------------------------------------------------------------
meta_p = load_meta("slow-perf25")
mv_p = load_mv(os.path.join(BASE, "slow-perf25", "mv.f32"), *meta_p["flow"])
o_p = load_bgra(os.path.join(BASE, "slow-perf25", "out.bgra"))
sq_s = np.mean((o_s - t_s) ** 2, axis=-1)
sq_p = np.mean((o_p - t_s) ** 2, axis=-1)
sq_m = np.mean((mix_s - t_s) ** 2, axis=-1)

# Check why benchmark said "centre 31.57 vs 43.74" — maybe centre excludes avatar or uses a different radius?
r_ell = np.hypot((xx - 960.0) / 960.0, (yy - 540.0) / 540.0)
r_ctr_noav = (r_ell < 0.55) & (~av_u) & (~hud_px)
print(f"\nslow-b100 r<0.55 excl avatar: out={psnr(sq_s[r_ctr_noav].mean()):.2f} dB, mix={psnr(sq_m[r_ctr_noav].mean()):.2f} dB")
print(f"slow-perf25 r<0.55 excl avatar: out={psnr(sq_p[r_ctr_noav].mean()):.2f} dB, mix={psnr(sq_m[r_ctr_noav].mean()):.2f} dB")
print(f"slow-b100 y=540..900 PSNR: out={psnr(sq_s[(yy>=540)&(yy<900)&(~av_u)].mean()):.2f}, perf25={psnr(sq_p[(yy>=540)&(yy<900)&(~av_u)].mean()):.2f}, mix={psnr(sq_m[(yy>=540)&(yy<900)&(~av_u)].mean()):.2f}")

# Check grey-mush blocks: distinguish (A) sharp wrong-phase blocks vs (B) mush blocks
# On slow-b100, in y=540..900, how much MSE is in mush (ratio<0.7) vs non-mush (ratio>=0.7) wrong-vector blocks?
def blk8_std(img):
    return luma(img).reshape(135, 8, 240, 8).transpose(0, 2, 1, 3).std(axis=(2, 3))
st_tr = blk8_std(t_s)
st_out = blk8_std(o_s)
blk_mse_s = sq_s.reshape(135, 8, 240, 8).mean(axis=(1, 3))
b_av = av_u.reshape(135, 8, 240, 8).any(axis=(1, 3))
b_hud = hud_px.reshape(135, 8, 240, 8).any(axis=(1, 3))
bx, by = (np.arange(240) + 0.5) * 8.0, (np.arange(135) + 0.5) * 8.0
b_xx, b_yy = np.meshgrid(bx, by)
_, _, b_isg, b_sd = analytic_flow(b_xx, b_yy, meta_s["f"], meta_s["f"] + 1.0, meta_s)
b_tex = b_isg & (b_sd < 120.0) & (~b_av) & (~b_hud) & (st_tr >= 3.0)
ratio = st_out / np.maximum(st_tr, 1e-6)
mush = b_tex & (ratio < 0.7)
tot_blk_mse = blk_mse_s.sum()
print(f"slow-b100 MSE share of mush blocks (5.6% tex blocks): {100*blk_mse_s[mush].sum()/tot_blk_mse:.1f}% of total frame MSE; non-mush tex ground: {100*blk_mse_s[b_tex & ~mush].sum()/tot_blk_mse:.1f}%")
print(f"  ratio percentiles on wrong-vector (err>5px) tex blocks: {np.percentile(ratio[b_tex & (err_s[np.clip((b_yy*fh/1080).astype(int),0,fh-1), np.clip((b_xx*fw/1920).astype(int),0,fw-1)] > 5.0)], [10,25,50,75,90]).round(2)}")

# ---------------------------------------------------------------------
# 4. Find worst regions and save 3 PNG crops for slow-b100!
#    Layout: truth | out | |out-truth|x4 | (a+b)/2
# ---------------------------------------------------------------------
# Search 256x256 sliding window (step 32) for worst outer region (r >= 0.55) and worst centre ground region (r < 0.55, excl avatar)
best_outer = (-1.0, 0, 0)
best_ctr = (-1.0, 0, 0)
W_CROP, H_CROP = 256, 256
for y0 in range(0, 1080 - H_CROP + 1, 32):
    for x0 in range(0, 1920 - W_CROP + 1, 32):
        cx0, cy0 = x0 + W_CROP / 2, y0 + H_CROP / 2
        r0 = np.hypot((cx0 - 960.0) / 960.0, (cy0 - 540.0) / 540.0)
        if av_u[y0:y0+H_CROP, x0:x0+W_CROP].any() or hud_px[y0:y0+H_CROP, x0:x0+W_CROP].any():
            continue
        mse_patch = float(sq_s[y0:y0+H_CROP, x0:x0+W_CROP].mean())
        if r0 >= 0.55 and mse_patch > best_outer[0]:
            best_outer = (mse_patch, x0, y0)
        if r0 < 0.55 and mse_patch > best_ctr[0]:
            best_ctr = (mse_patch, x0, y0)

print(f"\nWorst 256x256 outer patch: x={best_outer[1]}..{best_outer[1]+256}, y={best_outer[2]}..{best_outer[2]+256}, PSNR={psnr(best_outer[0]):.2f} dB (mix={psnr(sq_m[best_outer[2]:best_outer[2]+256, best_outer[1]:best_outer[1]+256].mean()):.2f} dB)")
print(f"Worst 256x256 ctr ground patch: x={best_ctr[1]}..{best_ctr[1]+256}, y={best_ctr[2]}..{best_ctr[2]+256}, PSNR={psnr(best_ctr[0]):.2f} dB (mix={psnr(sq_m[best_ctr[2]:best_ctr[2]+256, best_ctr[1]:best_ctr[1]+256].mean()):.2f} dB)")

def save_quad_crop(name, x0, y0, w, h):
    tr = t_s[y0:y0+h, x0:x0+w]
    ou = o_s[y0:y0+h, x0:x0+w]
    df = np.clip(np.abs(ou - tr) * 4.0, 0, 255)
    mx = mix_s[y0:y0+h, x0:x0+w]
    pad = 4
    bar_h = 22
    canvas = np.full((h + bar_h, w * 4 + pad * 3, 3), 24, dtype=np.uint8)
    panels = [tr, ou, df, mx]
    labels = [
        f"truth ({x0},{y0} {w}x{h})",
        f"out (PSNR {psnr(np.mean((ou-tr)**2)):.1f}dB)",
        "|out-truth| x4",
        f"(a+b)/2 (PSNR {psnr(np.mean((mx-tr)**2)):.1f}dB)",
    ]
    for idx, p in enumerate(panels):
        px0 = idx * (w + pad)
        canvas[bar_h:bar_h+h, px0:px0+w] = np.clip(np.round(p), 0, 255).astype(np.uint8)
    img = Image.fromarray(canvas)
    draw = ImageDraw.Draw(img)
    for idx, lbl in enumerate(labels):
        draw.text((idx * (w + pad) + 4, 4), lbl, fill=(240, 240, 240))
    path = os.path.join(OUT_DIR, name)
    img.save(path)
    print(f"Saved {path} ({img.size})")
    return path

os.makedirs(OUT_DIR, exist_ok=True)
save_quad_crop("r2-slow-b100-worst-outer.png", best_outer[1], best_outer[2], 256, 256)
save_quad_crop("r2-slow-b100-worst-ctr-ground.png", best_ctr[1], best_ctr[2], 256, 256)
# Avatar halo crop: covers full avatar + 32px border around [853..1066, 426..731] -> x=816, y=408, w=288, h=340
save_quad_crop("r2-slow-b100-avatar-halo.png", 816, 408, 288, 340)
