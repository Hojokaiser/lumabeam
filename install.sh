#!/usr/bin/env bash
# Installs LumaPort for this user (no password needed). ./install.sh --remove takes it off again.
set -euo pipefail
cd "$(dirname "$0")"
bin=$HOME/.local/bin/lumaport
data=${XDG_DATA_HOME:-$HOME/.local/share}
desktop=$data/applications/lumaport.desktop
icon=$data/icons/hicolor/scalable/apps/lumaport.svg
if [ "${1:-}" = --remove ]; then
    rm -f "$bin" "$desktop" "$icon"
    echo "LumaPort is removed. Its settings stay in ~/.config/lumaport."
    exit
fi
install -Dm755 dist/lumaport "$bin"
install -Dm644 ui/icons/lumaport.svg "$icon"
mkdir -p "$(dirname "$desktop")"
sed "s|^Exec=.*|Exec=\"$bin\"|" packaging/lumaport.desktop > "$desktop"
echo "LumaPort is installed: open it from your apps."
