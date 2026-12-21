"""Reuse the configured Blender scene or open Blender before starting Codex."""
import json
import os
from pathlib import Path
import socket
import subprocess
import time


def scene_ready():
    try:
        client = socket.create_connection(("127.0.0.1", 9876), timeout=2)
    except ConnectionRefusedError:
        return False
    with client:
        client.sendall(b'{"type":"get_scene_info","params":{}}')
        data = bytearray()
        while len(data) < 65536:
            chunk = client.recv(4096)
            if not chunk:
                break
            data.extend(chunk)
            try:
                reply = json.loads(data)
            except (json.JSONDecodeError, UnicodeDecodeError):
                continue
            if (isinstance(reply, dict) and reply.get("status") == "success"
                    and isinstance(reply.get("result"), dict)
                    and "object_count" in reply["result"]):
                print("Blender MCP ready on localhost:9876.")
                return True
            break
    raise SystemExit("Unexpected response on localhost:9876. Check Blender's MCP port.")


def main():
    if scene_ready():
        return
    log = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state") / "field-general/blender.log"
    log.parent.mkdir(parents=True, exist_ok=True)
    print(f"Starting Blender. Log: {log}", flush=True)
    with log.open("a") as output:
        process = subprocess.Popen(
            [Path(__file__).with_name("blender.sh"), "--mcp"],
            stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT,
            start_new_session=True,
        )
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise SystemExit(f"Blender exited before MCP was ready. Check {log}")
        time.sleep(0.5)
        if scene_ready():
            return
    raise SystemExit(f"Blender MCP timed out. Check the sidebar connection on port 9876 and {log}")


if __name__ == "__main__":
    try:
        main()
    except OSError as error:
        raise SystemExit(f"Blender startup or connection failed: {error}") from error
