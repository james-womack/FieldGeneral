#!/usr/bin/env bash
# CachyOS Blender links system Python but looks up python3.X on PATH.
# Keep uv and virtual environments available to other processes.
set -eu
unset PYTHONHOME PYTHONPATH VIRTUAL_ENV
export PATH="/usr/bin:$PATH"
if [[ ${1:-} == --mcp ]]; then
    shift
    set -- "$@" --python "$(dirname -- "${BASH_SOURCE[0]}")/show-blender-mcp.py"
fi
exec /usr/bin/blender "$@"
