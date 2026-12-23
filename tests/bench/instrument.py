"""Supplement timed runs with intrusive, PID-scoped heap samples or Xcode traces."""
import argparse
import json
from pathlib import Path
import re
import signal
import subprocess

from measure import OUT


def heap(executable, folder):
    stages = {"frame,selected-en-light-50000,5": "selection", "close,1": "early",
              "close,50": "middle", "close,80": "late"}
    env = dict(HOME=str(folder), PATH="/usr/bin:/bin")
    with subprocess.Popen([executable], env=env, stdout=subprocess.PIPE, text=True) as proc:
        try:
            with (folder / "heap.jsonl").open("x") as summary:
                for row in proc.stdout:
                    key = ",".join(row.split(",")[:2 if row.startswith("close,") else 3])
                    if key not in stages:
                        continue
                    # Freeze just the child between its output marker and vmmap.
                    # Otherwise a slow tool launch can sample the following phase.
                    proc.send_signal(signal.SIGSTOP)
                    try:
                        snapshot = subprocess.check_output(["/usr/bin/vmmap", "-summary", str(proc.pid)],
                                                           text=True, timeout=15)
                    finally:
                        proc.send_signal(signal.SIGCONT)
                    zones = snapshot.split("MALLOC ZONE ")[-1]
                    total = re.search(r"^TOTAL\s+(.*)", zones, re.MULTILINE)
                    if not total:
                        raise ValueError("unrecognized vmmap output")
                    fields = total[1].split()
                    print(json.dumps(dict(phase=stages.pop(key), allocations=int(fields[4]),
                                          allocated=fields[5], malloc_resident=fields[1])),
                          file=summary, flush=True)
            if proc.wait(timeout=10) or stages:
                raise RuntimeError("incomplete vmmap run")
        finally:
            if proc.poll() is None:
                proc.kill()


def traces(executable, folder):
    for template, extra in [("Time Profiler", []), ("Metal System Trace", []),
                            ("Time Profiler", ["--instrument", "VM Tracker"])]:
        name = extra[-1] if extra else template
        result = subprocess.run(["xcrun", "xctrace", "record", "--no-prompt", "--template",
                                 template, *extra, "--env", f"HOME={folder}", "--time-limit", "9s",
                                 "--output", folder / (name + ".trace"), "--launch", "--", executable],
                                timeout=180)
        if result.returncode:
            # With --launch a completed recording can return the status of
            # the target killed at the time limit. Check the trace, too.
            print(f"{name} returned {result.returncode}. Inspect run issues and exported tables.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("label")
    parser.add_argument("--traces", action="store_true")
    opts = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", opts.label):
        parser.error("invalid label")
    output = OUT / opts.label
    output.mkdir(parents=True, mode=0o700)
    (traces if opts.traces else heap)(opts.executable.resolve(), output)
