"""Summarize run.py --trace trials: output FPS, p99, hitches (>1.5x output slot), superseded, FG gaps.

Usage: python digest.py <run-dir> [--json out.json]
Trials are any `<run-dir>/**/trial.json` with a sibling flow-trace.txt.
"""

import json
import re
import sys
from pathlib import Path


def digest_trial(directory):
    meta = json.loads((directory / "trial.json").read_text())
    if "error" in meta:
        return {"error": meta["error"]}
    hz = meta["hz"]
    begin, end = meta["begin_qpc"] / hz, meta["end_qpc"] / hz
    presents, superseded, gaps = [], 0, 0
    for line in (directory / "flow-trace.txt").read_text().splitlines():
        t = float(line.split()[0])
        if not begin <= t < end:
            continue
        if " capture " in line:
            superseded += int(re.search(r"superseded=(\d+)", line).group(1))
            gaps += "gap=true" in line
        elif " present " in line and "result=submitted" in line:
            presents.append(float(re.search(r" start=([\d.]+)", line).group(1)))
    intervals = sorted((b - a) * 1000 for a, b in zip(presents, presents[1:]))
    slot = 1000 / (2 * meta["fps"])
    spikes = [i for i in intervals if i > 1.5 * slot]
    return {
        "fps": round(len(presents) / (end - begin), 2),
        "p99_ms": round(intervals[int(0.99 * len(intervals))], 3),
        "max_ms": round(intervals[-1], 3),
        "hitches": len(spikes),
        "excess_ms": round(sum(i - slot for i in spikes), 1),
        "superseded": superseded,
        "gaps": gaps,
    }


def digest(root):
    out = {}
    for trial in sorted(Path(root).rglob("trial.json")):
        if (trial.parent / "flow-trace.txt").exists() or "error" in trial.read_text():
            out[str(trial.parent.relative_to(root))] = digest_trial(trial.parent)
    return out


if __name__ == "__main__":
    result = digest(sys.argv[1])
    for name, row in result.items():
        print(name, row)
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(result, indent=2))
