#!/usr/bin/env bash
# Install pinned, checksum-verified tools for the Tier 1 runner.
set -euo pipefail

deny_version="0.22.3"
protoc_version="37.1"
case "$(uname -s):$(uname -m)" in
  Darwin:arm64)
    deny_target="aarch64-apple-darwin"
    deny_sha="be9bf38764d7b87998a27cd1897e507161bd6ac18fca12609cb292b6853ba4c9"
    protoc_target="osx-aarch_64"
    protoc_sha="54960dc0dd71d714d653ec2050bd3f3b0e8393f4c3f174dffc89445e5cee601f"
    ;;
  Linux:aarch64)
    deny_target="aarch64-unknown-linux-musl"
    deny_sha="7058ed596d0c395c793f8b9da2a5f9c1701bcf80988bead0e3774b30fc15b68d"
    protoc_target="linux-aarch_64"
    protoc_sha="9a7af4dd2e1fbfd72d84cf8c98733198d0aae28966871e57dca5e90236cc7462"
    ;;
  Linux:x86_64)
    deny_target="x86_64-unknown-linux-musl"
    deny_sha="f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c"
    protoc_target="linux-x86_64"
    protoc_sha="46f17ec11a31c78aee697c1e588924b8a3c85d72ffbd10690f6b617a331e4bd8"
    ;;
  *)
    echo "Tier 1 does not have tool pins for this platform." >&2
    exit 1
    ;;
esac

tools_dir="$(mktemp -d "${RUNNER_TEMP:?}/marsa-tools.XXXXXXXX")"
cd "$tools_dir"

download() {
  local url="$1" archive="$2" sha256="$3"
  curl --fail --silent --show-error --location --retry 3 \
    --proto '=https' --proto-redir '=https' --output "$archive" "$url"
  printf '%s  %s\n' "$sha256" "$archive" | shasum -a 256 -c -
}

deny_release="cargo-deny-$deny_version-$deny_target"
download "https://github.com/EmbarkStudios/cargo-deny/releases/download/$deny_version/$deny_release.tar.gz" \
  "$deny_release.tar.gz" "$deny_sha"
tar -xzf "$deny_release.tar.gz"
"$tools_dir/$deny_release/cargo-deny" --version
printf '%s\n' "$tools_dir/$deny_release" >> "${GITHUB_PATH:?}"

protoc_archive="protoc-$protoc_version-$protoc_target.zip"
download "https://github.com/protocolbuffers/protobuf/releases/download/v$protoc_version/$protoc_archive" \
  "$protoc_archive" "$protoc_sha"
unzip -q "$protoc_archive" -d protoc
"$tools_dir/protoc/bin/protoc" --version
printf '%s\n' "$tools_dir/protoc/bin" >> "$GITHUB_PATH"
