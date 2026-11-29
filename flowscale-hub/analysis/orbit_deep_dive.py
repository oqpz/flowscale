import os
import numpy as np
from PIL import Image, ImageDraw
import sys
sys.path.insert(0, r"D:\flowscale\flowscale-hub\analysis")
from orbit_metrics import (
    BASE, OUT_DIR, CASES, load_meta, load_bgra, load_mv,
    analytic_flow, cam_basis, bilinear_sample, psnr,
    compute_dist_outside, get_avatar_mask, get_hud_mask, luma
)

def unproject_ground(xs, ys, t, meta):
    D, H, F = meta["CAM_DIST"], meta["CAM_HEIGHT"], meta["FOCAL"]
    deg, yaw0 = meta["deg_per_frame"], meta["yaw0_deg"]
    cam, fwd, right, up = cam_basis(t, deg, yaw0, D, H)
    dx = (xs - 960.0) / F
    dy = -(ys - 540.0) / F
    d = fwd[None, None, :] + dx[:, :, None] * right[None, None, :] + dy[:, :, None] * up[None, None, :]
    is_g = d[:, :, 1] < -1e-6
    s = np.where(is_g, -cam[1] / np.where(is_g, d[:, :, 1], -1.0), np.nan)
    pw = cam[None, None, :] + s[:, :, None] * d
    return pw[:, :, 0], pw[:, :, 2], is_g, s

# ---------------------------------------------------------------------
# 1. Measure EXACT world-space stud period from a.bgra!
# ---------------------------------------------------------------------
meta_s = load_meta("slow-b100")
a_s = load_bgra(os.path.join(BASE, "slow-b100", "a.bgra"))
b_s = load_bgra(os.path.join(BASE, "slow-b100", "b.bgra"))
t_s = load_bgra(os.path.join(BASE, "slow-b100", "truth.bgra"))
o_s = load_bgra(os.path.join(BASE, "slow-b100", "out.bgra"))
mv_s = load_mv(os.path.join(BASE, "slow-b100", "mv.f32"), *meta_s["flow"])

yy, xx = np.mgrid[0:1080, 0:1920].astype(np.float64)
wx, wz, isg, s_px = unproject_ground(xx + 0.5, yy + 0.5, meta_s["f"], meta_s)
L_s = luma(a_s)

# Resample ground texture onto a regular world grid (wx in [-4, 4], wz in [-4, 4], step 0.02)
# Project world points (X, 0, Z) into frame f!
cam0, fwd0, right0, up0 = cam_basis(meta_s["f"], meta_s["deg_per_frame"], meta_s["yaw0_deg"], meta_s["CAM_DIST"], meta_s["CAM_HEIGHT"])
def project_world(X, Z, cam, fwd, right, up, F):
    p = np.stack([X, np.zeros_like(X), Z], axis=-1) - cam[None, None, :]
    z = np.sum(p * fwd[None, None, :], axis=-1)
    u = np.sum(p * right[None, None, :], axis=-1) / z * F + 960.0
    v = -np.sum(p * up[None, None, :], axis=-1) / z * F + 540.0
    return u, v

# Pick a clean ground patch in world coords (avoiding avatar around 0,0): X in [-8, -2], Z in [-3, 3]
gx = np.linspace(-8.0, -2.0, 600)
gz = np.linspace(-3.0, 3.0, 600)
GX, GZ = np.meshgrid(gx, gz)
pu, pv = project_world(GX, GZ, cam0, fwd0, right0, up0, meta_s["FOCAL"])
patch_w = bilinear_sample(L_s, pu, pv)
print(f"World patch [-8..-2, -3..3] screen bbox: u=[{pu.min():.0f}..{pu.max():.0f}], v=[{pv.min():.0f}..{pv.max():.0f}], std={patch_w.std():.2f}")

# 2D FFT / 1D autocorr along world X and world Z to find exact world stud period!
pw_zm = patch_w - patch_w.mean()
# 1D autocorr along X (step = 0.01 world units)
step = gx[1] - gx[0]
ac_x = np.array([np.mean(pw_zm[:, :-k] * pw_zm[:, k:]) for k in range(1, 250)]) / np.mean(pw_zm ** 2)
ac_z = np.array([np.mean(pw_zm[:-k, :] * pw_zm[k:, :]) for k in range(1, 250)]) / np.mean(pw_zm ** 2)
peaks_x = [k for k in range(5, len(ac_x) - 1) if ac_x[k] > ac_x[k-1] and ac_x[k] > ac_x[k+1] and ac_x[k] > 0.2]
peaks_z = [k for k in range(5, len(ac_z) - 1) if ac_z[k] > ac_z[k-1] and ac_z[k] > ac_z[k+1] and ac_z[k] > 0.2]
print("World X autocorr peaks (world units):", [(round((k+1)*step, 3), round(float(ac_x[k]), 3)) for k in peaks_x[:5]])
print("World Z autocorr peaks (world units):", [(round((k+1)*step, 3), round(float(ac_z[k]), 3)) for k in peaks_z[:5]])

# ---------------------------------------------------------------------
# 2. Screen-space stud period P_x(y), P_y(y) and band-by-band breakdown on slow-b100!
# ---------------------------------------------------------------------
stud_world = (peaks_x[0] + 1) * step if peaks_x else 1.0
print(f"Detected world stud pitch S = {stud_world:.4f} world units")

# Compute screen-space stud vector lengths at x=960 for every y band
fw, fh = meta_s["flow"]
ci = np.arange(fw, dtype=np.float64)
cj = np.arange(fh, dtype=np.float64)
c_xx, c_yy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
tfx, tfy, c_isg, c_s = analytic_flow(c_xx, c_yy, meta_s["f"], meta_s["f"] + 1.0, meta_s)
c_err = np.hypot(mv_s[:, :, 0] - tfx, mv_s[:, :, 1] - tfy)
c_tmag = np.hypot(tfx, tfy)
c_mvmag = np.hypot(mv_s[:, :, 0], mv_s[:, :, 1])

# Unproject cell center (x+tfx, y+tfy) vs (x+mvx, y+mvy) in frame f+1!
wx_tr, wz_tr, isg_tr, _ = unproject_ground(c_xx + tfx, c_yy + tfy, meta_s["f"] + 1.0, meta_s)
wx_mv, wz_mv, isg_mv, _ = unproject_ground(c_xx + mv_s[:, :, 0], c_yy + mv_s[:, :, 1], meta_s["f"] + 1.0, meta_s)
# World displacement error in stud units!
dwx = (wx_mv - wx_tr) / stud_world
dwz = (wz_mv - wz_tr) / stud_world
# Distance to nearest nonzero integer stud lattice point (m, n) != (0, 0)
m_near = np.round(dwx)
n_near = np.round(dwz)
is_nonzero_lattice = (np.abs(m_near) + np.abs(n_near)) >= 1
dist_to_lattice = np.hypot(dwx - m_near, dwz - n_near) # in stud units!

av_u = get_avatar_mask(a_s) | get_avatar_mask(t_s) | get_avatar_mask(b_s)
hud_px = get_hud_mask(xx, yy)
px_i = np.clip(np.floor(c_xx).astype(int), 0, 1919)
px_j = np.clip(np.floor(c_yy).astype(int), 0, 1079)
c_clean = c_isg & (c_s < 120.0) & (~av_u[px_j, px_i]) & (~hud_px[px_j, px_i])

# Compute local screen-space stud period (distance in px for 1 stud along X and Z)
u0, v0 = project_world(wx_tr, wz_tr, cam0, fwd0, right0, up0, meta_s["FOCAL"])
u1, v1 = project_world(wx_tr + stud_world, wz_tr, cam0, fwd0, right0, up0, meta_s["FOCAL"])
u2, v2 = project_world(wx_tr, wz_tr + stud_world, cam0, fwd0, right0, up0, meta_s["FOCAL"])
stud_px_x = np.hypot(u1 - u0, v1 - v0)
stud_px_z = np.hypot(u2 - u0, v2 - v0)
stud_px_min = np.minimum(stud_px_x, stud_px_z)
stud_px_med = 0.5 * (stud_px_x + stud_px_z)

print("\n=== SLOW-B100 BY VERTICAL BAND (Y) ===")
print(f"{'Y band':10s} | {'stud_px':11s} | {'med|tr|':7s} | {'<=1px':6s} | {'>5px':6s} | {'11-15':6s} | {'onLat<0.2':9s} | {'medErr':6s} | {'outPSNR':7s} | {'mixPSNR':7s} | {'%MSE':6s}")
sq_out = np.mean((o_s - t_s) ** 2, axis=-1)
sq_mix = np.mean((0.5 * (a_s + b_s) - t_s) ** 2, axis=-1)
tot_se = sq_out.sum()
for y0 in range(0, 1080, 90):
    y1 = y0 + 90
    m = c_clean & (c_yy >= y0) & (c_yy < y1)
    mp = (yy >= y0) & (yy < y1) & (~av_u) & (~hud_px)
    if m.sum() == 0:
        print(f"{y0:4d}-{y1:4d} | (sky/fog)   |         |        |        |        |           |        | {psnr(sq_out[mp].mean()):7.2f} | {psnr(sq_mix[mp].mean()):7.2f} | {100*sq_out[mp].sum()/tot_se:5.1f}%")
        continue
    e = c_err[m]
    wrong = m & (c_err > 2.0) & isg_mv
    # Among wrong vectors (>2px), what fraction land within 0.2 stud of a nonzero integer lattice shift (m,n)?
    # Note: random uniform in [0,1]^2 has area pi*0.2^2 = 12.6% chance of being within 0.2 of an integer!
    lat_frac = 100.0 * np.mean((dist_to_lattice[wrong] < 0.2) & is_nonzero_lattice[wrong]) if wrong.sum() > 0 else 0.0
    sx_m = np.median(stud_px_x[m])
    sz_m = np.median(stud_px_z[m])
    print(f"{y0:4d}-{y1:4d} | {sx_m:4.1f}/{sz_m:4.1f}px | {np.median(c_tmag[m]):7.2f} | {100*np.mean(e<=1):5.1f}% | {100*np.mean(e>5):5.1f}% | {100*np.mean((e>=11)&(e<=15)):5.1f}% | {lat_frac:8.1f}% | {np.median(e):6.2f} | {psnr(sq_out[mp].mean()):7.2f} | {psnr(sq_mix[mp].mean()):7.2f} | {100*sq_out[mp].sum()/tot_se:5.1f}%")

# Check lattice alignment across ALL 6 cases on wrong vectors (err > 2 px)!
print("\n=== WORLD-SPACE STUD LATTICE ALIGNMENT OF WRONG VECTORS (err > 2px, clean ground) ===")
print("(Random uniform baseline: <0.15 stud = 7.1%, <0.20 stud = 12.6%, <0.25 stud = 19.6%)")
for case in CASES:
    meta = load_meta(case)
    fw, fh = meta["flow"]
    mv = load_mv(os.path.join(BASE, case, "mv.f32"), fw, fh)
    ci = np.arange(fw, dtype=np.float64)
    cj = np.arange(fh, dtype=np.float64)
    cxx, cyy = np.meshgrid((ci + 0.5) * 1920.0 / fw, (cj + 0.5) * 1080.0 / fh)
    tfx, tfy, isg_c, sc = analytic_flow(cxx, cyy, meta["f"], meta["f"] + 1.0, meta)
    err = np.hypot(mv[:, :, 0] - tfx, mv[:, :, 1] - tfy)
    wx1, wz1, _, _ = unproject_ground(cxx + tfx, cyy + tfy, meta["f"] + 1.0, meta)
    wx2, wz2, isg2, _ = unproject_ground(cxx + mv[:, :, 0], cyy + mv[:, :, 1], meta["f"] + 1.0, meta)
    dwx = (wx2 - wx1) / stud_world
    dwz = (wz2 - wz1) / stud_world
    mn = np.round(dwx)
    nn = np.round(dwz)
    dlat = np.hypot(dwx - mn, dwz - nn)
    nzlat = (np.abs(mn) + np.abs(nn)) >= 1
    px_i = np.clip(np.floor(cxx).astype(int), 0, 1919)
    px_j = np.clip(np.floor(cyy).astype(int), 0, 1079)
    clean = isg_c & (sc < 120.0) & (~av_u[px_j, px_i]) & (~hud_px[px_j, px_i])
    wrong = clean & (err > 2.0) & isg2 & (np.hypot(dwx, dwz) < 20.0)
    # Count exact (m, n) hits within 0.2 stud
    hits_15 = 100.0 * np.mean((dlat[wrong] < 0.15) & nzlat[wrong])
    hits_20 = 100.0 * np.mean((dlat[wrong] < 0.20) & nzlat[wrong])
    hits_25 = 100.0 * np.mean((dlat[wrong] < 0.25) & nzlat[wrong])
    # Also check |m|+|n|==1 (exact 1-stud jump) vs >=2 (multi-stud jump)
    jump1 = 100.0 * np.mean((dlat[wrong] < 0.20) & (np.abs(mn[wrong]) + np.abs(nn[wrong]) == 1))
    jump2 = 100.0 * np.mean((dlat[wrong] < 0.20) & (np.abs(mn[wrong]) + np.abs(nn[wrong]) >= 2))
    # Also check fraction of wrong vectors with err within 0.25*local_stud_px of k*local_stud_px
    # Check median |mv| vs |true| on wrong vectors!
    mvm = np.hypot(mv[:, :, 0], mv[:, :, 1])
    trm = np.hypot(tfx, tfy)
    # Check if mv has systematic sign or huge magnitude!
    print(f"  {case:14s}: N_wrong={wrong.sum():5d} | lat<0.15={hits_15:4.1f}% <0.20={hits_20:4.1f}% <0.25={hits_25:4.1f}% (1-stud={jump1:4.1f}%, >=2-stud={jump2:4.1f}%) | wrong med|mv|={np.median(mvm[wrong]):5.1f} vs med|tr|={np.median(trm[wrong]):5.1f}, p90|mv|={np.percentile(mvm[wrong],90):5.1f}")
    if case == "slow-b100":
        # Inspect top (m,n) clusters and raw (mvx-tfx, mvy-tfy) on wrong vectors in y=540..810!
        w_mid = wrong & (cyy >= 540) & (cyy < 810)
        ex = (mv[:, :, 0] - tfx)[w_mid]
        ey = (mv[:, :, 1] - tfy)[w_mid]
        print(f"    slow-b100 y=540..810 wrong: ex p10/25/50/75/90={np.percentile(ex,[10,25,50,75,90]).round(1)}, ey p10/25/50/75/90={np.percentile(ey,[10,25,50,75,90]).round(1)}")
        print(f"    slow-b100 y=540..810 wrong: mvx p10/25/50/75/90={np.percentile(mv[:,:,0][w_mid],[10,25,50,75,90]).round(1)}, mvy={np.percentile(mv[:,:,1][w_mid],[10,25,50,75,90]).round(1)}")
        print(f"    slow-b100 y=540..810 wrong: tfx p10/25/50/75/90={np.percentile(tfx[w_mid],[10,25,50,75,90]).round(1)}, tfy={np.percentile(tfy[w_mid],[10,25,50,75,90]).round(1)}")
        # Print 15 sample wrong cells in y=600..750
        idx = np.where(w_mid)
        step_i = max(1, len(idx[0]) // 15)
        print("    Sample wrong cells (x, y) | true=(tx,ty) | mv=(mx,my) | err_px | stud_px | dWorld(studs):")
        for k in range(0, len(idx[0]), step_i)[:15]:
            j, i = idx[0][k], idx[1][k]
            print(f"      ({c_xx[j,i]:6.1f},{c_yy[j,i]:5.1f}) | tr=({tfx[j,i]:5.2f},{tfy[j,i]:5.2f}) | mv=({mv[j,i,0]:6.2f},{mv[j,i,1]:6.2f}) | e={err[j,i]:5.1f} | P={stud_px_x[j,i]:4.1f} | dw=({dwx[j,i]:+5.2f},{dwz[j,i]:+5.2f})")

# ---------------------------------------------------------------------
# 3. Grey mush mechanism on slow-b100: compare out vs warp_mv vs mix vs truth!
# ---------------------------------------------------------------------
print("\n=== Q3 MECHANISM ON SLOW-B100 (MUSH BLOCKS: std_out/std_truth < 0.7) ===")
u_x = (xx + 0.5) * fw / 1920.0 - 0.5
u_y = (yy + 0.5) * fh / 1080.0 - 0.5
mv_up_x = bilinear_sample(mv_s[:, :, 0], u_x, u_y)
mv_up_y = bilinear_sample(mv_s[:, :, 1], u_x, u_y)
warp_a = bilinear_sample(a_s, xx - 0.5 * mv_up_x, yy - 0.5 * mv_up_y)
warp_b = bilinear_sample(b_s, xx + 0.5 * mv_up_x, yy + 0.5 * mv_up_y)
warp_mv = 0.5 * (warp_a + warp_b)
mix_s = 0.5 * (a_s + b_s)

def blk8_std(img):
    return luma(img).reshape(135, 8, 240, 8).transpose(0, 2, 1, 3).std(axis=(2, 3))

st_tr = blk8_std(t_s)
st_out = blk8_std(o_s)
st_wmv = blk8_std(warp_mv)
st_mix = blk8_std(mix_s)
st_wa = blk8_std(warp_a)
st_wb = blk8_std(warp_b)

bx = (np.arange(240) + 0.5) * 8.0
by = (np.arange(135) + 0.5) * 8.0
b_xx, b_yy = np.meshgrid(bx, by)
_, _, b_isg, b_s_dist = analytic_flow(b_xx, b_yy, meta_s["f"], meta_s["f"] + 1.0, meta_s)
b_av = av_u.reshape(135, 8, 240, 8).any(axis=(1, 3))
b_hud = hud_px.reshape(135, 8, 240, 8).any(axis=(1, 3))
b_tex = b_isg & (b_s_dist < 120.0) & (~b_av) & (~b_hud) & (st_tr >= 3.0)
mush = b_tex & ((st_out / np.maximum(st_tr, 1e-6)) < 0.7)

def blk_rmse(img1, img2):
    return np.sqrt(np.mean((img1 - img2).reshape(135, 8, 240, 8, 3) ** 2, axis=(1, 3, 4)))

print(f"In mush blocks (N={mush.sum()}):")
print(f"  mean std: truth={st_tr[mush].mean():.2f}, out={st_out[mush].mean():.2f}, warp_mv={st_wmv[mush].mean():.2f}, mix={st_mix[mush].mean():.2f}, warp_a={st_wa[mush].mean():.2f}, warp_b={st_wb[mush].mean():.2f}")
print(f"  mean RMSE: out-truth={blk_rmse(o_s,t_s)[mush].mean():.2f}, out-mix={blk_rmse(o_s,mix_s)[mush].mean():.2f}, out-warp_mv={blk_rmse(o_s,warp_mv)[mush].mean():.2f}, warp_mv-truth={blk_rmse(warp_mv,t_s)[mush].mean():.2f}, mix-truth={blk_rmse(mix_s,t_s)[mush].mean():.2f}")
print(f"  mean |warp_a - warp_b| in mush={blk_rmse(warp_a,warp_b)[mush].mean():.2f} vs non-mush={blk_rmse(warp_a,warp_b)[b_tex & ~mush].mean():.2f}")
print(f"  mush Y distribution: y<270={100*np.mean(b_yy[mush]<270):.1f}%, 270-540={100*np.mean((b_yy[mush]>=270)&(b_yy[mush]<540)):.1f}%, 540-810={100*np.mean((b_yy[mush]>=540)&(b_yy[mush]<810)):.1f}%, 810+={100*np.mean(b_yy[mush]>=810):.1f}%")

# ---------------------------------------------------------------------
# 4. Avatar halo clean breakdown (static torso/head vs swinging arms)
# ---------------------------------------------------------------------
print("\n=== Q4 CLEAN AVATAR HALO BREAKDOWN (EXCLUDE SWINGING ARMS vs INCLUDE) ===")
# Identify where arms swing: pixels where av_a != av_b
av_a = get_avatar_mask(a_s)
av_t = get_avatar_mask(t_s)
av_b = get_avatar_mask(b_s)
arm_xor = av_a ^ av_b
ay, ax = np.where(arm_xor)
print(f"Swinging arm xor(a,b) bbox: x=[{ax.min()}..{ax.max()}], y=[{ay.min()}..{ay.max()}], px={arm_xor.sum()}")
# Also print true background flow magnitude around avatar (top/head y<480, mid/torso 480..620, bottom/legs y>620)
dist_u = compute_dist_outside(av_u, max_r=64)
dist_in_u = compute_dist_outside(~(av_a & av_b), max_r=64)
for case in ["slow-b100", "slow-perf25", "medium-b100", "fast-b100"]:
    meta = load_meta(case)
    fwc, fhc = meta["flow"]
    ac = load_bgra(os.path.join(BASE, case, "a.bgra"))
    bc = load_bgra(os.path.join(BASE, case, "b.bgra"))
    tc = load_bgra(os.path.join(BASE, case, "truth.bgra"))
    oc = load_bgra(os.path.join(BASE, case, "out.bgra"))
    mvc = load_mv(os.path.join(BASE, case, "mv.f32"), fwc, fhc)
    mixc = 0.5 * (ac + bc)
    av_ac, av_tc, av_bc = get_avatar_mask(ac), get_avatar_mask(tc), get_avatar_mask(bc)
    av_uc = av_ac | av_tc | av_bc
    av_sc = av_ac & av_bc & (np.abs(ac - bc).mean(axis=-1) < 2.0)
    du = compute_dist_outside(av_uc, max_r=64)
    din = compute_dist_outside(~av_sc, max_r=64)
    ring_clean = (~av_uc) & (du >= 4.0) & (du <= 16.0)
    ring_0_4 = (~av_uc) & (du > 0.0) & (du < 4.0)
    # Cells
    ci = np.arange(fwc, dtype=np.float64)
    cj = np.arange(fhc, dtype=np.float64)
    cxx, cyy = np.meshgrid((ci + 0.5) * 1920.0 / fwc, (cj + 0.5) * 1080.0 / fhc)
    tfx, tfy, _, _ = analytic_flow(cxx, cyy, meta["f"], meta["f"] + 1.0, meta)
    trm = np.hypot(tfx, tfy)
    mvm = np.hypot(mvc[:, :, 0], mvc[:, :, 1])
    err = np.hypot(mvc[:, :, 0] - tfx, mvc[:, :, 1] - tfy)
    pi = np.clip(np.floor(cxx).astype(int), 0, 1919)
    pj = np.clip(np.floor(cyy).astype(int), 0, 1079)
    cr = ring_clean[pj, pi]
    cr_nz = cr & (trm >= 1.5) # cells in ring where true bg motion is clearly nonzero!
    cin_edge = av_sc[pj, pi] & (din[pj, pi] <= 16.0)
    cin_edge_nz = cin_edge & (trm >= 1.5)
    # Inside static avatar edge: does mv align with bg flow? (cos > 0.7 and |mv| > 0.5*|tr|)
    dot = mvc[:, :, 0] * tfx + mvc[:, :, 1] * tfy
    bg_aligned = (mvm > 0.5 * trm) & (dot > 0.7 * mvm * np.maximum(trm, 1e-6))
    sqo = np.mean((oc - tc) ** 2, axis=-1)
    sqm = np.mean((mixc - tc) ** 2, axis=-1)
    print(f"  {case:12s}: clean_ring(4-16) out={psnr(sqo[ring_clean].mean()):5.2f} mix={psnr(sqm[ring_clean].mean()):5.2f} (0-4px out={psnr(sqo[ring_0_4].mean()):5.2f} mix={psnr(sqm[ring_0_4].mean()):5.2f}) | ring(|tr|>=1.5, N={cr_nz.sum():3d}): <=1px={100*np.mean(err[cr_nz]<=1):4.1f}% av->bg(|mv|<0.5)={100*np.mean(mvm[cr_nz]<0.5):4.1f}% (<0.5*|tr|)={100*np.mean(mvm[cr_nz]<0.5*trm[cr_nz]):4.1f}% | inside_edge(|tr|>=1.5, N={cin_edge_nz.sum():3d}): |mv|>1={100*np.mean(mvm[cin_edge_nz]>1):4.1f}% bg_aligned={100*np.mean(bg_aligned[cin_edge_nz]):4.1f}% med|mv|={np.median(mvm[cin_edge_nz]):4.2f}")
