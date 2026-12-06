#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

target=$(rustc -vV | sed -n 's/^host: //p')
suffix=""
case "$target" in *windows*) suffix=".exe" ;; esac

# `bash scripts/sidecar.sh` is the debug sidecar; `release` is the one a bundle packs.
profile=debug
if [ "${1:-}" = "release" ]; then
  profile=release
  cargo build --release --locked -p tisty-cli --bin tisty
else
  cargo build -p tisty-cli --bin tisty
fi
mkdir -p app/src-tauri/binaries
cp "${CARGO_TARGET_DIR:-target}/$profile/tisty$suffix" "app/src-tauri/binaries/tisty-$target$suffix"
echo "app/src-tauri/binaries/tisty-$target$suffix"
