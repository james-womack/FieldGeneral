"""Tiles, edges and loose props. One unit is one tile here, with the ground at zero and the tile centered."""
import random

from kit import *

SWATCH.update({
    'Plains': '9FB077', 'Plains light': 'AEBD87', 'Plains dark': '92A46B', 'Grass': '7F9659', 'Grass light': 'BAC78A',
    'Desert': 'E4D0A4', 'Desert light': 'EFDFBA', 'Desert dark': 'D6BE8D', 'Beach': 'F1E7CB', 'Beach wet': 'D9C9A2', 'Beach light': 'F9F2DD',
    'Asphalt': '737981', 'Asphalt dark': '646A72', 'Asphalt light': '81878F', 'Gravel': 'B7B19C', 'Line': 'E9E4D0',
    'Forest floor': '7E935F', 'Forest dark': '6F8553', 'Pine': '55754D', 'Pine light': '658657', 'Leaf': '6C8B52', 'Leaf light': '7F9E60', 'Bark': '7D6650',
    'Swamp': '8F9069', 'Swamp dark': '7D815C', 'Bog': '5F7B72', 'Bog light': '769086', 'Reed': 'B6AE72', 'Lily': '8FB076',
    'Hill': 'A3A56C', 'Hill light': 'CDC78F', 'Hill dark': '7F844D', 'Rock': '918B80', 'Rock light': 'ABA598', 'Rock dark': '777268', 'Snow': 'F4F6F4',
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


def pine(to, x, y, h, c='Pine'):
    r = h * .33
    cyl('Trunk', to, (x, y, 0), (x, y, h * .25), h * .055, 'Bark', n=5)
    turn = S['spread'].uniform(0, 1)
    for z0, z1, q, shade in ((.16, .62, 1, c), (.42, .84, .76, c), (.66, 1, .5, c + ' light')):
        lathe('Needles', to, (x, y, h * z0), (0, 0, 1), [(0, r * q), (h * (z1 - z0), .004)], shade, n=6, turn=turn, angle=10)


def tree(to, x, y, h, c='Leaf'):
    ran = S['spread']
    cyl('Trunk', to, (x, y, 0), (x, y, h * .5), h * .06, 'Bark', n=5)
    r = h * .32
    for dx, dy, z, q, shade in ((0, 0, .62, 1, c), (.5, .25, .5, .62, c), (-.2, -.45, .74, .66, c + ' light')):
        a = ran.uniform(0, 6)
        px, py = dx * math.cos(a) - dy * math.sin(a), dx * math.sin(a) + dy * math.cos(a)
        ball('Leaves', to, (x + px * r, y + py * r, h * z), (r * q, r * q, r * q * .85), shade, n=6, rows=3, angle=10)


def bush(to, x, y, r, c='Leaf', z=0.):
    ball('Bush', to, (x, y, z + r * .35), (r, r * .9, r * .75), c, n=7, rows=3, low=-.45, angle=10)
    ball('Bush', to, (x + r * .75, y + r * .3, z + r * .2), (r * .6, r * .6, r * .5), c, n=6, rows=3, low=-.35, angle=10)


def save_shelf(path=None):
    """Finish the file. Tiles have no clips."""
    S['meta']['clips'] = []
    S['pivots'][S['root']]['unit'] = json.dumps(S['meta'])
    studio(6.)
    print('terrain', len(S['tiles']), 'pieces,', len(bpy.data.objects), 'objects')
