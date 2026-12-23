"""Terrain: tiles with several looks each, their edges, and the loose props scattered over them."""
from land import *

ran = shelf()


def open_ground(file, terrain, count, base, light, dark, extra=None, weights=(4, 4, 3, 3, 2), n=7):
    """Variants of flat ground with soft patches of light and dark."""
    for k in range(count):
        to = piece(file, f'{file}-{k + 1}', terrain=terrain, kind='ground', weight=weights[k % len(weights)], turns=4)
        spots = [(ran.uniform(-.3, .3), ran.uniform(-.3, .3), ran.uniform(.16, .34), (light, dark)[(i + k) % 2], ran.uniform(.55, .95)) for i in range(3 + k % 2)]
        ground(to, base, spots, n=n)
        if extra:
            extra(to, k)


def fringe(file, terrain, color, count=2):
    """An uneven lip that lies on the neighboring tile, so that two terrains do not meet in a ruled line.
    It belongs to the +X side."""
    for k in range(count):
        to = piece(file, f'{file}-fringe-{k + 1}', terrain=terrain, kind='fringe', weight=1, turns=1)
        n = 9
        outer = [(.5 + (0 if i in (0, n) else ran.uniform(.012, .075)), i / n - .5) for i in range(n + 1)]
        points, faces = [], []
        for x, y in outer:
            points += [(.5, y, .002), (x, y, .002)]
        for i in range(n):
            a = 2 * i
            faces.append((a, a + 1, a + 3, a + 2))
        sheet('Fringe', to, points, faces, [tint(color, 1)] * len(points))


def tufts(to, k):
    # Every second tile has some grass of its own, near the edges.
    for i in range((0, 2, 0, 3, 1)[k]):
        a = ran.uniform(0, 6.28)
        blades(to, math.cos(a) * .4, math.sin(a) * .4, 4, .045, 'Grass' if i % 2 else 'Grass light', w=.012, spread=.02)


open_ground('plains', 'Plains', 5, 'Plains', 'Plains light', 'Plains dark', tufts)
fringe('plains', 'Plains', 'Plains')


def ripples(to, k):
    """Low dunes drawn as light crests. They stay inside the tile and away from its border."""
    turn = (.35, -.3, .1, .5, -.1)[k]
    for i in range((3, 2, 4, 2, 3)[k]):
        y0 = -.33 + i * (.66 / max(1, (3, 2, 4, 2, 3)[k] - 1)) + ran.uniform(-.04, .04)
        half, bend, upper, lower = ran.uniform(.14, .27), ran.uniform(.02, .05), [], []
        x0 = ran.uniform(-.12, .12)
        for s in range(6):
            u = -1 + s * .4
            x, y = x0 + u * half, y0 + bend * math.sin(u * 2.6)
            thick = .016 * (1 - u * u) + .001
            upper.append((x, y + thick))
            lower.append((x, y - thick))
        for shade, dy in (('Desert dark', -.012), ('Desert light', 0)):
            pts = [(x * math.cos(turn) - (y + dy) * math.sin(turn), x * math.sin(turn) + (y + dy) * math.cos(turn)) for x, y in lower + upper[::-1]]
            flat(to, pts, shade, .003 if dy else .005)


open_ground('desert', 'Desert', 5, 'Desert', 'Desert light', 'Desert dark', ripples)
fringe('desert', 'Desert', 'Desert')

# Roads lie on the ground of the land around them, so one set serves plains and desert.
# `sides` tells which edges they reach at rest: east (+X), south, west, north (+Y in Blender).
HALF, RIM = .25, .285
SHAPES = dict(single=(0, 0, 0, 0), end=(1, 0, 0, 0), straight=(1, 0, 1, 0), corner=(1, 1, 0, 0), tee=(1, 1, 1, 0), cross=(1, 1, 1, 1))


def arc(cx, cy, r, a0, a1, n):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def road_outline(shape, w):
    e, q = .5, .5 - w
    if shape == 'single':
        return arc(0, 0, w + .06, 0, 345, 15)
    if shape == 'end':
        return [(e, -w), (e, w), (.02, w)] + arc(.02, 0, w, 100, 260, 8) + [(.02, -w)]
    if shape == 'straight':
        return [(e, -w), (e, w), (-e, w), (-e, -w)]
    if shape == 'corner':
        # Around the corner of the tile between east and south.
        return arc(e, -e, e - w, 90, 180, 5) + arc(e, -e, e + w, 180, 90, 9)
    if shape == 'tee':
        return [(e, w), (-e, w), (-e, -w)] + arc(-e, -e, q, 90, 0, 3)[1:] + arc(e, -e, q, 180, 90, 3)
    return arc(e, e, q, 270, 180, 3) + arc(-e, e, q, 0, -90, 3) + arc(-e, -e, q, 90, 0, 3) + arc(e, -e, q, 180, 90, 3)


def dash(to, x, y, a, size=.09, w=.011):
    u, v = Vector((math.cos(a), math.sin(a))) * size / 2, Vector((-math.sin(a), math.cos(a))) * w
    p = Vector((x, y))
    flat(to, [tuple(p - u - v), tuple(p + u - v), tuple(p + u + v), tuple(p - u + v)], 'Line', .009)


def fill(to, outline, color, z):
    """A face for outlines that are not convex, cut into triangles."""
    from mathutils.geometry import tessellate_polygon
    area = sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(outline, outline[1:] + outline[:1]))
    outline = outline if area > 0 else outline[::-1]
    points = [Vector((x, y, 0)) for x, y in outline]
    faces = []
    for a, b, c in tessellate_polygon([points]):
        up = (points[b] - points[a]).cross(points[c] - points[a]).z
        if abs(up) > 1e-9:
            faces.append((a, b, c) if up > 0 else (a, c, b))
    sheet('Road', to, [(x, y, z) for x, y in outline], faces, [tint(color, 1)] * len(outline))


def crack(to, x, y, a, size, color='Asphalt dark', z=.0085):
    """A jagged line with one branch."""
    points = [(0, 0), (.3, .06), (.55, -.05), (1, .04)]
    for i in range(3):
        (u0, v0), (u1, v1) = points[i], points[i + 1]
        w = .012 * (1 - i * .25)
        pts = [(u0, v0 - w), (u1, v1 - w * .7), (u1, v1 + w * .7), (u0, v0 + w)]
        flat(to, [(x + (u * math.cos(a) - v * math.sin(a)) * size, y + (u * math.sin(a) + v * math.cos(a)) * size) for u, v in pts], color, z)


for shape in SHAPES:
    for k in range(3 if shape == 'straight' else 2):
        to = piece('road', f'road-{shape}-{k + 1}', terrain='Road', kind='path', shape=shape, sides=SHAPES[shape], weight=(3, 1, 1)[k], turns=1)
        fill(to, road_outline(shape, RIM), 'Gravel', .003)
        fill(to, road_outline(shape, HALF), 'Asphalt', .006)
        if k == 1:
            flat(to, blob(.06, -.1, .09, wobble=.2), 'Asphalt light' if shape in ('corner', 'cross') else 'Asphalt dark', .0078)
            crack(to, -.12, .1, .5, .18)
        if k == 2:
            crack(to, -.3, -.17, .2, .2)
            crack(to, .1, .16, -.3, .16)
        # The dashes keep the same rhythm across every edge.
        if shape == 'corner':
            for a in (99, 117, 135, 153, 171):
                r = math.radians(a)
                dash(to, .5 + math.cos(r) * .5, -.5 + math.sin(r) * .5, r + math.pi / 2, .08)
        else:
            for i, (dx, dy) in enumerate(((1, 0), (0, -1), (-1, 0), (0, 1))):
                if SHAPES[shape][i]:
                    for d in ((.1, .3, .5) if shape == 'straight' else (.3,)):
                        if d < .5:
                            dash(to, dx * d, dy * d, math.atan2(dy, dx))

CORNERS = [(1, 1), (-1, 1), (-1, -1), (1, -1)]


def corners(k, count=4):
    """The corners of the tile in a different order for every variant. Tall things stand only there: a vehicle
    fills the middle strip in either direction."""
    out = CORNERS[k % 4:] + CORNERS[:k % 4]
    return out[:count]


def beach(to, k):
    for i in range(2 + k % 2):
        y0, half, bend = -.3 + i * .28 + ran.uniform(-.04, .04), ran.uniform(.2, .36), ran.uniform(.015, .04)
        line = [(-half + half * .4 * s, y0 + bend * math.sin(s * 1.4 + k)) for s in range(6)]
        flat(to, [(x, y - .008) for x, y in line] + [(x, y + .008) for x, y in line[::-1]], 'Beach wet', .003)
    if k == 1:  # A starfish.
        x, y = .33, -.3
        flat(to, [(x + math.cos(a * math.pi / 5) * (.045 if a % 2 else .018), y + math.sin(a * math.pi / 5) * (.045 if a % 2 else .018)) for a in range(10)], 'Petal pink', .006)
    if k == 3:
        stone(to, .39, .36, .06, 'Rock light')
        stone(to, .32, .41, .035, 'Rock light')
    if k == 4:  # One leaning palm in a corner.
        base, top = Vector((.42, .42, 0)), Vector((.36, .37, .34))
        cyl('Palm', to, base, (base + top) / 2 + Vector((.02, .02, 0)), .02, 'Bark', r2=.016, n=5)
        cyl('Palm', to, (base + top) / 2 + Vector((.02, .02, 0)), top, .016, 'Bark', r2=.012, n=5)
        for a in range(6):
            u = Vector((math.cos(a * 1.047), math.sin(a * 1.047), 0))
            v = Vector((-u.y, u.x, 0)) * .024
            mid, end = top + u * .075 + Vector((0, 0, .03)), top + u * .15 - Vector((0, 0, .03))
            mesh('Palm leaf', to, [top, mid - v, mid + v, end, top - Vector((0, 0, .008)), mid - Vector((0, 0, .012))], [(0, 1, 2), (1, 3, 2), (4, 2, 5), (4, 5, 1), (5, 2, 3), (5, 3, 1)], 'Leaf light' if a % 2 else 'Leaf', angle=10)


open_ground('beach', 'Beach', 5, 'Beach', 'Beach light', 'Beach wet', beach, weights=(4, 3, 4, 2, 1))


def swamp(to, k):
    for i, (sx, sy) in enumerate(corners(k, 2 + k % 2)):
        x, y = sx * ran.uniform(.22, .3), sy * ran.uniform(.22, .3)
        turn = ran.uniform(0, 3)
        r = ran.uniform(.1, .15)
        state = ran.getstate()
        flat(to, blob(x, y, r + .018, n=9, wobble=.12, stretch=1.25, turn=turn), 'Swamp dark', .003)
        ran.setstate(state)
        flat(to, blob(x, y, r, n=9, wobble=.12, stretch=1.25, turn=turn), 'Bog', .005)
        flat(to, blob(x + .02, y + .02, r * .45, n=7, wobble=.2, stretch=1.3, turn=turn), 'Bog light', .007)
        for q in range(2):
            a = ran.uniform(0, 6)
            flat(to, blob(x + math.cos(a) * r * .6, y + math.sin(a) * r * .6, .022, n=6, wobble=.1), 'Lily', .009)
        blades(to, sx * .41, sy * .41, 4, .15, 'Reed', w=.009, lean=.25, spread=.04)
        blades(to, sx * .43, sy * .34, 3, .1, 'Grass', w=.012, lean=.4, spread=.03)
    if k in (1, 3):  # A dead tree.
        x, y = (-.41, .4) if k == 1 else (.4, -.41)
        cyl('Dead tree', to, (x, y, 0), (x * .96, y, .24), .026, 'Bark', r2=.012, n=5)
        cyl('Dead branch', to, (x * .97, y, .14), (x * .78, y * .92, .23), .011, 'Bark', r2=.004, n=4)
        cyl('Dead branch', to, (x * .96, y, .2), (x * 1.08, y * 1.05, .3), .009, 'Bark', r2=.004, n=4)
    if k == 2:
        cyl('Log', to, (.2, -.42, .02), (.42, -.36, .025), .026, 'Log', n=6)


open_ground('swamp', 'Swamp', 5, 'Swamp', 'Lily', 'Swamp dark', swamp, n=5)


def forest(to, k):
    """Trees in the corners, brush along the edges."""
    for i, (sx, sy) in enumerate(corners(k, (4, 3, 4, 3, 4, 2)[k])):
        x, y = sx * ran.uniform(.37, .41), sy * ran.uniform(.37, .41)
        big = ran.uniform(.36, .5)
        if (i + k) % 3:
            pine(to, x, y, big, 'Pine')
            if i < 3:
                pine(to, x - sx * .02, y - sy * ran.uniform(.12, .15), big * .62, 'Pine')
        else:
            tree(to, x, y, big * .9)
            if i < 3:
                bush(to, x - sx * .13, y + sy * .01, .042, 'Leaf')
    if k in (1, 3, 5):
        sx, sy = corners(k)[3]
        cyl('Log', to, (sx * .28, sy * .42, .022), (sx * .44, sy * .34, .026), .026, 'Log', n=6)
        cyl('Stump', to, (sx * .41, sy * .22, 0), (sx * .41, sy * .22, .045), .032, 'Bark', r2=.027, n=6)
        stone(to, sx * .26, sy * .36, .03)


open_ground('forest', 'Forest', 6, 'Forest floor', 'Plains dark', 'Forest dark', forest, weights=(4, 4, 4, 3, 3, 1), n=6)


def rolling(file, terrain, count, base, light, dark, tops, extra, n=8):
    """Ground with knolls near its corners and a level middle."""
    for k in range(count):
        to = piece(file, f'{file}-{k + 1}', terrain=terrain, kind='ground', weight=(4, 4, 3, 3, 2)[k], turns=4)
        rise, spots = [], [(ran.uniform(-.2, .2), ran.uniform(-.2, .2), .25, dark, .5)]
        for i, (sx, sy) in enumerate(corners(k, tops[k % len(tops)])):
            x, y = sx * ran.uniform(.3, .34), sy * ran.uniform(.3, .34)
            rise.append((x, y, ran.uniform(.21, .26), ran.uniform(.12, .17)))
            spots += [(x + .05, y + .05, .17, light, .95), (x - .09, y - .1, .12, dark, .7)]
        ground(to, base, spots, n=n, rise=rise)
        extra(to, k, rise)


def hill(to, k, rise):
    for i, (x, y, r, h) in enumerate(rise):
        if (i + k) % 2:
            stone(to, x * 1.1, y * 1.1, .035, 'Rock light', z=h * .55)
        else:
            blades(to, x, y, 5, .06, 'Grass light', w=.012, spread=.03)
    sx, sy = corners(k)[3]
    blades(to, sx * .4, sy * .4, 5, .06, 'Grass', w=.012, spread=.03)
    if k in (0, 3):
        bush(to, sx * .37, sy * .42, .045, 'Leaf light')


rolling('hill', 'Hill', 5, 'Hill', 'Hill light', 'Hill dark', (3, 4, 2, 3, 3), hill)


def peak(to, x, y, r, h, snow=True):
    """A faceted summit with a snow cap."""
    n, a0 = 7, ran.uniform(0, 6)
    rows = ((1, 0), (.8, .34), (.46, .68), (.1, 1))
    rings = []
    for q, z in rows:
        rings.append([(x + math.cos(a0 + 2 * math.pi * i / n) * r * q * ran.uniform(.72, 1.2), y + math.sin(a0 + 2 * math.pi * i / n) * r * q * ran.uniform(.72, 1.2), h * z * (ran.uniform(.82, 1.16) if 0 < z < 1 else 1)) for i in range(n)])
    # The foot stays inside the tile.
    rings[0] = [(max(-.495, min(.495, px)), max(-.495, min(.495, py)), pz) for px, py, pz in rings[0]]
    for k in range(3):
        color = 'Snow' if k == 2 and snow else ('Rock dark', 'Rock', 'Rock light')[k]
        mesh('Peak', to, rings[k] + rings[k + 1], [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)] + ([tuple(range(n, 2 * n))] if k == 2 else []), color, angle=10)


def mountain(to, k):
    for i, (sx, sy) in enumerate(corners(k, (3, 2, 4, 3, 2)[k])):
        big = ran.uniform(.34, .48) if i < 2 else ran.uniform(.18, .28)
        x, y = sx * ran.uniform(.3, .33), sy * ran.uniform(.3, .33)
        peak(to, x, y, .19, big, i < 2)
        # A lower shoulder beside it, along the edge.
        peak(to, x * .5 if i % 2 else x * 1.18, y * 1.18 if i % 2 else y * .45, .12, big * .42, False)
    sx, sy = corners(k)[3]
    if k in (1, 4):
        stone(to, sx * .36, sy * .36, .07, 'Rock')
        stone(to, sx * .26, sy * .41, .04, 'Rock light')
        pine(to, sx * .43, sy * .25, .2, 'Pine')


for k in range(5):
    to = piece('mountain', f'mountain-{k + 1}', terrain='Mountain', kind='ground', weight=(4, 3, 3, 3, 2)[k], turns=4)
    ground(to, 'Mountain', [(ran.uniform(-.25, .25), ran.uniform(-.25, .25), .3, ('Rock light', 'Rock dark')[i % 2], .7) for i in range(3)], n=6)
    mountain(to, k)


def house(to, x, y, w, d, h, wall, roof, along=True):
    box('House', to, (x, y, h / 2), (w, d, h), wall, 0)
    o, top = .014, h + min(w, d) * .42
    if along is None:
        box('Flat roof', to, (x, y, h + .006), (w + .016, d + .016, .014), roof, 0)
        box('Roof hatch', to, (x + w * .18, y - d * .1, h + .028), (w * .3, d * .3, .035), 'Wall grey', 0)
    elif along:
        a, b = [[(px, y - d / 2 - o, h), (px, y, top), (px, y + d / 2 + o, h)] for px in (x - w / 2 - o, x + w / 2 + o)]
        mesh('Roof', to, a + b, [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], roof, angle=10)
    else:
        a, b = [[(x - w / 2 - o, py, h), (x, py, top), (x + w / 2 + o, py, h)] for py in (y - d / 2 - o, y + d / 2 + o)]
        mesh('Roof', to, a + b, [(2, 1, 0), (3, 4, 5), (1, 4, 3, 0), (2, 5, 4, 1), (0, 3, 5, 2)], roof, angle=10)
    floors = max(1, round(h / .085))
    for f in range(floors):
        z = h * (f + .55) / floors
        for s in (-1, 1):
            for q in (-.24, .24):
                for c, u, out in (((x + s * (w / 2 + .002), y + q * d, z), (0, s * d * .1, 0), 0), ((x + q * w, y + s * (d / 2 + .002), z), (-s * w * .1, 0, 0), 0)):
                    c, u, v = Vector(c), Vector(u), Vector((0, 0, .017))
                    mesh('Pane', to, [c - u - v, c + u - v, c + u + v, c - u + v], [(0, 1, 2, 3)], 'Pane', angle=10)


HOUSES = [
    [(.2, .19, .17, 'Wall', 'Tile roof', True), (.19, .2, .3, 'Wall grey', 'Slate roof', None), (.2, .18, .15, 'Wall', 'Slate roof', False), None],
    [(.19, .19, .33, 'Wall', 'Street', None), (.2, .18, .16, 'Wall grey', 'Tile roof', True), None, (.18, .2, .2, 'Wall', 'Tile roof', False)],
    [(.2, .2, .18, 'Wall grey', 'Tile roof', False), (.18, .19, .17, 'Wall', 'Tile roof', True), (.19, .19, .25, 'Wall', 'Slate roof', None), (.17, .19, .15, 'Wall grey', 'Slate roof', False)],
    [(.2, .2, .36, 'Wall grey', 'Slate roof', None), None, (.2, .2, .28, 'Wall', 'Street', None), (.2, .18, .16, 'Wall', 'Tile roof', True)],
    [(.2, .18, .17, 'Wall', 'Slate roof', True), (.2, .18, .16, 'Wall', 'Tile roof', True), None, None],
]
for k, rows in enumerate(HOUSES):
    to = piece('urban', f'urban-{k + 1}', terrain='Urban', kind='ground', weight=(4, 3, 3, 3, 2)[k], turns=4)
    ground(to, 'Pavement', [(ran.uniform(-.2, .2), ran.uniform(-.2, .2), .25, 'Pavement light', .6)], n=4)
    # Streets cross in the middle, and lead on into the next block.
    cross = [(-.5, -.13), (-.13, -.13), (-.13, -.5), (.13, -.5), (.13, -.13), (.5, -.13), (.5, .13), (.13, .13), (.13, .5), (-.13, .5), (-.13, .13), (-.5, .13)]
    sheet('Street', to, [(x, y, .003) for x, y in cross], [(0, 1, 10, 11), (1, 4, 7, 10), (4, 5, 6, 7), (2, 3, 4, 1), (10, 7, 8, 9)], [tint('Street', 1)] * 12)
    for i, row in enumerate(rows):
        sx, sy = CORNERS[i]
        if row:
            w, d, h, wall, roof, along = row
            flat(to, [(sx * .36 + a * .125, sy * .36 + b * .125) for a, b in CORNERS], 'Pavement light', .003)
            house(to, sx * .375, sy * .375, w, d, h, wall, roof, along)
        else:
            flat(to, [(sx * .36 + a * .125, sy * .36 + b * .125) for a, b in CORNERS], 'Plains dark', .003)
            tree(to, sx * .4, sy * .4, .26, 'Leaf')
            bush(to, sx * .29, sy * .42, .035, 'Leaf')

# Edges where land meets land. Those later in `spread` lie under.
for file, terrain, color in (('forest', 'Forest', 'Forest floor'), ('hill', 'Hill', 'Hill'), ('swamp', 'Swamp', 'Swamp'), ('mountain', 'Mountain', 'Mountain')):
    fringe(file, terrain, color)

# Water. Its origin is at the surface. The shore climbs to the land inside the water tile, and `sides` tells
# where more water or a bridge follows. East and south at rest, as for roads.
WET, SHORE = .07, ((0, .07, 'Beach wet'), (.045, .004, 'Beach'), (.06, 0, 'Foam'), (.085, 0, 'Foam'), (.12, 0, 'Shallow'), (.21, 0, 'Water'), (9, 0, 'Water'))


def shore(d):
    """Height and color at a distance from the land."""
    for (d0, z0, c0), (d1, z1, c1) in zip(SHORE, SHORE[1:]):
        if d <= d1:
            k = (d - d0) / (d1 - d0)
            return z0 + (z1 - z0) * k, Vector(linear(SWATCH[c0])).lerp(Vector(linear(SWATCH[c1])), k)


SEA = dict(pond=(0, 0, 0, 0), end=(1, 0, 0, 0), straight=(1, 0, 1, 0), corner=(1, 1, 0, 0), tee=(1, 1, 1, 0), open=(1, 1, 1, 1))
LINES = [0, .045, .06, .085, .12, .21]


def water(to, sides, k):
    axis = sorted([-.5 + d for d in LINES] + [.5 - d for d in LINES] + [0])
    if all(sides):
        axis = [-.5, -.3, -.1, .1, .3, .5]
    points, colors, faces, n = [], [], [], len(axis)
    phase = k * 2.1
    for y in axis:
        for x in axis:
            gaps = [g for g, open_ in zip((.5 - x, .5 + y, .5 + x, .5 - y), sides) if not open_]
            calm = min(1, (.5 - max(abs(x), abs(y))) * 9)
            # Rounded where two shores meet.
            near = sorted(g for g in gaps if g < .21)
            d = 9 if not gaps else min(gaps)
            if len(near) >= 2:
                d = max(0, .21 - math.hypot(.21 - near[0], .21 - near[1]))
            if d < .2:  # An uneven line. Nothing moves at the border of the tile.
                along = min(1, max(0, .5 - abs(y if min(abs(.5 - x), abs(.5 + x)) < min(abs(.5 - y), abs(.5 + y)) else x)) * 5)
                wave = .5 + .5 * math.sin((x - y) * 14 + phase)
                d = max(0, d - .03 * along * wave * min(1, d * 20))
            z, c = shore(d)
            if d >= .21 and calm > 0:
                w = .5 + .5 * math.sin(x * 9 + phase) * math.cos(y * 8 - phase)
                c = c.lerp(Vector(linear(SWATCH['Water dark' if w < .5 else 'Water light'])), abs(w - .5) * 1.1 * calm)
            points.append((x, y, z))
            colors.append(c)
    for j in range(n - 1):
        for i in range(n - 1):
            a = j * n + i
            faces.append((a, a + 1, a + n + 1, a + n))
    sheet('Water', to, points, faces, colors)


def crest(to, x, y, size):
    line = [(x + (i / 4 - .5) * size, y + math.sin(i * math.pi / 4) * size * .16) for i in range(5)]
    flat(to, [(px, py - .001 - .007 * math.sin(i * math.pi / 4)) for i, (px, py) in enumerate(line)] + [(px, py + .001) for px, py in line[::-1]], 'Foam', .004)


for name, sides in SEA.items():
    for k in range(5 if name == 'open' else 2):
        to = piece('water', f'water-{name}-{k + 1}', terrain='Water', kind='water', sides=sides, weight=(4, 4, 3, .5, .3)[k] if name == 'open' else 1, turns=4 if name == 'open' else 1)
        water(to, sides, k)
        for i in range((1, 2, 0, 1, 1)[k] if name == 'open' else k):
            crest(to, ran.uniform(-.15, .15), -.16 + i * .3, ran.uniform(.1, .16))
        if name == 'open' and k == 3:  # Rocks that break the surface.
            stone(to, .36, .36, .055, 'Rock dark', z=-.015)
            stone(to, .42, .28, .03, 'Rock', z=-.01)
        if name == 'open' and k == 4:
            for x, y in ((.34, -.38), (.4, -.3), (.27, -.42)):
                flat(to, blob(x, y, .03, n=7, wobble=.08), 'Lily', .005)
        if name in ('pond', 'end') and k == 1:
            for x, y in ((-.2, .22), (-.14, .27)):
                flat(to, blob(x, y, .026, n=7, wobble=.08), 'Lily', .005)

# A corner of land that touches the water only at one point, between east and south at rest.
for k in range(2):
    to = piece('water', f'water-point-{k + 1}', terrain='Water', kind='point', weight=1, turns=1)
    points, colors, faces, m = [(.5, -.5, WET)], [Vector(linear(SWATCH['Beach wet']))], [], 6
    for r in LINES[1:6]:
        for i in range(m + 1):
            a = math.pi / 2 + math.pi / 2 * i / m
            d = r + (.012 * math.sin(i * 2 + k * 2) if 0 < i < m and r < .2 else 0)
            z, c = shore(r)
            points.append((.5 + math.cos(a) * d, -.5 + math.sin(a) * d, z + .0015))
            colors.append(c)
    faces = [(0, 1 + i, 2 + i) for i in range(m)]
    for q in range(4):
        for i in range(m):
            a = 1 + q * (m + 1) + i
            faces.append((a, a + m + 1, a + m + 2, a + 1))
    sheet('Point', to, points, faces, colors)


def wall(to, columns, rows, out, tones, rim):
    """An uneven step of one level that faces +X. It has no relief at its ends, so any two join."""
    points, colors, faces = [], [], []
    for j in range(rows + 1):
        z = -.3 * j / rows
        for i in range(columns + 1):
            y = -.5 + i / columns
            free = 0 < i < columns
            deep = 0 if not free or j == 0 else ran.uniform(.25, 1) * out * (.55 + .45 * j / rows)
            lift = ran.uniform(-.3, .3) * .3 / rows if free and 0 < j < rows else 0
            points.append((.5 + deep, y + (ran.uniform(-.3, .3) / columns if free and j else 0), z + lift))
    n = columns + 1
    for j in range(rows):
        for i in range(columns):
            a = j * n + i
            for tri in ((a, a + n, a + n + 1), (a, a + n + 1, a + 1)):
                shade = tones[ran.randrange(len(tones))] if 0 < i < columns - 1 else tones[0]
                base = len(points)
                faces.append((base, base + 1, base + 2))
                for v in tri:
                    points.append(points[v])
                    colors.append(tint(shade, 1))
    points = points[n * (rows + 1):]
    faces = [tuple(v - n * (rows + 1) for v in f) for f in faces]
    sheet('Step', to, points, faces, colors, flat=True)
    # A worn rim on top.
    pts = []
    for i in range(9):
        pts += [(.5, -.5 + i / 8, .003), (.5 - (.012 if i in (0, 8) else ran.uniform(.015, .04)), -.5 + i / 8, .003)]
    sheet('Rim', to, pts, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(8)], [tint(rim, 1)] * len(pts))


for k in range(3):
    to = piece('slopes', f'bank-{k + 1}', kind='bank', terrain='', weight=(3, 3, 2)[k], turns=1)
    wall(to, 8, 2, .05, ('Earth', 'Earth', 'Earth light', 'Earth dark'), 'Earth light')
    for i in range(k + 1):
        y = ran.uniform(-.38, .38)
        if (i + k) % 2:
            stone(to, .55, y, .035, 'Rock light', z=-.3)
        else:
            blades(to, .55, y, 4, .06, 'Grass', w=.012, spread=.02)
            for ob in S['pivots'][to].children:
                if ob.name.startswith('Blade') and 'low' not in ob:
                    ob.location.z -= .3
                    ob['low'] = 1
for k in range(3):
    to = piece('slopes', f'cliff-{k + 1}', kind='cliff', terrain='', weight=(3, 3, 2)[k], turns=1)
    wall(to, 7, 3, .075, ('Rock', 'Rock', 'Rock light', 'Rock dark'), 'Rock light')

# Bridges run along X at rest. Several side by side make a wide one, so the rails are pieces of their own.
for k in range(2):
    to = piece('bridge', f'bridge-deck-{k + 1}', kind='deck', terrain='Bridge', weight=(3, 1)[k], turns=1)
    box('Deck', to, (0, 0, -.028), (1, 1, .05), 'Wall grey', 0)
    flat(to, [(-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5)], 'Pavement', 0)
    flat(to, [(-.5, -.25), (.5, -.25), (.5, .25), (-.5, .25)], 'Asphalt', .004)
    for x in (-.48, 0, .48):
        flat(to, [(x - .008, -.5), (x + .008, -.5), (x + .008, .5), (x - .008, .5)], 'Street', .005)
    for x in (-.3, -.1, .1, .3):
        dash(to, x, 0, 0)
    if k:
        crack(to, -.25, .12, .4, .16)
to = piece('bridge', 'bridge-pier-1', kind='pier', terrain='Bridge', weight=1, turns=1)
box('Beam', to, (0, 0, -.068), (.12, .94, .035), 'Rock', 0)
for y in (-.36, .36):
    # Long enough for a deck three levels above the water.
    lathe('Pier', to, (0, y, -1.0), (0, 0, 1), [(0, .055), (.94, .045)], 'Wall grey', n=8, angle=10)
to = piece('bridge', 'bridge-rail-1', kind='rail', terrain='Bridge', weight=1, turns=1)
box('Curb', to, (.485, 0, .012), (.03, 1, .024), 'Wall grey', 0)
box('Rail', to, (.485, 0, .078), (.014, 1, .012), 'Wall', 0)
for i in range(5):
    box('Rail post', to, (.485, -.4 + i * .2, .045), (.014, .02, .06), 'Wall', 0)

# Loose props. The game places, turns and scales them.
P = dict(terrain='', kind='prop')
for k, (count, h, c) in enumerate(((5, .06, 'Grass'), (7, .05, 'Grass light'), (4, .085, 'Grass'))):
    blades(piece('props', f'grass-{k + 1}', scale=(.8, 1.3), **P), 0, 0, count, h, c, w=.012, spread=.025)
for k, c in enumerate(('Petal', 'Petal pink')):
    to = piece('props', f'flower-{k + 1}', scale=(.8, 1.2), **P)
    blades(to, 0, 0, 3, .035, 'Grass', w=.01, spread=.02)
    for x, y, z in ((.02, .01, .055), (-.025, .015, .045), (.0, -.03, .05)):
        cyl('Stem', to, (x, y, 0), (x, y, z), .003, 'Grass', n=3)
        ball('Petals', to, (x, y, z), (.014, .014, .008), c, n=5, rows=2)
for k, r in enumerate((.035, .05, .028)):
    to = piece('props', f'stone-{k + 1}', scale=(.7, 1.3), **P)
    stone(to, 0, 0, r, 'Rock light' if k != 1 else 'Rock')
    if k == 2:
        stone(to, .045, .02, r * .7, 'Rock light')
for k, c in enumerate(('Leaf', 'Pine light')):
    bush(piece('props', f'bush-{k + 1}', scale=(.8, 1.25), **P), 0, 0, .05, c)
to = piece('props', 'cactus-1', scale=(.8, 1.2), **P)
cyl('Cactus', to, (0, 0, 0), (0, 0, .11), .018, 'Cactus', r2=.014, n=6)
ball('Cactus', to, (0, 0, .11), .015, 'Cactus', n=6, rows=3)
for s, z in ((1, .05), (-1, .065)):
    cyl('Cactus arm', to, (0, 0, z), (0, s * .035, z), .009, 'Cactus', n=5)
    cyl('Cactus arm', to, (0, s * .035, z - .004), (0, s * .035, z + .035), .01, 'Cactus', r2=.006, n=5)
to = piece('props', 'cactus-2', scale=(.8, 1.2), **P)
ball('Cactus', to, (0, 0, .022), (.032, .032, .03), 'Cactus', n=7, rows=3, low=-.7)
ball('Cactus', to, (.04, .02, .014), (.02, .02, .02), 'Cactus', n=6, rows=3, low=-.7)
ball('Cactus flower', to, (0, 0, .052), .01, 'Petal pink', n=5, rows=2)
to = piece('props', 'brush-1', scale=(.8, 1.3), **P)
blades(to, 0, 0, 6, .05, 'Reed', w=.008, lean=.9, spread=.015)
to = piece('props', 'crack-1', scale=(.8, 1.3), **P)
crack(to, -.08, 0, 0, .16, 'Desert dark', .004)
to = piece('props', 'tracks-1', scale=(1, 1), **P)
# Old tire marks, faint enough to read as wear.
for y in (.035, -.035):
    for i in range(6):
        flat(to, [(-.15 + i * .05, y - .011), (-.12 + i * .05, y - .011), (-.112 + i * .05, y + .011), (-.142 + i * .05, y + .011)], 'Earth light', .0045)

for k in range(2):
    to = piece('props', f'log-{k + 1}', scale=(.8, 1.1), **P)
    cyl('Log', to, (-.07, 0, .018), (.07, .01, .02), .02, 'Log', n=6)
    if k:
        cyl('Branch', to, (.01, 0, .02), (.03, .045, .045), .008, 'Log', n=4)
to = piece('props', 'mushroom-1', scale=(.8, 1.2), **P)
for x, y, h in ((0, 0, .035), (.03, .015, .025)):
    cyl('Stalk', to, (x, y, 0), (x, y, h), .005, 'Snow', n=4)
    ball('Cap', to, (x, y, h), (.015, .015, .012), 'Tile roof', n=6, rows=3, low=0)
for k, c in enumerate(('Snow', 'Petal pink')):
    to = piece('props', f'shell-{k + 1}', scale=(.8, 1.2), **P)
    lathe('Shell', to, (0, 0, .008), (1, .3, .1), [(0, .014), (.02, .01), (.035, .002)], c, n=6, angle=10)
to = piece('props', 'reed-1', scale=(.8, 1.2), **P)
blades(to, 0, 0, 6, .12, 'Reed', w=.008, lean=.25, spread=.03)
to = piece('props', 'lamp-1', scale=(.95, 1.05), **P)
cyl('Lamp post', to, (0, 0, 0), (0, 0, .15), .006, 'Pane', n=5)
ball('Lamp', to, (0, 0, .155), .014, 'Petal', n=6, rows=4)
to = piece('props', 'barrel-1', scale=(.9, 1.1), **P)
cyl('Barrel', to, (0, 0, 0), (0, 0, .045), .017, 'Slate roof', n=7)
box('Box', to, (.04, .012, .016), (.032, .032, .032), 'Log', 0)

SCATTER = [
    ('Plains', (1, 4), {'grass-1': 5, 'grass-2': 5, 'grass-3': 3, 'flower-1': 1.2, 'flower-2': .8, 'stone-1': 1, 'stone-3': 1, 'bush-1': .7, 'tracks-1': .3}),
    ('Desert', (0, 3), {'stone-1': 3, 'stone-2': 1.5, 'stone-3': 3, 'cactus-1': 1, 'cactus-2': 1.2, 'brush-1': 2.5, 'crack-1': 1.5, 'tracks-1': .3}),
    ('Road', (0, 2), {'grass-1': 3, 'grass-2': 3, 'stone-1': 1, 'stone-3': 2}),
    ('Forest', (1, 4), {'grass-1': 4, 'grass-3': 4, 'bush-1': 2, 'bush-2': 2, 'mushroom-1': 1.5, 'log-1': .7, 'stone-1': 1}),
    ('Swamp', (1, 3), {'reed-1': 5, 'grass-3': 3, 'log-2': 1, 'stone-1': .7}),
    ('Beach', (0, 3), {'shell-1': 3, 'shell-2': 3, 'stone-3': 2, 'log-2': .7, 'brush-1': 1.5}),
    ('Hill', (1, 3), {'grass-1': 4, 'grass-2': 4, 'stone-1': 2, 'stone-2': 1, 'flower-1': 1}),
    ('Mountain', (0, 2), {'stone-1': 3, 'stone-2': 3, 'stone-3': 2, 'grass-2': 1}),
    ('Urban', (0, 2), {'lamp-1': 3, 'barrel-1': 1.5, 'grass-1': 1}),
]
# Where two of these meet, the one further left spreads its fringe over the other.
S['meta'].update(scatter=SCATTER, level=.3, water=-.07, spread=['Forest', 'Hill', 'Plains', 'Swamp', 'Mountain', 'Desert', 'Beach', 'Urban'])
save_shelf()
