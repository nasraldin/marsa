"""Sample only a fixture PID. The optional GPU gauge is machine-wide."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'target' / 'qualification'


def compile_sampler():
    OUT.mkdir(parents=True, exist_ok=True)
    subprocess.run(['xcrun', 'clang', '-Wall', '-Werror', Path(__file__).parent / 'platform/process.c',
                    '-o', OUT / 'process'], check=True)


def sample(pid):
    reading = subprocess.run([OUT / 'process', str(pid)], capture_output=True, timeout=3)
    return json.loads(reading.stdout) if reading.returncode == 0 else None


def gpu():
    raw = subprocess.check_output(['/usr/sbin/ioreg', '-r', '-c', 'AGXAccelerator', '-d', '1'], timeout=3)
    match = re.search(rb'"Device Utilization %"=(\d+)', raw)
    return int(match[1]) if match else None


def desktop(executable, label, visible=False, bulk=False):
    compile_sampler()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", label):
        raise ValueError("invalid measurement label")
    folder = OUT / label
    folder.mkdir(mode=0o700)
    env = dict(HOME=str(folder), PATH='/usr/bin:/bin', MARSA_CAPTURE_DIR=str(folder),
               DOCKER_HOST=f'unix://{folder}/docker.sock')
    if bulk:
        env["MARSA_BENCH_BULK"] = "1"
    with (folder / 'frames.csv').open('x') as frames, (folder / 'process.jsonl').open('x') as stats:
        start = time.monotonic()
        with subprocess.Popen([Path(executable).resolve()], env=env, stdout=frames) as proc:
            try:
                while proc.poll() is None:
                    elapsed = time.monotonic() - start
                    if elapsed > 240:
                        raise TimeoutError('native fixture exceeded 240s')
                    data = sample(proc.pid)
                    if data:
                        print(json.dumps(dict(t=round(elapsed, 4), system_gpu_percent=gpu(), **data)),
                              file=stats, flush=True)
                    time.sleep(0.2)
            finally:
                if proc.poll() is None:
                    proc.kill()
        if proc.returncode:
            raise SystemExit(proc.returncode)
    rows = (folder / 'frames.csv').read_text().splitlines()
    if bulk:
        if sum(line.startswith('frame,bulk-') for line in rows) != 8 * 31:
            raise RuntimeError('incomplete container selection run')
    elif sum(line.startswith('close,') for line in rows) != 100:
        raise RuntimeError('incomplete window lifecycle run')
    if visible:
        with (folder / 'visible.csv').open('x') as stream:
            subprocess.run([Path(executable).resolve()], env=dict(env, MARSA_BENCH_VISIBLE='1'),
                           stdout=stream, check=True, timeout=60)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("label")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--visible", action="store_true", help="also activate and resize a visible window")
    mode.add_argument("--bulk", action="store_true", help="measure only fully selected container tables")
    options = parser.parse_args()
    desktop(options.executable, options.label, options.visible, options.bulk)
