"""Exercise actual GUI startup and verify previously confirmed choices on macOS."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
import time


def run(executable, home, *, onboard=False, tour=False):
    env = dict(PATH="/usr/bin:/bin", HOME=str(home), MARSA_CAPTURE_DIR=str(home),
               DOCKER_HOST=f"unix://{home}/docker.sock", MARSA_REVIEW="interactive",
               MARSA_REVIEW_LARGE="1", MARSA_REVIEW_PROFILE=str(home / "appearance.json"))
    if onboard:
        env.update(MARSA_REVIEW_VARIANT="ar-dark", MARSA_REVIEW_ONBOARD="1")
    if tour:
        env.update(MARSA_REVIEW_VARIANT="en-light", MARSA_REVIEW_TOUR="1")
    with subprocess.Popen([executable], env=env, stdout=subprocess.PIPE, text=True) as child:
        try:
            time.sleep(39 if tour else 3)
            if child.poll() is not None:
                raise RuntimeError(f"native startup failed with {child.returncode}")
        finally:
            if child.poll() is None:
                child.terminate()
        output = child.communicate(timeout=10)[0]
        if tour:
            assert "tour,escape" in output, output


def check_profile(path):
    saved = json.loads(path.read_bytes())
    expected = dict(version=3, design="studio", language="ar", theme="dark", compact=True,
                    collapsed=True, accent="ocean", reverse_gradient=True, soft_gradient=True)
    for key, value in expected.items():
        assert saved[key] == value, (key, saved[key], value)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--tour", action="store_true")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        folder = Path(directory)
        profile = folder / "appearance.json"
        preview = args.executable.resolve()
        run(preview, folder, onboard=True)
        assert not profile.exists()
        if args.tour:
            run(preview, folder, tour=True)
            check_profile(profile)
            before = profile.read_bytes()
            run(preview, folder)
            assert profile.read_bytes() == before
