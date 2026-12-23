#!/usr/bin/env bash
# Makes the release files from dist/lumabeam (run ./build.sh first):
#   dist/lumabeam-<version>.flatpak              any Linux with Flatpak
#   dist/lumabeam-<version>-linux-x86_64.AppImage  one file, nothing to install
# UxPlay is in neither: LumaBeam asks the user, and then the user's own system installs it.
#   APPIMAGETOOL and APPIMAGE_RUNTIME: paths of the two AppImage tools.
set -euo pipefail
cd "$(dirname "$0")"
id=io.github.hojokaiser.LumaBeam
version=$(cat VERSION)
tools=$HOME/.cache/lumacast-build/appimage-tools
appimagetool=${APPIMAGETOOL:-$tools/appimagetool}
runtime=${APPIMAGE_RUNTIME:-$tools/runtime-x86_64}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
chmod 755 "$work"

licenses() {
    install -Dm644 LICENSE "$1/LICENSE"
    install -Dm644 packaging/THIRD-PARTY.txt "$1/THIRD-PARTY.txt"
    install -Dm644 ui/fonts/LICENSE-Inter.txt "$1/LICENSE-Inter.txt"
}

# ---- Flatpak
app=$work/flatpak
flatpak build-init "$app" $id org.freedesktop.Sdk org.freedesktop.Platform 25.08
install -Dm755 dist/lumabeam "$app/files/bin/lumabeam"
install -Dm644 ui/icons/lumabeam.svg "$app/files/share/icons/hicolor/scalable/apps/$id.svg"
mkdir -p "$app/files/share/applications" "$app/files/share/metainfo"
sed "s/^Icon=.*/Icon=$id/; s/^StartupWMClass=.*/StartupWMClass=$id/" packaging/lumabeam.desktop > "$app/files/share/applications/$id.desktop"
sed "s/@VERSION@/$version/; s/@DATE@/$(echo "$version" | cut -d. -f1-3 | tr . -)/" packaging/flatpak/$id.metainfo.xml > "$app/files/share/metainfo/$id.metainfo.xml"
licenses "$app/files/share/licenses/$id"
# org.freedesktop.Flatpak: UxPlay is a program of the PC, outside the sandbox. LumaBeam starts it
# there, and installs it there if the user agrees.
flatpak build-finish "$app" --command=lumabeam --share=network --share=ipc \
    --socket=wayland --socket=fallback-x11 --device=dri --talk-name=org.freedesktop.Flatpak
flatpak build-export "$work/repo" "$app" stable
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "dist/lumabeam-$version.flatpak" $id stable

# ---- AppImage
app=$work/AppDir
install -Dm755 "${PROGRAM:-$HOME/.cache/lumabeam-build/release/lumabeam}" "$app/AppRun"
install -m644 ui/icons/lumabeam.svg packaging/lumabeam.desktop "$app/"
licenses "$app/usr/share/licenses/lumabeam"
ARCH=x86_64 "$appimagetool" --appimage-extract-and-run --no-appstream --comp zstd \
    --mksquashfs-opt -Xcompression-level --mksquashfs-opt 22 --mksquashfs-opt -b --mksquashfs-opt 1M \
    --runtime-file "$runtime" "$app" "dist/lumabeam-$version-linux-x86_64.AppImage" > "$work/log" 2>&1 \
    || { tail -20 "$work/log"; exit 1; }
cd dist && ls -l lumabeam-"$version"* && sha256sum lumabeam-"$version"*
