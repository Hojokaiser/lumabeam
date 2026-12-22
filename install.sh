#!/usr/bin/env bash
# Installs LumaBeam for this user (no password needed). ./install.sh --remove takes it off again.
set -euo pipefail
cd "$(dirname "$0")"
bin=$HOME/.local/bin/lumabeam
data=${XDG_DATA_HOME:-$HOME/.local/share}
desktop=$data/applications/lumabeam.desktop
icon=$data/icons/hicolor/scalable/apps/lumabeam.svg
if [ "${1:-}" = --remove ]; then
    rm -f "$bin" "$desktop" "$icon"
    echo "LumaBeam is removed. Its settings stay in ~/.config/lumabeam."
    exit
fi
install -Dm755 dist/lumabeam "$bin"
install -Dm644 ui/icons/lumabeam.svg "$icon"
mkdir -p "$(dirname "$desktop")"
sed "s|^Exec=.*|Exec=\"$bin\"|" packaging/lumabeam.desktop > "$desktop"
echo "LumaBeam is installed: open it from your apps."
