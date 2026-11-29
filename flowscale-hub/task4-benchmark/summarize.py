"""Join benchmark trials to PresentMon's QPC clock and summarize one swap chain per PID."""

import argparse
from collections import Counter, defaultdict
import csv
import json
from pathlib import Path
from statistics import quantiles


def display_qpc(row, hz):
    if row["MsUntilDisplayed"] in ("NA", ""):
        return None
    return int(row["TimeInQPC"]) + float(row["MsUntilDisplayed"]) * hz / 1000


def fixture_covered(rows, meta):
    begin, end, hz = (meta[k] for k in ("begin_qpc", "end_qpc", "hz"))
    times = [int(row["TimeInQPC"]) for row in rows if row["Application"].lower() == "fg-fixture.exe"]
    return (
        any(begin - 10 * hz <= time < begin for time in times)
        and any(end <= time < end + 2 * hz for time in times)
    )


def summarize(rows, meta):
    begin, end, hz = (meta[k] for k in ("begin_qpc", "end_qpc", "hz"))
    duration = (end - begin) / hz
    chains = defaultdict(list)
    for row in rows:
        if row["PresentRuntime"] == "Other" and int(row["SwapChainAddress"], 16) == 0:
            continue
        present = int(row["TimeInQPC"])
        displayed = display_qpc(row, hz)
        if begin <= present < end or (displayed is not None and begin <= displayed < end):
            chains[row["SwapChainAddress"]].append((present, displayed, row))
    if not chains:
        return {"error": "no PresentMon events for the scored process"}
    ordered = sorted(chains.values(), key=len, reverse=True)
    chain = ordered[0]
    if len(ordered) > 1 and len(ordered[1]) >= len(chain) * 0.05:
        return {"error": "ambiguous output swap chain"}
    submissions = [row for present, _, row in chain if begin <= present < end]
    displayed = [(ts, row) for _, ts, row in chain if ts is not None and begin <= ts < end]
    times = sorted(ts for ts, _ in displayed)
    intervals = [(b - a) * 1000 / hz for a, b in zip(times, times[1:])]
    if len(intervals) < 2:
        return {"error": "fewer than three displayed presents"}
    pts = quantiles(intervals, n=100, method="inclusive")
    ideal = 1000 / (meta["fps"] * (1 if meta["variant"] == "baseline" else 2))
    return dict(
        submitted_fps=round(len(submissions) / duration, 2),
        displayed_fps=round(len(displayed) / duration, 2),
        p50_ms=round(pts[49], 3), p95_ms=round(pts[94], 3), p99_ms=round(pts[98], 3),
        gaps_gt_1_5x=sum(interval > 1.5 * ideal for interval in intervals),
        unused_submissions=sum(row["MsUntilDisplayed"] in ("NA", "") for row in submissions),
        present_modes=dict(Counter(row["PresentMode"] for _, row in displayed)),
        swapchain_address=chain[0][2]["SwapChainAddress"],
    )


def test():
    meta = dict(begin_qpc=100, end_qpc=800, hz=1000, fps=60, variant="baseline")
    rows = [
        dict(TimeInQPC=str(t), MsUntilDisplayed=d, SwapChainAddress="0x1",
             PresentRuntime="DXGI", PresentMode="test", Application="fg-fixture.exe")
        for t, d in [(85, "20"), (115, "NA"), (121, "0"), (152, "2"), (799, "2")]
    ]
    result = summarize(rows, meta)
    assert result["submitted_fps"] == 5.71
    assert result["displayed_fps"] == 4.29
    assert result["unused_submissions"] == 1
    assert result["p50_ms"] == 24.5 and result["gaps_gt_1_5x"] == 1
    assert "error" in summarize([], meta)
    assert summarize(rows + [dict(rows[2], PresentRuntime="Other", SwapChainAddress="0x0")], meta) == result
    assert "error" in summarize(rows + [dict(rows[2], SwapChainAddress="0x2")], meta)
    assert not fixture_covered(rows, meta)
    assert fixture_covered(rows + [dict(rows[-1], TimeInQPC="801")], meta)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trials", type=Path)
    parser.add_argument("presentmon_csv", type=Path)
    args = parser.parse_args()
    runs = [(f.parent.name, json.loads(f.read_text())) for f in sorted(args.trials.glob("*/trial.json"))]
    pids = {m[k] for _, m in runs if "error" not in m for k in ("flow_pid", "fixture_pid") if k in m}
    rows = defaultdict(list)
    with args.presentmon_csv.open(newline="", encoding="utf-8-sig") as file:
        reader = csv.DictReader(file)
        required = {"Application", "ProcessID", "TimeInQPC", "MsUntilDisplayed", "PresentMode",
                    "PresentRuntime", "SwapChainAddress"}
        if not required.issubset(reader.fieldnames or ()):
            parser.error("CSV requires PresentMon's default metrics and --qpc_time")
        for row in reader:
            if row["ProcessID"] and row["TimeInQPC"] and int(row["ProcessID"]) in pids:
                rows[int(row["ProcessID"])].append(row)
    for run, meta in runs:
        if "error" not in meta:
            if not fixture_covered(rows[meta["fixture_pid"]], meta):
                meta["error"] = "ETW does not cover the scored window"
            else:
                pid = meta.get("flow_pid") or meta["fixture_pid"]
                exe = {"baseline": "fg-fixture.exe", "Lossless": "losslessscaling.exe"}.get(meta["variant"], "flowscale.exe")
                process_rows = [r for r in rows[pid] if r["Application"].lower() == exe]
                meta.update(summarize(process_rows, meta))
        meta["trial"] = run
        print(json.dumps(meta))


if __name__ == "__main__":
    test()
    main()
