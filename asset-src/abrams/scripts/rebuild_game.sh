#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# Match the system Python on distributions that use it for Blender.
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH"
blender --factory-startup -noaudio -b art/abrams-teams.blend --python-exit-code 1 -P scripts/bake_game.py
python3 scripts/add_clips.py
python3 scripts/check_game.py
cp assets/models/abrams-game.glb ../../assets/models/
