#!/usr/bin/env bash
# Tests and builds LumaPort into dist/lumaport.
#
#   ./build.sh            test and build
#   ./build.sh --stamp    the same, with the current time as the new version
#
# Uses this PC's Rust if there is one, otherwise LumaCast's build setup (Rust from the
# Freedesktop SDK Flatpak, and the packages it already downloaded).
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD
[ "${1:-}" = --stamp ] && date +%Y.%m.%d.%H.%M > VERSION
# The tests and the program are built at the same time; both must succeed.
steps='export RUSTC_WRAPPER=$PWD/tools/rustc-small.sh; cargo test --profile release-test --locked & t=$!; cargo build --release --locked && wait $t'
if command -v cargo > /dev/null; then
    bash -c "$steps"
    out=${CARGO_TARGET_DIR:-target}/release/lumaport
else
    cache=$(dirname "$PWD")/LumaCast/LumaCast-Build
    target=$PWD/LumaPort-Build
    mkdir -p "$target"
    flatpak run --user --filesystem="$here" --filesystem="$cache" --filesystem="$target" \
        --env=FLATPAK_ENABLE_SDK_EXT=rust-stable --command=bash org.freedesktop.Sdk//25.08 -c "
        . '$cache/tools/env.sh'; export CARGO_TARGET_DIR='$target' CARGO_NET_OFFLINE=true
        cd '$here' && $steps"
    out=$target/release/lumaport
fi
mkdir -p dist
# Stored compressed; tools/launcher.sh in front unpacks it when it starts.
{ cat tools/launcher.sh; xz --x86 --lzma2=preset=9e,dict=16MiB,lc=0,lp=0,pb=0 -c "$out"; } > dist/lumaport
chmod 755 dist/lumaport
echo "Built dist/lumaport, version $(cat VERSION): $(stat -c %s "$out") bytes, stored in $(stat -c %s dist/lumaport)"
