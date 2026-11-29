"""Deep-dive diagnostics for 30fps DXGI vs WGC: periodicity, pacer interval drift, and far anomalies."""

import bisect
import json
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(r"D:\flowscale-task4-evidence\p30-120022")
TRIALS = ["30-dxgi-1", "30-dxgi-2", "30-dxgi-3", "30-wgc-1", "30-wgc-2", "30-wgc-3"]


def inspect_trial(trial_dir: Path):
    meta = json.loads((trial_dir / "trial.json").read_text())
    hz = meta["hz"]
    begin = meta["begin_qpc"] / hz
    end = meta["end_qpc"] / hz

    rows = [
        list(map(int, r.split(",")[:5]))
        for r in (trial_dir / "frames.csv").read_text().splitlines()
        if r[:1].isdigit()
    ]
    deadlines = [r[1] / r[4] for r in rows]
    p_starts = [r[2] / r[4] for r in rows]
    p_ends = [r[3] / r[4] for r in rows]

    src_to_frame = {}
    src_to_prev_frame = {}
    src_to_cap = {}
    wait_map = {}
    prev_cap_frame = None

    caps = []
    presents = []
    intervals_ms = []

    for line in (trial_dir / "flow-trace.txt").read_text().splitlines():
        parts = line.split()
        if len(parts) < 2:
            continue
        t = float(parts[0])
        ev = parts[1]
        in_w = begin <= t < end

        if ev == "capture":
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            cap = float(re.search(r" captured=([\d.]+)", line).group(1))
            prev = int(re.search(r" previous=(-?\d+)", line).group(1))
            sup = int(re.search(r" superseded=(\d+)", line).group(1))
            i = bisect.bisect_right(p_starts, cap) - 1
            if i >= 0:
                src_to_frame[src] = i
            if prev in src_to_frame and i >= 0:
                src_to_prev_frame[src] = src_to_frame[prev]
            step = (i - prev_cap_frame) if (i >= 0 and prev_cap_frame is not None) else None
            cls = "FIRST" if step is None else ("REAL-NEW" if step == 1 else ("PHANTOM" if step == 0 else "AFTER-SKIP"))
            rec = {"t": t, "src": src, "cap": cap, "sup": sup, "cls": cls, "frame": i}
            src_to_cap[src] = rec
            if in_w:
                caps.append(rec)
            if i >= 0:
                prev_cap_frame = i
        elif ev == "wait":
            out = int(re.search(r" output=(\d+)", line).group(1))
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            alpha = float(re.search(r" alpha=([\d.]+)", line).group(1))
            interval = float(re.search(r" interval=([\d.]+)", line).group(1))
            wait_map[out] = (src, alpha, interval)
            if in_w:
                intervals_ms.append(interval * 1000.0)
        elif ev == "present" and "result=submitted" in line and in_w:
            out = int(re.search(r" output=(\d+)", line).group(1))
            start = float(re.search(r" start=([\d.]+)", line).group(1))
            if out not in wait_map:
                continue
            src, alpha, interval = wait_map[out]
            i = src_to_frame.get(src)
            if i is None or i == 0:
                continue
            j = src_to_prev_frame.get(src, i - 1)
            content = deadlines[j] + alpha * (deadlines[i] - deadlines[j])
            presents.append({
                "idx": len(presents),
                "t": t,
                "out": out,
                "src": src,
                "alpha": alpha,
                "interval_ms": interval * 1000.0,
                "start": start,
                "content": content,
                "cls": src_to_cap[src]["cls"],
                "sup": src_to_cap[src]["sup"],
            })

    # Inspect all jumps (disp>25 or cont>25) in detail
    src_to_idxs = defaultdict(list)
    for p in presents:
        src_to_idxs[p["src"]].append(p["idx"])
    present_ts = [p["t"] for p in presents]

    def anchors_for(pred):
        anc = set()
        for c in caps:
            if pred(c):
                idxs = src_to_idxs.get(c["src"], [])
                if idxs:
                    anc.update(idxs)
                else:
                    pos = bisect.bisect_left(present_ts, c["t"])
                    if pos < len(presents):
                        anc.add(pos)
                    if pos > 0:
                        anc.add(pos - 1)
        for p in presents:
            if pred({"cls": p["cls"], "sup": p["sup"]}):
                anc.add(p["idx"])
        return anc

    anc_ph_skip = anchors_for(lambda c: c["cls"] in ("PHANTOM", "AFTER-SKIP"))
    anc_ph_skip_sup = anchors_for(lambda c: c["cls"] in ("PHANTOM", "AFTER-SKIP") or c["sup"] > 0)

    # Check mismatch>2 near PHANTOM/AFTER-SKIP/SUPERSEDED
    mm_near_all = 0
    mm_far_all = 0
    jump_near_all = 0
    jump_far_all = 0
    far_jumps = []
    for k in range(1, len(presents)):
        p0, p1 = presents[k - 1], presents[k]
        disp = (p1["start"] - p0["start"]) * 1000.0
        cont = (p1["content"] - p0["content"]) * 1000.0
        err = abs(cont - disp)
        near_all = any(abs(k - a) <= 3 for a in anc_ph_skip_sup)
        if disp > 25 or cont > 25:
            if near_all:
                jump_near_all += 1
            else:
                jump_far_all += 1
                far_jumps.append((k, round(p1["t"] - begin, 2), round(disp, 2), round(cont, 2), p0["alpha"], p1["alpha"], p1["cls"], p1["sup"]))
        if err > 2.0:
            if near_all:
                mm_near_all += 1
            else:
                mm_far_all += 1

    # Check fine-grained periodicity of PHANTOM and SUPERSEDED
    ph_t = [c["cap"] - begin for c in caps if c["cls"] == "PHANTOM"]
    sup_t = [c["cap"] - begin for c in caps if c["sup"] > 0]
    iv_s = sorted(intervals_ms)
    return {
        "trial": trial_dir.name,
        "iv_p05": round(iv_s[int(0.05 * len(iv_s))], 2),
        "iv_p50": round(iv_s[int(0.50 * len(iv_s))], 2),
        "iv_p95": round(iv_s[int(0.95 * len(iv_s))], 2),
        "jump_near_ph_skip_sup": jump_near_all,
        "jump_far_ph_skip_sup": jump_far_all,
        "mm_near_ph_skip_sup": mm_near_all,
        "mm_far_ph_skip_sup": mm_far_all,
        "far_jumps": far_jumps,
        "ph_t_first15": [round(x, 3) for x in ph_t[:15]],
        "sup_t_first15": [round(x, 3) for x in sup_t[:15]],
        "ph_dts": [b - a for a, b in zip(ph_t, ph_t[1:])],
        "sup_dts": [b - a for a, b in zip(sup_t, sup_t[1:])],
    }


def main():
    res = [inspect_trial(ROOT / t) for t in TRIALS]
    print("=== PACER INTERVAL (ms) & +-3 OF (PHANTOM | AFTER-SKIP | SUPERSEDED) ===")
    for r in res:
        print(
            f"{r['trial']:10s} wait.interval p05/p50/p95={r['iv_p05']}/{r['iv_p50']}/{r['iv_p95']}ms "
            f"| jump near={r['jump_near_ph_skip_sup']} far={r['jump_far_ph_skip_sup']} "
            f"| mm>2 near={r['mm_near_ph_skip_sup']} far={r['mm_far_ph_skip_sup']}"
        )
        if r["far_jumps"]:
            print("  far_jumps:", r["far_jumps"])

    print("\n=== FIRST 15 EVENT TIMES (s from begin) IN 30-dxgi-1 ===")
    print("  PHANTOM   :", res[0]["ph_t_first15"])
    print("  SUPERSEDED:", res[0]["sup_t_first15"])

    print("\n=== FINE HISTOGRAM (0.1s bins) OF DXGI INTER-EVENT TIMES ===")
    bins = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.2, 2.0, 5.0]
    for name, key in [("PHANTOM", "ph_dts"), ("SUPERSEDED", "sup_dts")]:
        dts = [d for r in res[:3] for d in r[key]]
        h = Counter()
        for d in dts:
            for i in range(len(bins) - 1):
                if bins[i] <= d < bins[i + 1]:
                    h[f"[{bins[i]:.1f},{bins[i+1]:.1f})"] += 1
                    break
            else:
                h[f">={bins[-1]:.1f}"] += 1
        print(f"DXGI {name} (n={len(dts)}):", {f"[{bins[i]:.1f},{bins[i+1]:.1f})": h[f"[{bins[i]:.1f},{bins[i+1]:.1f})"] for i in range(len(bins) - 1)})


if __name__ == "__main__":
    main()
