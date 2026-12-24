#!/bin/sh
# LumaPort, stored compressed to save space. This start part unpacks the program into memory
# and runs it; the program then removes the unpacked copy itself, so nothing stays behind.
for base in "${XDG_RUNTIME_DIR:-/tmp}" "${TMPDIR:-/tmp}"; do
    dir=$(mktemp -d "$base/lumaport.XXXXXX") || continue
    if tail -n +13 "$0" | xz -dc > "$dir/lumaport" && chmod 700 "$dir/lumaport" && [ -x "$dir/lumaport" ]; then
        LUMAPORT_UNPACKED=1 exec "$dir/lumaport" "$@"
    fi
    rm -r "$dir"
done
echo "LumaPort could not be unpacked. Is xz installed, and is there free space?" >&2
exit 1
