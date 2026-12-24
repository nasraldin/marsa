#!/bin/bash
# Isolated fixtures by default. Only live uses the real external desktop client. Keep Cargo's home for the build only.
set -eu
cd "$(dirname "$0")/../.."
mode=${1:-interactive}
variant=${2:-en-light}
design=${3:-}
case "$design" in ""|lagoon|studio|tide|harbor) ;; *) echo 'Expected lagoon, studio, tide or harbor' >&2; exit 2;; esac
case "$mode" in interactive|gallery|bench|onboarding|live) ;; *) echo 'Expected interactive, onboarding, gallery, bench or live' >&2; exit 2;; esac
case "$variant" in en-light|en-dark|ar-light|ar-dark) ;; *) echo 'Expected en-light, en-dark, ar-light or ar-dark' >&2; exit 2;; esac
out="$PWD/target/qualification"
mkdir -p "$out"
home=$(mktemp -d /tmp/marsa-review.XXXXXX)
export MACOSX_DEPLOYMENT_TARGET=27.0
if [ "$mode" = live ]; then
  # Keep the user’s preferences and registry config separate from this review.
  # Discovery uses the existing owner-validated local provider sockets.
  case "${DOCKER_HOST:-}" in ""|unix:///*) ;; *) echo 'Live review expects a local Unix socket' >&2; exit 2;; esac
  mkdir -p "$home/.marsa"
  cargo build --release --locked -p marsa-gui --features qualification,design-preview --bin marsa-gui
  echo "Live external Docker environment. Actions affect real resources."
  exec env -i PATH="/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin" HOME="$home" DOCKER_HOST="${DOCKER_HOST:-}" \
    MARSA_REVIEW_LARGE=1 MARSA_REVIEW_DESIGN="$design" MARSA_REVIEW_PROFILE="$out/appearance-v3.json" \
    MARSA_REVIEW=live MARSA_REVIEW_VARIANT="$variant" "${CARGO_TARGET_DIR:-$PWD/target}/release/marsa-gui"
fi
cargo test --release --locked -p marsa-gui --features qualification,design-preview \
  --test native_desktop --no-run --message-format=json >"$home/build.jsonl"
fixture=$(python3 -c 'import json,sys
rows=map(json.loads,sys.stdin)
paths=[r["executable"] for r in rows if r.get("target",{}).get("name")=="native_desktop" and r.get("executable")]
assert len(paths)==1
print(paths[0])' <"$home/build.jsonl")
folder=$(mktemp -d "$out/review.XXXXXX")
echo "Review output in $folder"
extras=()
if [ "$mode" = onboarding ]; then
  mode=interactive
  extras+=(MARSA_REVIEW_ONBOARD=1)
fi
exec env -i PATH=/usr/bin:/bin HOME="$home" DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_REVIEW_LARGE=1 MARSA_REVIEW_DESIGN="$design" MARSA_REVIEW_PROFILE="$out/appearance-v3.json" MARSA_REVIEW_LEGACY="$out/appearance-v2.json" ${extras[@]+"${extras[@]}"} MARSA_CAPTURE_DIR="$folder" MARSA_REVIEW="$mode" MARSA_REVIEW_VARIANT="$variant" "$fixture"
