"""Prepare the exact storage tools. Alpine verifies each package in the guest."""

import hashlib
import pathlib
import subprocess

ISO_SHA256 = "cf1d3e11b10a910f56c09f5c72209f895ad568cc1bf05518958c3d1675bd4ebd"
REPOSITORY = "https://dl-cdn.alpinelinux.org/alpine/v3.25/main/aarch64"

ISO_PACKAGES = (
    "e2fsprogs-1.47.4-r0",
    "e2fsprogs-extra-1.47.4-r0",
    "e2fsprogs-libs-1.47.4-r0",
    "libblkid-2.42.4-r3",
    "libcom_err-1.47.4-r0",
    "libeconf-0.8.8-r0",
    "libuuid-2.42.4-r3",
    "musl-1.2.6-r7",
)
REPOSITORY_PACKAGES = {
    "fstrim-2.42.4-r3": "679afa49485125bd1d2a5c841ca4e67ba7275f601297b4b795e381c072276489",
    "libmount-2.42.4-r3": "1bf855470db4d8d7c2e0ecc64481fee827b84b4f690a9d249a7b87ef4b96a2cf",
}


def digest(path: pathlib.Path) -> str:
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def prepare_packages(iso: pathlib.Path, destination: pathlib.Path) -> None:
    if digest(iso) != ISO_SHA256:
        raise ValueError("Alpine ISO SHA-256 mismatch")
    destination.mkdir(mode=0o700)
    for name in ISO_PACKAGES:
        filename = f"{name}.apk"
        with (destination / filename).open("xb") as output:
            subprocess.run(
                ["bsdtar", "-xOf", str(iso), f"apks/aarch64/{filename}"],
                stdout=output,
                check=True,
            )
    for name, checksum in REPOSITORY_PACKAGES.items():
        filename = f"{name}.apk"
        path = destination / filename
        subprocess.run(
            [
                "curl", "--proto", "=https", "--proto-redir", "=https", "--fail",
                "--location", "--silent", "--show-error", "--max-time", "30",
                "--max-filesize", "2097152", "--output", str(path),
                f"{REPOSITORY}/{filename}",
            ],
            check=True,
        )
        if digest(path) != checksum:
            raise ValueError(f"SHA-256 mismatch for {filename}")
