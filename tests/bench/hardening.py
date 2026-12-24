"""Collect native synthetic PID counters or process-to-first-input samples on macOS."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

import measure


def capture(executable, folder, case, index):
    with tempfile.TemporaryDirectory(prefix="marsa-") as home:
        env = dict(HOME=home, PATH="/usr/bin:/bin", DOCKER_HOST=f"unix://{home}/docker.sock",
                   MARSA_REVIEW_PROFILE=f"{home}/profile.json", MARSA_CAPTURE_DIR=home,
                   MARSA_REVIEW_LARGE="1", MARSA_REVIEW_VARIANT="en-light",
                   MARSA_REVIEW_DESIGN=case if case in ("tide", "studio", "lagoon") else "harbor",
                   MARSA_REVIEW=case if case in ("launch", "redraw") else "interactive")
        if case == "stopped":
            env["MARSA_REVIEW_STOPPED"] = "1"
        label = f"{case}-{index}"
        with (folder / f"{label}.log").open("x") as log, (folder / f"{label}.jsonl").open("x") as raw:
            def report(**data):
                print(json.dumps(dict(seconds=time.monotonic()-start, **data)), file=raw, flush=True)
            print(label, flush=True)
            start = time.monotonic()
            report(spawn_us=time.time_ns()//1000)
            with subprocess.Popen([executable], env=env, stdout=log, stderr=log) as proc:
                try:
                    if case in ("launch", "redraw"):
                        if proc.wait(timeout=60) != 0:
                            raise RuntimeError(f"failed {label}")
                        lines = (folder / f"{label}.log").read_text().splitlines()
                        if not lines or lines[-1] != "released":
                            raise RuntimeError(f"incomplete {label}")
                        if case == "redraw":
                            for enabled in ("true", "false"):
                                run = lines[lines.index("begin,"+enabled)+1:lines.index("end,"+enabled)]
                                if any(row.startswith("scan,") for row in run):
                                    raise RuntimeError(f"unexpected scan during {label}")
                                if sum(row.startswith("redraw,") for row in run) != 100:
                                    raise RuntimeError(f"missing draws during {label}")
                            if lines.count("scan,counts,50000") != 2 or lines[-3:-1] != ["resized,1024", "resized,1440"]:
                                raise RuntimeError(f"missing inventory or resize boundary during {label}")
                        report(exited=True)
                        return
                    tool = folder / "visibility"
                    time.sleep(6)
                    for action in ("status", "hide" if case != "minimize" else "minimize"):
                        state = subprocess.check_output([tool, str(proc.pid), action], text=True, timeout=5)
                        report(visibility=state.strip())
                        time.sleep(2)
                        for _ in range(41):
                            counters = measure.sample(proc.pid)
                            if not counters:
                                raise RuntimeError("lost fixture")
                            report(action=action, **counters)
                            time.sleep(0.5)
                    if index == 0 and case == "harbor":
                        for cmd in (["vmmap", "-summary"], ["leaks"], ["sample"], ["footprint", "-p"]):
                            with (folder / (cmd[0]+".log")).open("x") as trace:
                                result = subprocess.run([*cmd, str(proc.pid)] + (["2", "5"] if cmd[0]=="sample" else []),
                                                        stdout=trace, stderr=trace, timeout=40, check=False)
                                report(profile=cmd[0], status=result.returncode)
                finally:
                    if proc.poll() is None:
                        proc.terminate()
                        try:
                            proc.wait(timeout=5)
                        except subprocess.TimeoutExpired:
                            proc.kill()
                            proc.wait()
                            raise



def inventory(exe, folder, index):
    """Isolate first-window 50k memory from the intrusive readback matrix."""
    for layout in ("lagoon", "studio", "tide", "harbor"):
        for view in ("table", "cards"):
            label = f"{layout}-{view}-{index}"
            with tempfile.TemporaryDirectory(prefix="marsa-") as home:
                env = dict(HOME=home, PATH="/usr/bin:/bin", DOCKER_HOST=f"unix://{home}/docker.sock",
                           MARSA_CAPTURE_DIR=home, MARSA_REVIEW="matrix", MARSA_REVIEW_DESIGN=layout,
                           MARSA_REVIEW_PHASE="settled-"+view)
                print(label, flush=True)
                with (folder / f"{label}.log").open("x") as log, (folder / f"{label}.jsonl").open("x") as raw:
                    start = time.monotonic()
                    with subprocess.Popen([exe], env=env, stdout=log, stderr=log) as proc:
                        try:
                            while proc.poll() is None:
                                elapsed = time.monotonic() - start
                                if elapsed > 45:
                                    raise RuntimeError(f"stalled {label}")
                                counters = measure.sample(proc.pid)
                                if counters:
                                    print(json.dumps(dict(seconds=elapsed, **counters)), file=raw, flush=True)
                                time.sleep(0.5)
                        finally:
                            if proc.poll() is None:
                                proc.kill()
                lines = (folder / f"{label}.log").read_text().splitlines()
                if (proc.returncode or f"config,{layout.capitalize()},settled-{view}" not in lines
                        or not lines[-2].startswith("checkpoint,settled,") or lines[-1] != "released"):
                    raise RuntimeError(f"incomplete {label}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("folder", type=Path)
    parser.add_argument("cases", nargs="+", choices=["inventory", "launch", "redraw", "harbor", "lagoon", "studio", "tide", "stopped", "minimize"])
    parser.add_argument("--trials", type=int, default=1)
    args = parser.parse_args()
    if args.trials < 1:
        parser.error("at least one trial is required")
    os.umask(0o077)
    args.folder.mkdir(parents=True)
    if any(c not in ("launch", "redraw") for c in args.cases):
        measure.OUT = args.folder.resolve()
        measure.compile_sampler()
    if any(c not in ("launch", "redraw", "inventory") for c in args.cases):
        subprocess.run(["xcrun", "swiftc", Path(__file__).parent / "platform/visibility.swift",
                        "-o", args.folder / "visibility"], check=True)
    for i in range(args.trials):
        for scenario in args.cases:
            exe = args.executable.resolve(strict=True)
            if scenario == "inventory":
                inventory(exe, args.folder, i)
            else:
                capture(exe, args.folder, scenario, i)
