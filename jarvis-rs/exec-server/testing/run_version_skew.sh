#!/usr/bin/env bash

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
minimum_supported_release="$(
  sed -n 's/^pub const MINIMUM_SUPPORTED_JARVIS_VERSION: &str = "\([^"]*\)";$/\1/p' \
    "${repo_root}/jarvis-rs/exec-server-protocol/src/lib.rs"
)"
: "${minimum_supported_release:?minimum supported Jarvis release is missing}"
release_directory="$(mktemp -d "${TMPDIR:-/tmp}/jarvis-exec-server-skew.XXXXXX")"
trap 'rm -rf "${release_directory:?}"' EXIT

if [[ $# -eq 0 ]]; then
  releases=(latest "${minimum_supported_release}")
else
  releases=("$@")
fi

case "$(uname -s):$(uname -m)" in
  Darwin:arm64) target="aarch64-apple-darwin" ;;
  Darwin:x86_64) target="x86_64-apple-darwin" ;;
  Linux:aarch64 | Linux:arm64) target="aarch64-unknown-linux-musl" ;;
  Linux:x86_64) target="x86_64-unknown-linux-musl" ;;
  *)
    echo "Unsupported platform: $(uname -s) $(uname -m)" >&2
    exit 1
    ;;
esac

asset="jarvis-${target}.tar.gz"
cd "${repo_root}/jarvis-rs"
cargo build -p jarvis-cli --bin jarvis
export JARVIS_TEST_CURRENT_JARVIS="${CARGO_TARGET_DIR:-${repo_root}/jarvis-rs/target}/debug/jarvis"

echo "Testing current Jarvis compatibility through authenticated Noise"
export JARVIS_TEST_RELEASED_JARVIS="${JARVIS_TEST_CURRENT_JARVIS}"
just test -p jarvis-exec-server --test relay version_skew --test-threads 1

tested_release_version=""
for release in "${releases[@]}"; do
  release="${release#rust-v}"
  if [[ "${release}" == "${tested_release_version}" ]]; then
    echo "Skipping Jarvis ${release}; this release was already tested"
    continue
  fi

  if [[ "${release}" == "latest" ]]; then
    release_url="https://github.com/kolygri/jarvis/releases/latest/download/${asset}"
  else
    release_url="https://github.com/kolygri/jarvis/releases/download/rust-v${release}/${asset}"
  fi

  binary_directory="${release_directory}/${release}"
  mkdir -p "${binary_directory}"
  echo "Downloading released Jarvis from ${release_url}"
  curl -fsSL "${release_url}" -o "${binary_directory}/${asset}"
  tar -xzf "${binary_directory}/${asset}" -C "${binary_directory}"

  export JARVIS_TEST_RELEASED_JARVIS="${binary_directory}/jarvis-${target}"
  release_output="$("${JARVIS_TEST_RELEASED_JARVIS}" --version)"
  echo "${release_output}"
  tested_release_version="${release_output##* }"

  just test -p jarvis-exec-server --test relay version_skew --test-threads 1
done
