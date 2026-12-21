"""Bake rigid assemblies and split the flight timeline into Bevy clips."""

import bpy as b, struct, json, os

scene = b.context.scene
objects = b.data.objects
scene.frame_set(1)
surfaces = [kind + side for kind in ("Elevator", "Aileron", "Rudder") for side in "RL"]
particles = [
    o.name
    for o in objects["Flight"].children
    if o.name.startswith(("Spark", "Puff")) and o.name.endswith("R")
]
for name in ["Airframe", "MissileR", "MissileL", "PlumeR", "PlumeL"] + [
    part + "TrimL" for part in surfaces
]:
    pivot = objects[name]
    parts = [o for o in pivot.children if o.type == "MESH"]
    b.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
    b.context.view_layer.objects.active = parts[0]
    b.ops.object.convert(target="MESH")
    b.ops.object.join()
    b.context.object.name = name + " mesh"
b.ops.object.select_all(action="DESELECT")
for o in [objects["Raptor"], *objects["Raptor"].children_recursive]:
    o.select_set(True)
path = os.path.abspath("assets/models/raptor.glb")
b.ops.export_scene.gltf(filepath=path, use_selection=True, export_animations=False, export_yup=True)
raw = open(path, "rb").read()
end = 20 + struct.unpack_from("<I", raw, 12)[0]
doc = json.loads(raw[20:end])
data = bytearray(raw[end + 8 :])


def acc(vals):
    n = len(vals[0])
    buf = b"".join(struct.pack("<" + "f" * n, *v) for v in vals)
    doc["bufferViews"].append(dict(buffer=0, byteOffset=len(data), byteLength=len(buf)))
    data.extend(buf)
    entry = dict(
        bufferView=len(doc["bufferViews"]) - 1,
        componentType=5126,
        count=len(vals),
        type={1: "SCALAR", 3: "VEC3", 4: "VEC4"}[n],
    )
    if n == 1:
        entry.update(min=vals[0], max=vals[-1])
    doc["accessors"].append(entry)
    return len(doc["accessors"]) - 1


ids = {o["name"]: i for i, o in enumerate(doc["nodes"])}
doc["animations"] = []
roll = [("Flight", "rotation")] + [(part, "rotation") for part in surfaces]
loop = roll + [("Flight", "translation")]
fire = [("MissileR", "translation"), ("MissileR", "scale"), ("PlumeR", "scale")]
fire += [(part + "TrimR", "rotation") for part in surfaces]
fire += [(part, prop) for part in particles for prop in ("translation", "scale")]
# Sample all active tracks together, including quaternion hinges.
samples = {track: {} for track in loop + fire}
for i in range(1, 218):
    scene.frame_set(i)
    for (obj, prop), frames in samples.items():
        if i < 171 and (obj, prop) in fire:
            continue
        o = objects[obj]
        if prop == "rotation":
            q = (
                o.rotation_quaternion
                if o.rotation_mode == "QUATERNION"
                else o.rotation_euler.to_quaternion()
            )
            v = [q.x, q.z, -q.y, q.w]
            if frames and sum(a * c for a, c in zip(frames[i - 1], v)) < 0:
                v = [-a for a in v]
        elif prop == "translation":
            x, y, z = o.location
            v = [x, z, -y]
        else:
            v = list(o.scale)
        frames[i] = v
for name, start, end, tracks in [
    ("Roll", 13, 61, roll),
    ("Loop", 68, 164, loop),
    ("FireR", 171, 217, fire),
    ("FireL", 171, 217, fire),
    ("Demo", 1, 217, loop + fire),
]:
    channels = []
    samplers = []
    doc["animations"].append(dict(name=name, channels=channels, samplers=samplers))
    time = acc([[(i - start) / 24] for i in range(start, end + 1)])
    for obj, prop in tracks:
        frames = samples[obj, prop]
        first = min(frames)
        values = [frames[max(i, first)] for i in range(start, end + 1)]
        target = obj
        if name == "FireL":
            target = obj[:-1] + "L"
            if prop == "rotation":
                target = obj[:-6] + ("R" if obj[-6] == "L" else "L") + "TrimL"
                values = [[-x, -y, z, w] for x, y, z, w in values]
            elif prop == "translation":
                values = [[x, y, -z] for x, y, z in values]
        channels.append(dict(sampler=len(samplers), target=dict(node=ids[target], path=prop)))
        samplers.append(dict(input=time, output=acc(values), interpolation="LINEAR"))
doc["buffers"][0]["byteLength"] = len(data)


def chunk(kind, buf):
    buf += b" " * (-len(buf) % 4)
    return struct.pack("<I", len(buf)) + kind + buf


chunks = chunk(b"JSON", json.dumps(doc, separators=(",", ":")).encode()) + chunk(b"BIN\0", data)
open(path, "wb").write(struct.pack("<4sII", b"glTF", 2, len(chunks) + 12) + chunks)
print("Exported", path, len(ids), "nodes", flush=True)
