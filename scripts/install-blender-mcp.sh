#!/usr/bin/env bash
# Run as your normal desktop user.
set -euo pipefail

fail() { printf '%s\n' "$*" >&2; exit 1; }
(( EUID != 0 )) || fail "Run without sudo. Only pacman needs elevated privileges."
export PATH="$PATH:$HOME/.local/bin"
command -v codex >/dev/null || fail "Install the Codex CLI first."
# A process named blender may be a renderer or a defunct child. Existing
# sessions can pick up the saved add-on preferences on their next launch.
while read -r pid; do
    args=()
    mapfile -d '' -t args 2>/dev/null < "/proc/$pid/cmdline" || continue
    (( ${#args[@]} )) || continue
    case " ${args[*]} " in
        *" --background "*|*" -b "*) continue ;;
    esac
    echo "Blender PID $pid may be open. If so, save your work and restart it after setup." >&2
done < <(pgrep -u "$UID" -x blender || true)

packages=()
[[ -x /usr/bin/blender ]] || packages+=(blender)
command -v uvx >/dev/null || packages+=(uv)
if (( ${#packages[@]} )); then
    sudo pacman -S --needed "${packages[@]}"
fi

launcher="$(dirname -- "${BASH_SOURCE[0]}")/blender.sh"
uvx_bin=$(command -v uvx)
export DISABLE_TELEMETRY=true BLENDER_MCP_SAFE_MODE=1 BLENDER_HOST=127.0.0.1
# Ask this Blender installation for its version-specific user directory.
addons=$("$launcher" --background --factory-startup --python-exit-code 1 --python-expr '
import bpy, math, subprocess
bpy.ops.preferences.addon_enable.get_rna_type()
print("ADDONS_DIR=" + bpy.utils.user_resource("SCRIPTS", path="addons", create=True))
' | sed -n 's/^ADDONS_DIR=//p')
[[ -n "$addons" && -d "$addons" ]] || fail "Could not locate Blender user add-ons."
BLENDERMCP_ADDONS_DIR="$addons" "$uvx_bin" mcp-for-blender install-addon
[[ -s "$addons/blender_mcp.py" ]] || fail "MCP add-on missing from $addons."

# Load normal preferences before saving, so existing settings are retained.
"$launcher" --background --python-exit-code 1 --python-expr '
import bpy
if "blender_mcp" not in bpy.context.preferences.addons:
    bpy.ops.preferences.addon_enable(module="blender_mcp")
    if "blender_mcp" not in bpy.context.preferences.addons:
        raise RuntimeError("Could not enable MCP for Blender")
    if "FINISHED" not in bpy.ops.wm.save_userpref():
        raise RuntimeError("Could not save Blender preferences")
'

if codex mcp get blender --json >/dev/null 2>&1; then
    echo "Keeping existing Codex blender entry. Check its command and settings below."
else
    codex mcp add blender --env DISABLE_TELEMETRY=true --env BLENDER_MCP_SAFE_MODE=1 \
        --env BLENDER_HOST=127.0.0.1 -- "$uvx_bin" mcp-for-blender
fi
codex mcp get blender
echo "Run $launcher --mcp to open the MCP for Blender sidebar. Click Connect to MCP server if disconnected."
echo "Restart Codex and ask it to list the objects in the current Blender scene."
