#!/bin/sh
# Used by build.sh as Cargo's RUSTC_WRAPPER. Leaves out the text library's dictionaries for
# splitting Thai, Khmer, Lao, Burmese, Chinese and Japanese into words (3 MB). LumaPort's own text
# is English, and names in those languages still show. Slint offers no setting for this.
case " $* " in
*" --crate-name parley_engine "*)
    n=$#
    while [ "$n" -gt 0 ]; do
        arg=$1; shift; n=$((n - 1))
        if [ "$arg" = --cfg ] && [ "${1:-}" = 'feature="complex-scripts"' ]; then
            shift; n=$((n - 1))
        else
            set -- "$@" "$arg"
        fi
    done ;;
esac
# The program shouldn't name this PC's folders.
here=$(dirname "$(dirname "$0")")
exec "$@" --remap-path-prefix="$(dirname "$here")=/build"
