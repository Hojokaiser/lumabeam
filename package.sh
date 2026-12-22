#!/usr/bin/env bash
# Packs dist/lumabeam and what install.sh needs into dist/lumabeam-<version>-linux-x86_64.tar.xz.
# Usage: ./package.sh   (after ./build.sh)
set -euo pipefail
cd "$(dirname "$0")"
name=lumabeam-$(cat VERSION)-linux-x86_64
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
for f in dist/lumabeam install.sh packaging/lumabeam.desktop ui/icons/lumabeam.svg README.md LICENSE; do
    install -D -m "$(stat -c %a "$f")" "$f" "$work/$name/$f"
done
install -Dm644 ui/fonts/LICENSE-Inter.txt "$work/$name/ui/fonts/LICENSE-Inter.txt"
install -Dm644 packaging/THIRD-PARTY.txt "$work/$name/THIRD-PARTY.txt"
tar -C "$work" --owner=0 --group=0 --sort=name -cf - "$name" | xz -9e > "dist/$name.tar.xz"
(cd dist && sha256sum "$name.tar.xz")
