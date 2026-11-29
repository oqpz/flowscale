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
    # BGRA -> RGB float32 [0,255]
    return arr[:, :, [2, 1, 0]].astype(np.float32)

def load_mv(path, fw, fh):
    return np.fromfile(path, dtype=np.float32).reshape(fh, fw, 2)

def psnr(a, b, mask=None):
    diff = a - b
    if mask is not None:
        mse = np.mean(diff[mask] ** 2)
    else:
        mse = np.mean(diff ** 2)
    if mse <= 0:
        return 999.0
    return 10.0 * np.log10((255.0 ** 2) / mse)

def cam_basis(t, deg_per_frame, yaw0_deg=20.0, D=14.0, H=6.5, flip_up=False):
    yaw = np.deg2rad(yaw0_deg + deg_per_frame * t)
    s, c = np.sin(yaw), np.cos(yaw)
    cam = np.array([s * D, H, c * D], dtype=np.float64)
    fwd = np.array([-s * D, -H + 1.0, -c * D], dtype=np.float64)
    fwd /= np.linalg.norm(fwd)
    right = np.array([fwd[2], 0.0, -fwd[0]], dtype=np.float64)
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    if flip_up:
        up = -up
    return cam, fwd, right, up

def analytic_flow(xs, ys, t0, t1, meta, flip_up=False):
    # xs, ys: arrays of pixel coords
    D = meta["CAM_DIST"]
    H = meta["CAM_HEIGHT"]
    F = meta["FOCAL"]
    deg = meta["deg_per_frame"]
    yaw0 = meta["yaw0_deg"]
    cam0, fwd0, right0, up0 = cam_basis(t0, deg, yaw0, D, H, flip_up=flip_up)
    cam1, fwd1, right1, up1 = cam_basis(t1, deg, yaw0, D, H, flip_up=flip_up)

    dx = (xs - 960.0) / F
    dy = -(ys - 540.0) / F
    # ray d0 = fwd0 + dx*right0 + dy*up0
    d0 = fwd0[None, None, :] + dx[:, :, None] * right0[None, None, :] + dy[:, :, None] * up0[None, None, :]

    # Ground plane y=0: cam0.y + s * d0.y = 0 => s = -cam0.y / d0.y
    is_ground = d0[:, :, 1] < -1e-6
    s = np.where(is_ground, -cam0[1] / np.where(is_ground, d0[:, :, 1], -1.0), 1.0)
    # world point for ground; for sky use infinite point in direction d0
    p_rel1 = np.where(is_ground[:, :, None],
                      (cam0[None, None, :] + s[:, :, None] * d0) - cam1[None, None, :],
                      d0)

    z1 = np.sum(p_rel1 * fwd1[None, None, :], axis=-1)
    x1 = np.sum(p_rel1 * right1[None, None, :], axis=-1) / z1 * F + 960.0
    y1 = -np.sum(p_rel1 * up1[None, None, :], axis=-1) / z1 * F + 540.0
    return x1 - xs, y1 - ys, is_ground, s

def bilinear_sample(img, x, y):
    h, w, c = img.shape
    x = np.clip(x, 0, w - 1.0001)
    y = np.clip(y, 0, h - 1.0001)
    x0 = np.floor(x).astype(np.int32)
    y0 = np.floor(y).astype(np.int32)
    fx = (x - x0)[:, :, None]
    fy = (y - y0)[:, :, None]
    v00 = img[y0, x0]
    v10 = img[y0, x0 + 1]
    v01 = img[y0 + 1, x0]
    v11 = img[y0 + 1, x0 + 1]
    return (v00 * (1 - fx) + v10 * fx) * (1 - fy) + (v01 * (1 - fx) + v11 * fx) * fy

# Check slow-b100 first
meta = load_meta("slow-b100")
print("slow-b100 meta:", meta)
a = load_bgra(os.path.join(BASE, "slow-b100", "a.bgra"))
b = load_bgra(os.path.join(BASE, "slow-b100", "b.bgra"))
truth = load_bgra(os.path.join(BASE, "slow-b100", "truth.bgra"))
out = load_bgra(os.path.join(BASE, "slow-b100", "out.bgra"))
mv = load_mv(os.path.join(BASE, "slow-b100", "mv.f32"), *meta["flow"])

# Check basic benchmark PSNR numbers
h, w = 1080, 1920
yy, xx = np.mgrid[0:h, 0:w].astype(np.float64)
r_norm = np.hypot((xx - 960.0) / 960.0, (yy - 540.0) / 540.0)
r_px_norm = np.hypot((xx - 960.0) / 960.0, (yy - 540.0) / 960.0)
mix = 0.5 * (a + b)

print(f"slow-b100 ALL   out vs truth: {psnr(out, truth):.2f} dB, mix vs truth: {psnr(mix, truth):.2f} dB")
for name, m in [("r_ell<0.55", r_norm < 0.55), ("r_circ<0.55", r_px_norm < 0.55)]:
    print(f"  {name}: out={psnr(out, truth, m):.2f} dB, mix={psnr(mix, truth, m):.2f} dB")
# Also check central box 55% or radius < 0.55*min(w,h)/2
for name, m in [
    ("box_0.55", (np.abs(xx - 960) < 0.55 * 960) & (np.abs(yy - 540) < 0.55 * 540)),
    ("r_ell<0.55_outer", r_norm >= 0.55),
]:
    print(f"  {name}: out={psnr(out, truth, m):.2f} dB, mix={psnr(mix, truth, m):.2f} dB")

# Check image vertical profile to see where sky vs ground is
print("\nVertical mean RGB at x=200:")
for y in range(0, 1080, 100):
    print(f"  y={y:4d}: a={a[y,200].round(1)}")

# Test analytic flow on fast-b100 (big motion makes verification super clear!)
meta_f = load_meta("fast-b100")
af = load_bgra(os.path.join(BASE, "fast-b100", "a.bgra"))
bf = load_bgra(os.path.join(BASE, "fast-b100", "b.bgra"))
tf = load_bgra(os.path.join(BASE, "fast-b100", "truth.bgra"))
mvf = load_mv(os.path.join(BASE, "fast-b100", "mv.f32"), *meta_f["flow"])

print("\nTesting analytic flow conventions on fast-b100 (ground ROI y=700..1050, x=200..600):")
ys_roi, xs_roi = np.mgrid[700:1050, 200:600].astype(np.float64)
for flip_up in [False, True]:
    for pix_off in [0.0, 0.5]:
        fx, fy, is_g, s = analytic_flow(xs_roi + pix_off, ys_roi + pix_off, meta_f["f"], meta_f["f"] + 1, meta_f, flip_up=flip_up)
        # Flow is prev->curr: pixel (x,y) in a moves to (x+fx, y+fy) in b.
        # So b(x+fx, y+fy) should equal a(x,y)!
        b_warped = bilinear_sample(bf, xs_roi + fx, ys_roi + fy)
        p_ab = psnr(af[700:1050, 200:600], b_warped)
        # Also check backward: a(x-fx, y-fy) vs b(x,y)
        fx_b, fy_b, _, _ = analytic_flow(xs_roi + pix_off, ys_roi + pix_off, meta_f["f"] + 1, meta_f["f"], meta_f, flip_up=flip_up)
        a_warped = bilinear_sample(af, xs_roi + fx_b, ys_roi + fy_b)
        p_ba = psnr(bf[700:1050, 200:600], a_warped)
        print(f"  flip_up={str(flip_up):5s} off={pix_off}: is_g={is_g.mean():.2f} mean_flow=({fx.mean():.2f},{fy.mean():.2f}) PSNR(a, b(x+f))={p_ab:.2f} PSNR(b, a(x+fb))={p_ba:.2f}")

# Compare mv.f32 in same ROI on fast-b100
fw, fh = meta_f["flow"]
ci = np.arange(fw)
cj = np.arange(fh)
cx = (ci + 0.5) * 1920.0 / fw
cy = (cj + 0.5) * 1080.0 / fh
roi_i = (cx >= 200) & (cx < 600)
roi_j = (cy >= 700) & (cy < 1050)
mv_roi = mvf[np.ix_(roi_j, roi_i)]
print(f"fast-b100 mv.f32 in ROI: mean=({mv_roi[:,:,0].mean():.2f}, {mv_roi[:,:,1].mean():.2f}), median=({np.median(mv_roi[:,:,0]):.2f}, {np.median(mv_roi[:,:,1]):.2f})")

# Check all 6 cases PSNR overview
print("\nAll 6 cases PSNR (all / r_ell<0.55 / r_ell>=0.55):")
for c in CASES:
    ac = load_bgra(os.path.join(BASE, c, "a.bgra"))
    bc = load_bgra(os.path.join(BASE, c, "b.bgra"))
    tc = load_bgra(os.path.join(BASE, c, "truth.bgra"))
    oc = load_bgra(os.path.join(BASE, c, "out.bgra"))
    mc = 0.5 * (ac + bc)
    print(f"  {c:14s}: ALL out={psnr(oc,tc):5.2f} mix={psnr(mc,tc):5.2f} | CTR out={psnr(oc,tc,r_norm<0.55):5.2f} mix={psnr(mc,tc,r_norm<0.55):5.2f} | OUT out={psnr(oc,tc,r_norm>=0.55):5.2f} mix={psnr(mc,tc,r_norm>=0.55):5.2f}")
