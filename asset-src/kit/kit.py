"""Shared modeling kit for Field General, used by every asset-src/<id>/scripts/build.py.

Blender axes: +X forward, +Y left, +Z up, ground at Z = 0. Coordinates are in the rest pose.
Plain functions and a few standard modules only, so the same source also passes the safe mode of
blender-mcp, which allows no classes, lambdas or file access.
"""
import json
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

FPS = 24
GAP = 6  # Frames between two clips on the timeline.
TINY = .001  # Hides a part without making its matrix singular.
SWATCH = {
    'Olive': '829454', 'Sage': 'B5BF76', 'Forest': '465F3D', 'Graphite': '2B3345', 'Treads': '464F5E',
    'Steel': '6C7986', 'Ivory': 'FFF6D7', 'Optics': '2CDDFF', 'Signal': 'FF6524',
    'Sand': 'E5B579', 'Sunlit': 'FDD89E', 'Ochre': 'B18052',
    'Cloud': 'A4B1C2', 'Silver': 'DAE3EF', 'Slate': '596880', 'Blue steel': '7888A0', 'Ink': '202A43',
    'Canopy': '104367', 'Cyan': '13ACD6', 'Glint': '88F8FF', 'White': 'FFFBE8', 'Orange': 'FF5624',
    'Skin': 'E9B48A', 'Skin shade': 'C98D66', 'Leather': '7A5638', 'Canvas': 'A08A5B', 'Brass': 'D9A441',
    'Hazard': 'FFC22E', 'Deck': '6F7F86', 'Hull red': '8E4A48', 'Wood': '9A6B42', 'Moss': '6B7F45',
    'Concrete': 'B9BDB4', 'Concrete dark': '8D948F', 'Brick': 'B5654A', 'Edge': 'FFF6D7', 'Earth yard': 'BBA57C', 'Asphalt pad': '6F767F', 'Pave': 'C4BFB2', 'Team': '2185F5',
}
S = {}  # What is being built.


def linear(hexa):
    out = []
    for i in (0, 2, 4):
        v = int(hexa[i:i + 2], 16) / 255
        out.append(v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4)
    return (out[0], out[1], out[2], 1.)


def shader(m):
    return [n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'][0]


def material(name):
    if name in S['mats']:
        return S['mats'][name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    color = linear(SWATCH[name])
    shader(m).inputs['Base Color'].default_value = color
    shader(m).inputs['Roughness'].default_value = .54 if name not in ('Canopy', 'Optics', 'Cyan') else .3
    m.diffuse_color = color
    m.use_backface_culling = True
    S['mats'][name] = m
    return m


def unit(ident, title, scale, **meta):
    """Start an empty file. `title` names the root node."""
    for data in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.actions,
                 bpy.data.images, bpy.data.cameras, bpy.data.lights):
        for thing in list(data):
            data.remove(thing)
    for c in list(bpy.data.collections):
        bpy.data.collections.remove(c)
    S.clear()
    S.update(id=ident, title=title, mats={}, pivots={}, at={}, clips=[], keys={}, solved={}, lines=[],
             now=None, meta=dict(meta, id=ident, scale=scale), used={})
    scene = bpy.context.scene
    scene.render.fps = FPS
    scene.timeline_markers.clear()
    S['collection'] = bpy.data.collections.new(title)
    scene.collection.children.link(S['collection'])
    pivot(title, None, role='root')
    S['root'] = title


def pivot(name, to='', at=(0, 0, 0), role='clip', tilt=0):
    """A moving node. Role: clip (animated), aim (turned by the game), state (kept between clips)
    or fixed (a marker such as a muzzle). `tilt` raises an aim pivot at rest, by degrees. Its parts are
    still modeled level."""
    taken = bpy.data.objects.get(name)
    if taken:
        taken.name = name + ' part'
    ob = bpy.data.objects.new(name, None)
    ob.empty_display_size = .3
    ob.empty_display_type = 'ARROWS'
    S['collection'].objects.link(ob)
    if to is not None:
        parent = to or S['root']
        ob.parent = S['pivots'][parent]
        ob.location = Vector(at) - S['at'][parent]
    if tilt:
        ob.rotation_euler = (0, -math.radians(tilt), 0)
    ob['role'] = role
    S['pivots'][name] = ob
    S['at'][name] = Vector(at)
    return name


def exhaust(to, at, way=(-1, 0, 0), m=False):
    """A marker where smoke leaves. Its +X points the way the smoke goes. The game draws the plume."""
    for s in ((1, -1) if m else (1,)):
        count = S.get('exhausts', 0) + 1
        S['exhausts'] = count
        name = pivot('Exhaust' if count == 1 else 'Exhaust ' + str(count), to, (at[0], at[1] * s, at[2]), role='fixed')
        S['pivots'][name].rotation_euler = Vector((way[0], way[1] * s, way[2])).to_track_quat('X', 'Z').to_euler()


def fresh(name):
    count = S['used'].get(name, 0)
    S['used'][name] = count + 1
    return name if not count else name + ' ' + str(count + 1)


def mesh(name, to, points, faces, c, b=0., seg=2, g=None, m=False, angle=35, mats=None, rot=None, about=None):
    """One editable part. `c` is its color, `b` its bevel width and `m` adds a copy mirrored to -Y.

    `g` says what the game version keeps: 0 nothing, 1 the plain shape, 2 the shape with one bevel step.
    `mats` optionally gives an index into the list `c` for each face. `rot` turns the part by degrees.
    """
    points = [Vector(p) for p in points]
    if rot:
        turn = Euler([math.radians(v) for v in rot]).to_matrix()
        mid = Vector(about) if about else sum(points, Vector()) / len(points)
        points = [turn @ (p - mid) + mid for p in points]
    made = None
    for sign in ((1, -1) if m else (1,)):
        host = to
        if sign < 0 and to and to.endswith(' L') and to[:-1] + 'R' in S['pivots']:
            host = to[:-1] + 'R'
        host = host or S['root']
        pts = [Vector((p.x, p.y * sign, p.z)) for p in points]
        mid = sum(pts, Vector()) / len(pts)
        data = bpy.data.meshes.new(name)
        data.from_pydata([p - mid for p in pts], [], [tuple(f) for f in faces])
        for one in (c if mats else [c]):
            data.materials.append(material(one))
        if mats:
            for poly, index in zip(data.polygons, mats):
                poly.material_index = index
        work = bmesh.new()
        work.from_mesh(data)
        bmesh.ops.recalc_face_normals(work, faces=work.faces)
        work.to_mesh(data)
        work.free()
        for poly in data.polygons:
            poly.use_smooth = True
        if not b:
            data.set_sharp_from_angle(angle=math.radians(angle))
        ob = bpy.data.objects.new(fresh(name), data)
        S['collection'].objects.link(ob)
        ob.parent = S['pivots'][host]
        ob.location = mid - S['at'][host]
        if b:
            mod = ob.modifiers.new('Bevel', 'BEVEL')
            mod.width = b
            mod.segments = seg
            mod.limit_method = 'ANGLE'
            mod.angle_limit = math.radians(30)
            mod.harden_normals = True
        ob['game'] = (2 if b else 1) if g is None else g
        made = made or ob
    return made


def box(name, to, at, size, c, b=.05, top=(1, 1), shift=(0, 0), **kw):
    """`top` scales the upper face, `shift` moves it, for wedges and sloped sides."""
    x, y, z = at
    a, d, h = size[0] / 2, size[1] / 2, size[2] / 2
    low = [(-a, -d), (a, -d), (a, d), (-a, d)]
    pts = [(x + p, y + q, z - h) for p, q in low]
    pts += [(x + p * top[0] + shift[0], y + q * top[1] + shift[1], z + h) for p, q in low]
    faces = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    return mesh(name, to, pts, faces, c, b, **kw)


def prism(name, to, low, high, c, b=.05, **kw):
    """Join two outlines with the same number of points."""
    n = len(low)
    faces = [tuple(range(n))[::-1], tuple(range(n, 2 * n))]
    faces += [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    return mesh(name, to, list(low) + list(high), faces, c, b, **kw)


def side(name, to, outline, y0, y1, c, b=.05, narrow=None, **kw):
    """A side profile [(x, z)] from y0 to y1. `narrow` lists a share of the half width per point."""
    low, high = [], []
    mid = (y0 + y1) / 2
    for i, (x, z) in enumerate(outline):
        k = narrow[i] if narrow else 1
        low.append((x, mid + (y0 - mid) * k, z))
        high.append((x, mid + (y1 - mid) * k, z))
    return prism(name, to, low, high, c, b, **kw)


def plan(name, to, outline, z0, z1, c, b=.05, top=1., shift=(0, 0), **kw):
    """An outline [(x, y)] seen from above, from z0 to z1. `top` scales the upper outline."""
    cx = sum(p[0] for p in outline) / len(outline)
    cy = sum(p[1] for p in outline) / len(outline)
    tx, ty = top if isinstance(top, tuple) else (top, top)
    low = [(x, y, z0) for x, y in outline]
    high = [(cx + (x - cx) * tx + shift[0], cy + (y - cy) * ty + shift[1], z1) for x, y in outline]
    return prism(name, to, low, high, c, b, **kw)


def both(outline):
    """Mirror half an outline [(x, y)] with y >= 0 into a closed one."""
    return list(outline) + [(x, -y) for x, y in reversed(outline) if abs(y) > 1e-6]


def lathe(name, to, at, way, rings, c, n=12, turn=0., mats=None, **kw):
    """Rings [(distance along `way`, radius)] around an axis. Caps close the ends."""
    way = Vector(way).normalized()
    basis = way.to_track_quat('Z', 'Y').to_matrix()
    at = Vector(at)
    pts, faces, index = [], [], []
    for d, r in rings:
        for i in range(n):
            a = 2 * math.pi * (i + turn) / n
            pts.append(at + basis @ Vector((max(r, TINY) * math.cos(a), max(r, TINY) * math.sin(a), d)))
    for k in range(len(rings) - 1):
        for i in range(n):
            faces.append((k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i))
            index.append(mats[k] if mats else 0)
    faces += [tuple(range(n))[::-1], tuple(range((len(rings) - 1) * n, len(rings) * n))]
    index += [mats[0], mats[-1]] if mats else [0, 0]
    kw.setdefault('angle', 38)
    return mesh(name, to, pts, faces, c, kw.pop('b', 0.), mats=index if mats else None, **kw)


def cyl(name, to, a, z, r, c, r2=None, n=12, **kw):
    """A cylinder or cone from point a to point z."""
    a, z = Vector(a), Vector(z)
    return lathe(name, to, a, z - a, [(0, r), ((z - a).length, r if r2 is None else r2)], c, n=n, **kw)


def ball(name, to, at, r, c, n=12, rows=6, low=-1., high=1., **kw):
    """A sphere or, with three radii, an ellipsoid. `low` and `high` cut it, as shares of its height."""
    r = r if isinstance(r, tuple) else (r, r, r)
    pts, faces = [], []
    a0, a1 = math.asin(low), math.asin(high)
    for k in range(rows + 1):
        a = a0 + (a1 - a0) * k / rows
        q = max(math.cos(a), TINY)
        for i in range(n):
            t = 2 * math.pi * i / n
            pts.append((at[0] + r[0] * q * math.cos(t), at[1] + r[1] * q * math.sin(t), at[2] + r[2] * math.sin(a)))
    for k in range(rows):
        for i in range(n):
            faces.append((k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i))
    faces += [tuple(range(n))[::-1], tuple(range(rows * n, (rows + 1) * n))]
    kw.setdefault('angle', 50)
    return mesh(name, to, pts, faces, c, **kw)


def loft(name, to, sections, c, n=12, power=2., mats=None, y=0., **kw):
    """A body through sections [(x, z center, half width, half height)]. Higher `power` is boxier."""
    pts, faces, index = [], [], []
    for x, z, w, h in sections:
        for i in range(n):
            a = 2 * math.pi * (i + .5) / n
            co, si = math.cos(a), math.sin(a)
            pts.append((x, y + math.copysign(abs(co) ** (2 / power), co) * w,
                        z + math.copysign(abs(si) ** (2 / power), si) * h))
    for k in range(len(sections) - 1):
        for i in range(n):
            faces.append((k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i))
            index.append(mats[k] if mats else 0)
    faces += [tuple(range(n))[::-1], tuple(range((len(sections) - 1) * n, len(sections) * n))]
    index += [mats[0], mats[-1]] if mats else [0, 0]
    kw.setdefault('angle', 40)
    return mesh(name, to, pts, faces, c, mats=index if mats else None, **kw)


def grown(points, by):
    """Move every corner of an outline outward."""
    mid = sum(points, Vector()) / len(points)
    out = []
    for i, p in enumerate(points):
        a = (points[i - 1] - p).normalized()
        z = (points[(i + 1) % len(points)] - p).normalized()
        turn = a + z
        sharp = max(.35, math.sqrt(max(0, (1 - a.dot(z)) / 2)))
        way = -turn.normalized() if turn.length > .05 else (p - mid).normalized()
        if way.dot(p - mid) < 0:
            way = -way
        out.append(p + way * by / sharp)
    return out


def plate(name, to, outline, t, c, out=(0, 0, 1), sink=.03, b=0., grow=0., **kw):
    """A flat panel of thickness t on a surface. `out` tells which way it faces, `sink` how far it
    reaches into the surface below."""
    pts = [Vector(p) for p in outline]
    normal = Vector()
    for i, p in enumerate(pts):
        normal += p.cross(pts[(i + 1) % len(pts)])
    normal.normalize()
    if normal.dot(Vector(out)) < 0:
        normal.negate()
    if grow:
        pts = grown(pts, grow)
    return prism(name, to, [p - normal * sink for p in pts], [p + normal * t for p in pts], c, b, **kw)


def team(name, to, outline, out=(0, 0, 1), t=.05, edge=.05, **kw):
    """A patch of the player's color with the thin light edge the guide asks for."""
    plate(name + ' edge', to, outline, t * .5, 'Edge', out, grow=edge, **kw)
    return plate(name, to, outline, t, 'Team', out, **kw)


def star(to, at, r, out=(0, 0, 1), up=(1, 0, 0), t=.02, c='Ivory', points=5, inner=.42, **kw):
    """The shared insignia."""
    out, up = Vector(out).normalized(), Vector(up)
    up = (up - out * up.dot(out)).normalized()
    across = out.cross(up)
    pts = []
    for i in range(points * 2):
        a = math.pi * i / points
        q = r if i % 2 == 0 else r * inner
        pts.append(Vector(at) + (up * math.cos(a) + across * math.sin(a)) * q)
    return plate('Insignia', to, pts, t, c, out, sink=.01, **kw)


def wheel(to, at, r, w, hub='Sage', m=True, n=14, spokes=True):
    """A tire with a hub that shows it turning. `at` is the center, with +Y outside."""
    x, y, z = at
    lathe('Tire', to, (x, y - w / 2, z), (0, 1, 0),
          [(0, r * .8), (w * .18, r), (w * .82, r), (w, r * .84), (w, r * .6)], 'Treads', n=n, m=m, angle=30)
    lathe('Hub', to, (x, y + w * .3, z), (0, 1, 0),
          [(0, r * .62), (w * .22, r * .62), (w * .3, r * .3), (w * .42, r * .22)], hub, n=10, m=m, angle=20)
    if spokes:
        for i in range(3):
            a = 2 * math.pi * i / 3
            box('Lug', to, (x + math.cos(a) * r * .46, y + w * .52, z + math.sin(a) * r * .46),
                (r * .17, w * .14, r * .17), 'Graphite', b=0, m=m)


def hull2d(points):
    points = sorted(set((round(x, 5), round(z, 5)) for x, z in points))
    halves = []
    for seq in (points, points[::-1]):
        half = []
        for p in seq:
            while len(half) > 1 and ((half[-1][0] - half[-2][0]) * (p[1] - half[-2][1])
                                     - (half[-1][1] - half[-2][1]) * (p[0] - half[-2][0])) <= 0:
                half.pop()
            half.append(p)
        halves += half[:-1]
    return halves


def track_material(name):
    if name in S['mats']:
        return S['mats'][name]
    size = 32
    image = bpy.data.images.new(name + ' links', size, size)
    tone = {}
    for part in ('Steel', 'Treads', 'Graphite'):
        tone[part] = [int(SWATCH[part][i:i + 2], 16) / 255 for i in (0, 2, 4)] + [1.]
    pixels = []
    for y in range(size):
        for x in range(size):
            pixels += tone['Graphite'] if y < 6 else tone['Steel'] if 12 <= y < 26 and 5 <= x < 27 else tone['Treads']
    image.pixels = pixels
    image.pack()
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    shader(m).inputs['Roughness'].default_value = .54
    picture = m.node_tree.nodes.new('ShaderNodeTexImage')
    picture.image = image
    m.node_tree.links.new(picture.outputs[0], shader(m).inputs['Base Color'])
    m.diffuse_color = linear(SWATCH['Treads'])
    S['mats'][name] = m
    return m


def tracks(to, circles, y, w, links=36, thick=.1):
    """A belt around wheels [(x, z, radius)] on both sides, with one texture row per link.

    Driving forward adds distance / `track_length` to the texture's vertical position.
    """
    cloud = []
    for x, z, r in circles:
        cloud += [(x + r * math.cos(math.pi * i / 16), z + r * math.sin(math.pi * i / 16)) for i in range(32)]
    # Same direction as on the Abrams: the row number grows backward along the ground.
    ring = [Vector((x, 0, z)) for x, z in hull2d(cloud)][::-1]
    spans = [(ring[(i + 1) % len(ring)] - p).length for i, p in enumerate(ring)]
    step = sum(spans) / links
    path, i, start = [], 0, 0.
    for k in range(links):
        want = k * step
        while start + spans[i] < want:
            start += spans[i]
            i += 1
        path.append(ring[i].lerp(ring[(i + 1) % len(ring)], (want - start) / spans[i]))
    mid = sum(path, Vector()) / links
    for sign, name in ((1, 'Track L'), (-1, 'Track R')):
        y0, y1 = y * sign - w / 2, y * sign + w / 2
        pts, faces, uvs = [], [], []
        for k, p in enumerate(path):
            along = (path[(k + 1) % links] - path[k - 1]).normalized()
            out = Vector((along.z, 0, -along.x))
            if out.dot(p - mid) < 0:
                out.negate()
            a = p - out * thick
            pts += [(a.x, y0, a.z), (p.x, y0, p.z), (p.x, y1, p.z), (a.x, y1, a.z)]
        for k in range(links):
            n = (k + 1) % links
            for j, (u0, u1) in enumerate([(0, .1), (.1, .9), (.9, 1)]):
                faces.append((k * 4 + j, k * 4 + j + 1, n * 4 + j + 1, n * 4 + j))
                uvs.append([(u0, k), (u1, k), (u1, k + 1), (u0, k + 1)])
        data = bpy.data.meshes.new(name)
        data.from_pydata(pts, [], faces)
        layer = data.uv_layers.new(name='UVMap')
        for poly, uv in zip(data.polygons, uvs):
            for loop, value in zip(poly.loop_indices, uv):
                layer.data[loop].uv = value
        data.materials.append(track_material(name))
        work = bmesh.new()
        work.from_mesh(data)
        work.faces.ensure_lookup_table()
        work.normal_update()
        # The belt has no inside, so take its direction from the first outer face.
        face = work.faces[1]
        if face.normal.dot(face.calc_center_median() - Vector((mid.x, y * sign, mid.z))) < 0:
            bmesh.ops.reverse_faces(work, faces=work.faces)
        work.to_mesh(data)
        work.free()
        for poly in data.polygons:
            poly.use_smooth = True
        data.set_sharp_from_angle(angle=math.radians(40))
        ob = bpy.data.objects.new(name, data)
        S['collection'].objects.link(ob)
        host = to or S['root']
        ob.parent = S['pivots'][host]
        ob.location = -S['at'][host]
        ob['game'] = 1
    S['meta']['track_length'] = round(step, 5)


# Clips. Every clip keys every animated node, so it also clears what an interrupted one left behind.

def clip(name, seconds, loop=False, **info):
    """Start a clip. `info` may hold distance (model units per cycle) and shot (seconds)."""
    start = S['clips'][-1]['end'] + GAP if S['clips'] else 0
    S['now'] = dict(info, name=name, start=start, end=start + round(seconds * FPS), loop=loop, owns=[])
    S['clips'].append(S['now'])


def length():
    return (S['now']['end'] - S['now']['start']) / FPS


def key(name, t, loc=None, rot=None, scale=None, line=False):
    """Offset from rest at t seconds: loc in units, rot in degrees, scale as a number or three."""
    if name not in S['now']['owns']:
        S['now']['owns'].append(name)
    if isinstance(scale, (int, float)):
        scale = (scale, scale, scale)
    S['keys'].setdefault(name, []).append((S['now']['start'] + t * FPS, S['now']['name'], loc, rot, scale))
    if line:
        S['lines'].append((name, S['now']['start'], S['now']['end']))


def keys(name, times, line=False, **values):
    """Several keys at once: keys('Kick', (0, .1, .8), rot=((0, 0, 0), (0, -4, 0), (0, 0, 0)))."""
    for i, t in enumerate(times):
        one = {}
        for k in values:
            one[k] = values[k][i]
        key(name, t, line=line, **one)


def wave(name, loc=(0, 0, 0), rot=(0, 0, 0), turns=1, phase=0., steps=8):
    """A smooth loop over the whole current clip that starts and ends at rest."""
    base = math.sin(phase * 2 * math.pi)
    for i in range(steps * turns + 1):
        s = math.sin((i / steps + phase) * 2 * math.pi) - base
        key(name, length() * i / (steps * turns), loc=[v * s for v in loc], rot=[v * s for v in rot])


def spin(name, degrees, axis=1):
    """Turn evenly over the whole current clip."""
    rot = [0, 0, 0]
    rot[axis] = degrees
    keys(name, (0, length()), rot=((0, 0, 0), rot), line=True)


def wreck(body, seconds=1., sink=.35, lean=(9, -7, 0), parts=()):
    """The shared Destroyed clip: a jolt up, a tumble, then out of sight. `parts` fly off."""
    clip('Destroyed', seconds)
    keys(body, (0, .12, .38, .75, seconds),
         loc=((0, 0, 0), (0, 0, .3), (0, 0, -sink * .5), (0, 0, -sink), (0, 0, -sink)),
         rot=((0, 0, 0), [v * .5 for v in lean], [v * 1.15 for v in lean], lean, lean),
         scale=(1, 1.04, .97, .92, TINY))
    for name, loc, rot in parts:
        keys(name, (0, .3, .62, seconds),
             loc=((0, 0, 0), (loc[0] * .6, loc[1] * .6, loc[2]), (loc[0], loc[1], loc[2] * .1), (loc[0], loc[1], 0)),
             rot=((0, 0, 0), [v * .6 for v in rot], rot, rot), scale=(1, 1, .9, TINY))


def hit(body, back=.16, lean=6, seconds=.5):
    """The shared Hit clip: knocked back and rocking."""
    clip('Hit', seconds)
    keys(body, (0, .08, .22, .36, seconds),
         loc=((0, 0, 0), (-back, 0, .05), (back * .3, 0, 0), (-back * .1, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (lean * .5, -lean, 0), (-lean * .3, lean * .5, 0), (0, -lean * .2, 0), (0, 0, 0)))


def weapon(name, muzzles, **info):
    """Record a weapon for the manifest. `name` is its clip."""
    S['meta'].setdefault('weapons', []).append(dict(info, clip=name, muzzles=list(muzzles)))


def smooth(t):
    return t * t * (3 - 2 * t)


# Figures. Limbs hang straight down when modeled, then every pose is solved from hands and feet.

BONE = dict(hip=(0, .34, 1.2), knee=(0, .34, .78), ankle=(0, .34, .34), shoulder=(0, .74, 2.0),
            elbow=(0, .74, 1.4), hand=(0, .74, .82), neck=(.02, 0, 2.28), waist=(0, 0, 1.2))
SOLE = [(-.26, -.2, 0), (.5, -.2, 0), (-.26, .2, 0), (.5, .2, 0)]


def figure(head=True, props=()):
    """Pivots for a foot unit. Without `head` the head moves with the body, which leaves a node free."""
    pivot('Body', '', BONE['waist'])
    if head:
        pivot('Head', 'Body', BONE['neck'])
    for s, mark in ((1, ' L'), (-1, ' R')):
        for upper, lower, a, z in (('Arm', 'Forearm', 'shoulder', 'elbow'), ('Leg', 'Shin', 'hip', 'knee')):
            p, q = BONE[a], BONE[z]
            pivot(upper + mark, 'Body' if upper == 'Arm' else '', (p[0], p[1] * s, p[2]))
            pivot(lower + mark, upper + mark, (q[0], q[1] * s, q[2]))
    for name in props:
        # Modeled around the world origin, which is the right hand's grip for a weapon.
        pivot(name, '', (0, 0, 0))
    S['figure'] = dict(head=head, props=list(props))
    for ob in S['pivots'].values():
        ob.rotation_mode = 'QUATERNION' if ob['role'] == 'clip' else 'XYZ'


def spot(at, rot=(0, 0, 0), scale=1.):
    turn = Euler([math.radians(v) for v in rot]).to_matrix().to_4x4()
    return Matrix.Translation(at) @ turn @ Matrix.Diagonal((scale, scale, scale, 1))


def limb(top, aim, a, b, pole):
    """Two bones from `top` toward `aim`. Returns both rotations, the middle joint and the miss."""
    way = aim - top
    far = way.length
    reach = min(max(far, abs(a - b) + .02), (a + b) * .999)
    way = way.normalized()
    bend = (pole - way * pole.dot(way)).normalized()
    along = (a * a - b * b + reach * reach) / (2 * reach)
    middle = top + way * along + bend * math.sqrt(max(a * a - along * along, 0))
    turns = []
    for start, stop in ((top, middle), (middle, top + way * reach)):
        down = (stop - start).normalized()
        front = (bend - down * bend.dot(down)).normalized()
        turns.append(Matrix((front, (-down).cross(front), -down)).transposed())
    return turns[0], turns[1], middle, max(0, far - reach)


REST = dict(body=(0, 0, 0, 0, 0, 0), head=(0, 0, 0), left=(0, 0, 0), right=(0, 0, 0), knees=(1, .12, 0),
            elbow_l=(-.35, 1, -.7), elbow_r=(-.45, -1, -.6), size=(1,))


def merged(pose):
    out = dict(REST)
    out.update(S['figure'].get('stand', {}))
    out.update(pose)
    return out


def at_hand(spec, body, world):
    """A hand's target: (node, x, y, z), measured from Body's waist, a prop or the World."""
    base = body if spec[0] == 'Body' else Matrix() if spec[0] == 'World' else world[spec[0]]
    return base @ Vector(spec[1:])


def held(value, body):
    """A prop's x, y, z, roll, pitch, yaw, scale and 1 when it is measured from the body's waist."""
    return (body if value[7] else Matrix()) @ spot(value[:3], value[3:6], max(value[6], TINY))


def between(a, z, mix):
    (p, q, s), (u, v, w) = a.decompose(), z.decompose()
    return Matrix.LocRotScale(p.lerp(u, mix), q.slerp(v, mix), s.lerp(w, mix))


def solve(pose, other=None, mix=0.):
    """World matrices for all nodes of one pose, or of a blend of two."""
    def blend(name):
        a = pose[name]
        z = other[name] if other else a
        return [u + (v - u) * mix for u, v in zip(a, z)]
    waist = Vector(BONE['waist'])
    move = blend('body')
    body = spot(waist + Vector(move[:3]), move[3:])
    world = {'Body': body}
    for name in S['figure']['props']:
        world[name] = held(pose[name], body)
        if other:
            world[name] = between(world[name], held(other[name], body), mix)
    if S['figure']['head']:
        world['Head'] = body @ spot(Vector(BONE['neck']) - waist, blend('head'))
    miss = 0.
    for s, mark, hand, foot, elbow in ((1, ' L', 'hand_l', 'left', 'elbow_l'), (-1, ' R', 'hand_r', 'right', 'elbow_r')):
        a = at_hand(pose[hand], body, world)
        if other:
            a = a.lerp(at_hand(other[hand], body, world), mix)
        top = body @ (Vector((BONE['shoulder'][0], BONE['shoulder'][1] * s, BONE['shoulder'][2])) - waist)
        pole = body.to_3x3() @ Vector(blend(elbow))
        one, two, middle, off = limb(top, a, BONE['shoulder'][2] - BONE['elbow'][2],
                                     BONE['elbow'][2] - BONE['hand'][2], pole)
        # Elbows point backward and knees forward, so the front of an arm is the other way around.
        flip = Matrix.Rotation(math.pi, 3, 'Z')
        world['Arm' + mark] = Matrix.Translation(top) @ (one @ flip).to_4x4()
        world['Forearm' + mark] = Matrix.Translation(middle) @ (two @ flip).to_4x4()
        if pose[hand][0] in S['figure']['props'] and mix == 0:  # Free hands may point anywhere.
            miss = max(miss, off)
        hip = body @ (Vector((BONE['hip'][0], BONE['hip'][1] * s, BONE['hip'][2])) - waist)
        step = blend(foot)
        knees = blend('knees')
        goal = Vector((BONE['ankle'][0] + step[0], BONE['ankle'][1] * s + step[1], BONE['ankle'][2] + step[2]))
        for turn in range(4):
            one, two, middle, off = limb(hip, goal, BONE['hip'][2] - BONE['knee'][2],
                                         BONE['knee'][2] - BONE['ankle'][2], Vector((knees[0], knees[1] * s, knees[2])))
            ankle = middle + two @ Vector((0, 0, BONE['ankle'][2] - BONE['knee'][2]))
            low = min((ankle + two @ Vector((p[0], p[1], p[2] - BONE['ankle'][2]))).z for p in SOLE)
            if low < step[2] or step[2] < .02:
                goal.z += step[2] - low
        world['Leg' + mark] = Matrix.Translation(hip) @ one.to_4x4()
        world['Shin' + mark] = Matrix.Translation(middle) @ two.to_4x4()
    size = max(blend('size')[0], TINY)
    for name in world:
        world[name] = Matrix.Diagonal((size, size, size, 1)) @ world[name]
    S['miss'] = max(S.get('miss', 0), miss)
    return world


def record(frame, world):
    for name in world:
        up = S['pivots'][name].parent.name
        local = (world[up].inverted() if up in world else Matrix()) @ world[name]
        S['solved'].setdefault(name, []).append((frame, local.decompose()))


def reached(name):
    if S['miss'] > .06:
        print(S['id'], name, 'hands miss by', round(S['miss'], 2))


def poses(name, seconds, steps, loop=False, **info):
    """A clip through poses [(seconds, changes from the standing pose)], eased in between."""
    clip(name, seconds, loop, **info)
    steps = [(t, merged(p)) for t, p in steps]
    S['miss'] = 0
    for frame in range(S['now']['end'] - S['now']['start'] + 1):
        t = frame / FPS
        i = max([k for k in range(len(steps)) if steps[k][0] <= t + 1e-6])
        if i + 1 < len(steps):
            mix = smooth(min(1, (t - steps[i][0]) / (steps[i + 1][0] - steps[i][0])))
            world = solve(steps[i][1], steps[i + 1][1], mix)
        else:
            world = solve(steps[i][1])
        record(S['now']['start'] + frame, world)
    reached(name)


def phases(seconds):
    """The phases from 0 to 1 at which a loop of this length needs a pose."""
    count = round(seconds * FPS)
    return [i / count % 1. for i in range(count + 1)]


def cycle(name, seconds, steps, loop=True, **info):
    """A clip with one pose per frame, usually [pose(p) for p in phases(seconds)]."""
    clip(name, seconds, loop, **info)
    S['miss'] = 0
    for i, pose in enumerate(steps):
        record(S['now']['start'] + i, solve(merged(pose)))
    reached(name)


def write_keys(name):
    """Turn the collected keys of one node into its animation."""
    ob = S['pivots'][name]
    ob.animation_data_create()
    ob.animation_data.action = bpy.data.actions.new(name)
    if name in S['solved']:
        last = None
        for frame, (loc, rot, scale) in S['solved'][name]:
            if last and last.dot(rot) < 0:
                rot.negate()
            last = rot
            ob.location, ob.rotation_quaternion, ob.scale = loc, rot, scale
            for prop in ('location', 'rotation_quaternion', 'scale'):
                ob.keyframe_insert(prop, frame=frame)
        return
    rest = ob.location.copy()
    for one in S['clips']:
        mine = [k for k in S['keys'][name] if k[1] == one['name']]
        for channel, prop, still in ((2, 'location', (0, 0, 0)), (3, 'rotation_euler', (0, 0, 0)), (4, 'scale', (1, 1, 1))):
            given = [(k[0], k[channel]) for k in mine if k[channel] is not None] or [(one['start'], still)]
            if given[0][0] > one['start'] + .01:
                given = [(one['start'], given[0][1])] + given
            if given[-1][0] < one['end'] - .01:
                given = given + [(one['end'], given[-1][1])]
            for frame, value in given:
                if channel == 2:
                    ob.location = rest + Vector(value)
                elif channel == 3:
                    ob.rotation_euler = [math.radians(v) for v in value]
                else:
                    ob.scale = value
                ob.keyframe_insert(prop, frame=frame)


def finish(path=None, view=7.):
    """Write all clips onto one timeline with a marker each, set the rest pose and save."""
    scene = bpy.context.scene
    moved = [n for n in S['pivots'] if n in S['keys'] or n in S['solved']]
    for name in moved:
        write_keys(name)
        for layer in S['pivots'][name].animation_data.action.layers:
            for strip in layer.strips:
                for bag in strip.channelbags:
                    for curve in bag.fcurves:
                        for point in curve.keyframe_points:
                            straight = [1 for n, a, z in S['lines'] if n == name and a <= point.co.x <= z]
                            point.interpolation = 'LINEAR' if straight or name in S['solved'] else 'BEZIER'
                            point.handle_left_type = 'AUTO_CLAMPED'
                            point.handle_right_type = 'AUTO_CLAMPED'
                        curve.update()
    for one in S['clips']:
        scene.timeline_markers.new(one['name'], frame=one['start'])
        one['owns'] = [n for n in moved if S['pivots'][n]['role'] == 'clip' or n in one['owns']]
    scene.frame_start = 0
    scene.frame_end = S['clips'][-1]['end'] if S['clips'] else 1
    scene.frame_set(0)
    S['meta']['clips'] = S['clips']
    S['pivots'][S['root']]['unit'] = json.dumps(S['meta'])
    studio(view)
    if path:
        bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)
    print(S['id'], len(S['clips']), 'clips,', len(moved), 'animated nodes,', len(bpy.data.objects), 'objects')


def studio(size):
    """A camera and lights apart from the model."""
    scene = bpy.context.scene
    shed = bpy.data.collections.new('Studio')
    scene.collection.children.link(shed)
    eye = bpy.data.cameras.new('Camera')
    eye.lens = 60
    camera = bpy.data.objects.new('Camera', eye)
    camera.location = Vector((1., -1.1, 1.)) * size * 1.35 + Vector((0, 0, 1))
    camera.rotation_euler = (Vector((0, 0, 1)) - camera.location).to_track_quat('-Z', 'Y').to_euler()
    shed.objects.link(camera)
    scene.camera = camera
    for name, energy, at in (('Sun', 4., (3, -4, 7)), ('Fill', 1.2, (-5, 3, 4))):
        light = bpy.data.lights.new(name, 'SUN')
        light.energy = energy
        lamp = bpy.data.objects.new(name, light)
        lamp.location = at
        lamp.rotation_euler = (-Vector(at)).to_track_quat('-Z', 'Y').to_euler()
        shed.objects.link(lamp)
    world = scene.world or bpy.data.worlds.new('World')
    scene.world = world
    world.color = (.35, .42, .5)
    scene.view_settings.view_transform = 'Standard'
