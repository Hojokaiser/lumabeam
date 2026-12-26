#!/usr/bin/env bash
# Builds LumaPort for Windows (64-bit) from Linux: in dist/, the files
#   lumaport-<version>-windows-setup.exe      normal install for one user: Start menu, uninstaller
#   LumaPortPortable_<version>_English.paf.exe  for PortableApps.com; needs LumaPort-PAF, see tools/make-paf.py
#   lumaport-<version>-windows-store.msix     for the Microsoft Store, which signs it
#
# Uses LumaCast's build setup: Rust with the target x86_64-pc-windows-gnu, and MinGW-w64.
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD cache=$(dirname "$PWD")/LumaCast/LumaCast-Build target=$PWD/LumaPort-Build/windows
mkdir -p dist "$target"
sdk() {
flatpak run --user --filesystem="$here" --filesystem="$cache" --filesystem="$target" \
    --env=FLATPAK_ENABLE_SDK_EXT=rust-stable --command=bash org.freedesktop.Sdk//25.08 -c "
    . '$cache/tools/env.sh'; export CARGO_TARGET_DIR='$target' CARGO_NET_OFFLINE=true RUSTC_WRAPPER='$here/tools/rustc-small.sh'
    cd '$here' && $1"
}
sdk "cargo ${LUMAPORT_CARGO:-build} --release --target x86_64-pc-windows-gnu ${LUMAPORT_LOCKED---locked}"
[ -z "${LUMAPORT_CARGO:-}" ] || exit 0
out=$target/x86_64-pc-windows-gnu/release/lumaport.exe
sdk "LUMAPORT_EXE='$out' cargo build --release --locked --target x86_64-pc-windows-gnu --manifest-path packaging/windows/setup/Cargo.toml"
cp "$target/x86_64-pc-windows-gnu/release/lumaport-setup.exe" "dist/lumaport-$(cat VERSION)-windows-setup.exe"

# ---- the PortableApps.com folder
sdk "cargo build --release --locked --target x86_64-pc-windows-gnu --manifest-path packaging/windows/portable/Cargo.toml"
app=dist/LumaPortPortable src=packaging/windows/portable
rm -rf "$app"
mkdir -p "$app/App/AppInfo" "$app/App/LumaPort" "$app/Data" "$app/Other/Source"
cp "$target/x86_64-pc-windows-gnu/release/LumaPortPortable.exe" $src/help.html "$app/"
cp "$out" "$app/App/LumaPort/lumaport.exe"
# Their version has four numbers: hour and minute become one.
package=$(IFS=. read -r y m d h n < VERSION; echo "$y.$((10#$m)).$((10#$d)).$((10#$h$n))")
sed "s/@PACKAGE@/$package/; s/@VERSION@/$(cat VERSION)/" $src/appinfo.ini > "$app/App/AppInfo/appinfo.ini"
cp $src/installer.ini "$app/App/AppInfo/"
cp packaging/windows/lumaport.ico "$app/App/AppInfo/appicon.ico"
for i in 16 32 75 128 256; do
    flatpak run --user --filesystem="$here" --command=rsvg-convert org.freedesktop.Sdk//25.08 -w $i -h $i \
        "$here/ui/icons/lumaport.svg" 2>/dev/null > "$app/App/AppInfo/appicon_$i.png"
done
sed -i 's/$/\r/' "$app"/App/AppInfo/*.ini
cp LICENSE "$app/Other/Source/LICENSE.txt"
cp packaging/windows/THIRD-PARTY.txt ui/fonts/LICENSE-Inter.txt "$app/Other/Source/"
tools/make-paf.py "$app" "$(cat VERSION)" LumaPort-PAF dist
ls -l dist/*"$(cat VERSION)"*windows* dist/LumaPortPortable_"$(cat VERSION)"*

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
