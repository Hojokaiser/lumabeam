#!/usr/bin/env bash
# Builds LumaBeam for Windows (64-bit) from Linux: dist/lumabeam-<version>-windows.exe
#
# Uses LumaCast's build setup: Rust with the target x86_64-pc-windows-gnu, and MinGW-w64.
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD cache=$HOME/.cache/lumacast-build target=$HOME/.cache/lumabeam-build
mkdir -p dist "$target"
flatpak run --user --filesystem="$here" --filesystem="$cache" --filesystem="$target" \
    --env=FLATPAK_ENABLE_SDK_EXT=rust-stable --command=bash org.freedesktop.Sdk//25.08 -c "
    . '$cache/tools/env.sh'; export CARGO_TARGET_DIR='$target' CARGO_NET_OFFLINE=true RUSTC_WRAPPER='$here/tools/rustc-small.sh'
    cd '$here' && cargo ${LUMABEAM_CARGO:-build} --release --target x86_64-pc-windows-gnu ${LUMABEAM_LOCKED---locked}"
[ -z "${LUMABEAM_CARGO:-}" ] || exit 0
out=dist/lumabeam-$(cat VERSION)-windows.exe
cp "$target/x86_64-pc-windows-gnu/release/lumabeam.exe" "$out"
ls -l "$out"
