#!/bin/sh
# Generate, bake, list, check and picture the named models: the whole path after editing build.py.
set -eu
here=$(dirname "$0")
"$here/build.sh" "$@"
"$here/rebuild.sh" "$@"
python3 "$here/manifest.py"
for id in "$@"; do
    if [ ! -f "$here/../$id/scripts/build_game.py" ]; then python3 "$here/readme.py" "$id"; fi
done
python3 "$here/check.py" "$@" || true
new=$(mktemp -d)
for kind in clips teams; do
    "$here/pictures.sh" $kind "$new" "$@" 2>&1 | grep -A5 "panicked\|ERROR" || true
done
for id in "$@"; do
    name=$id
    # The reference models have pictures of their own.
    if [ -f "$here/../$id/scripts/build_game.py" ]; then name=$id-game; fi
    for kind in clips bevy; do
        python3 "$here/shrink.py" "$new/$id-$kind.png"
        mv "$new/$id-$kind.png" "$here/../$id/art/$name-$kind.png"
    done
done
rmdir "$new"
