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


def palm(to, x, y, h):
    """A bent trunk with broad fronds, leaning toward the middle."""
    spots = [Vector((x - .1 * t * t * h, y - .08 * t * t * h, h * t)) for t in (0, .35, .7, 1)]
    for i, (a, b) in enumerate(zip(spots, spots[1:])):
        cyl('Palm', to, a, b, .034 - .006 * i, 'Bark', r2=.028 - .005 * i, n=6)
    top = spots[-1]
    for i in range(8):
        a = i * math.pi / 4 + .2
        u, long = Vector((math.cos(a), math.sin(a), 0)), (.27, .22)[i % 2]
        v = Vector((-u.y, u.x, 0)) * .045
        ridge = [top + u * long * t + Vector((0, 0, z)) for t, z in ((0, .01), (.45, .07), (.8, .01), (1.05, -.09))]
        down = Vector((0, 0, .028))
        points = [ridge[0], ridge[1] - v - down, ridge[1], ridge[1] + v - down, ridge[2] - v * .8 - down, ridge[2], ridge[2] + v * .8 - down, ridge[3]]
        faces = [(0, 1, 2), (0, 2, 3), (1, 4, 5, 2), (2, 5, 6, 3), (4, 7, 5), (5, 7, 6)]
        colors = [tint('Oak', .85)] + [tint('Leaf light', q) for q in (.85, 1.1, .85, .9, 1.15, .9, 1.1)]
        sheet('Frond', to, points + points, faces + [tuple(n + 8 for n in f[::-1]) for f in faces], colors + [shade(c, .7) for c in colors], flat=True)
    for i in range(3):
        a = i * 2.1
        ball('Coconut', to, top + Vector((math.cos(a) * .035, math.sin(a) * .035, -.025)), .024, 'Bark', n=5, rows=3)


def beach(to, k):
    for i in range(2 + k % 2):
        y0, half, bend = -.3 + i * .28 + ran.uniform(-.04, .04), ran.uniform(.2, .36), ran.uniform(.015, .04)
        line = [(-half + half * .4 * s, y0 + bend * math.sin(s * 1.4 + k)) for s in range(6)]
        flat(to, [(x, y - .008) for x, y in line] + [(x, y + .008) for x, y in line[::-1]], 'Beach wet', .003)
    if k == 1:  # A starfish.
        x, y = .33, -.3
        flat(to, [(x + math.cos(a * math.pi / 5) * (.045 if a % 2 else .018), y + math.sin(a * math.pi / 5) * (.045 if a % 2 else .018)) for a in range(10)], 'Petal pink', .006)
    if k == 3:
        boulder(to, .38, .36, .11)
        boulder(to, .25, .42, .06)
    if k == 4:  # One leaning palm in a corner.
        palm(to, .39, .39, .86)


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
        blades(to, sx * .41, sy * .41, 5, .26, 'Reed', w=.012, lean=.25, spread=.04)
        blades(to, sx * .43, sy * .34, 3, .16, 'Grass', w=.015, lean=.4, spread=.04)
    if k in (1, 3):  # A dead tree.
        x, y = (-.41, .4) if k == 1 else (.4, -.41)
        cyl('Dead tree', to, (x, y, 0), (x * .95, y, .62), .042, 'Bark', r2=.016, n=6)
        for z, dx, dy, up, r in ((.3, -.2, -.1, .17, .018), (.42, .1, .16, .2, .015), (.52, -.12, .1, .2, .012)):
            sx, sy = (1 if x > 0 else -1), (1 if y > 0 else -1)
            cyl('Dead branch', to, (x * .97, y, z), (x * .97 + dx * sx, y + dy * sy * .6, z + up), r, 'Bark', r2=.004, n=4)
    if k == 2:
        lay_log(to, (.12, -.43, .04), (.46, -.3, .045), .042)


open_ground('swamp', 'Swamp', 5, 'Swamp', 'Lily', 'Swamp dark', swamp, n=5)


def turned(points, k):
    """Places after k quarter turns, so that variants do not line up."""
    a = (k % 4) * math.pi / 2
    return [(x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a)) for x, y in points]


# Trees stand around an uneven clearing. The tallest are in the corners: seen from a diagonal, a tree there covers
# the feet of a unit in the middle but not its head.
ROUND = [(.36, .35), (-.34, .37), (-.37, -.35), (.35, -.36), (.42, .05), (-.03, .42), (-.41, -.02), (.05, -.41), (.41, .19), (-.19, .41), (-.41, -.2), (.18, -.41)]


def grove(to, rows):
    """Trees as (place in ROUND, kind, height), a little off their places."""
    for i, kind, h in rows:
        x, y = ROUND[i]
        x, y = x + ran.uniform(-.025, .025), y + ran.uniform(-.025, .025)
        room = .60 - max(abs(x), abs(y))
        if kind in ('Pine', 'Fir'):
            conifer(to, x, y, h, kind, width=min(.27, room / h / 1.1), tiers=4 if h > .75 else 3, n=6 if h > .75 else 5)
        elif kind == 'Birch':
            birch(to, x, y, h, lean=(-x * .15, -y * .15) if h < .9 else (0, 0))
        else:
            broadleaf(to, x, y, h, kind, width=min(.3, room / h / 1.32), lobes=3 if h > .75 else 2)


def undergrowth(to, k, count):
    for i in range(count):
        a, r = 2.4 * i + k * 1.1, ran.uniform(.2, .33)
        x, y = math.cos(a) * r, math.sin(a) * r
        if i % 3 == 0:
            bush(to, x, y, ran.uniform(.045, .065), ('Oak', 'Moss')[i % 2])
        else:
            blades(to, x, y, 4, ran.uniform(.07, .12), ('Grass', 'Grass light')[i % 2], w=.013, spread=.03)


WOODS = [
    # Dense conifers.
    [(0, 'Pine', 1.12), (1, 'Fir', 1.24), (2, 'Pine', 1.02), (3, 'Fir', 1.14), (4, 'Fir', .82), (5, 'Pine', .9), (6, 'Pine', .78), (7, 'Fir', .86), (8, 'Pine', .56), (10, 'Fir', .6)],
    # Broad-leaved.
    [(0, 'Oak', 1.02), (1, 'Leaf', .92), (2, 'Oak', 1.1), (3, 'Leaf', 1.0), (4, 'Leaf', .72), (5, 'Oak', .8), (7, 'Oak', .7)],
    # Mixed.
    [(0, 'Fir', 1.2), (1, 'Oak', .98), (2, 'Pine', 1.08), (3, 'Leaf', .92), (4, 'Oak', .74), (5, 'Pine', .84), (6, 'Fir', .9), (7, 'Pine', .7), (11, 'Fir', .5)],
    # A few giants.
    [(0, 'Fir', 1.32), (2, 'Fir', 1.28), (3, 'Oak', 1.16), (5, 'Pine', .6), (6, 'Fir', .7), (1, 'Pine', .8), (4, 'Leaf', .58)],
    # Young growth around one older tree.
    [(0, 'Pine', .8), (1, 'Pine', 1.05), (2, 'Leaf', .82), (3, 'Fir', .92), (4, 'Pine', .62), (5, 'Fir', .56), (6, 'Pine', .68), (7, 'Pine', .6), (8, 'Fir', .44), (9, 'Pine', .46), (10, 'Fir', .5), (11, 'Pine', .42)],
    # A fallen trunk.
    [(0, 'Oak', 1.04), (1, 'Pine', 1.14), (2, 'Fir', 1.0), (4, 'Pine', .82), (5, 'Leaf', .74), (6, 'Pine', .74)],
    # Rocks.
    [(0, 'Pine', 1.16), (1, 'Fir', .96), (3, 'Pine', 1.08), (4, 'Fir', .78), (5, 'Pine', .86), (7, 'Fir', .7), (9, 'Pine', .52)],
    # Birches.
    [(0, 'Birch', 1.04), (1, 'Birch', .94), (2, 'Birch', 1.1), (3, 'Birch', .98), (4, 'Birch', .84), (6, 'Birch', .9), (7, 'Birch', .8), (5, 'Birch', .76)],
    # Birches with dark firs.
    [(0, 'Birch', 1.1), (1, 'Fir', 1.2), (2, 'Birch', 1.0), (3, 'Fir', 1.02), (4, 'Fir', .72), (5, 'Birch', .86), (6, 'Fir', .8), (7, 'Birch', .82)],
]


def forest(to, k):
    grove(to, WOODS[k])
    undergrowth(to, k, (4, 6, 4, 9, 4, 5, 5, 6, 5)[k])
    if k == 5:
        lay_log(to, (.17, -.42, .045), (.46, -.18, .05), .045)
        cyl('Stump', to, (.42, -.43, 0), (.42, -.43, .1), .06, 'Bark', r2=.05, n=7)
        cyl('Stump top', to, (.42, -.43, .1), (.42, -.43, .104), .042, 'Log', n=7)
    if k == 6:
        for x, y, r in ((-.37, -.38, .15), (-.24, -.42, .08), (-.43, -.21, .09), (.33, .24, .06)):
            boulder(to, x, y, r)
    if k == 3:
        boulder(to, -.3, .3, .05, 'Rock', light='Moss')


ran.seed(41)
open_ground('forest', 'Forest', 9, 'Forest floor', 'Moss', 'Forest dark', forest, weights=(4, 4, 5, 2, 2, 2, 2, 2, 2), n=5)


def reach(x, y, spurs, power, seed):
    """Distance from the middle, strength of the spur in this direction, and the distance to the foot. The foot is
    uneven and round, and only spurs run out into the corners of the tile."""
    r = max(math.hypot(x, y), 1e-6)
    a = math.atan2(y, x)
    spur = min(1, sum(k * max(0, math.cos(a - math.radians(at))) ** power for at, k in spurs))
    foot = .475 + .025 * math.sin(3 * a + seed) + .17 * spur
    return r, spur, min(foot, .499 / max(abs(x) / r, abs(y) / r))


def high_ground(file, terrain, weights, make):
    """Tiles that rise to a level place in the middle. `make` returns its height."""
    for k, weight in enumerate(weights):
        ran.seed(f'{file} {k}')
        to = piece(file, f'{file}-{k + 1}', terrain=terrain, kind='ground', weight=weight, turns=4)
        ob = S['pivots'][to]
        ob['tile'] = json.dumps(dict(json.loads(ob['tile']), stand=make(to, k)))


def swell(top, lobes, seed, steps=0):
    """A rounded hill. `lobes` are (direction in degrees, strength) of its spurs."""
    def height(x, y):
        r, spur, end = reach(x, y, lobes, 3, seed)
        t = min(1, max(0, (end - r) / (end - .2)))
        if steps:
            t = min(1, (math.floor(t * steps) + smooth(min(1, t * steps % 1 * 2.2))) / steps)
        full = smooth(t) ** (1.05 - .5 * spur)
        return top * full * (1 + .12 * noise(x, y, seed) * t * (1 - t) * 4) + .006 * noise(x * 1.5, y * 1.5, seed) * t
    return height


HILLS = [
    dict(top=.22, lobes=((20, .9), (200, .6))),
    dict(top=.27, lobes=((100, 1), (330, .7))),
    dict(top=.19, lobes=((60, 1), (150, 1), (270, .8))),
    dict(top=.25, lobes=((240, 1), (50, .4))),
    dict(top=.24, lobes=((10, 1), (120, .5)), steps=3),
    dict(top=.28, lobes=((180, .9), (300, .9))),
    dict(top=.2, lobes=((45, .8), (225, .8))),
]


def hill(to, k):
    look = HILLS[k]
    top, height = look['top'], swell(**look, seed=k + 2)
    base, light, dark, bare = (Vector(tint(c, 1)) for c in ('Hill', 'Hill light', 'Hill dark', 'Earth light'))

    def paint(x, y, z, normal):
        c = base.lerp(light, smooth(min(1, max(0, z / top))) * .85)
        steep = smooth(min(1, max(0, (1 - normal.z) * 4.5)))
        c = c.lerp(bare if k in (3, 4) else dark, steep * .55)
        return shade(c, 1 + .07 * noise(x * 2, y * 2, k + 9))
    relief(to, 12, height, paint, 'Hill', False)

    def put(make, x, y, *rest, sink=.02, **more):
        lifted(make, to, x, y, height(x, y) - sink, *rest, **more)
    for x, y in turned(((.3, .27), (-.33, .16), (.08, -.37)), k):
        put(blades, x, y, 4, ran.uniform(.07, .1), 'Grass light' if k % 2 else 'Grass', sink=.004, w=.013, spread=.03)
    if k in (1, 5):  # Rock breaking through the slope.
        for x, y, r in ((-.33, -.3, .1), (-.22, -.36, .06), (-.38, -.18, .055)):
            put(boulder, x, y, r)
    if k in (0, 4):
        for x, y, r in ((.36, -.32, .07), (-.3, .36, .055)):
            put(bush, x, y, r, 'Moss')
    if k == 2:
        put(broadleaf, -.36, .36, .72, 'Oak', width=.27, lobes=1)
    if k == 3:
        for x, y, h in ((.38, .36, .66), (.41, .2, .46)):
            put(conifer, x, y, h, 'Pine', width=.22, tiers=3, n=5)
    if k == 6:
        put(boulder, .37, -.36, .085)
        put(bush, .25, -.4, .055, 'Moss')
    return top


high_ground('hill', 'Hill', (4, 4, 3, 2, 3, 2, 3), hill)


def massif(look, seed):
    """A mountain with a small level place in the middle. `ridges` are (direction, strength) and make a slope full,
    between them it falls away into gullies. `horns` are rocks beside the summit: (x, y, radius, height)."""
    top, steps = look['top'], look.get('steps')

    def height(x, y):
        r, ridge, end = reach(x, y, look['ridges'], 6, seed)
        rim = .22 + .02 * math.sin(5 * math.atan2(y, x) + seed * 2) + .07 * ridge
        t = min(1, max(0, (end - r) / (end - rim)))
        if steps and t < 1:
            t = .35 * t + .65 * (math.floor(t * steps) + smooth(min(1, t * steps % 1 * 2))) / steps
        rough = noise(x * 1.6, y * 1.6, seed)
        z = top * t ** (1.35 - .5 * ridge + .3 * rough)
        z += .07 * rough * min(1, 4 * t * (1 - t)) * min(1, t * 3)
        for hx, hy, size, high in look.get('horns', ()):
            d = math.hypot(x - hx, y - hy) / size
            if d < 1:
                rise = high * (1 - d) ** .9 * (1 + .3 * rough * d)
                # Nothing of it reaches the summit or the border.
                if rise > top:
                    rise = top + (rise - top) * min(1, max(0, (r - .19) / .12))
                z = max(z, rise * min(1, max(0, (.5 - max(abs(x), abs(y))) / .21)))
        return z if r > .2 else top + .01 * rough * min(1, r / .1)
    return height


PEAKS = [
    # Twin peak with a saddle.
    dict(top=.58, ridges=((40, 1), (220, 1), (125, .5)), horns=((.27, .24, .42, 1.12), (-.28, -.23, .38, .95))),
    # A long ridge.
    dict(top=.55, ridges=((8, 1), (188, 1)), horns=((.31, .08, .36, .86), (-.32, -.06, .34, .78))),
    # A broken crag.
    dict(top=.6, ridges=((80, .7), (170, .6), (300, .9)), horns=((-.24, .28, .36, 1.12), (.05, .31, .24, 1.0), (-.32, .02, .26, .9)), rocks=7),
    # Terraces.
    dict(top=.6, ridges=((60, .8), (235, .8), (330, .5)), steps=3, horns=((.26, -.27, .36, .94),)),
    # Pines low down.
    dict(top=.55, ridges=((110, 1), (235, 1), (10, .5)), horns=((-.2, .29, .4, 1.02), (.1, .32, .3, .84)), pines=1),
    # A single high shoulder above a long scree slope.
    dict(top=.64, ridges=((135, 1), (45, .7), (225, .7)), horns=((-.26, .26, .46, 1.15),), rocks=5),
    # A broad dome between gullies, without a peak.
    dict(top=.62, ridges=((45, 1), (135, .9), (225, 1), (315, .9)), rocks=3),
    # A hollow below a wall of rock.
    dict(top=.55, ridges=((80, .8), (200, .8), (315, .8)), horns=((.3, .17, .38, 1.08), (.3, -.12, .28, .86), (.08, .32, .3, .88)), pines=2),
]


def mountain(to, k):
    look = PEAKS[k]
    top, height = look['top'], massif(look, k + 1)
    tones = {c: Vector(tint(c, 1)) for c in ('Mountain', 'Rock', 'Rock light', 'Rock dark', 'Scree', 'Snow', 'Moss')}

    def paint(x, y, z, normal):
        spot = noise(x * 3, y * 3, k + 5)
        if z > max(.84, top + .16) - .03 * spot and normal.z > .2:
            return shade(tones['Snow'], 1)
        steep = min(1, max(0, (.8 - normal.z) / .5))
        c = tones['Rock light'].lerp(tones['Rock dark'], smooth(steep))
        if math.hypot(x, y) < .27 + .08 * spot and steep < .4:  # Worn stone and gravel on the summit.
            c = tones['Rock'].lerp(tones['Scree'], .5 + .5 * spot)
        if z < top * .42 and steep < .75:
            c = c.lerp(tones['Scree' if spot > -.1 else 'Moss' if 'pines' in look else 'Mountain'], .75)
        return shade(c, 1 + .1 * spot + ran.uniform(-.05, .05))
    relief(to, 18, height, paint, 'Mountain', True, jitter=.26)
    # Fallen rock at the foot.
    for i in range(look.get('rocks', 2)):
        a, q = 2.4 * i + k * 1.7, ran.uniform(.52, .58)
        x, y = max(-.44, min(.44, math.cos(a) * q)), max(-.44, min(.44, math.sin(a) * q))
        boulder(to, x, y, ran.uniform(.035, .075), z=height(x, y) - .02)
    if 'pines' in look:
        for (x, y), h in zip(turned(((.41, -.4), (.43, -.26), (.28, -.43)), look['pines']), (.52, .4, .44)):
            lifted(conifer, to, x, y, height(x, y) - .03, h, 'Fir', width=.22, tiers=3, n=5)
    return top


high_ground('mountain', 'Mountain', (3, 3, 3, 3, 3, 3, 2, 3), mountain)
ran.seed(7)


def house(to, x, y, w, d, h, wall, roof, along=True):
    box('House', to, (x, y, h / 2), (w, d, h), wall, 0)
    o, top = .018, h + min(w, d) * .55
    if along is None:
        box('Flat roof', to, (x, y, h + .006), (w + .016, d + .016, .014), roof, 0)
        box('Roof hatch', to, (x + w * .18, y - d * .1, h + .028), (w * .3, d * .3, .035), 'Wall grey', 0)
    elif along:
        a, b = [[(px, y - d / 2 - o, h), (px, y, top), (px, y + d / 2 + o, h)] for px in (x - w / 2 - o, x + w / 2 + o)]
        mesh('Roof', to, a + b, [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], roof, angle=10)
    else:
        a, b = [[(x - w / 2 - o, py, h), (x, py, top), (x + w / 2 + o, py, h)] for py in (y - d / 2 - o, y + d / 2 + o)]
        mesh('Roof', to, a + b, [(2, 1, 0), (3, 4, 5), (1, 4, 3, 0), (2, 5, 4, 1), (0, 3, 5, 2)], roof, angle=10)
    floors = max(1, round(h / .17))
    for f in range(floors):
        z = h * (f + .55) / floors
        for s in (-1, 1):
            for q in (-.24, .24):
                for c, u, out in (((x + s * (w / 2 + .002), y + q * d, z), (0, s * d * .1, 0), 0), ((x + q * w, y + s * (d / 2 + .002), z), (-s * w * .1, 0, 0), 0)):
                    c, u, v = Vector(c), Vector(u), Vector((0, 0, .036))
                    mesh('Pane', to, [c - u - v, c + u - v, c + u + v, c - u + v], [(0, 1, 2, 3)], 'Pane', angle=10)


# A cottage is a little taller than a soldier with its roof, a block up to four floors.
HOUSES = [
    [(.23, .22, .34, 'Wall', 'Tile roof', True), (.22, .23, .7, 'Wall grey', 'Slate roof', None), (.23, .21, .3, 'Wall', 'Slate roof', False), None],
    [(.22, .22, .78, 'Wall', 'Street', None), (.23, .21, .32, 'Wall grey', 'Tile roof', True), None, (.21, .23, .42, 'Wall', 'Tile roof', False)],
    [(.23, .23, .36, 'Wall grey', 'Tile roof', False), (.21, .22, .32, 'Wall', 'Tile roof', True), (.22, .22, .56, 'Wall', 'Slate roof', None), (.2, .22, .3, 'Wall grey', 'Slate roof', False)],
    [(.23, .23, .86, 'Wall grey', 'Slate roof', None), None, (.23, .23, .6, 'Wall', 'Street', None), (.23, .21, .34, 'Wall', 'Tile roof', True)],
    [(.23, .21, .34, 'Wall', 'Slate roof', True), (.23, .21, .3, 'Wall', 'Tile roof', True), None, None],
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
            broadleaf(to, sx * .37, sy * .37, .84, 'Leaf', width=.21, lobes=2, lean=(0, 0))
            bush(to, sx * .29, sy * .43, .055, 'Moss')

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
box('Rail', to, (.485, 0, .16), (.018, 1, .018), 'Wall', 0)
for i in range(5):
    box('Rail post', to, (.485, -.4 + i * .2, .085), (.018, .026, .14), 'Wall', 0)

# Loose props. The game places, turns and scales them.
P = dict(terrain='', kind='prop')
for k, (count, h, c) in enumerate(((5, .075, 'Grass'), (7, .06, 'Grass light'), (4, .11, 'Grass'))):
    blades(piece('props', f'grass-{k + 1}', scale=(.8, 1.3), **P), 0, 0, count, h, c, w=.012, spread=.025)
for k, c in enumerate(('Petal', 'Petal pink')):
    to = piece('props', f'flower-{k + 1}', scale=(.8, 1.2), **P)
    blades(to, 0, 0, 3, .035, 'Grass', w=.01, spread=.02)
    for x, y, z in ((.02, .01, .055), (-.025, .015, .045), (.0, -.03, .05)):
        cyl('Stem', to, (x, y, 0), (x, y, z), .003, 'Grass', n=3)
        ball('Petals', to, (x, y, z), (.014, .014, .008), c, n=5, rows=2)
for k, r in enumerate((.05, .08, .04)):
    to = piece('props', f'stone-{k + 1}', scale=(.7, 1.3), **P)
    stone(to, 0, 0, r, 'Rock light' if k != 1 else 'Rock')
    if k == 2:
        stone(to, .065, .03, r * .7, 'Rock light')
for k, c in enumerate(('Oak', 'Moss')):
    bush(piece('props', f'bush-{k + 1}', scale=(.8, 1.25), **P), 0, 0, .085, c)
to = piece('props', 'cactus-1', scale=(.8, 1.2), **P)
cyl('Cactus', to, (0, 0, 0), (0, 0, .34), .04, 'Cactus', r2=.034, n=7)
ball('Cactus', to, (0, 0, .34), .034, 'Cactus', n=7, rows=3)
for q, z in ((1, .14), (-1, .19)):
    cyl('Cactus arm', to, (0, 0, z), (0, q * .085, z), .022, 'Cactus', n=5)
    cyl('Cactus arm', to, (0, q * .085, z - .012), (0, q * .085, z + .1), .024, 'Cactus', r2=.015, n=5)
to = piece('props', 'cactus-2', scale=(.8, 1.2), **P)
ball('Cactus', to, (0, 0, .05), (.07, .07, .066), 'Cactus', n=7, rows=3, low=-.7)
ball('Cactus', to, (.09, .04, .032), (.045, .045, .045), 'Cactus', n=6, rows=3, low=-.7)
ball('Cactus flower', to, (0, 0, .115), .02, 'Petal pink', n=5, rows=2)
to = piece('props', 'brush-1', scale=(.8, 1.3), **P)
blades(to, 0, 0, 6, .1, 'Reed', w=.012, lean=.9, spread=.03)
to = piece('props', 'crack-1', scale=(.8, 1.3), **P)
crack(to, -.08, 0, 0, .16, 'Desert dark', .004)
to = piece('props', 'tracks-1', scale=(1, 1), **P)
# Old tire marks, faint enough to read as wear.
for y in (.035, -.035):
    for i in range(6):
        flat(to, [(-.15 + i * .05, y - .011), (-.12 + i * .05, y - .011), (-.112 + i * .05, y + .011), (-.142 + i * .05, y + .011)], 'Earth light', .0045)

for k in range(2):
    to = piece('props', f'log-{k + 1}', scale=(.8, 1.1), **P)
    cyl('Log', to, (-.12, 0, .032), (.12, .015, .034), .036, 'Log', n=6)
    if k:
        cyl('Branch', to, (.02, 0, .035), (.05, .08, .08), .014, 'Log', n=4)
to = piece('props', 'mushroom-1', scale=(.8, 1.2), **P)
for x, y, h in ((0, 0, .035), (.03, .015, .025)):
    cyl('Stalk', to, (x, y, 0), (x, y, h), .005, 'Snow', n=4)
    ball('Cap', to, (x, y, h), (.015, .015, .012), 'Tile roof', n=6, rows=3, low=0)
for k, c in enumerate(('Snow', 'Petal pink')):
    to = piece('props', f'shell-{k + 1}', scale=(.8, 1.2), **P)
    lathe('Shell', to, (0, 0, .008), (1, .3, .1), [(0, .014), (.02, .01), (.035, .002)], c, n=6, angle=10)
to = piece('props', 'reed-1', scale=(.8, 1.2), **P)
blades(to, 0, 0, 6, .22, 'Reed', w=.012, lean=.25, spread=.04)
to = piece('props', 'lamp-1', scale=(.95, 1.05), **P)
cyl('Lamp post', to, (0, 0, 0), (0, 0, .5), .011, 'Pane', n=5)
ball('Lamp', to, (0, 0, .51), .03, 'Petal', n=6, rows=4)
to = piece('props', 'barrel-1', scale=(.9, 1.1), **P)
cyl('Barrel', to, (0, 0, 0), (0, 0, .13), .045, 'Slate roof', n=8)
box('Box', to, (.105, .03, .045), (.09, .09, .09), 'Log', 0)

# Single trees for the land around the board.
for k, (c, h, width) in enumerate((('Pine', 1.1, .24), ('Fir', 1.28, .2), ('Pine', .88, .25), ('Fir', 1.0, .23))):
    conifer(piece('trees', f'pine-{k + 1}', scale=(.9, 1.1), **P), 0, 0, h, c, width=width, tiers=5, n=6)
for k, (c, h, width) in enumerate((('Oak', 1.08, .25), ('Leaf', .92, .26), ('Oak', .86, .28), ('Leaf', 1.16, .22))):
    broadleaf(piece('trees', f'leaf-{k + 1}', scale=(.9, 1.1), **P), 0, 0, h, c, width=width)
for k, h in enumerate((1.14, .94)):
    birch(piece('trees', f'birch-{k + 1}', scale=(.9, 1.1), **P), 0, 0, h)

# Hills and mountains bring their own rocks and grass, since loose props would stand below their slopes.
SCATTER = [
    ('Plains', (1, 4), {'grass-1': 5, 'grass-2': 5, 'grass-3': 3, 'flower-1': 1.2, 'flower-2': .8, 'stone-1': 1, 'stone-3': 1, 'bush-1': .7, 'tracks-1': .3}),
    ('Desert', (0, 3), {'stone-1': 3, 'stone-2': 1.5, 'stone-3': 3, 'cactus-1': 1, 'cactus-2': 1.2, 'brush-1': 2.5, 'crack-1': 1.5, 'tracks-1': .3}),
    ('Road', (0, 2), {'grass-1': 3, 'grass-2': 3, 'stone-1': 1, 'stone-3': 2}),
    ('Forest', (1, 4), {'grass-1': 4, 'grass-3': 4, 'bush-1': 2, 'bush-2': 2, 'mushroom-1': 1.5, 'log-1': .7, 'stone-1': 1}),
    ('Swamp', (1, 3), {'reed-1': 5, 'grass-3': 3, 'log-2': 1, 'stone-1': .7}),
    ('Beach', (0, 3), {'shell-1': 3, 'shell-2': 3, 'stone-3': 2, 'log-2': .7, 'brush-1': 1.5}),
    ('Urban', (0, 2), {'lamp-1': 3, 'barrel-1': 1.5, 'grass-1': 1}),
]
# Where two of these meet, the one further left spreads its fringe over the other.
S['meta'].update(scatter=SCATTER, level=.3, water=-.07, spread=['Forest', 'Hill', 'Plains', 'Swamp', 'Mountain', 'Desert', 'Beach', 'Urban'])
save_shelf()
