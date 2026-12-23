#!/bin/sh
# Generate art/<id>.blend from scripts/build.py. This overwrites changes made to the blend by hand.
set -eu
cd "$(dirname "$0")/.."
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH" PYTHONDONTWRITEBYTECODE=1
for id in "$@"; do
    log=$(nice -n 15 blender --factory-startup -noaudio -t 8 -b --python-use-system-env --python-exit-code 1 -P kit/run.py -- "$id" 2>&1) ||
        { echo "$log"; exit 1; }
    echo "$log" | grep "^$id" || true
done
