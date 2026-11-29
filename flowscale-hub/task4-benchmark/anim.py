"""Animation error per trial: true content time of each submitted output (lerp of its two fixture frames' deadlines by alpha)
vs its present time. Reports mean |err| and p99 |err| of (d_content - d_present) in ms.
Usage: python anim.py <run-dir> [--json out.json]
"""
import bisect
import json
import re
import sys
from pathlib import Path


def anim_trial(directory):
    meta = json.loads((directory / "trial.json").read_text())
    if "error" in meta:
        return {"error": meta["error"]}
    hz = meta["hz"]
    begin, end = meta["begin_qpc"] / hz, meta["end_qpc"] / hz
    # Fixture truth: frames.csv rows = index, deadline_qpc, before_qpc, after_qpc, freq, ...;
    # content time of a frame is its deadline (game time follows the real schedule).
    rows = [list(map(int, r.split(",")[:5])) for r in (directory / "frames.csv").read_text().splitlines() if r[:1].isdigit()]
    befores = [r[2] / r[4] for r in rows]
    contents = [r[1] / r[4] for r in rows]
    frame, wait, prev_frame = {}, {}, {}
    pts = []
    for line in (directory / "flow-trace.txt").read_text().splitlines():
        t = float(line.split()[0])
        if " capture " in line:
            cap = float(re.search(r" captured=([\d.]+)", line).group(1))
            i = bisect.bisect_right(befores, cap) - 1
            if i >= 0:
                frame[int(re.search(r" source=(-?\d+)", line).group(1))] = i
            prev = int(re.search(r" previous=(-?\d+)", line).group(1))
            if prev in frame and frame.get(int(re.search(r" source=(-?\d+)", line).group(1))) is not None:
                prev_frame[int(re.search(r" source=(-?\d+)", line).group(1))] = frame[prev]
        elif " wait " in line:
            out = int(re.search(r" output=(\d+)", line).group(1))
            src = int(re.search(r" source=(-?\d+)", line).group(1))
            wait[out] = (src, float(re.search(r" alpha=([\d.]+)", line).group(1)))
        elif " present " in line and "result=submitted" in line and begin <= t < end:
            out = int(re.search(r" output=(\d+)", line).group(1))
            if out not in wait:
                continue
            src, alpha = wait[out]
            i = frame.get(src)
            if i is None or i == 0:
                continue
            j = prev_frame.get(src, i - 1)
            content = contents[j] + alpha * (contents[i] - contents[j])
            pts.append((float(re.search(r" start=([\d.]+)", line).group(1)), content))
    errs = sorted(abs((c1 - c0) - (p1 - p0)) * 1000 for (p0, c0), (p1, c1) in zip(pts, pts[1:]))
    if not errs:
        return {"error": "no outputs"}
    return {
        "anim_mean_ms": round(sum(errs) / len(errs), 3),
        "anim_p99_ms": round(errs[int(0.99 * len(errs))], 3),
        "anim_gt2ms": sum(e > 2.0 for e in errs),
        "n": len(errs),
    }


def main():
    root = Path(sys.argv[1])
    out = {}
    for trial in sorted(root.rglob("trial.json")):
        if (trial.parent / "flow-trace.txt").exists():
            key = str(trial.parent.relative_to(root)).replace("\\", "/")
            out[key] = anim_trial(trial.parent)
            print(key, out[key])
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
