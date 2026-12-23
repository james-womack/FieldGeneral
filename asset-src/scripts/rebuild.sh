#!/bin/sh
# Rebuild the game version of each named model from its saved blend, then copy it to the game.
set -eu
cd "$(dirname "$0")/.."
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH" PYTHONDONTWRITEBYTECODE=1
for id in "$@"; do
    script=kit/bake.py
    name=$id
    if [ -f "$id/scripts/build_game.py" ]; then name=$id-game; fi
    if [ "$id" = terrain ]; then script=kit/bake_land.py; fi
    if [ -f "$id/scripts/bake_game.py" ]; then script="$id/scripts/bake_game.py"; fi
    log=$(nice -n 15 blender --factory-startup -noaudio -t 8 -b "$id/art/$name.blend" --python-use-system-env --python-exit-code 1 -P "$script" 2>&1) ||
        { echo "$log"; exit 1; }
    echo "$log" | grep "^$id" || true
    if [ "$id" = terrain ]; then echo "$log" | grep "glb:"; continue; fi
    cp "$id/assets/models/$name.glb" "../assets/models/$id.glb"
done
