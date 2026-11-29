"""Run three foreground fixture trials per FPS and FlowScale capture API."""

import argparse
import csv
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import subprocess
import time


USER = ctypes.WinDLL("user32", use_last_error=True)
WINDOW_CALLBACK = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
USER.EnumWindows.argtypes = (WINDOW_CALLBACK, wintypes.LPARAM)
USER.GetWindowThreadProcessId.argtypes = (wintypes.HWND, ctypes.POINTER(wintypes.DWORD))
USER.GetWindowTextW.argtypes = (wintypes.HWND, wintypes.LPWSTR, ctypes.c_int)
USER.SetForegroundWindow.argtypes = (wintypes.HWND,)
USER.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)

class ProcessMemory(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
        (name, ctypes.c_size_t) for name in (
            "peak_working_set", "working_set", "peak_paged", "paged",
            "peak_nonpaged", "nonpaged", "pagefile", "peak_pagefile", "private_bytes",
        )
    ]


def process_metrics(pid):
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = (wintypes.HANDLE,)
    kernel.GetProcessTimes.argtypes = (wintypes.HANDLE,) + (ctypes.POINTER(wintypes.FILETIME),) * 4
    memory_api = ctypes.WinDLL("psapi").GetProcessMemoryInfo
    memory_api.argtypes = (wintypes.HANDLE, ctypes.POINTER(ProcessMemory), wintypes.DWORD)
    handle = kernel.OpenProcess(0x410, False, pid)
    if not handle:
        raise OSError("Cannot read benchmark process metrics")
    try:
        memory = ProcessMemory()
        memory.cb = ctypes.sizeof(memory)
        times = [wintypes.FILETIME() for _ in range(4)]
        if not memory_api(handle, ctypes.byref(memory), memory.cb) or not kernel.GetProcessTimes(
            handle, *(ctypes.byref(t) for t in times)
        ):
            raise OSError("Cannot read benchmark memory or CPU times")
        cpu = sum((t.dwHighDateTime << 32) | t.dwLowDateTime for t in times[2:]) / 10_000_000
        return cpu, memory.working_set, memory.private_bytes
    finally:
        kernel.CloseHandle(handle)


def focus(process, title):
    """Bring the fixture to the front. A synthetic Alt tap counts as user input, lifting the
    foreground lock so automated (non-interactive) runs can start the fixture."""
    found = []

    @WINDOW_CALLBACK
    def match(hwnd, _):
        pid = wintypes.DWORD()
        USER.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        buffer = ctypes.create_unicode_buffer(256)
        USER.GetWindowTextW(hwnd, buffer, len(buffer))
        if pid.value == process.pid and buffer.value == title:
            found.append(hwnd)
            return False
        return True

    USER.EnumWindows(match, 0)
    if found:
        USER.keybd_event(0x12, 0, 0, 0)
        USER.keybd_event(0x12, 0, 2, 0)
        USER.SetForegroundWindow(found[0])


def close(process, title):
    if process.poll() is not None:
        return

    @WINDOW_CALLBACK
    def post_close(hwnd, _):
        pid = wintypes.DWORD()
        USER.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if pid.value == process.pid:
            buffer = ctypes.create_unicode_buffer(256)
            USER.GetWindowTextW(hwnd, buffer, len(buffer))
            if buffer.value == title:
                USER.PostMessageW(hwnd, 0x0010, 0, 0)
                return False
        return True

    USER.EnumWindows(post_close, 0)
    try:
        process.wait(4)
    except subprocess.TimeoutExpired:
        process.terminate()
        process.wait(3)


def start(exe, args, directory, name, env=None):
    with (directory / f"{name}.log").open("w") as stdout, (
        directory / f"{name}.err"
    ).open("w") as stderr:
        return subprocess.Popen(
            [str(exe), *args], cwd=exe.parent, env=env,
            stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
            creationflags=subprocess.CREATE_NO_WINDOW,
        )


def read_frames(path):
    if not path.exists():
        return []
    with path.open(newline="") as file:
        return [row for row in csv.DictReader(file) if row.get("focused") in ("0", "1")]


def fixture_window(frames, fps, warmup=10, seconds=30):
    if not frames:
        raise ValueError("fixture never started presenting")
    hz = int(frames[0]["qpc_hz"])
    epoch = int(frames[0]["deadline_qpc"])
    begin, end = epoch + warmup * hz, epoch + (warmup + seconds) * hz
    if int(frames[-1]["present_start_qpc"]) < end:
        raise ValueError("fixture stopped before the end of the scored window")
    scored = [r for r in frames if begin <= int(r["present_start_qpc"]) < end]
    if any(r["focused"] != "1" for r in scored):
        raise ValueError("fixture lost foreground focus in the scored window")
    successful = [r for r in scored if r["result"] == "0"]
    measured = len(successful) / seconds
    # FIXTURE_SPIKE (fixture.cpp variable-frametime mode) lowers the mean rate by design.
    if abs(measured - fps) > 0.02 * fps and not os.environ.get("FIXTURE_SPIKE"):
        raise ValueError(f"source cadence {measured:.3f} FPS outside ±2% of {fps}")
    return dict(hz=hz, begin_qpc=begin, end_qpc=end, source_submit_fps=measured)


def run_trial(args, fps, variant, directory):
    directory.mkdir()
    app = fixture = None
    meta = dict(variant=variant, fps=fps, trace=args.trace,
                warmup=args.warmup, seconds=args.seconds)
    try:
        if variant not in ("baseline", "Lossless"):
            if subprocess.check_output(
                ["tasklist", "/FI", "IMAGENAME eq flowscale.exe", "/NH"],
                text=True, creationflags=subprocess.CREATE_NO_WINDOW,
            ).lower().startswith("flowscale.exe"):
                raise ValueError("a FlowScale process is already running")
            config = directory / "appdata" / "FlowScale"
            config.mkdir(parents=True)
            profile = dict(
                id="fixture", title="Fixture", path=str(args.fixture), auto_scale=True,
                frame_generation="Lsfg3", lsfg3_mode="Fixed", lsfg3_multiplier=2,
                lsfg_flow_scale=100, lsfg_size=args.lsfg_size,
                capture_api="Gdi" if variant == "CpuVulkan" else variant,
                cpu_vulkan=variant == "CpuVulkan",
                scaling_type="Off", clip_cursor=False, draw_fps=False,
                hdr_support=False, gsync_support=False, sync_mode=args.sync,
            )
            (config / "settings.json").write_text(json.dumps(dict(
                profiles=[{"id": "default"}, profile], close_to_tray=False,
                start_minimized=True,
            )), encoding="utf-8")
            env = dict(os.environ, LOCALAPPDATA=str(config.parent))
            env.pop("FLOWSCALE_OUTPUT_TRACE", None)
            if args.trace:
                env["FLOWSCALE_OUTPUT_TRACE"] = str(directory / "flow-trace.txt")
            app = start(args.flowscale, [], directory, "flow", env)
            meta["flow_pid"] = app.pid
            time.sleep(2)
            if app.poll() is not None:
                raise ValueError(f"FlowScale exited during startup ({app.returncode})")

        frames_path = directory / "frames.csv"
        fixture_args = [str(fps), str(frames_path)]
        if args.size:
            fixture_args.extend(map(str, args.size))
        fixture = start(args.fixture, fixture_args, directory, "fixture")
        meta["fixture_pid"] = fixture.pid
        start_limit = time.perf_counter() + 34
        while not (frames := read_frames(frames_path)):
            focus(fixture, "FlowScale FG Benchmark Fixture")
            if fixture.poll() is not None or time.perf_counter() >= start_limit:
                raise ValueError("fixture did not start presenting in the foreground")
            time.sleep(0.1)
        if variant == "Lossless":
            # Lossless Scaling (already running) scales the foreground window on its hotkey.
            for key, up in ((0x11, 0), (0x12, 0), (0x53, 0), (0x53, 2), (0x12, 2), (0x11, 2)):
                USER.keybd_event(key, 0, up, 0)
            meta["flow_pid"] = args.ls_pid
        hz = int(frames[0]["qpc_hz"])
        duration = args.warmup + args.seconds + 1
        seconds_left = int(frames[0]["deadline_qpc"]) / hz + duration - time.perf_counter()
        if not duration - 3 <= seconds_left <= duration + 1:
            raise ValueError("fixture and Python performance counters disagree")
        if app and variant == "CpuVulkan":
            epoch = int(frames[0]["deadline_qpc"]) / hz
            time.sleep(max(0, epoch + args.warmup - time.perf_counter()))
            cpu_start, peak_ram, peak_private = process_metrics(app.pid)
            while time.perf_counter() < epoch + args.warmup + args.seconds:
                time.sleep(min(1, max(0, epoch + args.warmup + args.seconds - time.perf_counter())))
                cpu_end, ram, private = process_metrics(app.pid)
                peak_ram = max(peak_ram, ram)
                peak_private = max(peak_private, private)
            meta.update(cpu_seconds=round(cpu_end - cpu_start, 3),
                        peak_working_set_mib=round(peak_ram / 1048576, 1),
                        peak_private_mib=round(peak_private / 1048576, 1))
            time.sleep(max(0, epoch + duration - time.perf_counter()))
        else:
            time.sleep(seconds_left)
        meta.update(fixture_window(read_frames(frames_path), fps, args.warmup, args.seconds))
        if app and app.poll() is not None:
            raise ValueError(f"FlowScale exited during capture ({app.returncode})")
    except (ValueError, OSError) as error:
        meta["error"] = str(error)
    finally:
        if fixture:
            close(fixture, "FlowScale FG Benchmark Fixture")
        if app:
            close(app, "FlowScale")
            backend_lines = (directory / "flow.err").read_text(errors="replace").splitlines()
            backends = [line.split(": ", 1)[1] for line in backend_lines
                        if line.startswith("FlowScale capture backend: ")]
            if not backends and args.trace and (directory / "flow-trace.txt").exists():
                backends = [line.split("backend=", 1)[1] for line in
                            (directory / "flow-trace.txt").read_text().splitlines()
                            if " session backend=" in line]
            meta["actual_backends"] = backends
            if "error" not in meta and (not backends or any(api != variant for api in backends)):
                meta["error"] = f"requested {variant}, observed backends {backends}"
        (directory / "trial.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    print(directory.name, meta.get("error", f"{meta.get('source_submit_fps', 0):.3f} source FPS"), flush=True)
    return "error" not in meta


def test_fixture_window():
    spike = os.environ.pop("FIXTURE_SPIKE", None)  # the cadence bypass must not hide the self-test
    frames = [dict(qpc_hz="6000", deadline_qpc=str(i * 100),
                   present_start_qpc=str(i * 100), result="0", focused="1")
              for i in range(721)]
    assert fixture_window(frames, 60, 3, 8)["source_submit_fps"] == 60
    for invalid in (frames[:600], [dict(r, focused="0") for r in frames], frames[::2]):
        try:
            fixture_window(invalid, 60, 3, 8)
        except ValueError:
            pass
        else:
            raise AssertionError("incomplete, unfocused or slow sources must be rejected")
    if spike is not None:
        os.environ["FIXTURE_SPIKE"] = spike


def main():
    test_fixture_window()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("flowscale", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--trace", action="store_true", help="separate diagnostic runs only")
    parser.add_argument("--pilot", action="store_true", help="one WGC run at 71 FPS")
    parser.add_argument("--backends", nargs="+", choices=["baseline", "Wgc", "Dxgi", "CpuVulkan", "Lossless"],
                        default=["baseline", "Wgc", "Dxgi"])
    parser.add_argument("--fps", nargs="+", type=int, choices=[24, 30, 60, 71], default=[60, 71])
    parser.add_argument("--size", nargs=2, type=int, metavar=("WIDTH", "HEIGHT"))
    parser.add_argument("--lsfg-size", default="Balanced", help="FlowScale lsfg_size")
    parser.add_argument("--sync", default="Default", help="FlowScale sync_mode")
    parser.add_argument("--ls-pid", type=int, help="running LosslessScaling.exe PID (Lossless variant)")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--warmup", type=int, default=10)
    parser.add_argument("--seconds", type=int, default=30)
    args = parser.parse_args()
    if min(args.rounds, args.warmup, args.seconds) < 1:
        parser.error("rounds, warmup and seconds must be positive")
    if args.size and any(n < 1 or n > 8192 for n in args.size):
        parser.error("fixture dimensions must be between 1 and 8192")
    args.fixture = args.fixture.resolve(strict=True)
    args.flowscale = args.flowscale.resolve(strict=True)
    args.output = args.output.resolve()
    args.output.mkdir()
    variants = args.backends
    cases = [
        (fps, round_no + 1, variant)
        for round_no in range(args.rounds)
        for fps in (args.fps if round_no % 2 == 0 else list(reversed(args.fps)))
        for variant in variants[round_no % len(variants):] + variants[:round_no % len(variants)]
    ]
    if args.pilot:
        cases = [(71, 1, "Wgc")]
    failed = False
    for fps, number, variant in cases:
        name = f"{fps}-{variant.lower()}-{number}"
        if not run_trial(args, fps, variant, args.output / name):
            if not run_trial(args, fps, variant, args.output / (name + "-retry")):
                failed = True
    if failed:
        parser.exit(1, "One or more benchmark cases failed both attempts.\n")


if __name__ == "__main__":
    main()
