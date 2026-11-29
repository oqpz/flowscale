"""Parse fgbench logs into summary.json and compare with fgbench/baseline.json.
Usage: python fgbench_compare.py <run-dir> [--baseline]
Higher is better for every metric (PSNR dB, contrast retention). A metric regresses when it drops by more
than its tolerance (0.10 dB PSNR, 0.010 contrast); prints REGRESSION lines and exits 1 if any.
"""
import json
import re
import sys
from pathlib import Path

CONFIGS = ("b100", "b50", "b25", "perf100", "perf25", "low25", "crossfade", "repeat")


def read(path):
    if not path.exists():
        return ""
    raw = path.read_bytes()
    for enc in ("utf-8-sig", "utf-16"):
        try:
            text = raw.decode(enc)
            if "fg_" in text or "config" in text or "overall" in text:
                return text
        except UnicodeDecodeError:
            pass
    return raw.decode("utf-8", "replace")


def parse(run):
    s = {}
    num = r"(-?[\d.]+)"
    # fg_flick.log = fg_orbit with ORBIT_FLICK (Roblox mouse flick, avatar moving with pitch).
    # The flick log's own "-- overall" block is dropped so it cannot overwrite the standard orbit.* keys.
    t = read(run / "fg_orbit.log") + "\n" + read(run / "fg_flick.log").split("-- overall")[0]
    speed = None
    for line in t.splitlines():
        m = re.match(r"-- (slow|medium|fast|flick) orbit", line)
        if m:
            speed = m.group(1)
            continue
        if line.startswith("-- overall"):
            speed = "overall"
            continue
        parts = line.split()
        if not parts or parts[0] not in CONFIGS:
            continue
        c = parts[0]
        if speed == "overall":
            m = re.search(rf"all\s+{num}\s+outer\s+{num}\s+contrast\s+{num}\s+worst\s+{num}", line)
            if m:
                s[f"orbit.{c}.all"], s[f"orbit.{c}.outer"], s[f"orbit.{c}.contrast"], s[f"orbit.{c}.worst"] = map(float, m.groups())
        elif speed:
            v = re.findall(num, " ".join(parts[1:]))
            if len(v) >= 8:
                keys = ("all", "outer", "centre", "halo", "avatar", "hud", "contrast", "worst")
                for k, x in zip(keys, v[:8]):
                    s[f"orbit_{speed}.{c}.{k}"] = float(x)
    t = read(run / "fg_ship.log")
    for line in t.splitlines():
        parts = line.split()
        if parts and parts[0] in CONFIGS:
            v = re.findall(num, " ".join(parts[1:]))
            for k, x in zip(("all", "board", "lines", "ship", "hud", "worst"), v[:6]):
                s[f"ship.{parts[0]}.{k}"] = float(x)
    t = read(run / "fg_spikes.log")
    for line in t.splitlines():
        parts = line.split()
        if parts and parts[0] in CONFIGS:
            v = re.findall(num, " ".join(parts[1:]))
            for k, x in zip(("4", "8", "16", "32", "overall", "worst"), v[:6]):
                s[f"spikes.{parts[0]}.{k}"] = float(x)
    t = read(run / "fg_quality.log")
    overall = False
    for line in t.splitlines():
        if line.startswith("overall"):
            overall = True
            continue
        parts = line.split()
        if overall and parts and parts[0] in CONFIGS:
            v = re.findall(num, " ".join(parts[1:]))
            for k, x in zip(("scene", "hud_box", "hud_panel", "crosshair", "hud_slight"), v[:5]):
                s[f"quality.{parts[0]}.{k}"] = float(x)
    t = read(run / "fg_real.log")
    for line in t.splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[0] in CONFIGS:
            s[f"real.{parts[0]}"] = float(parts[1])
    t = read(run / "fg_breakdown.log")
    for line in t.splitlines():
        parts = line.split()
        if parts and parts[0] in CONFIGS:
            v = re.findall(num, " ".join(parts[1:]))
            if len(v) >= 3:
                s[f"breakdown.{parts[0]}.worst"], s[f"breakdown.{parts[0]}.p10"], s[f"breakdown.{parts[0]}.median"] = map(float, v[:3])
    # fg_menu.log: scrolling settings menu (text rows, arrows, cursor over a still scene). PSNR per
    # region; clean = 100 - ghost% (pixels off by > 48 levels), so higher is better like every key.
    t = read(run / "fg_menu.log")
    overall = False
    for line in t.splitlines():
        if line.startswith("overall"):
            overall = True
            continue
        parts = line.replace("|", " ").split()
        if len(parts) < 7 or parts[0] not in CONFIGS:
            continue
        c = parts[0]
        prefix = "menu" if overall else f"menu_{parts[1]}"
        v = [float(x) for x in parts[1 if overall else 2:]]
        s[f"{prefix}.{c}.body"], s[f"{prefix}.{c}.body_clean"] = v[0], 100.0 - v[1]
        s[f"{prefix}.{c}.bars"], s[f"{prefix}.{c}.cursor"] = v[2], v[4]
        if overall:
            s[f"{prefix}.{c}.cursor_clean"] = 100.0 - v[5]
        if len(v) >= 8:  # vgrad: PSNR of vertical luma steps (slicing); phase: 100 = midpoint, 0 = hold/skip
            s[f"{prefix}.{c}.vgrad"], s[f"{prefix}.{c}.phase"] = v[6], v[7]
    return s


def main():
    run = Path(sys.argv[1])
    summary = parse(run)
    (run / "summary.json").write_text(json.dumps(summary, indent=1, sort_keys=True))
    base_path = run.parent / "baseline.json"
    if "--baseline" in sys.argv:
        base_path.write_text(json.dumps(summary, indent=1, sort_keys=True))
        print(f"BASELINE saved ({len(summary)} metrics) -> {base_path}")
        return 0
    base = json.loads(base_path.read_text())
    reg, imp = [], []
    for k, now in sorted(summary.items()):
        if ".crossfade." in k or ".repeat." in k or k.endswith("crossfade") or k.endswith("repeat") or k not in base:
            continue
        was = base[k]
        tol = 0.010 if "contrast" in k else 0.10
        if now < was - tol:
            reg.append(f"{k}: {was:.3f} -> {now:.3f} ({now - was:+.3f})")
        elif now > was + tol:
            imp.append(f"{k}: {was:.3f} -> {now:.3f} ({now - was:+.3f})")
    print(f"metrics {len(summary)} | improved {len(imp)} | regressed {len(reg)}")
    for k in ("orbit.b100.all", "orbit.b100.outer", "orbit.b100.contrast", "orbit_slow.b100.all",
              "ship.b100.all", "ship.b100.hud", "spikes.b100.overall", "quality.b100.scene", "real.b100"):
        if k in summary:
            print(f"  KEY {k}: {base.get(k, float('nan')):.3f} -> {summary[k]:.3f}")
    for line in imp:
        print("IMPROVED", line)
    for line in reg:
        print("REGRESSION", line)
    # --ref <run dir>: also gate against the current accepted build (a baseline-only gate hides losses of
    # gains made since the baseline).
    ref_reg = []
    if "--ref" in sys.argv:
        ref = json.loads((Path(sys.argv[sys.argv.index("--ref") + 1]) / "summary.json").read_text())
        for k, now in sorted(summary.items()):
            if k in ref and ".crossfade." not in k and ".repeat." not in k:
                tol = 0.010 if "contrast" in k else 0.10
                if now < ref[k] - tol:
                    ref_reg.append(f"{k}: {ref[k]:.3f} -> {now:.3f} ({now - ref[k]:+.3f})")
        print(f"vs ref: regressed {len(ref_reg)}")
        for line in ref_reg:
            print("REFREG", line)
    (run / "compare.txt").write_text("\n".join([f"IMPROVED {x}" for x in imp] + [f"REGRESSION {x}" for x in reg]
                                               + [f"REFREG {x}" for x in ref_reg]))
    return 1 if reg or ref_reg else 0


if __name__ == "__main__":
    sys.exit(main())
