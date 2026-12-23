"""Create a portable, offline comparison of the native qualification captures."""
import argparse
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import zlib


def check_png(path):
    with path.open("rb") as stream:
        assert stream.read(8) == b"\x89PNG\r\n\x1a\n", path
        dimensions = None
        while True:
            length, tag = struct.unpack(">I4s", stream.read(8))
            data = stream.read(length)
            assert len(data) == length and zlib.crc32(tag + data) == int.from_bytes(stream.read(4), "big"), path
            if tag == b"IHDR":
                dimensions = struct.unpack(">II", data[:8])
            if tag == b"IEND":
                assert not stream.read() and dimensions and min(dimensions) > 0, path
                return dimensions


def main(folder):
    out = folder / "review"
    out.mkdir(exist_ok=True)
    index = {}
    for label in ("original", "v1", "v2", "pass1", "pass2", "pass3", "v3", "windows"):
        source = folder / (label if label == "windows" else label + "-images")
        if not source.is_dir() and label.startswith("pass"):
            continue
        images = {}
        for path in sorted(source.glob("*.png")):
            match = re.fullmatch(r"([A-Za-z0-9_-]+)-((?:ar|en)-(?:light|dark))", path.stem)
            if not match:
                raise ValueError(path)
            case, variant = match.groups()
            dest = out / label / path.name
            dest.parent.mkdir(exist_ok=True)
            shutil.copyfile(path, dest)
            images.setdefault(case, {})[variant] = [str(dest.relative_to(out)), *check_png(dest)]
        assert images and all(len(group) == 4 for group in images.values()), source
        index[label] = images
        print(label, 4 * len(images))
    assert len(index["windows"]) == 4
    for name in ["tour.mp4", "restored.png", "onboarding-native.png"]:
        shutil.copyfile(folder / name, out / name)
        if name.endswith(".png"):
            check_png(out / name)
    subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-i", out / "tour.mp4", "-f", "null", "-"], check=True)
    page = Path(__file__).with_name("review-package.html").read_text().replace("/*DATA*/{}", json.dumps(index))
    script = page.split("<script>")[1].split("</script>")[0]
    subprocess.run(["node", "--check"], input=script, text=True, check=True)
    (out / "index.html").write_text(page)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    main(parser.parse_args().folder)
