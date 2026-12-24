#!/usr/bin/env bash
# Builds LumaPort for Windows (64-bit) from Linux: in dist/, the three files
#   lumaport-<version>-windows-setup.exe      normal install for one user: Start menu, uninstaller
#   lumaport-<version>-windows-portable.exe   the program itself
#   lumaport-<version>-windows-store.msix     for the Microsoft Store, which signs it
#
# Uses LumaCast's build setup: Rust with the target x86_64-pc-windows-gnu, and MinGW-w64.
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD cache=$HOME/.cache/lumacast-build target=$HOME/.cache/lumabeam-build
mkdir -p dist "$target"
sdk() {
flatpak run --user --filesystem="$here" --filesystem="$cache" --filesystem="$target" \
    --env=FLATPAK_ENABLE_SDK_EXT=rust-stable --command=bash org.freedesktop.Sdk//25.08 -c "
    . '$cache/tools/env.sh'; export CARGO_TARGET_DIR='$target' CARGO_NET_OFFLINE=true RUSTC_WRAPPER='$here/tools/rustc-small.sh'
    cd '$here' && $1"
}
sdk "cargo ${LUMAPORT_CARGO:-build} --release --target x86_64-pc-windows-gnu ${LUMAPORT_LOCKED---locked}"
[ -z "${LUMAPORT_CARGO:-}" ] || exit 0
out=dist/lumaport-$(cat VERSION)-windows-portable.exe
cp "$target/x86_64-pc-windows-gnu/release/lumaport.exe" "$out"
sdk "LUMAPORT_EXE='$here/$out' cargo build --release --locked --target x86_64-pc-windows-gnu --manifest-path packaging/windows/setup/Cargo.toml"
cp "$target/x86_64-pc-windows-gnu/release/lumaport-setup.exe" "dist/lumaport-$(cat VERSION)-windows-setup.exe"
ls -l dist/lumaport-"$(cat VERSION)"-windows-*

# ---- the Microsoft Store package. For the Store itself: MSIX="--identity ... --publisher ... --publisher-name ..."
# with the values from Partner Center > Product identity. Without them it is a test package.
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
mkdir "$work/msix" "$work/msix/Assets"
cp "$out" "$work/msix/lumaport.exe"
cp LICENSE "$work/msix/LICENSE.txt"
cp packaging/windows/THIRD-PARTY.txt ui/fonts/LICENSE-Inter.txt "$work/msix/"
for i in StoreLogo:100 Square150x150Logo:300 Square44x44Logo:176; do
    flatpak run --user --filesystem="$here" --command=rsvg-convert org.freedesktop.Sdk//25.08 -w "${i#*:}" -h "${i#*:}" \
        "$here/ui/icons/lumaport.svg" 2>/dev/null > "$work/msix/Assets/${i%:*}.png"
done
eval "extra=(${MSIX:-})"
tools/make-msix.py "$work/msix" packaging/windows/AppxManifest.xml "$(cat VERSION)" \
    "dist/lumaport-$(cat VERSION)-windows-store$([ -n "${MSIX:-}" ] || echo -test).msix" "${extra[@]}"
