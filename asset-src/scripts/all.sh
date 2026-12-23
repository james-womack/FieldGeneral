#!/bin/sh
# Generate, bake, list, check and picture the named models: the whole path after editing build.py.
set -eu
here=$(dirname "$0")
"$here/build.sh" "$@"
"$here/rebuild.sh" "$@"
python3 "$here/manifest.py"
python3 "$here/readme.py" "$@"
python3 "$here/check.py" "$@" || true
"$here/pictures.sh" clips "$here/../{id}/art" "$@" 2>&1 | grep -A5 "panicked\|ERROR" || true
"$here/pictures.sh" teams "$here/../{id}/art" "$@" 2>&1 | grep -A5 "panicked\|ERROR" || true
for id in "$@"; do python3 "$here/shrink.py" "$here/../$id/art/$id-clips.png" "$here/../$id/art/$id-bevy.png"; done
