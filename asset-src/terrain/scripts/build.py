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

SCATTER = [
    ('Plains', (1, 4), {'grass-1': 5, 'grass-2': 5, 'grass-3': 3, 'flower-1': 1.2, 'flower-2': .8, 'stone-1': 1, 'stone-3': 1, 'bush-1': .7, 'tracks-1': .3}),
    ('Desert', (0, 3), {'stone-1': 3, 'stone-2': 1.5, 'stone-3': 3, 'cactus-1': 1, 'cactus-2': 1.2, 'brush-1': 2.5, 'crack-1': 1.5, 'tracks-1': .3}),
    ('Road', (0, 2), {'grass-1': 3, 'grass-2': 3, 'stone-1': 1, 'stone-3': 2}),
]
# Where two of these meet, the one further left spreads its fringe over the other.
S['meta'].update(scatter=SCATTER, level=.3, water=-.07, spread=['Plains', 'Desert'])
save_shelf()
