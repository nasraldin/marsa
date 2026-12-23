"""Measure native M6-17 workspaces and assert complete matrix and switch runs."""
import argparse
import csv
import json
import math
import os
from pathlib import Path
import re
import signal
import statistics
import subprocess
import tempfile
import threading
import time

import measure

LAYOUTS = ("lagoon", "studio", "tide", "harbor")
VIEWS = ("table", "cards")
SIZES = (50000, 0, 1, 10, 100, 1000, 5000, 10000)
SWITCHES = {"layout": 100, "view": 100, "combined": 200}


def allocations(child):
    """Intrusive second pass only. Keep raw vmmap paths out of published results."""
    child.send_signal(signal.SIGSTOP)
    try:
        output = subprocess.check_output(
            ["/usr/bin/vmmap", "-summary", str(child.pid)], text=True, timeout=15
        )
    finally:
        child.send_signal(signal.SIGCONT)
    zones = output.split("MALLOC ZONE ")[-1]
    total = re.search(r"^TOTAL\s+(.*)", zones, re.MULTILINE)
    if not total or "MALLOC ZONE " not in output:
        raise RuntimeError("unrecognized vmmap zone output")
    fields = total[1].split()
    metrics = dict(allocations=int(fields[4]), allocated=fields[5], resident=fields[1])
    # These are resident mappings visible to vmmap, a partial view of
    # graphics memory on Apple silicon. Keep the two classes separate.
    for key, label in (("accelerator", "IOAccelerator (graphics)"), ("surface", "IOSurface")):
        match = re.search(rf"^{re.escape(label)}\s+\S+\s+(\S+)\s+.*?\s+(\d+)\s*$",
                          output, re.MULTILINE)
        if match:
            metrics[f"{key}_resident"] = match[1]
            metrics[f"{key}_regions"] = int(match[2])
    return metrics


def trial(args, phase, style="", index=0, heap=False):
    suite = "matrix" if style else "stress"
    label = f"{style}-{phase}-{index}" if style else ("heap-" if heap else "") + phase
    print(label, flush=True)
    folder = args.folder
    with tempfile.TemporaryDirectory() as home, (folder / f"{label}.csv").open("x") as raw:
        env = dict(PATH="/usr/bin:/bin", HOME=home, DOCKER_HOST=f"unix://{home}/docker.sock",
                   MARSA_CAPTURE_DIR=home, MARSA_REVIEW=suite, MARSA_REVIEW_DESIGN=style,
                   MARSA_REVIEW_PHASE=phase, MARSA_REVIEW_PROJECTIONS="1")
        start = time.monotonic_ns()
        print(f"spawn,{time.time_ns() // 1000}", file=raw)
        with subprocess.Popen([args.exe], env=env, stdout=subprocess.PIPE, text=True) as child:
            watchdog = threading.Timer(120, child.kill)
            watchdog.start()
            checkpoints = []
            try:
                for line in child.stdout:
                    print(line, file=raw, end="")
                    if not line.startswith("checkpoint,"):
                        continue
                    _, stage, step, timer = line.strip().split(",")
                    mark = time.monotonic_ns()
                    counters = measure.sample(child.pid)
                    if counters is None:
                        raise RuntimeError("checkpoint sampler missed child")
                    sample = dict(ms=(time.monotonic_ns() - start) / 1e6, host_gpu=measure.gpu(),
                                  stage=stage, step=int(step), connection_timer=int(timer), **counters)
                    if time.monotonic_ns() - mark > 125_000_000:
                        raise RuntimeError("sampler exceeded the native checkpoint pause")
                    if heap:
                        sample.update(allocations(child))
                    checkpoints.append(sample)
                status = child.wait(timeout=10)
                if status:
                    raise RuntimeError(f"{label} failed with exit status {status}")
            finally:
                watchdog.cancel()
                if child.poll() is None:
                    child.kill()
        (folder / f"{label}.json").write_text(json.dumps(checkpoints, indent=2) + "\n")
    rows = list(csv.reader((folder / f"{label}.csv").read_text().splitlines()))
    if sum(r[0] == "released" for r in rows) != (len(SIZES) if style else 1):
        raise RuntimeError(f"{label} did not release every window")
    if style:
        if ["config", style.capitalize(), phase] not in rows:
            raise RuntimeError(f"{label} loaded the wrong presentation")
        if [c["stage"] for c in checkpoints] != ["startup", "active"]:
            raise RuntimeError(f"{label} missing active checkpoints")
    else:
        steps = SWITCHES[phase]
        if [int(r[1]) for r in rows if r[0] == "switch"] != list(range(1, steps + 1)):
            raise RuntimeError(f"{label} missing in-place transitions")
        points = [i for i in range(steps + 1) if i % 100 in (0, 10, 25, 50, 75)]
        expected = [(phase, i) for i in points] + [("settled", steps)]
        if [(c["stage"], c["step"]) for c in checkpoints] != expected:
            raise RuntimeError(f"{label} missing stress checkpoints")
        start = next(i for i, r in enumerate(rows) if r[0] == "checkpoint")
        projections = sum(r[0] == "projection" for r in rows[start:])
        # The diagnosis, ordering and inventory are constant. Returning from
        # Inspect must also reuse the retained list.
        if projections:
            raise RuntimeError(f"{label} rebuilt {projections} projections")
    return rows


def percentile(values, rank):
    return round(sorted(values)[math.ceil(rank * len(values) / 100) - 1] / 1000, 4)


def summarize(series, kind):
    frames = [[r for r in rows if r[0] == kind] for rows in series]
    draws = [int(r[2]) for batch in frames for r in batch]
    tails = [percentile([int(r[2]) for r in batch], 95) for batch in frames]
    values = dict(frames=len(draws), p50=percentile(draws, 50), p95=percentile(draws, 95),
                  p99=percentile(draws, 99), min_p95=min(tails), max_p95=max(tails),
                  input_p50=percentile([int(r[3]) for batch in frames for r in batch], 50),
                  input_p95=percentile([int(r[3]) for batch in frames for r in batch], 95),
                  readback_p95=percentile([int(r[4]) for batch in frames for r in batch], 95))
    return values


def group_windows(rows):
    windows = {}
    for row in rows:
        if row[0] == "spawn":
            spawn = int(row[1])
        elif row[0] == "count":
            count = int(row[1])
            windows[count] = []
        elif row[0] != "config":
            windows[count].append(row)
            if row[0] == "first" and count == 50000:
                windows[count].append(["action", "launch", int(row[2]) - spawn])
    if tuple(windows) != SIZES:
        raise RuntimeError("incomplete or out-of-order workload")
    for count, group in windows.items():
        frames = [i for i, r in enumerate(group) if r[0] == "frame"]
        if [int(group[i][1]) for i in frames] != list(range(1, 31 if count == 50000 else 11)):
            raise RuntimeError(f"incomplete scrolling case at {count}")
        if sum(row[0] == "projection" for row in group[:frames[-1]]) != 1:
            raise RuntimeError(f"repeated projection while scrolling {count}")
        if count:
            actions = {row[1] for row in group if row[0] == "action"}
            if not {"full-view", "full-layout", "view", "layout"} <= actions:
                raise RuntimeError(f"incomplete presentation switch at {count}")
            for i in range(frames[-1] + 1, len(group)):
                if group[i][0] == "projection" and (
                    i + 1 == len(group) or group[i + 1][0] != "action"
                    or group[i + 1][1] not in {"sort", "group", "search", "filter"}
                ):
                    raise RuntimeError(f"unexpected new ordering after scroll at {count}")
    return windows


def matrix(folder, trials):
    # CSV timing columns are milliseconds. First window and action values are
    # trial medians, draw and input percentiles pool the frames for one case.
    summary = []
    for style in LAYOUTS:
        for view in VIEWS:
            runs = trials[style, view]
            for n in SIZES:
                series = [run[n] for run in runs]
                result = dict(layout=style, view=view, count=n, **summarize(series, "frame"))
                for name in ("first", "index", "projection"):
                    durations = [next((int(r[1]) for r in run if r[0] == name), None)
                                 for run in series]
                    if None not in durations:
                        result[name] = statistics.median(durations) / 1000
                for name in sorted({r[1] for r in series[0] if r[0] in ("action", "background")}):
                    times = [statistics.median(int(r[2]) for r in run
                                               if r[0] in ("action", "background") and r[1] == name)
                             for run in series]
                    column = f"switch_{name}" if name in ("view", "layout") else name
                    result[column] = statistics.median(times) / 1000
                summary.append(result)
    write_csv(folder / "matrix.csv", summary)


def write_csv(path, rows):
    with path.open("x", newline="") as stream:
        fields = list(dict.fromkeys(field for row in rows for field in row))
        writer = csv.DictWriter(stream, fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path, help="release native_desktop with qualification,design-preview")
    parser.add_argument("folder", type=Path, help="new directory under target/qualification")
    parser.add_argument("--trials", type=int, default=3)
    parser.add_argument("--suite", choices=["matrix", "stress", "all"], default="all")
    parser.add_argument("--heap", action="store_true", help="also run separate vmmap stress trials")
    args = parser.parse_args()
    if args.trials < 1 or (args.heap and args.suite == "matrix"):
        parser.error("use at least one trial and enable stress when requesting vmmap")
    args.exe = args.exe.resolve(strict=True)
    os.umask(0o077)
    args.folder.mkdir(parents=True)
    measure.compile_sampler()
    # First execution of the newly linked tool can take longer than a
    # checkpoint on macOS. Prime the sampler before launching the first child.
    if measure.sample(os.getpid()) is None:
        raise RuntimeError("cannot read PID counters")
    measure.gpu()
    if args.suite != "matrix":
        stress = [dict(phase=p, **summarize([trial(args, p)], "switch")) for p in SWITCHES]
        write_csv(args.folder / "stress.csv", stress)
    if args.suite != "stress":
        trials = {(s, v): [] for s in LAYOUTS for v in VIEWS}
        for index in range(args.trials):
            for style, view in (reversed(trials) if index % 2 else trials):
                rows = trial(args, view, style, index)
                trials[style, view].append(group_windows(rows))
        matrix(args.folder, trials)
    if args.heap:
        for phase in SWITCHES:
            trial(args, phase, heap=True)


if __name__ == "__main__":
    main()
