#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH"
blender --factory-startup -noaudio -b art/raptor.blend --python-exit-code 1 -P scripts/export.py
