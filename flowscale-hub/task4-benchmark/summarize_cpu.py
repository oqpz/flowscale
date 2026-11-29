"""Summarize scored CPU Vulkan traces. Rates are submissions, not displayed FPS."""

import argparse
import json
from pathlib import Path
from statistics import median, quantiles


def summarize(meta, trace):
    if "error" in meta:
        raise ValueError(meta["error"])
    if meta["actual_backends"] != ["CpuVulkan"]:
        raise ValueError("CPU trace must contain exactly one CPU Vulkan session")
    begin, end = (meta[k] / meta["hz"] for k in ("begin_qpc", "end_qpc"))
    duration = end - begin
    if duration <= 0:
        raise ValueError("Scored duration must be positive")
    rows = [line.split() for line in trace.splitlines() if line.strip()]
    rows = [row for row in rows if begin <= float(row[0]) < end]
    presents = [row for row in rows if row[1] == "cpu_present"]
    generated = [row for row in presents if "alpha=0.5" in row]
    work = [float(field[3:]) for row in rows if row[1] == "cpu_work"
            for field in row[2:] if field.startswith("ms=")]
    intervals = [(float(b[0]) - float(a[0])) * 1000 for a, b in zip(presents, presents[1:])]
    return dict(
        source_fps=meta["source_submit_fps"],
        captured_fps=round(sum(row[1] == "cpu_capture" for row in rows) / duration, 2),
        submitted_fps=round(len(presents) / duration, 2),
        generated_fps=round(len(generated) / duration, 2),
        interpolation_median_ms=round(median(work), 3) if work else None,
        submission_p95_ms=round(quantiles(intervals, n=100, method="inclusive")[94], 3)
        if len(intervals) >= 2 else None,
        cpu_logical_cores=round(meta["cpu_seconds"] / duration, 3),
        peak_working_set_mib=meta["peak_working_set_mib"],
        peak_private_mib=meta["peak_private_mib"],
    )


def test():
    meta = dict(actual_backends=["CpuVulkan"], begin_qpc=100, end_qpc=200, hz=100,
                source_submit_fps=1, cpu_seconds=2, peak_working_set_mib=100, peak_private_mib=200)
    result = summarize(meta, "0.9 cpu_present alpha=0.5\n1.1 cpu_capture source=1\n"
                       "1.2 cpu_present alpha=1\n1.4 cpu_work source=2 ms=12\n"
                       "1.7 cpu_present alpha=0.5\n2.0 cpu_present alpha=1\n")
    assert result["submitted_fps"] == 2 and result["generated_fps"] == 1
    assert result["captured_fps"] == 1 and result["interpolation_median_ms"] == 12
    assert result["cpu_logical_cores"] == 2
    try:
        summarize(dict(meta, error="invalid foreground"), "")
    except ValueError:
        pass
    else:
        raise AssertionError("Invalid trials must not produce benchmark numbers")


def main():
    test()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trials", type=Path)
    args = parser.parse_args()
    results = {}
    for path in sorted(args.trials.glob("*/trial.json")):
        try:
            results[path.parent.name] = summarize(json.loads(path.read_text()),
                                                  (path.parent / "flow-trace.txt").read_text())
        except (ValueError, OSError) as error:
            results[path.parent.name] = {"error": str(error)}
    if not results:
        parser.error("No CPU trials found")
    print(json.dumps(results, indent=2))
    if any("error" in result for result in results.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
