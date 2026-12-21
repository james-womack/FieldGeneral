#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# Match the system Python on distributions that use it for Blender.
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH"
export ALSOFT_DRIVERS=null SDL_AUDIODRIVER=dummy
blender --factory-startup -noaudio -b art/howitzer.blend --python-exit-code 1 -P scripts/bake_howitzer.py
python3 scripts/pack_howitzer.py
python3 scripts/check.py
