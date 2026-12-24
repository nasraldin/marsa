"""Supervise the service-free native Desktop endurance fixture on Apple silicon."""
import argparse
import fcntl
import hashlib
import json
import logging
from logging.handlers import RotatingFileHandler
import os
from pathlib import Path
import select
import signal
import subprocess
import sys
import tempfile
import time

import measure

# A and B are distinct. The 24 h checkpoint is inside the 72 h stage.
HOUR = 3_600_000_000
TARGETS = {"smoke": 0, "stress": 0, "A": HOUR // 2, "B": HOUR * 5 // 2,
           "24h": HOUR * 53 // 2, "72h": HOUR * 149 // 2}


def checkpoint(folder, state):
    state["updated_unix_s"] = time.time()
    if state["target_us"]:
        state["reached"] = [name for name, threshold in TARGETS.items()
                            if threshold and state["active_us"] >= threshold]
    tmp = folder / "progress.tmp"
    tmp.write_text(json.dumps(state, indent=2) + "\n")
    tmp.replace(folder / "progress.json")


def record(log, event, **values):
    log.info(json.dumps(dict(t=time.time(), event=event, **values), separators=(",", ":")))


def collect(child, folder, state, log):
    """Read bounded chunks. A valid batch requires five draws and a native success marker."""
    record(log, "started", attempt=state["attempts"], pid=child.pid)
    state["fixture_pid"] = child.pid
    checkpoint(folder, state)
    pending = b""
    step = state["batches"] * 5
    before = time.monotonic()
    last_verified = state["batches"]
    last_release = None
    prior_samples = state["samples"]
    # Native checkpoints also collect per-process metrics every batch. Avoid
    # spawning ioreg every two seconds throughout the multi-day workload.
    sample_interval = 30 if state["target_us"] else 2
    sample_due = before
    last_batch = before
    finished = False
    while True:
        now = time.monotonic()
        if now - last_batch > 75:
            raise TimeoutError("no completed batch in 75 seconds")
        if now >= sample_due:
            counters = measure.sample(child.pid)
            if counters:
                try:
                    gpu = measure.gpu()
                except (OSError, subprocess.SubprocessError):
                    gpu = None
                record(log, "sample", step=step, host_gpu_pct=gpu, **counters)
                state["samples"] += 1
            sample_due = now + sample_interval
        deadline = min(last_batch + 75, sample_due)
        if not select.select([child.stdout], [], [], max(0, deadline - time.monotonic()))[0]:
            continue
        chunk = os.read(child.stdout.fileno(), 16384)
        if not chunk:
            break
        pending += chunk
        if len(pending) > 65536:
            raise RuntimeError("oversized fixture output line")
        while b"\n" in pending:
            line, pending = pending.split(b"\n", 1)
            row = line.decode(errors="replace")
            record(log, "native", row=row)
            if row.startswith("first,"):
                last_release = None
            elif row.startswith("switch,"):
                _, number, draw, response, readback = row.split(",")
                step += 1
                if int(number) != step or int(draw) > int(response) or int(readback) < 0:
                    raise RuntimeError("invalid transition")
            elif row.startswith("checkpoint,"):
                _, phase, batch, pending_timer = row.split(",")
                if phase == "endurance":
                    last_verified = int(batch)
                counters = measure.sample(child.pid)
                if not counters:
                    raise RuntimeError("missing native checkpoint counters")
                record(log, "checkpoint", step=step, phase=phase, batch=int(batch),
                       pending_timer=int(pending_timer), **counters)
            elif row == "released":
                last_release = step
                state["releases"] += 1
            elif row.startswith("finished,"):
                finished = int(row.split(",")[1]) == state["batches"]
            elif row.startswith("batch,"):
                _, batch, active, elapsed = row.split(",")
                number, credit, duration = int(batch), int(active), int(elapsed)
                if (number != state["batches"] + 1 or step != 5 * number or last_verified != number
                        or not 0 <= credit <= duration or credit > 20_000_000):
                    raise RuntimeError("incomplete batch or invalid time")
                if not credit:
                    state["excluded_batches"] += 1
                state["batches"] = number
                state["active_us"] += credit
                last_batch = time.monotonic()
                finished = False
                checkpoint(folder, state)
    if pending:
        record(log, "truncated", row=pending.decode(errors="replace"))
    code = child.wait(timeout=10)
    record(log, "exit", code=code, elapsed_s=time.monotonic() - before)
    if code:
        state["abnormal_exits"] += 1
        raise RuntimeError(f"fixture exit {code}")
    if (not finished or last_release != step or step != 5 * state["batches"]
            or state["samples"] == prior_samples
            or state["batches"] < state["minimum_batches"]
            or state["active_us"] < state["target_us"]):
        raise RuntimeError("fixture exited before the required work and final release")


def supervise(exe, folder, state, log):
    # Never inherit a Docker context, live review setting or credential path.
    with tempfile.TemporaryDirectory(prefix="marsa-soak-", dir="/tmp") as home:
        env = dict(HOME=home, PATH="/usr/bin:/bin", DOCKER_HOST=f"unix://{home}/docker.sock",
                   MARSA_REVIEW="stress", MARSA_REVIEW_PHASE="endurance",
                   MARSA_SOAK_START=str(state["batches"]),
                   MARSA_SOAK_MINIMUM=str(state["minimum_batches"]),
                   MARSA_SOAK_US=str(max(0, state["target_us"] - state["active_us"])))
        with subprocess.Popen([exe], env=env, cwd=home, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as child:
            try:
                collect(child, folder, state, log)
            finally:
                if child.poll() is None:
                    child.terminate()
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        child.kill()


def interrupt(*_):
    raise KeyboardInterrupt


def run(args):
    with args.exe.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    folder = args.folder.resolve()
    folder.mkdir(mode=0o700, parents=True, exist_ok=args.resume)
    with (folder / "lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit("This run is already active.")
        if args.resume:
            state = json.loads((folder / "progress.json").read_text())
            if state["sha256"] != digest or state["through"] != args.through:
                sys.exit("Resume requires the original fixture and duration.")
            if state["status"] == "completed":
                sys.exit("Already completed. Use a new directory to repeat.")
        else:
            state = dict(sha256=digest, through=args.through, target_us=TARGETS[args.through],
                         minimum_batches=4 if args.through == "smoke" else 201,
                         attempts=0, batches=0, active_us=0, samples=0, releases=0,
                         excluded_batches=0, errors=0, abnormal_exits=0)
        log = logging.getLogger("endurance")
        log.setLevel(logging.INFO)
        log.addHandler(RotatingFileHandler(folder / "trace.jsonl", maxBytes=32 << 20,
                                           backupCount=7))
        state.update(status="running", supervisor_pid=os.getpid(), fixture_pid=None,
                     attempts=state["attempts"] + 1)
        checkpoint(folder, state)
        try:
            measure.OUT = folder
            measure.compile_sampler()
            if not measure.sample(os.getpid()):
                raise RuntimeError("unavailable PID counters")
            supervise(args.exe.resolve(), folder, state, log)
            state["status"] = "completed"
        except KeyboardInterrupt:
            state["status"] = "interrupted"
            raise SystemExit(130)
        except Exception as error:
            state["status"] = "failed"
            state["errors"] += 1
            record(log, "failure", reason=str(error))
            raise
        finally:
            record(log, state["status"], batches=state["batches"], active_us=state["active_us"])
            checkpoint(folder, state)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path, help="copied release native_desktop with qualification,design-preview")
    parser.add_argument("folder", type=Path, help="new output directory under target/qualification")
    parser.add_argument("--through", required=True, choices=TARGETS)
    parser.add_argument("--resume", action="store_true")
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupt)
    signal.signal(signal.SIGHUP, interrupt)
    run(parser.parse_args())
