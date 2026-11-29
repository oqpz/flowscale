import os
import re
import numpy as np
from PIL import Image

BASE = r"D:\flowscale-ab\orbitdump"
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
    D = meta["CAM_DIST"]
    H = meta["CAM_HEIGHT"]
    F = meta["FOCAL"]
    deg = meta["deg_per_frame"]
    yaw0 = meta["yaw0_deg"]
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
    return x1 - xs, y1 - ys, is_ground, s, p_world

def bilinear_sample(img, x, y):
    h, w, c = img.shape
    x = np.clip(x, 0, w - 1.0001)
    y = np.clip(y, 0, h - 1.0001)
    x0 = np.floor(x).astype(np.int32)
    y0 = np.floor(y).astype(np.int32)
    fx = (x - x0)[:, :, None]
    fy = (y - y0)[:, :, None]
    return ((img[y0, x0] * (1 - fx) + img[y0, x0 + 1] * fx) * (1 - fy) +
            (img[y0 + 1, x0] * (1 - fx) + img[y0 + 1, x0 + 1] * fx) * fy)

def psnr_mse(mse):
    if mse <= 1e-12:
        return 99.9
    return 10.0 * np.log10((255.0 ** 2) / mse)

def compute_dist_outside(mask):
    # Exact Euclidean distance transform for binary mask (distance from True pixels)
    # Use scipy if available, else fast Felzenszwalb 1D parabola EDT in pure numpy
    try:
        from scipy.ndimage import distance_transform_edt
        return distance_transform_edt(~mask)
    except ImportError:
        pass
    # Pure numpy 2D EDT (fast enough on 1080x1920? Let's do cropped around avatar or separable)
    # Avatar is inside a ~400x400 box; outside that box we can clip or run Chamfer/exact
    h, w = mask.shape
    # Fast exact EDT on bounding box padded by 64 px
    ys, xs = np.where(mask)
    y0, y1 = max(0, ys.min() - 64), min(h, ys.max() + 65)
    x0, x1 = max(0, xs.min() - 64), min(w, xs.max() + 65)
    dist = np.full((h, w), 999.0, dtype=np.float32)
    sub = mask[y0:y1, x0:x1]
    sh, sw = sub.shape
    # Vertical pass: distance to nearest True in same column
    inf = 1e9
    g = np.where(sub, 0.0, inf).astype(np.float32)
    for r in range(1, sh):
        g[r] = np.minimum(g[r], g[r - 1] + 1.0)
    for r in range(sh - 2, -1, -1):
        g[r] = np.minimum(g[r], g[r + 1] + 1.0)
    g2 = g * g
    # Horizontal exact pass using shifts up to 64
    best = g2.copy()
    for dx in range(1, 65):
        d2 = float(dx * dx)
        best[:, dx:] = np.minimum(best[:, dx:], g2[:, :-dx] + d2)
        best[:, :-dx] = np.minimum(best[:, :-dx], g2[:, dx:] + d2)
    dist[y0:y1, x0:x1] = np.sqrt(best)
    return dist

# Step 1: Inspect avatar, HUD, stud period, and pixel-center convention on slow-b100 and fast-b100
meta_s = load_meta("slow-b100")
a_s = load_bgra(os.path.join(BASE, "slow-b100", "a.bgra"))
b_s = load_bgra(os.path.join(BASE, "slow-b100", "b.bgra"))
t_s = load_bgra(os.path.join(BASE, "slow-b100", "truth.bgra"))

# Check exact avatar segmentation in x=750..1170, y=300..800
# Ground has very low chroma (max(RGB)-min(RGB) <= 15). Let's check chroma histogram in center box!
box = t_s[300:800, 750:1170]
chroma = box.max(axis=-1) - box.min(axis=-1)
print("Chroma percentiles in center box [300:800, 750:1170]:", np.percentile(chroma, [50, 80, 85, 90, 95, 99]))
# Check ground chroma outside avatar
g_chroma = (t_s[100:700, 250:700].max(axis=-1) - t_s[100:700, 250:700].min(axis=-1))
print("Ground chroma max/99.9%:", g_chroma.max(), np.percentile(g_chroma, 99.9))

# Also check dark/bright avatar parts (maybe avatar has dark legs or outline?)
# Compare truth vs warped a using analytic flow on fast-b100!
meta_f = load_meta("fast-b100")
a_f = load_bgra(os.path.join(BASE, "fast-b100", "a.bgra"))
b_f = load_bgra(os.path.join(BASE, "fast-b100", "b.bgra"))
t_f = load_bgra(os.path.join(BASE, "fast-b100", "truth.bgra"))
yy, xx = np.mgrid[0:1080, 0:1920].astype(np.float64)

# Verify exact subpixel convention (0.0 vs 0.5) on ground ROI
for off in [0.0, 0.5]:
    fx, fy, _, _, _ = analytic_flow(xx[100:600, 250:650] + off, yy[100:600, 250:650] + off, meta_f["f"], meta_f["f"] + 0.5, meta_f)
    tw = bilinear_sample(t_f, xx[100:600, 250:650] + fx, yy[100:600, 250:650] + fy)
    print(f"fast a->truth off={off}: PSNR={psnr_mse(np.mean((a_f[100:600,250:650]-tw)**2)):.2f} dB")

# Find exact avatar silhouette from chroma > 15 inside [300:800, 750:1170] AND check if any low-chroma pixels differ from ground
av_chroma = np.zeros((1080, 1920), dtype=bool)
av_chroma[300:800, 750:1170] = chroma > 15.0
ys_a, xs_a = np.where(av_chroma)
print(f"Avatar chroma>15 bbox: x=[{xs_a.min()}..{xs_a.max()}], y=[{ys_a.min()}..{ys_a.max()}], pixels={av_chroma.sum()}")

# Check if avatar has any low-chroma pixels (e.g. black border or grey legs) by warping fast-b100 ground
fx_f, fy_f, isg_f, s_f, pw_f = analytic_flow(xx + 0.5, yy + 0.5, meta_f["f"], meta_f["f"] + 1.0, meta_f)
b_warp_f = bilinear_sample(b_f, xx + fx_f, yy + fy_f)
diff_warp = np.abs(a_f - b_warp_f).mean(axis=-1)
diff_static = np.abs(a_f - b_f).mean(axis=-1)
# Pixels where static diff < 2 and ground-warp diff > 5 inside center box are static avatar pixels!
extra_static = np.zeros((1080, 1920), dtype=bool)
extra_static[300:800, 750:1170] = (diff_static[300:800, 750:1170] < 3.0) & (diff_warp[300:800, 750:1170] > 5.0) & (~av_chroma[300:800, 750:1170])
print(f"Extra low-chroma static pixels in avatar box: {extra_static.sum()}")
if extra_static.sum() > 0:
    ey, ex = np.where(extra_static)
    print(f"  bbox: x=[{ex.min()}..{ex.max()}], y=[{ey.min()}..{ey.max()}], mean RGB={t_f[extra_static].mean(axis=0).round(1)}")

# Check avatar moving parts (arms!) between a_s, t_s, b_s
av_a = np.zeros((1080, 1920), dtype=bool)
av_b = np.zeros((1080, 1920), dtype=bool)
av_a[300:800, 750:1170] = (a_s[300:800, 750:1170].max(axis=-1) - a_s[300:800, 750:1170].min(axis=-1)) > 15.0
av_b[300:800, 750:1170] = (b_s[300:800, 750:1170].max(axis=-1) - b_s[300:800, 750:1170].min(axis=-1)) > 15.0
print(f"Avatar pixel count a={av_a.sum()}, truth={av_chroma.sum()}, b={av_b.sum()}, xor(a,b)={(av_a ^ av_b).sum()}")
av_diff_ab = np.abs(a_s - b_s).mean(axis=-1)
print(f"Inside avatar (a&b): mean |a-b|={av_diff_ab[av_a & av_b].mean():.2f}, frac >2={(av_diff_ab[av_a & av_b] > 2).mean():.4f}")

# Check HUD regions using fast-b100 static mask outside avatar
hud_cand = (diff_static < 1.5) & (diff_warp > 4.0) & (~av_chroma) & (yy < 900)
# Check top-left and bottom-right specifically
print(f"HUD static cand y<100, x<300: {hud_cand[0:100, 0:300].sum()}")
# Check bottom-right text (y=900..1020, x=1500..1900) where sky/fog diff_warp might be small; check local contrast
br_patch = t_s[950:1000, 1550:1880]
print(f"Bot-right patch RGB min={br_patch.min(axis=(0,1)).round(0)} max={br_patch.max(axis=(0,1)).round(0)}")
# Check top-left HUD RGB range
tl_patch = t_s[0:100, 0:250]
print(f"Top-left patch RGB min={tl_patch.min(axis=(0,1)).round(0)} max={tl_patch.max(axis=(0,1)).round(0)}")

# Measure empirical and analytic stud period vs y!
print("\nLocal ground distance s(y) and analytic stud period (px/stud) vs y at x=960:")
# World coords change per pixel -> 1 / |dp_world/dx| gives px per world unit!
# Wait: let's check empirically via 1D autocorrelation of a_s[y, 200:700] to find exact stud period in px!
luma_s = 0.299 * a_s[:, :, 0] + 0.587 * a_s[:, :, 1] + 0.114 * a_s[:, :, 2]
for y in [50, 150, 250, 350, 450, 550, 650, 750, 850, 950]:
    row = luma_s[y, 200:700] - luma_s[y, 200:700].mean()
    std = row.std()
    # Autocorrelation for lags 3..45
    ac = [np.corrcoef(row[:-lag], row[lag:])[0, 1] for lag in range(3, 45)]
    best_lag = int(np.argmax(ac)) + 3
    best_corr = ac[best_lag - 3]
    # Analytic world scale: ||pw(x+1,y) - pw(x,y)||
    dp = np.linalg.norm(pw_f[y, 451] - pw_f[y, 450])
    # Also compute true slow/med/fast flow mag at (450, y)
    print(f"  y={y:3d}: dist_s={s_f[y,450]:6.1f}, row_std={std:5.2f}, ac_peak_lag={best_lag:2d} px (r={best_corr:.2f}), 1/dp={1.0/dp:5.2f} px/unit")
