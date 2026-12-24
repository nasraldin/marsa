"""Build a portable viewer from the private M6-17 fixture galleries."""
import argparse
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess

# Keep the original package and its PNG decoder in place for historical reviews.
check_png = runpy.run_path(str(Path(__file__).with_name("review-package.py")))["check_png"]
VARIANTS = {"en-light", "en-dark", "ar-light", "ar-dark"}
LAYOUTS = ("lagoon", "studio", "tide", "harbor")
SIZES = ("960x600", "1024x768", "1280x800", "1440x900", "1728x1117", "1920x1080", "2560x1440")
CORE = {style + suffix for style in LAYOUTS
        for suffix in ("", "-min", "-cards", "-cards-min", "-overview", "-overview-min", "-notifications")}
CORE.update(("harbor-overview-settings", "harbor-wide", "onboarding", "style-selector", "confirm"))


def fit_checks(folder, dest, images):
    for size in SIZES:
        dimensions = tuple(2 * int(n) for n in size.split("x"))
        for layout in LAYOUTS:
            for view in ("table", "cards", "overview"):
                case = f"{layout}-{view}-fitcheck"
                key = f"{case}-{size}"
                images[key] = {}
                for variant in sorted(VARIANTS):
                    path = folder / size / f"{case}-{variant}.png"
                    if not path.is_file() or path.is_symlink():
                        raise ValueError(path)
                    copy = dest / f"{key}-{variant}.png"
                    shutil.copyfile(path, copy)
                    if check_png(copy) != dimensions:
                        raise ValueError(f"{key} {variant} dimensions")
                    images[key][variant] = [str(copy.relative_to(dest.parent)), *dimensions]


def gallery(folder, out, stage):
    images = {}
    source = folder / ("final" if stage == "after" and (folder / "final").is_dir() else stage)
    dest = out / stage
    dest.mkdir(exist_ok=True)
    for path in sorted(source.glob("*.png")):
        match = re.fullmatch(r"([A-Za-z0-9_-]+)-((?:ar|en)-(?:light|dark))", path.stem)
        if not match or path.is_symlink():
            raise ValueError(path)
        case, variant = match.groups()
        copy = dest / path.name
        shutil.copyfile(path, copy)
        width, height = check_png(copy)
        images.setdefault(case, {})[variant] = [str(copy.relative_to(out)), width, height]
    missing = {key for key in images if set(images[key]) != VARIANTS}
    if stage != "round2":
        missing |= CORE - images.keys()
    if not images or missing:
        raise ValueError(f"{stage} incomplete gallery {sorted(missing)}")
    if stage != "round2" and any((folder / f"fit-{side}").exists() for side in ("before", "after")):
        fit_checks(folder / f"fit-{stage}", dest, images)
    print(stage, len(images) * len(VARIANTS), "captures from", source)
    return images


def package(folder):
    out = folder / "review"
    out.mkdir(exist_ok=True)
    index = {stage: gallery(folder, out, stage) for stage in ("before", "round2", "after")
             if stage != "round2" or (folder / stage).is_dir()}
    for key in CORE:
        for variant in VARIANTS:
            if index["before"][key][variant][1:] != index["after"][key][variant][1:]:
                raise ValueError(f"{key} {variant} has unmatched dimensions")
    recordings = []
    for name in ("tour", "retour", "controls"):
        path = folder / (name + ".mp4")
        if path.is_file():
            copy = out / path.name
            shutil.copyfile(path, copy)
            subprocess.run(["ffmpeg", "-v", "error", "-xerror", "-i", copy,
                            "-map", "0:v:0", "-f", "null", "-"], check=True)
            recordings.append(name)
    restored = folder / "restored.png"
    if restored.is_file():
        check_png(restored)
        shutil.copyfile(restored, out / restored.name)
    brand = Path(__file__).resolve().parents[2] / "assets/brand"
    shutil.copyfile(brand / "colors.css", out / "colors.css")
    shutil.copyfile(brand / "manta.svg", out / "manta.svg")
    page = Path(__file__).with_suffix(".html").read_text()
    page = page.replace("/*GALLERY*/{}", json.dumps(index)).replace("/*VIDEOS*/[]", json.dumps(recordings))
    page = page.replace("/*RESTORED*/false", json.dumps(restored.is_file()))
    page = page.replace("/*SIZES*/[]", json.dumps(SIZES if (folder / "fit-before").is_dir() else []))
    subprocess.run(["node", "--check"], input=page.split("<script>")[1].split("</script>")[0],
                   text=True, check=True)
    (out / "index.html").write_text(page)
    print(len(recordings), "recordings", out / "index.html")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    package(parser.parse_args().folder)
