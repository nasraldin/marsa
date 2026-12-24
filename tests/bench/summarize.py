"""Nearest-rank summaries of live or archived Marsa native fixture runs."""
import csv
import gzip
import json
import math
from collections import defaultdict
from pathlib import Path
import statistics
import sys


def read(folder, name):
    path = folder / name
    return path.open() if path.exists() else gzip.open(str(path) + ".gz", "rt")


def percentiles(values):
    seq = sorted(values)
    return [seq[math.ceil(len(seq) * p / 100) - 1] for p in (50, 95, 99)]


def summarize(folders):
    frames, other = defaultdict(list), defaultdict(list)
    for folder in folders:
        with read(folder, "frames.csv") as stream:
            for kind, case, *fields in csv.reader(stream):
                if kind == "frame":
                    step, draw, latency, readback, rows = map(int, fields)
                    if step or case == "reopen":
                        frames[case].append((draw, latency, readback, rows))
                elif kind == "updates" and fields[0] != "0":
                    other[kind, case].append(int(fields[1]))
                elif kind in {"index", "open", "delivery"}:
                    other[kind, case].append(int(fields[0]))
        if (folder / "visible.csv").exists():
            with read(folder, "visible.csv") as stream:
                for kind, case, *fields in csv.reader(stream):
                    if kind == "callback" and int(case) > 0 and fields[1] == "true":
                        other["callback", "visible"].append(int(fields[0]))
                    elif kind == "transition":
                        other[kind, case].append(int(fields[0]))
        with read(folder, "process.jsonl") as stream:
            readings = [json.loads(line) for line in stream]
        last = readings[-1]
        gpu = [s["system_gpu_percent"] for s in readings if s["system_gpu_percent"] is not None]
        stats = {k: last[k] for k in ("t", "cpu_ns", "peak", "read", "written", "energy_nj", "wakeups")}
        for k in ("rss", "footprint", "threads", "fds"):
            vals = [s[k] for s in readings if s[k] >= 0]
            stats[k + "_p50_max_end"] = [statistics.median(vals), max(vals), vals[-1]] if vals else []
        stats["system_gpu_percent"] = percentiles(gpu) if gpu else []
        yield ["process", folder.name, json.dumps(stats, separators=(",", ":"))]
    yield ["case", "n", "draw50", "draw95", "draw99", "input50", "input95", "input99",
           "readback50", "readback95", "readback99", "max_rows", "over_60hz_draw_budget"]
    for case, values in sorted(frames.items()):
        draw, latency, readback, rows = zip(*values)
        yield [case, len(values), *percentiles(draw), *percentiles(latency),
               *percentiles(readback), max(rows), sum(t * 60 > 1_000_000 for t in draw)]
    yield ["kind", "case", "n", "p50", "p95", "p99"]
    for (kind, case), values in sorted(other.items()):
        yield [kind, case, len(values), *percentiles(values)]


if __name__ == "__main__":
    csv.writer(sys.stdout, lineterminator="\n").writerows(summarize(map(Path, sys.argv[1:])))
