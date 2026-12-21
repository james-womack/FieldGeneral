"""Check the baked Bevy animation channels using Python's standard library."""

import json
import math
import struct
from pathlib import Path

raw = (Path(__file__).resolve().parents[1] / "assets/models/raptor.glb").read_bytes()
end = 20 + struct.unpack_from("<I", raw, 12)[0]
doc = json.loads(raw[20:end])
defaults = dict(rotation=[0, 0, 0, 1], translation=[0, 0, 0], scale=[1, 1, 1])


def samples(index):
    accessor = doc["accessors"][index]
    view = doc["bufferViews"][accessor["bufferView"]]
    start = end + 8 + view["byteOffset"]
    fmt = "<" + "f" * int(accessor["type"][-1])
    return list(struct.iter_unpack(fmt, raw[start : start + view["byteLength"]]))


# Check that both racks use the embedded, alpha-blended Abrams cards.
for node in doc["nodes"]:
    if not node["name"].startswith("Puff"):
        continue
    primitive = doc["meshes"][node["mesh"]]["primitives"][0]
    assert "TEXCOORD_0" in primitive["attributes"]
    mat = doc["materials"][primitive["material"]]
    assert mat["name"] == "Smoke • soft ash" and mat["alphaMode"] == "BLEND" and mat["doubleSided"]
    texture = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
    image = doc["images"][doc["textures"][texture]["source"]]
    assert "bufferView" in image and image["mimeType"] == "image/png"

clips = {}
for anim in doc["animations"]:
    clip = anim["name"]
    tracks = clips[clip] = {}
    for channel in anim["channels"]:
        target = channel["target"]
        values = samples(anim["samplers"][channel["sampler"]]["output"])
        node = doc["nodes"][target["node"]]
        prop = target["path"]
        rest = node.get(prop, defaults[prop])
        name = node["name"]
        for v in (values[0], values[-1]):
            # Opposite quaternion signs represent the same orientation.
            error = math.dist(rest, v)
            if prop == "rotation":
                error = min(error, math.dist(rest, [-x for x in v]))
            assert error < 1e-5, (clip, name, prop, "bad rest pose")
        tracks[name, prop] = values
    for kind in ("Aileron", "Elevator", "Rudder"):
        for side in "RL":
            control = kind + side + ("Trim" + clip[-1] if clip.startswith("Fire") else "")
            rotations = tracks[control, "rotation"]
            assert max(math.dist(q, rotations[0]) for q in rotations) > 0.01, (clip, control)
    if clip.startswith("Fire") or clip == "Demo":
        side = "L" if clip == "FireL" else "R"
        for kind, count in (("Puff", 26), ("Spark", 14)):
            for i in range(count):
                scales = tracks[f"{kind}{i:02}{side}", "scale"]
                assert max(v[0] for v in scales) > 0.05, (clip, kind, i)
    print(clip, len(tracks), "channels passed")
assert list(clips) == ["Roll", "Loop", "FireR", "FireL", "Demo"]
for shot in ("FireR", "FireL"):
    for other in ("Roll", "Loop"):
        assert clips[shot].keys().isdisjoint(clips[other])
