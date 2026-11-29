"""Deep analysis of 30 FPS DXGI vs WGC FlowScale x2 traces."""

import bisect
import json
import math
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(r"D:\flowscale-task4-evidence\p30-120022")
TRIALS = [
    "30-dxgi-1",
    "30-dxgi-2",
    "30-dxgi-3",
    "30-wgc-1",
    "30-wgc-2",
    "30-wgc-3",
]


def pct(vals, p):
    if not vals:
        return float("nan")
    s = sorted(vals)
    idx = min(len(s) - 1, max(0, int(round(p * (len(s) - 1)))))
    return s[idx]


def stats_ms(vals):
    if not vals:
        return {"n": 0}
    s = sorted(vals)
    return {
        "n": len(s),
        "min": round(s[0], 3),
        "p05": round(pct(s, 0.05), 3),
        "p25": round(pct(s, 0.25), 3),
        "p50": round(pct(s, 0.50), 3),
        "mean": round(sum(s) / len(s), 3),
        "p75": round(pct(s, 0.75), 3),
        "p95": round(pct(s, 0.95), 3),
        "max": round(s[-1], 3),
        "neg": sum(1 for v in s if v < 0),
    }


def analyze_trial(trial_dir: Path):
    meta = json.loads((trial_dir / "trial.json").read_text())
    hz = meta["hz"]
    begin = meta["begin_qpc"] / hz
    end = meta["end_qpc"] / hz

    # Load frames.csv: frame,deadline_qpc,present_start_qpc,present_end_qpc,qpc_hz,result,focused
    rows = []
    for line in (trial_dir / "frames.csv").read_text().splitlines():
        if line[:1].isdigit():
            parts = list(map(int, line.split(",")[:5]))
            rows.append(parts)
    deadlines = [r[1] / r[4] for r in rows]
    p_starts = [r[2] / r[4] for r in rows]
    p_ends = [r[3] / r[4] for r in rows]

    # Parse flow-trace.txt
    src_to_frame = {}
    src_to_prev_frame = {}
    src_to_cap_info = {}
    wait_map = {}

    captures_scored = []
    presents_scored = []
    drops_scored = []
    prev_cap_frame = None
    prev_src_id = None

    for line in (trial_dir / "flow-trace.txt").read_text().splitlines():
        parts = line.split()
        if len(parts) < 2:
            continue
        t = float(parts[0])
        ev = parts[1]
        in_window = begin <= t < end

        if ev == "capture":
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            cap = float(re.search(r" captured=([\d.]+)", line).group(1))
            prev = int(re.search(r" previous=(-?\d+)", line).group(1))
            sup = int(re.search(r" superseded=(\d+)", line).group(1))
            gap = "gap=true" in line
            disc = "discontinuity=true" in line
            elig = "eligible=true" in line

            i = bisect.bisect_right(p_starts, cap) - 1
            if i >= 0:
                src_to_frame[src] = i
            if prev in src_to_frame and i >= 0:
                src_to_prev_frame[src] = src_to_frame[prev]

            # Step relative to previous capture (check both sequential and `previous=`)
            step_seq = (i - prev_cap_frame) if (i >= 0 and prev_cap_frame is not None) else None
            step_prev = (i - src_to_frame[prev]) if (i >= 0 and prev in src_to_frame) else None

            if step_seq is None:
                cls = "FIRST"
            elif step_seq == 1:
                cls = "REAL-NEW"
            elif step_seq == 0:
                cls = "PHANTOM"
            elif step_seq >= 2:
                cls = "AFTER-SKIP"
            else:
                cls = f"NEG({step_seq})"

            cap_rec = {
                "t": t,
                "src": src,
                "cap": cap,
                "prev": prev,
                "superseded": sup,
                "gap": gap,
                "disc": disc,
                "elig": elig,
                "frame": i,
                "step_seq": step_seq,
                "step_prev": step_prev,
                "cls": cls,
                "in_window": in_window,
                "delta_end_ms": (cap - p_ends[i]) * 1000.0 if i >= 0 else None,
                "delta_start_ms": (cap - p_starts[i]) * 1000.0 if i >= 0 else None,
            }
            src_to_cap_info[src] = cap_rec
            if in_window:
                captures_scored.append(cap_rec)

            if i >= 0:
                prev_cap_frame = i
            prev_src_id = src

        elif ev == "wait":
            out = int(re.search(r" output=(\d+)", line).group(1))
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            alpha = float(re.search(r" alpha=([\d.]+)", line).group(1))
            interval = float(re.search(r" interval=([\d.]+)", line).group(1))
            expired_m = re.search(r" expired=(\d+)", line)
            expired = int(expired_m.group(1)) if expired_m else 0
            wait_map[out] = (src, alpha, interval, expired)

        elif ev == "present" and "result=submitted" in line and in_window:
            out = int(re.search(r" output=(\d+)", line).group(1))
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            start = float(re.search(r" start=([\d.]+)", line).group(1))
            if out not in wait_map:
                continue
            w_src, alpha, w_interval, expired = wait_map[out]
            i = src_to_frame.get(w_src)
            if i is None or i == 0:
                continue
            j = src_to_prev_frame.get(w_src, i - 1)
            content = deadlines[j] + alpha * (deadlines[i] - deadlines[j])
            cap_info = src_to_cap_info.get(w_src)
            presents_scored.append(
                {
                    "idx": len(presents_scored),
                    "t": t,
                    "out": out,
                    "src": w_src,
                    "alpha": alpha,
                    "start": start,
                    "content": content,
                    "frame_i": i,
                    "frame_j": j,
                    "cap_cls": cap_info["cls"] if cap_info else "UNKNOWN",
                    "cap_sup": cap_info["superseded"] if cap_info else 0,
                    "cap_gap": cap_info["gap"] if cap_info else False,
                    "expired": expired,
                }
            )
        elif ev == "drop" and in_window:
            drops_scored.append(line)

    # Check if step_seq ever differs from step_prev in scored window
    step_diffs = sum(
        1 for c in captures_scored if c["step_seq"] != c["step_prev"]
    )

    # Map PHANTOM and AFTER-SKIP captures (in scored window, or right before window affecting first outputs)
    # to output indices
    src_to_out_indices = defaultdict(list)
    for p in presents_scored:
        src_to_out_indices[p["src"]].append(p["idx"])

    present_times = [p["t"] for p in presents_scored]

    bad_cap_anchor_indices = set()
    bad_cap_with_outputs = 0
    bad_cap_without_outputs = 0
    for c in captures_scored:
        if c["cls"] in ("PHANTOM", "AFTER-SKIP"):
            idxs = src_to_out_indices.get(c["src"], [])
            if idxs:
                bad_cap_with_outputs += 1
                bad_cap_anchor_indices.update(idxs)
            else:
                bad_cap_without_outputs += 1
                # Anchor to nearest present in time
                pos = bisect.bisect_left(present_times, c["t"])
                if pos < len(presents_scored):
                    bad_cap_anchor_indices.add(pos)
                if pos > 0:
                    bad_cap_anchor_indices.add(pos - 1)

    # Also check any capture right before window whose source appears in scored presents
    for p in presents_scored:
        if p["cap_cls"] in ("PHANTOM", "AFTER-SKIP"):
            bad_cap_anchor_indices.add(p["idx"])

    # Compute per-output-transition metrics (for presents_scored[k-1] -> presents_scored[k])
    near_stats = Counter()
    far_stats = Counter()
    far_examples = []

    for k in range(1, len(presents_scored)):
        p0 = presents_scored[k - 1]
        p1 = presents_scored[k]
        disp_ms = (p1["start"] - p0["start"]) * 1000.0
        cont_ms = (p1["content"] - p0["content"]) * 1000.0
        err_ms = abs(cont_ms - disp_ms)

        # Within +-3 outputs of a PHANTOM or AFTER-SKIP capture
        is_near = any(abs(k - a) <= 3 for a in bad_cap_anchor_indices)
        bucket = near_stats if is_near else far_stats

        bucket["total"] += 1
        d_gt25 = disp_ms > 25.0
        c_gt25 = cont_ms > 25.0
        jump = d_gt25 or c_gt25
        m_gt2 = err_ms > 2.0

        if d_gt25:
            bucket["disp_gt25"] += 1
        if c_gt25:
            bucket["cont_gt25"] += 1
        if jump:
            bucket["jump_either_gt25"] += 1
        if m_gt2:
            bucket["mismatch_gt2"] += 1
        if cont_ms <= 0.001:
            bucket["cont_zero_or_neg"] += 1

        if not is_near and (jump or m_gt2):
            far_examples.append(
                {
                    "k": k,
                    "out": p1["out"],
                    "t": round(p1["t"] - begin, 3),
                    "disp_ms": round(disp_ms, 2),
                    "cont_ms": round(cont_ms, 2),
                    "err_ms": round(err_ms, 2),
                    "alpha0": p0["alpha"],
                    "alpha1": p1["alpha"],
                    "cls0": p0["cap_cls"],
                    "cls1": p1["cap_cls"],
                    "sup1": p1["cap_sup"],
                    "exp1": p1["expired"],
                    "gap1": p1["cap_gap"],
                }
            )

    # Inter-event times for PHANTOM and superseded>0
    phantom_ts = [c["cap"] for c in captures_scored if c["cls"] == "PHANTOM"]
    sup_ts = [c["cap"] for c in captures_scored if c["superseded"] > 0]
    either_ts = [
        c["cap"]
        for c in captures_scored
        if c["cls"] == "PHANTOM" or c["superseded"] > 0
    ]
    skip_ts = [c["cap"] for c in captures_scored if c["cls"] == "AFTER-SKIP"]

    def dts(ts):
        return [b - a for a, b in zip(ts, ts[1:])]

    return {
        "trial": trial_dir.name,
        "backend": meta["variant"],
        "duration_s": round(end - begin, 3),
        "captures_total": len(captures_scored),
        "cls_counts": dict(Counter(c["cls"] for c in captures_scored)),
        "superseded_events": sum(1 for c in captures_scored if c["superseded"] > 0),
        "superseded_sum": sum(c["superseded"] for c in captures_scored),
        "superseded_by_cls": dict(
            Counter(c["cls"] for c in captures_scored if c["superseded"] > 0)
        ),
        "gaps": sum(1 for c in captures_scored if c["gap"]),
        "drops": len(drops_scored),
        "step_diffs": step_diffs,
        "presents": len(presents_scored),
        "bad_cap_with_outputs": bad_cap_with_outputs,
        "bad_cap_without_outputs": bad_cap_without_outputs,
        "near": dict(near_stats),
        "far": dict(far_stats),
        "far_examples_sample": far_examples[:15],
        "far_examples_count": len(far_examples),
        "phantom_dts": dts(phantom_ts),
        "sup_dts": dts(sup_ts),
        "either_dts": dts(either_ts),
        "skip_dts": dts(skip_ts),
        "delta_end_real": [
            c["delta_end_ms"]
            for c in captures_scored
            if c["cls"] == "REAL-NEW" and c["delta_end_ms"] is not None
        ],
        "delta_end_phantom": [
            c["delta_end_ms"]
            for c in captures_scored
            if c["cls"] == "PHANTOM" and c["delta_end_ms"] is not None
        ],
        "delta_end_skip": [
            c["delta_end_ms"]
            for c in captures_scored
            if c["cls"] == "AFTER-SKIP" and c["delta_end_ms"] is not None
        ],
    }


def make_hist(dts, edges):
    counts = [0] * (len(edges) - 1)
    overflow = 0
    for d in dts:
        placed = False
        for idx in range(len(edges) - 1):
            if edges[idx] <= d < edges[idx + 1]:
                counts[idx] += 1
                placed = True
                break
        if not placed:
            overflow += 1
    labels = [f"[{edges[i]},{edges[i+1]})" for i in range(len(edges) - 1)]
    out = dict(zip(labels, counts))
    if overflow:
        out[f">={edges[-1]}"] = overflow
    return out


def main():
    results = [analyze_trial(ROOT / t) for t in TRIALS]

    print("=== Q1: CAPTURE CLASSIFICATION ===")
    for r in results:
        print(
            f"{r['trial']:10s} total={r['captures_total']:4d} "
            f"REAL-NEW={r['cls_counts'].get('REAL-NEW',0):4d} "
            f"PHANTOM={r['cls_counts'].get('PHANTOM',0):3d} "
            f"AFTER-SKIP={r['cls_counts'].get('AFTER-SKIP',0):3d} "
            f"sup_ev={r['superseded_events']:2d} sup_sum={r['superseded_sum']:2d} "
            f"sup_by_cls={r['superseded_by_cls']} gaps={r['gaps']} drops={r['drops']} step_diffs={r['step_diffs']}"
        )

    print("\n=== Q2: PACING & CONTENT ERRORS NEAR (+-3 outputs of PHANTOM/AFTER-SKIP) VS ELSEWHERE ===")
    for r in results:
        n = r["near"]
        f = r["far"]
        print(
            f"{r['trial']:10s} | NEAR(n={n.get('total',0):4d}): "
            f"disp>25={n.get('disp_gt25',0):3d} cont>25={n.get('cont_gt25',0):3d} "
            f"jump={n.get('jump_either_gt25',0):3d} mm>2={n.get('mismatch_gt2',0):3d} "
            f"| FAR(n={f.get('total',0):4d}): "
            f"disp>25={f.get('disp_gt25',0):3d} cont>25={f.get('cont_gt25',0):3d} "
            f"jump={f.get('jump_either_gt25',0):3d} mm>2={f.get('mismatch_gt2',0):3d}"
        )

    for backend in ("Dxgi", "Wgc"):
        sub = [r for r in results if r["backend"] == backend]
        tot_near = Counter()
        tot_far = Counter()
        for r in sub:
            tot_near.update(r["near"])
            tot_far.update(r["far"])
        print(f"\nAGG {backend}:")
        for key in ("total", "disp_gt25", "cont_gt25", "jump_either_gt25", "mismatch_gt2"):
            nv = tot_near[key]
            fv = tot_far[key]
            pct_near = 100.0 * nv / (nv + fv) if (nv + fv) > 0 else 0.0
            print(f"  {key:18s}: near={nv:4d} far={fv:4d} total={nv+fv:4d} ({pct_near:5.1f}% near)")

    print("\n=== SAMPLE FAR (ELSEWHERE) ANOMALIES ===")
    for r in results:
        if r["far_examples_sample"]:
            print(f"{r['trial']} (total far anomalies={r['far_examples_count']}):")
            for ex in r["far_examples_sample"][:6]:
                print("  ", ex)

    print("\n=== Q3: INTER-EVENT TIME HISTOGRAMS ===")
    edges = [0.0, 0.1, 0.5, 1.0, 2.0, 2.5, 3.5, 4.5, 6.0, 10.0, 30.0]
    for backend in ("Dxgi", "Wgc"):
        sub = [r for r in results if r["backend"] == backend]
        for label, key in [
            ("PHANTOM", "phantom_dts"),
            ("SUPERSEDED>0", "sup_dts"),
            ("PHANTOM_OR_SUP", "either_dts"),
            ("AFTER-SKIP", "skip_dts"),
        ]:
            all_dts = [d for r in sub for d in r[key]]
            if not all_dts:
                print(f"{backend} {label}: n=0")
                continue
            s = sorted(all_dts)
            print(
                f"{backend} {label}: n={len(s)} min={s[0]:.3f}s p25={pct(s,0.25):.3f}s "
                f"p50={pct(s,0.5):.3f}s mean={sum(s)/len(s):.3f}s p75={pct(s,0.75):.3f}s max={s[-1]:.3f}s"
            )
            print("  hist:", make_hist(s, edges))

    print("\n=== Q4: TIMESTAMP QUALITY (captured - present_end) in ms ===")
    for backend in ("Dxgi", "Wgc"):
        sub = [r for r in results if r["backend"] == backend]
        for label, key in [
            ("REAL-NEW", "delta_end_real"),
            ("PHANTOM", "delta_end_phantom"),
            ("AFTER-SKIP", "delta_end_skip"),
        ]:
            vals = [v for r in sub for v in r[key]]
            print(f"{backend:4s} {label:10s}: {stats_ms(vals)}")


if __name__ == "__main__":
    main()
