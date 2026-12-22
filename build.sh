#!/usr/bin/env bash
# Tests and builds LumaBeam into dist/lumabeam.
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
steps='cargo test --profile release-test --locked & t=$!; cargo build --release --locked && wait $t'
if command -v cargo > /dev/null; then
    bash -c "$steps"
    out=${CARGO_TARGET_DIR:-target}/release/lumabeam
else
    cache=$HOME/.cache/lumacast-build
    target=$HOME/.cache/lumabeam-build
    mkdir -p "$target"
    flatpak run --user --filesystem="$here" --filesystem="$cache" --filesystem="$target" \
        --env=FLATPAK_ENABLE_SDK_EXT=rust-stable --command=bash org.freedesktop.Sdk//25.08 -c "
        . '$cache/tools/env.sh'; export CARGO_TARGET_DIR='$target' CARGO_NET_OFFLINE=true
        cd '$here' && $steps"
    out=$target/release/lumabeam
fi
mkdir -p dist
cp "$out" dist/lumabeam
echo "Built dist/lumabeam, version $(cat VERSION)"
