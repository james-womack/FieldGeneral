"""Generate the editable flight study in Blender."""

import bpy as b, bmesh, os
from math import pi, sin, cos
from mathutils import Vector, Quaternion

b.ops.wm.read_factory_settings(use_empty=True)
scene = b.context.scene
scene.render.fps = 24
scene.frame_start = 1
scene.frame_end = 217
palette = {}


def paint(name, h, glow=0):
    m = b.data.materials.new(name)
    m.use_nodes = True
    bs = m.node_tree.nodes.get("Principled BSDF")
    rgba = [(int(h[i : i + 2], 16) / 255) ** 2.2 for i in (0, 2, 4)] + [1.0]
    m.diffuse_color = rgba
    bs.inputs["Base Color"].default_value = rgba
    bs.inputs["Roughness"].default_value = 0.54
    if glow:
        bs.inputs["Emission Color"].default_value = rgba
        bs.inputs["Emission Strength"].default_value = glow
    palette[name] = m


for name, h in zip(
    "Cloud Silver Slate Ink Steel Team Snow Glass Sky Glint Signal".split(),
    "A4B1C2 DAE3EF 596880 202A43 7888A0 2185F5 FFFBE8 104367 13ACD6 88F8FF FF5624".split(),
):
    paint(name, h)
paint("Hot", "FF6412", 2)
paint("Core", "FFE887", 4)


def node(name, parent=None, pos=(0, 0, 0), mesh=None):
    o = b.data.objects.new(name, mesh)
    scene.collection.objects.link(o)
    o.parent = parent
    o.location = pos
    return o


root = node("Raptor")
flight = node("Flight", root, (0, 0, 0.57))
hull = node("Airframe", flight)


def shape(name, verts, faces, color, w=0.025, parent=hull):
    me = b.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(me)
    bm.free()
    me.materials.append(palette[color])
    o = node(name, parent, mesh=me)
    if w:
        mod = o.modifiers.new("Soft corners", "BEVEL")
        mod.width = w
        mod.segments = 2
        mod.harden_normals = True
        o.modifiers.new("Weighted planes", "WEIGHTED_NORMAL")
    return o


def rings(name, rows, *args):
    n = len(rows[0])
    end = (len(rows) - 1) * n
    faces = [list(range(n)), list(range(end, end + n))]
    for a in range(0, end, n):
        for i in range(n):
            j = (i + 1) % n
            faces.append((a + i, a + j, a + j + n, a + i + n))
    return shape(name, sum(rows, []), faces, *args)


def plate(name, pts, z, t, *args):
    return rings(name, [[(x, y, h) for x, y in pts] for h in (z - t, z)], *args)


def loft(name, sections, y, *args):
    profile = [
        (-0.61, 1),
        (0.61, 1),
        (1, 0.35),
        (1, -0.34),
        (0.65, -1),
        (-0.65, -1),
        (-1, -0.34),
        (-1, 0.35),
    ]
    return rings(
        name, [[(x, y + a * r, z + c * h) for a, c in profile] for x, r, z, h in sections], *args
    )


loft(
    "Fuselage",
    [
        (-2.37, 0.59, 0, 0.19),
        (-1.4, 0.81, 0.025, 0.32),
        (0.4, 0.84, 0.04, 0.36),
        (1.57, 0.54, 0.025, 0.29),
        (2.71, 0.28, -0.01, 0.17),
        (3.24, 0.075, -0.045, 0.06),
    ],
    0,
    "Cloud",
    0.055,
)
loft(
    "Radome",
    [(2.65, 0.299, -0.01, 0.18), (3.22, 0.103, -0.044, 0.081), (3.32, 0.035, -0.05, 0.036)],
    0,
    "Slate",
    0.024,
)
loft("Spine", [(-2, 0.16, 0.2, 0.055), (-0.24, 0.38, 0.34, 0.13), (0.84, 0.39, 0.33, 0.12)], 0, "Silver")
loft(
    "Cockpit seal",
    [
        (0.04, 0.21, 0.39, 0.046),
        (0.64, 0.432, 0.39, 0.16),
        (1.57, 0.414, 0.31, 0.169),
        (2.22, 0.19, 0.245, 0.04),
    ],
    0,
    "Ink",
    0.038,
)
loft(
    "Canopy",
    [
        (0.14, 0.205, 0.42, 0.04),
        (0.79, 0.39, 0.48, 0.29),
        (1.42, 0.38, 0.44, 0.325),
        (2.13, 0.152, 0.28, 0.05),
    ],
    0,
    "Glass",
    0.045,
)
loft(
    "Sky reflection",
    [
        (0.29, 0.17, 0.511, 0.02),
        (0.8, 0.306, 0.665, 0.115),
        (1.42, 0.285, 0.657, 0.116),
        (1.95, 0.134, 0.422, 0.033),
    ],
    0,
    "Sky",
    0.022,
)
plate(
    "Gleam", [(0.84, -0.16), (1.35, -0.16), (1.28, -0.075), (0.93, -0.075)], 0.787, 0.019, "Glint", 0.009
)
controls = {}
particles = []
# Packed copy of the feathered opacity map from abrams-rigged.glb.
ash = "Smoke • soft ash"
paint(ash, "BACCDA")
material = palette[ash]
material.surface_render_method = "BLENDED"
material.diffuse_color = (0.49, 0.57, 0.65, 1)
tree = material.node_tree
shader = tree.nodes.get("Principled BSDF")
shader.inputs["Base Color"].default_value = material.diffuse_color
shader.inputs["Roughness"].default_value = 0.5
texture = tree.nodes.new("ShaderNodeTexImage")
texture.location = (-600, 0)
texture.image = b.data.images.load(os.path.abspath("art/soft-ash.png"))
texture.image.pack()
tree.links.new(texture.outputs["Alpha"], shader.inputs["Alpha"])
card = b.data.meshes.new("Ash card")
card.from_pydata([(-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0)], [], [(0, 1, 2, 3)])
uv = card.uv_layers.new()
for loop, point in zip(uv.data, [(0, 0), (1, 0), (1, 1), (0, 1)]):
    loop.uv = point
card.materials.append(material)

for s in (-1, 1):
    side = "R" if s < 0 else "L"

    def hinge(kind, origin, axis):
        pivot = node(kind + side, flight, origin)
        right = node(kind + side + "TrimR", pivot)
        left = node(kind + side + "TrimL", right)
        for part in (pivot, right, left):
            part.rotation_mode = "QUATERNION"
        controls[kind, side] = (pivot, right, Vector(axis).normalized())
        return left

    def attach(part, pivot):
        part.parent = pivot
        part.location = -pivot.parent.parent.location

    def panel(n, pts, z, t, c, w=0.02):
        return plate(n, [(x, s * y) for x, y in pts], z, t, c, w)

    panel(
        "Diamond wing",
        [
            (1.58, 0.52),
            (-0.64, 2.99),
            (-1.38, 2.99),
            (-1.4, 2.85),
            (-1.105, 2.85),
            (-1.105, 1.22),
            (-1.64, 1.22),
            (-1.74, 0.55),
        ],
        0.12,
        0.193,
        "Cloud",
        0.046,
    )
    panel(
        "Leading edge",
        [(1.47, 0.62), (-0.649, 2.978), (-0.83, 2.978), (1.22, 0.62)],
        0.137,
        0.047,
        "Silver",
    )
    ail = hinge("Aileron", (-1.14, s * 2, 0.02), (0, 1, 0))
    attach(
        panel(
            "Roll flap",
            [(-1.145, 1.26), (-1.145, 2.81), (-1.414, 2.81), (-1.637, 1.26)],
            0.102,
            0.159,
            "Steel",
            0.025,
        ),
        ail,
    )
    attach(
        panel(
            "Flap trim",
            [(-1.22, 1.38), (-1.22, 2.71), (-1.28, 2.71), (-1.28, 1.38)],
            0.116,
            0.022,
            "Silver",
            0.008,
        ),
        ail,
    )
    panel(
        "Wing badge",
        [(0.55, 1.4), (-0.57, 2.69), (-1.06, 2.69), (-1.06, 1.4)],
        0.151,
        0.038,
        "Team",
        0.013,
    )
    panel(
        "Tip band", [(-0.534, 2.86), (-0.65, 3), (-1.38, 3), (-1.392, 2.86)], 0.145, 0.237, "Team", 0.026
    )
    panel(
        "Star",
        [
            (
                -0.56 + (0.364 if i % 2 == 0 else 0.16) * cos(i * pi / 5),
                1.92 + (0.364 if i % 2 == 0 else 0.16) * sin(i * pi / 5),
            )
            for i in range(10)
        ],
        0.167,
        0.021,
        "Snow",
        0.008,
    )
    elev = hinge("Elevator", (-2.24, s * 1.13, 0), (0, 1, 0))
    attach(
        panel(
            "Stabilator",
            [(-1.88, 1.159), (-2.34, 2.01), (-2.98, 2.01), (-2.8, 1.159)],
            0.073,
            0.15,
            "Cloud",
            0.036,
        ),
        elev,
    )
    attach(
        panel(
            "Tail stripe",
            [(-2.24, 1.84), (-2.33, 2.016), (-2.98, 2.016), (-2.945, 1.84)],
            0.084,
            0.17,
            "Team",
        ),
        elev,
    )
    loft(
        "Elevator axle", [(-2.33, 0.118, 0, 0.065), (-2.14, 0.118, 0, 0.065)], s * 1.066, "Slate", 0.016
    )
    y = 0.664 * s
    loft(
        "Engine shoulder",
        [
            (-2.38, 0.402, 0, 0.247),
            (-1.42, 0.51, 0.03, 0.34),
            (0.55, 0.505, 0.01, 0.326),
            (1.28, 0.33, 0, 0.237),
        ],
        y,
        "Cloud",
        0.047,
    )
    loft("Intake lip", [(1.23, 0.36, 0, 0.245), (1.37, 0.322, 0, 0.22)], y, "Silver")
    loft("Intake", [(1.369, 0.28, 0, 0.183), (1.404, 0.27, 0, 0.173)], y, "Ink", 0.013)
    loft("Intake paint", [(1.03, 0.39, 0.214, 0.057), (1.34, 0.302, 0.178, 0.058)], y, "Team", 0.016)
    loft("Vector nozzle", [(-2.693, 0.37, 0, 0.153), (-2.355, 0.393, 0, 0.22)], y, "Slate")
    loft("Exhaust", [(-2.71, 0.323, 0, 0.115), (-2.69, 0.33, 0, 0.12)], y, "Ink", 0.006)
    loft("Burner", [(-2.72, 0.257, 0, 0.055), (-2.70, 0.27, 0, 0.06)], y, "Hot", 0.004)
    for i in range(4):
        x = -1.26 + 0.147 * i
        panel(
            "Cooling slot",
            [(x, 0.54), (x + 0.075, 0.54), (x + 0.012, 0.807), (x - 0.063, 0.807)],
            0.383,
            0.057,
            "Slate",
            0.012,
        )

    def fin(n, points, c, t):
        return rings(
            n, [[(x, s * (0.805 + 0.39 * z + d), z) for x, z in points] for d in (-t, t)], c, 0.019
        )

    fin(
        "Vertical stabilizer",
        [(-1.12, 0.22), (-1.99, 1.35), (-2.21, 1.35), (-2.21, 0.19)],
        "Team",
        0.078,
    )
    fin("Fin cap", [(-1.89, 1.237), (-2, 1.38), (-2.21, 1.38), (-2.21, 1.237)], "Silver", 0.082)
    fin("Squadron bars", [(-1.87, 0.87), (-1.965, 1), (-2.19, 1), (-2.19, 0.87)], "Snow", 0.085)
    rud = hinge("Rudder", (-2.244, s * (0.805 + 0.39 * 0.4), 0.4), (0, s * 0.39, 1))
    attach(
        fin("Yaw flap", [(-2.25, 0.39), (-2.25, 1.35), (-2.62, 1.35), (-2.5, 0.39)], "Team", 0.066), rud
    )
    attach(
        fin(
            "Yaw cap", [(-2.246, 1.237), (-2.246, 1.38), (-2.635, 1.38), (-2.62, 1.237)], "Silver", 0.073
        ),
        rud,
    )
    attach(fin("Yaw bars", [(-2.25, 0.87), (-2.25, 1), (-2.577, 1), (-2.56, 0.87)], "Snow", 0.075), rud)
    panel("Rail", [(0.34, 2.19), (0.34, 2.31), (-0.72, 2.31), (-0.72, 2.19)], -0.047, 0.253, "Slate")
    side = "R" if s < 0 else "L"
    m = node("Missile" + side, flight, (0.08, s * 2.25, -0.373))

    def tube(n, rows, c, p=m):
        rings(
            n,
            [[(x, r * cos(i * pi / 6), r * sin(i * pi / 6)) for i in range(12)] for x, r in rows],
            c,
            0.009,
            p,
        )

    tube("Rocket", [(-1, 0.112), (-0.92, 0.136), (0.81, 0.136), (1.1, 0.08)], "Snow")
    tube("Seeker", [(0.868, 0.13), (1.15, 0.075), (1.21, 0.028)], "Signal")
    tube("Band", [(0.612, 0.142), (0.72, 0.142)], "Ink")
    tube("Motor", [(-1.08, 0.102), (-0.91, 0.126)], "Slate")
    for k in range(4):
        f = plate(
            "Vane",
            [(-0.46, 0.102), (-0.86, 0.274), (-1.054, 0.274), (-0.976, 0.102)],
            0.019,
            0.038,
            "Signal",
            0.009,
            m,
        )
        f.rotation_euler.x = pi / 4 + k * pi / 2
    fx = node("Plume" + side, m, (-1.065, 0, 0))
    tube("Flame", [(0, 0.076), (-0.19, 0.155), (-1.63, 0.008)], "Hot", fx)
    tube("Flare", [(-0.08, 0.118), (-0.25, 0.17), (-0.86, 0.01)], "Core", fx)
    # Independent ballistic sparks, then slower expanding clusters of vapor.
    for j in range(14):
        spark = node(f"Spark{j:02}" + side, flight)
        tube(
            "Tracer", [(0, 0.009), (0.27, 0.034), (0.56, 0.002)], "Hot" if j % 3 == 0 else "Core", spark
        )
        direction = Vector((-1, 0.53 * s * cos(j * 2.4), 0.49 * sin(j * 2.4) - 0.14))
        spark.rotation_euler = direction.to_track_quat("X", "Z").to_euler()
        particles.append((spark, s, j, direction))
    for j in range(26):
        puff = node(f"Puff{j:02}" + side, flight, mesh=card)
        particles.append((puff, s, j, None))
for part, s, j, direction in particles:
    part.scale = (0.0001,) * 3


def key(o, path, v):
    setattr(o, path, v)
    o.keyframe_insert(path, frame=i)


for i in range(1, 218):
    u = max(0, min(1, (i - 13) / 48))
    a = 2 * pi * max(0, min(1, (i - 68) / 96))
    key(flight, "rotation_euler", (2 * pi * u * u * (3 - 2 * u), -a, 0))
    key(flight, "location", (4 * sin(a), 0, 0.57 + 4 * (1 - cos(a))))
    # Opposed roll input and a short counter-input to arrest the roll.
    bank = sin(pi * u) ** 0.65
    pull = sin(a / 2) ** 0.55
    roll = bank * (0.49 * cos(pi * u) + 0.17)
    t = i - 171
    kick = sin(pi * (t - 1) / 20) ** 2 if 1 < t < 21 else 0
    for (kind, side), (pivot, trim, axis) in controls.items():
        sign = 1 if side == "L" else -1
        angle, correction = {
            "Aileron": (-sign * roll + 0.126 * pull, -sign * 0.22 * kick),
            "Elevator": (0.49 * pull + 0.11 * bank - sign * 0.22 * roll, 0.105 * kick),
            "Rudder": (0.38 * roll - sign * 0.21 * pull, 0.28 * kick),
        }[kind]
        key(pivot, "rotation_quaternion", Quaternion(axis, angle))
        if i >= 171:
            key(trim, "rotation_quaternion", Quaternion(axis, correction))
    if i >= 171:
        for part, s, j, direction in particles:
            if s > 0:
                continue
            if direction:
                age = t - 5 - j % 4
                d = max(0, age) * (0.155 + 0.024 * (j % 6))
                pos = Vector((-0.99, s * 2.25, -0.74)) + direction * d
                r = max(0, 1 - age / 9) if age >= 0 else 0
                scale = (r, r, r)
            else:
                birth = 6 + j
                age = max(0, t - birth)
                x = -1.28 + 0.022 * (birth - 5) ** 2 - 0.081 * age
                pos = (x, s * (2.25 + 0.12 * sin(3.7 * j)), -1.04 + 0.1 * cos(j * 2.4) + age * 0.015)
                life = min(15 + (j % 4), 45 - birth)
                # Leave overlapping wisps as the rocket gains speed.
                r = (0.58 + 0.12 * sin(j * 4.3)) * sin(pi * age / life) ** 0.55 if 0 < age < life else 0
                scale = (r * (1.08 + j * 0.094), r, r)
            key(part, "location", pos if 0 < t < 46 else (0, 0, 0))
            key(part, "scale", tuple(max(0.0001, k) for k in scale))
    for side in "RL":
        m = b.data.objects["Missile" + side]
        fx = b.data.objects["Plume" + side]
        t = i - 171 if side == "R" else 0
        key(m, "scale", ((0.0001 if 38 <= t <= 40 else 1.0),) * 3)
        if t >= 40:
            t = 0
        key(
            m,
            "location",
            (
                0.08 + 0.022 * max(0, t - 5) ** 2,
                m.location.y,
                -0.373 - 0.65 * min(1, max(t, 0) ** 2 / 81),
            ),
        )
        length = min(1, (t - 4) / 3) * (1 + 0.085 * sin(t * 2)) if t > 4 else 0.0001
        width = {5: 1.55, 6: 2.42, 7: 1.88, 8: 1.23}.get(t, length)
        key(fx, "scale", (length, width, width))
for i, label in [(13, "Roll"), (68, "Loop"), (171, "Fire R"), (211, "Reload")]:
    scene.timeline_markers.new(label, frame=i)
scene.frame_set(1)
b.ops.object.camera_add(location=(8, -12, 7.43))
cam = scene.camera = b.context.object
cam.data.type = "ORTHO"
cam.data.ortho_scale = 10
cam.rotation_euler = (Vector((0, 0, 0.6)) - cam.location).to_track_quat("-Z", "Y").to_euler()
c = cam.constraints.new("COPY_LOCATION")
c.target = flight
c.use_offset = True
for part, _, _, direction in particles:
    if direction is None:
        part.constraints.new("COPY_ROTATION").target = cam
for loc, power in [((4, -4, 8), 1250), ((-4, 5, 6), 900)]:
    b.ops.object.light_add(type="AREA", location=loc)
    l = b.context.object
    l.data.energy = power
    l.data.size = 6
    l.rotation_euler = (-l.location).to_track_quat("-Z", "Y").to_euler()
scene.world = b.data.worlds.new("Sky")
scene.world.color = (0.21, 0.32, 0.46)
b.ops.object.select_all(action="DESELECT")
for area in b.context.screen.areas:
    if area.type == "VIEW_3D":
        v = area.spaces.active
        v.shading.color_type = "MATERIAL"
        v.shading.type = "MATERIAL"
        v.overlay.show_overlays = False
        v.region_3d.view_rotation = cam.rotation_euler.to_quaternion()
        v.lock_object = flight
        v.region_3d.view_distance = 8
        v.region_3d.view_perspective = "ORTHO"
b.context.preferences.filepaths.save_version = 0
b.ops.wm.save_as_mainfile(filepath=os.path.abspath("art/raptor.blend"))
