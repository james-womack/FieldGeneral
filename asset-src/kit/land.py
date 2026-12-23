"""Tiles, edges and loose props. One unit is one tile here, with the ground at zero and the tile centered."""
import random

from kit import *

SWATCH.update({
    'Plains': '9FB077', 'Plains light': 'AEBD87', 'Plains dark': '92A46B', 'Grass': '7F9659', 'Grass light': 'BAC78A',
    'Desert': 'E4D0A4', 'Desert light': 'EFDFBA', 'Desert dark': 'D6BE8D', 'Beach': 'F1E7CB', 'Beach wet': 'D9C9A2', 'Beach light': 'F9F2DD',
    'Asphalt': '737981', 'Asphalt dark': '646A72', 'Asphalt light': '81878F', 'Gravel': 'B7B19C', 'Line': 'E9E4D0',
    'Forest floor': '6E8452', 'Forest dark': '5B7045', 'Fir': '4A6B4E', 'Fir light': '64855E', 'Moss': '86945A', 'Moss light': '9CA868', 'Oak': '5F7F46', 'Oak light': '84A35A', 'Birch leaf': '94AA58', 'Birch leaf light': 'B4C273', 'Birch bark': 'E6E1D3', 'Birch mark': '5F5B55', 'Scree': 'A8A296', 'Pine': '55754D', 'Pine light': '658657', 'Leaf': '6C8B52', 'Leaf light': '7F9E60', 'Bark': '7D6650',
    'Swamp': '8F9069', 'Swamp dark': '7D815C', 'Bog': '5F7B72', 'Bog light': '769086', 'Reed': 'B6AE72', 'Lily': '8FB076',
    'Hill': '9DA768', 'Hill light': 'BEC384', 'Hill dark': '78874C', 'Rock': '8B8780', 'Rock light': 'A8A49A', 'Rock dark': '75726C', 'Snow': 'F4F6F4',
    'Mountain': '8F8A80', 'Earth': 'A58E6A', 'Earth dark': '8E7958', 'Earth light': 'BBA47E',
    'Pavement': 'C2BEB4', 'Pavement light': 'CFCBC2', 'Street': '9A9C9E', 'Wall': 'D8CFBC', 'Wall grey': 'B9BBB8', 'Tile roof': 'A8765F', 'Slate roof': '7D8791', 'Pane': '5C6F7E',
    'Water': '5F9DB4', 'Water light': '78B2C4', 'Water dark': '528FA8', 'Foam': 'D3E6E4', 'Shallow': '8CC2C4', 'Petal': 'F3E3A0', 'Petal pink': 'DDB6B0', 'Cactus': '7E9C6A', 'Log': 'A48A6C',
})
S.update(tiles=[])


def shelf():
    """Start an empty file for tiles. Every tile sits on its own Empty, laid out in rows to look at."""
    unit('terrain', 'Terrain', 1, domain='terrain')
    S['tiles'], S['spread'], S['row'], S['column'] = [], random.Random(7), 0, 0
    return S['spread']


def piece(file, name, **info):
    """Start one variant. `file` groups variants into a GLB."""
    if S['tiles'] and S['tiles'][-1][0] != file or S['column'] == 12:
        S['row'] += 1
        S['column'] = 0
    pivot(name, '', (0, 0, 0), role='tile')
    ob = S['pivots'][name]
    ob.location = (S['column'] * 1.4, -S['row'] * 1.4, 0)
    ob['tile'] = json.dumps(dict(info, file=file))
    S['column'] += 1
    S['tiles'].append((file, name))
    return name


def tint(name, k):
    """A linear color made lighter or darker."""
    c = linear(SWATCH[name])
    return (min(1, c[0] * k), min(1, c[1] * k), min(1, c[2] * k), 1)


def painted():
    """The one material of the ground, colored at its corners."""
    if 'Painted' in S['mats']:
        return S['mats']['Painted']
    m = bpy.data.materials.new('Painted')
    m.use_nodes = True
    shader(m).inputs['Roughness'].default_value = .95
    node = m.node_tree.nodes.new('ShaderNodeVertexColor')
    node.layer_name = 'Color'
    m.node_tree.links.new(node.outputs[0], shader(m).inputs['Base Color'])
    S['mats']['Painted'] = m
    return m


def sheet(name, to, points, faces, colors, flat=False):
    """A mesh with a color for each corner point. It faces up, or outward for `flat` walls."""
    data = bpy.data.meshes.new(name)
    data.from_pydata([Vector(p) for p in points], [], [tuple(f) for f in faces])
    layer = data.color_attributes.new('Color', 'FLOAT_COLOR', 'POINT')
    for i, c in enumerate(colors):
        layer.data[i].color = c
    data.materials.append(painted())
    for poly in data.polygons:
        poly.use_smooth = not flat
    ob = bpy.data.objects.new(fresh(name), data)
    S['collection'].objects.link(ob)
    ob.parent = S['pivots'][to]
    ob['game'] = 1
    return ob


def ground(to, base, spots=(), n=7, rise=(), z=0.):
    """The surface of a tile. `spots` are (x, y, radius, color, strength) and blend into the base, and
    `rise` lists knolls (x, y, radius, height). The border always keeps the plain color at zero height,
    so any two tiles of a terrain join without a seam."""
    points, colors, faces = [], [], []
    c0 = Vector(linear(SWATCH[base]))
    for j in range(n + 1):
        for i in range(n + 1):
            x, y = i / n - .5, j / n - .5
            inside = 0 < i < n and 0 < j < n
            if inside:  # A little off the grid, so that no rows show.
                a = math.sin(i * 12.9 + j * 78.2 + len(S['tiles']) * 3.7) * 43758.5
                a = (a - math.floor(a)) * 2 * math.pi
                x, y = x + math.cos(a) * .22 / n, y + math.sin(a) * .22 / n
            c, h = c0.copy(), 0.
            edge = min(1, max(0, (.5 - max(abs(x), abs(y))) / .16)) if inside else 0
            for sx, sy, r, color, k in spots:
                w = max(0, 1 - ((x - sx) ** 2 + (y - sy) ** 2) / (r * r))
                c = c.lerp(Vector(linear(SWATCH[color])), min(1, w * 1.6) * k * edge)
            for sx, sy, r, top in rise:
                w = max(0, 1 - ((x - sx) ** 2 + (y - sy) ** 2) / (r * r))
                h = max(h, smooth(w) * top * min(1, edge * 1.4))
            points.append((x, y, z + h))
            colors.append(c)
    for j in range(n):
        for i in range(n):
            a = j * (n + 1) + i
            faces += [(a, a + 1, a + n + 2), (a, a + n + 2, a + n + 1)] if (i + j) % 2 else [(a, a + 1, a + n + 1), (a + 1, a + n + 2, a + n + 1)]
    return sheet('Ground', to, points, faces, colors)


def flat(to, outline, color, z=.004, k=1.):
    """A single painted face just above the ground."""
    area = sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(outline, outline[1:] + outline[:1]))
    outline = outline if area > 0 else outline[::-1]
    return sheet('Mark', to, [(x, y, z) for x, y in outline], [tuple(range(len(outline)))], [tint(color, k)] * len(outline))


def blob(x, y, r, n=9, wobble=.25, stretch=1., turn=0.):
    """A round, uneven outline."""
    out = []
    for i in range(n):
        a = 2 * math.pi * i / n
        q = r * (1 + S['spread'].uniform(-wobble, wobble))
        u, v = math.cos(a) * q * stretch, math.sin(a) * q
        out.append((x + u * math.cos(turn) - v * math.sin(turn), y + u * math.sin(turn) + v * math.cos(turn)))
    return out


def stone(to, x, y, r, c='Rock', squash=.7, z=0.):
    """A faceted rock."""
    ran = S['spread']
    n = 6
    a0 = ran.uniform(0, 6)
    rings = []
    for k, (q, h) in enumerate(((1., 0), (.92, .55), (.45, 1))):
        rings += [(x + math.cos(a0 + 2 * math.pi * i / n) * r * q * ran.uniform(.82, 1.12), y + math.sin(a0 + 2 * math.pi * i / n) * r * q * ran.uniform(.82, 1.12),
                   z + r * squash * h * ran.uniform(.88, 1.1)) for i in range(n)]
    faces = [(k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i) for k in range(2) for i in range(n)] + [tuple(range(2 * n, 3 * n))]
    return mesh('Stone', to, rings, faces, c, angle=10)


def blades(to, x, y, count, h, c='Grass', w=.018, lean=.45, spread=.05):
    """A tuft of pointed leaves, visible from both sides."""
    ran = S['spread']
    for i in range(count):
        a = 2 * math.pi * (i + ran.uniform(-.3, .3)) / count
        u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))
        p = Vector((x, y, 0)) + u * ran.uniform(.2, 1) * spread
        top = p + u * h * lean + Vector((0, 0, h * ran.uniform(.75, 1.1)))
        mesh('Blade', to, [p - v * w, p + v * w, p + u * w * 1.2, top], [(0, 1, 3), (1, 2, 3), (2, 0, 3)], c, angle=10)


def luck(low, high):
    return S['spread'].uniform(low, high)


def shade(color, k):
    return tuple(min(1, max(0, v * k)) for v in color[:3]) + (1,)


def trunk(to, x, y, h, r, c='Bark', lean=(0, 0), top=.7):
    """A trunk without caps. The crown hides its end."""
    n, points, colors = 5, [], []
    for z, q, k in ((0, 1.25, .8), (h, top, 1)):
        for i in range(n):
            a = 2 * math.pi * i / n
            points.append((x + lean[0] * z + math.cos(a) * r * q, y + lean[1] * z + math.sin(a) * r * q, z))
            colors.append(tint(c, k))
    sheet('Trunk', to, points, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], colors, flat=True)


def conifer(to, x, y, h, c='Pine', width=.24, tiers=4, n=8, lean=None, bare=.14):
    """Skirts of drooping branches, lighter at their tips. `width` is the radius as a share of the height."""
    lean = lean or (luck(-.05, .05), luck(-.05, .05))
    trunk(to, x, y, h * (bare + .1), h * .035, lean=lean)
    points, faces, colors, own = [], [], [], luck(.86, 1.1)
    for k in range(tiers):
        low = bare + (.8 - bare) * (k / tiers) ** .92
        high = min(1, low + (1 - bare) * 1.75 / tiers) if k < tiers - 1 else 1
        r = h * width * (1 - k / tiers) ** .8 * luck(.92, 1.08)
        a0, base = luck(0, 6), len(points)
        for i in range(2 * n):
            a = a0 + math.pi * i / n
            q, z = (r * luck(.9, 1.12), h * (low - .012)) if i % 2 == 0 else (r * .74, h * (low + .035))
            points.append((x + lean[0] * z + math.cos(a) * q, y + lean[1] * z + math.sin(a) * q, z))
            colors.append(tint(c + ' light', 1.06 * own) if i % 2 == 0 else tint(c, .95 * own))
        for z, q in ((high, .92 if k < tiers - 1 else 1.12), (low + .07, .55)):
            points.append((x + lean[0] * h * z, y + lean[1] * h * z, h * z))
            colors.append(tint(c, q * own))
        for i in range(2 * n):
            a, b = base + i, base + (i + 1) % (2 * n)
            faces.append((a, b, base + 2 * n))
            if k == 0:  # Only the lowest skirt can be seen from below.
                faces.append((b, a, base + 2 * n + 1))
    sheet('Needles', to, points, faces, colors, flat=True)


G = (1 + 5 ** .5) / 2
ICO = [Vector(v).normalized() for v in ((-1, G, 0), (1, G, 0), (-1, -G, 0), (1, -G, 0), (0, -1, G), (0, 1, G), (0, -1, -G), (0, 1, -G), (G, 0, -1), (G, 0, 1), (-G, 0, -1), (-G, 0, 1))]
ICO_FACES = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
             (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]


def clump(name, to, at, r, c, fine=False, rough=.12, light=None, dark=.72):
    """An uneven faceted lump, darker below and lighter on top: a crown, a bush or a boulder. `r` has three radii."""
    points, faces = list(ICO), list(ICO_FACES)
    if fine:
        middle, split = {}, []

        def half(a, b):
            key = (min(a, b), max(a, b))
            if key not in middle:
                middle[key] = len(points)
                points.append(((points[a] + points[b]) / 2).normalized())
            return middle[key]
        for a, b, d in faces:
            ab, bd, da = half(a, b), half(b, d), half(d, a)
            split += [(a, ab, da), (b, bd, ab), (d, da, bd), (ab, bd, da)]
        faces = split
    turn = Euler((luck(0, 6), luck(0, 6), luck(0, 6))).to_matrix()
    low, high = Vector(tint(c, dark)), Vector(tint(light or c, 1.08))
    out, colors = [], []
    for p in points:
        p = turn @ p * luck(1 - rough, 1 + rough)
        out.append((at[0] + p.x * r[0], at[1] + p.y * r[1], at[2] + p.z * r[2]))
        colors.append(shade(low.lerp(high, smooth(min(1, max(0, .5 + p.z * .6)))), luck(.95, 1.05)))
    return sheet(name, to, out, faces, colors, flat=True)


def broadleaf(to, x, y, h, c='Oak', width=.27, lobes=3, lean=None):
    """A round crown of one large and several smaller lumps."""
    lean = lean or (luck(-.08, .08), luck(-.08, .08))
    trunk(to, x, y, h * .5, h * .042, lean=lean)
    r = h * width
    x, y = x + lean[0] * h * .6, y + lean[1] * h * .6
    clump('Leaves', to, (x, y, h * .68), (r, r, h * .29), c, fine=True, light=c + ' light')
    a0 = luck(0, 6)
    for i in range(lobes):
        a = a0 + 2 * math.pi * i / lobes + luck(-.3, .3)
        q = r * luck(.6, .74)
        clump('Leaves', to, (x + math.cos(a) * r * .6, y + math.sin(a) * r * .6, h * luck(.42, .56)), (q, q, q * .95), c, light=c + ' light')


def birch(to, x, y, h, lean=None):
    """A slim tree with a pale, marked trunk and an airy crown."""
    lean = lean or (luck(-.1, .1), luck(-.1, .1))
    trunk(to, x, y, h * .72, h * .028, 'Birch bark', lean=lean, top=.55)
    for i in range(4):  # Dark marks on all sides.
        z, a = h * (.1 + .09 * i), i * 1.9
        v, w = Vector((math.cos(a), math.sin(a), 0)) * h * .036, Vector((-math.sin(a), math.cos(a), 0)) * h * .016
        o = Vector((x + lean[0] * z, y + lean[1] * z, z)) + v
        up = Vector((0, 0, h * .011))
        sheet('Mark', to, [o - w - up, o + w - up, o + w + up, o - w + up], [(0, 1, 2, 3)], [tint('Birch mark', 1)] * 4, flat=True)
    for z, q, d in ((.56, .115, .06), (.66, .14, .04), (.8, .12, .025), (.92, .08, 0)):
        a = luck(0, 6)
        clump('Leaves', to, (x + lean[0] * h * z + math.cos(a) * d * h, y + lean[1] * h * z + math.sin(a) * d * h, h * z), (h * q, h * q, h * q * .9), 'Birch leaf', light='Birch leaf light', dark=.8)


def bush(to, x, y, r, c='Oak', z=0.):
    a = luck(0, 6)
    clump('Bush', to, (x, y, z + r * .5), (r, r * .9, r * .8), c, light=c + ' light')
    clump('Bush', to, (x + math.cos(a) * r * .8, y + math.sin(a) * r * .8, z + r * .3), (r * .62, r * .62, r * .55), c, light=c + ' light')


def boulder(to, x, y, r, c='Rock', z=0., tall=.75, light='Rock light'):
    clump('Boulder', to, (x, y, z + r * tall * .45), (r, r * .85, r * tall), c, rough=.16, light=light, dark=.8)


def lay_log(to, a, z, r, c='Log'):
    """A fallen trunk with cut ends and two stubs."""
    a, z = Vector(a), Vector(z)
    cyl('Log', to, a, z, r, 'Bark', r2=r * .75, n=7)
    way = (z - a).normalized()
    cyl('Log end', to, a - way * .002, a + way * .004, r * .8, c, n=7)
    for t, q in ((.45, 1), (.7, -1)):
        p = a.lerp(z, t)
        cyl('Stub', to, p, p + Vector((-way.y * q, way.x * q, .7)) * r * 2.6, r * .3, 'Bark', r2=r * .12, n=4)


def noise(x, y, seed):
    """Smooth values from -1 to 1."""
    out = 0
    for i, f in enumerate((5.3, 9.7, 17.)):
        a = seed * 2.399 + i * 1.7
        out += math.sin((x * math.cos(a) + y * math.sin(a)) * f + seed * (i + 1.3)) * math.sin((y * math.cos(a * 1.3) - x * math.sin(a * 1.3)) * f * .9 + seed) / (1 + i * .7)
    return max(-1, min(1, out * .8))


def relief(to, n, height, paint, border, flat, jitter=.2):
    """Ground from a height function. `paint(x, y, z, normal)` gives colors, except for the border, which keeps one."""
    points = []
    for j in range(n + 1):
        for i in range(n + 1):
            x, y = i / n - .5, j / n - .5
            if 0 < i < n and 0 < j < n:
                x, y = x + luck(-jitter, jitter) / n, y + luck(-jitter, jitter) / n
                points.append(Vector((x, y, height(x, y))))
            else:
                points.append(Vector((x, y, 0)))
    faces = []
    for j in range(n):
        for i in range(n):
            a = j * (n + 1) + i
            b, c, d = a + 1, a + n + 2, a + n + 1
            # The diagonal that follows ridges and gullies.
            if abs(points[a].z - points[c].z) < abs(points[b].z - points[d].z):
                faces += [(a, b, c), (a, c, d)]
            else:
                faces += [(a, b, d), (b, c, d)]
    edge = tint(border, 1)

    def on_border(p):
        return max(abs(p.x), abs(p.y)) > .4999
    if flat:
        out, colors = [], []
        for f in faces:
            a, b, c = (points[v] for v in f)
            m, normal = (a + b + c) / 3, (b - a).cross(c - a).normalized()
            color = paint(m.x, m.y, m.z, normal)
            out += [a, b, c]
            colors += [edge if on_border(p) else color for p in (a, b, c)]
        return sheet('Ground', to, out, [(i, i + 1, i + 2) for i in range(0, len(out), 3)], colors, flat=True)
    colors = []
    for p in points:
        e = .01
        normal = Vector((height(p.x - e, p.y) - height(p.x + e, p.y), height(p.x, p.y - e) - height(p.x, p.y + e), 2 * e)).normalized()
        colors.append(edge if on_border(p) else paint(p.x, p.y, p.z, normal))
    return sheet('Ground', to, points, faces, colors)


def lifted(make, to, x, y, z, *rest, **more):
    """Put a plant that starts at zero onto a slope."""
    before = set(S['pivots'][to].children)
    make(to, x, y, *rest, **more)
    for ob in S['pivots'][to].children:
        if ob not in before:
            ob.location.z += z


def save_shelf(path=None):
    """Finish the file. Tiles have no clips."""
    S['meta']['clips'] = []
    S['pivots'][S['root']]['unit'] = json.dumps(S['meta'])
    studio(6.)
    print('terrain', len(S['tiles']), 'pieces,', len(bpy.data.objects), 'objects')
