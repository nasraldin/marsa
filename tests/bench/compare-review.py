"""Matched M6-17 full-shell runs on a Mac. Binaries must use the same review harness."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

import measure

DESIGNS = ("lagoon", "studio", "tide", "harbor")


def trial(exe, label, folder, design):
    with tempfile.TemporaryDirectory() as home:
        env = dict(HOME=home, PATH="/usr/bin:/bin", DOCKER_HOST=f"unix://{home}/docker.sock",
                   MARSA_CAPTURE_DIR=home, MARSA_REVIEW="bench", MARSA_REVIEW_DESIGN=design)
        readings = []
        with (folder / f"{label}.csv").open("x") as output:
            start = time.monotonic_ns()
            with subprocess.Popen([exe], env=env, stdout=output) as child:
                try:
                    while child.poll() is None:
                        ms = (time.monotonic_ns() - start) / 1e6
                        if ms > 120000:
                            raise TimeoutError(label)
                        data = measure.sample(child.pid)
                        if data:
                            readings.append(dict(ms=ms, host_gpu=measure.gpu(), **data))
                        time.sleep(.1)
                finally:
                    if child.poll() is None:
                        child.kill()
            if child.returncode:
                raise RuntimeError(label)
        elapsed = (time.monotonic_ns() - start) / 1e6
        (folder / f"{label}.json").write_text(json.dumps(dict(ms=elapsed, samples=readings), indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--design", choices=DESIGNS, default="lagoon")
    parser.add_argument("--before-design", choices=DESIGNS,
                        help="override the control layout, e.g. studio when comparing V2 to Harbor")
    args = parser.parse_args()
    measure.compile_sampler()
    os.umask(0o077)
    args.folder.mkdir(parents=True)
    for i in range(4):
        order = ("after", "before") if i % 2 else ("before", "after")
        for build in order:
            style = args.before_design if build == "before" and args.before_design else args.design
            trial(getattr(args, build).resolve(), f"{build}-{i}", args.folder, style)
