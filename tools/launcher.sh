#!/bin/sh
# LumaBeam, stored compressed to save space. This start part unpacks the program into memory
# and runs it; the program then removes the unpacked copy itself, so nothing stays behind.
for base in "${XDG_RUNTIME_DIR:-/tmp}" "${TMPDIR:-/tmp}"; do
    dir=$(mktemp -d "$base/lumabeam.XXXXXX") || continue
    if tail -n +13 "$0" | xz -dc > "$dir/lumabeam" && chmod 700 "$dir/lumabeam" && [ -x "$dir/lumabeam" ]; then
        LUMABEAM_UNPACKED=1 exec "$dir/lumabeam" "$@"
    fi
    rm -r "$dir"
done
echo "LumaBeam could not be unpacked. Is xz installed, and is there free space?" >&2
exit 1
