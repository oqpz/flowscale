"""Digest a FLOWSCALE_OUTPUT_TRACE log into the output-collapse episodes (<= ~60 lines).

Each trace line: `<now_sec> <event> key=value ...` with events session/capture/fg/wait/present/drop/schedule_rejected.
A collapse = 250 ms buckets where presented FPS < 60% of 2x captured FPS while the game still delivers >= 30 FPS.
For each episode it prints what the engine did instead of presenting: FG not eligible, superseded/gap captures,
expired slots, drops, rejected schedules, late presents.
Usage: python trace_digest.py <trace.log>
"""
import sys
from collections import defaultdict

BUCKET = 0.25


def parse(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            parts = line.split()
            if len(parts) < 2:
                continue
            try:
                t = float(parts[0])
            except ValueError:
                continue
            fields = dict(p.split("=", 1) for p in parts[2:] if "=" in p)
            yield t, parts[1], fields


def main(path):
    buckets = defaultdict(lambda: defaultdict(float))
    sessions, t0, last_expired = [], None, None
    for t, ev, f in parse(path):
        t0 = t if t0 is None else t0
        b = buckets[int((t - t0) / BUCKET)]
        b[ev] += 1
        if ev == "session":
            sessions.append((t - t0, f.get("backend", "?")))
        elif ev == "capture":
            b["ineligible"] += f.get("eligible") == "false"
            b["superseded"] += float(f.get("superseded", 0) or 0)
            b["gap"] += f.get("gap") == "true"
            b["discontinuity"] += f.get("discontinuity") == "true"
        elif ev == "fg":
            b["interpolated"] += f.get("interpolated") == "true"
        elif ev == "wait":
            expired = float(f.get("expired", 0) or 0)
            if last_expired is not None and expired >= last_expired:
                b["expired"] += expired - last_expired
            last_expired = expired
            b["wait_timeout"] += "Timeout" in f.get("result", "") or "false" == f.get("result", "")
            try:
                b["late_ms"] = max(b["late_ms"], (t - float(f["deadline"])) * 1000)
            except (KeyError, ValueError):
                pass

    if not buckets:
        print("Trace is empty: was FlowScale started through trace.ps1 and was scaling active?")
        return
    keys = sorted(buckets)
    span = (keys[-1] + 1) * BUCKET
    total = lambda k: sum(buckets[i][k] for i in keys)
    print(f"# FlowScale output trace digest\n")
    print(f"Duration {span:.0f} s · captures {total('capture'):.0f} ({total('capture')/span:.1f}/s) · "
          f"presents {total('present'):.0f} ({total('present')/span:.1f}/s) · interpolated {total('interpolated'):.0f}")
    print(f"FG-ineligible captures {total('ineligible'):.0f} · superseded {total('superseded'):.0f} · gaps {total('gap'):.0f} · "
          f"discontinuities {total('discontinuity'):.0f} · drops {total('drop'):.0f} · expired slots {total('expired'):.0f} · "
          f"rejected schedules {total('schedule_rejected'):.0f}")
    print("Backends: " + (", ".join(f"{s:.1f}s {b}" for s, b in sessions) or "none logged"))

    # Episodes: consecutive bad buckets.
    episodes, cur = [], []
    for i in keys:
        b = buckets[i]
        cap, pres = b["capture"] / BUCKET, b["present"] / BUCKET
        bad = cap >= 30 and pres < 0.6 * 2 * cap
        if bad:
            cur.append(i)
        elif cur:
            episodes.append(cur)
            cur = []
    if cur:
        episodes.append(cur)

    print(f"\n## Collapse episodes: {len(episodes)} (output < 60% of 2x capture while capture >= 30 FPS)\n")
    if not episodes:
        print("None found.")
        return
    print("| start s | dur s | cap/s | pres/s | interp | inelig | supers | gaps | disc | drops | expired | rejected | max late ms |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for ep in sorted(episodes, key=len, reverse=True)[:15]:
        dur = len(ep) * BUCKET
        s = lambda k: sum(buckets[i][k] for i in ep)
        late = max(buckets[i]["late_ms"] for i in ep)
        print(f"| {ep[0]*BUCKET:.2f} | {dur:.2f} | {s('capture')/dur:.0f} | {s('present')/dur:.0f} | {s('interpolated'):.0f} | "
              f"{s('ineligible'):.0f} | {s('superseded'):.0f} | {s('gap'):.0f} | {s('discontinuity'):.0f} | {s('drop'):.0f} | "
              f"{s('expired'):.0f} | {s('schedule_rejected'):.0f} | {late:.1f} |")
    print("\nRead: high `inelig`/`gaps` = FG skipped (cadence); high `expired`/`late` = generation too slow for the deadline;"
          " high `supers`/`drops` = source frames replaced before use; `rejected` = scheduler refused the output.")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "output_trace.log")
