"""Shared pieces of buildings. They fill the back (-X) and left (+Y) edge of a tile 6.4 units wide and
leave the rest open, so that a unit on the same tile stays visible."""
from kit import *
from parts import *

SITE = .155
STAND = (1.2, -1.2, .06)


def site(ident, title, stand=.62, tiers=True, **meta):
    """A building with its ground plate, its flag and the place for a unit."""
    unit(ident, title, SITE, domain='building', stand_scale=stand, tiers=tiers, rigid=True, **meta)
    pivot('Body')
    if stand:
        pivot('Stand', '', STAND, role='fixed')
    if tiers:
        # The whole upgrade hangs on this node. Hide it for a basic building.
        pivot('Advanced', 'Body')


def ground(c='Concrete', marks='Ivory', rim='Concrete dark'):
    """A thin plate, low enough to stay under the game's overlay for reach and routes."""
    r, q = 3.1, .35
    outline = [(r, r - q), (r - q, r), (q - r, r), (-r, r - q), (-r, q - r), (q - r, -r), (r - q, -r), (r, q - r)]
    plan('Plate', 'Body', outline, 0, .03, rim, 0)
    plan('Plate top', 'Body', [(x * .96, y * .96) for x, y in outline], .0, .055, c, 0)
    if marks:
        # Corners around the standing place.
        x, y = STAND[0], STAND[1]
        for a in (1, -1):
            for b in (1, -1):
                box('Mark', 'Body', (x + a * 1.45, y + b * 1.68, .058), (.45, .09, .02), marks, 0)
                box('Mark', 'Body', (x + a * 1.68, y + b * 1.45, .058), (.09, .45, .02), marks, 0)


def flagpole(at, high=4.6, size=1.):
    """The owner's flag. It slides down the pole when the building changes hands."""
    x, y = at[0], at[1]
    z = at[2] if len(at) > 2 else 0
    cyl('Pole', 'Body', (x, y, z), (x, y, high), .06, 'Ivory', n=6)
    ball('Finial', 'Body', (x, y, high + .06), .13, 'Brass', n=8, rows=4)
    pivot('Flag', 'Body', (x, y, high - .1))
    a, w, h = high - .12, 1.5 * size, .95 * size
    # Diagonal to the tile, so that no camera direction sees it edge-on.
    out = [(0, 0), (.36, -.1), (.7, .05), (1, 0)]
    for i in range(3):
        (u0, v0), (u1, v1) = out[i], out[i + 1]
        p, q = Vector((x + .06 + u0 * w, y + v0 * w, 0)), Vector((x + .06 + u1 * w, y + v1 * w, 0))
        up = Vector((0, 0, 1))
        plate('Flag edge', 'Flag', [p + up * a, q + up * a, q + up * (a - h), p + up * (a - h)], .02, 'Edge', (0, 1, 0), sink=.02)
        inset = .07
        k = .07 if i == 2 else 0
        plate('Flag cloth', 'Flag', [p + up * (a - inset), q + up * (a - inset) - (q - p) * k, q + up * (a - h + inset) - (q - p) * k, p + up * (a - h + inset)],
              .04, 'Team', (0, 1, 0), sink=.04)


def windows(to, at, count, step, size, way, c='Canopy'):
    """A row of lit windows on a wall. `way` is the direction of the row, 0 along X and 1 along Y."""
    for i in range(count):
        p = [at[0], at[1], at[2]]
        p[way] += (i - (count - 1) / 2) * step
        box('Window frame', to, p, (size[0] + .1, .08, size[1] + .1) if way == 0 else (.08, size[0] + .1, size[1] + .1), 'Ivory', 0)
        box('Window', to, p, (size[0], .12, size[1]) if way == 0 else (.12, size[0], size[1]), c, 0)


def roof(name, to, low, high, z, c='Team', t=.08):
    """A broad painted roof panel with its light edge."""
    x0, y0, x1, y1 = low[0], low[1], high[0], high[1]
    team(name, to, [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], (0, 0, 1), t=t, edge=.07)


def flag_wave():
    n = 8 * max(1, round(length()))
    for i in range(n + 1):
        a = math.pi * i / 4
        key('Flag', length() * i / n, rot=(0, 2.5 * math.sin(a + .7) - 2.5 * math.sin(.7), 9 * math.sin(a)))


def flag_loop(name, seconds=2.):
    """Idle or Produce with a waving flag. Add keys for the machinery after this call."""
    clip(name, seconds, True)
    flag_wave()


def site_clips(high=4.6, door=None, tiers=True, build=True, breakable=True):
    """The clips all buildings share. `door` is (node, offset, degrees) of the exit."""
    drop = -(high - 1.3)
    # Without an owner there is no flag, and with an enemy inside it hangs at half height.
    clip('Neutral', 1., True)
    keys('Flag', (0, 1), loc=((0, 0, drop), (0, 0, drop)), scale=(TINY, TINY))
    clip('Suspended', 2., True)
    keys('Flag', (0, 1, 2), loc=[(0, 0, drop * .5)] * 3, rot=((0, 0, 0), (0, 0, 4), (0, 0, 0)))
    if door:
        node, move, turn = door
        clip('Deploy', 1.25)
        keys(node, (0, .3, .9, 1.25), loc=((0, 0, 0), move, move, (0, 0, 0)), rot=((0, 0, 0), turn, turn, (0, 0, 0)))
    if tiers:
        clip('Upgrade', 1.)
        keys('Advanced', (0, .15, .7, .85, 1), loc=((0, 0, -.2), (0, 0, -.2), (0, 0, .16), (0, 0, -.03), (0, 0, 0)),
             scale=(TINY, .05, 1.08, .98, 1))
    if build:
        clip('Construct', 1.)
        keys('Body', (0, .12, .65, .82, 1), scale=((.9, .9, TINY), (1, 1, .06), (1, 1, 1.1), (1, 1, .96), (1, 1, 1)))
    # The game changes the paint while the flag is down, at 0.6 seconds.
    clip('Captured', 1.25)
    keys('Flag', (0, .5, .66, 1.05, 1.25), loc=((0, 0, 0), (0, 0, drop), (0, 0, drop), (0, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (0, 0, -14), (0, 0, 14), (0, 0, -8), (0, 0, 0)))
    clip('Hit', .5)
    keys('Body', (0, .06, .16, .28, .5), loc=((0, 0, 0), (-.1, .08, 0), (.08, -.06, 0), (-.04, .03, 0), (0, 0, 0)),
         scale=((1, 1, 1), (1.01, 1.01, .95), (1, 1, 1.02), (1, 1, .99), (1, 1, 1)))
    if breakable:
        clip('Destroyed', 1.)
        keys('Body', (0, .12, .5, .8, 1), loc=((0, 0, 0), (0, 0, .1), (0, 0, 0), (0, 0, 0), (0, 0, 0)),
             rot=((0, 0, 0), (2, -2, 0), (-3, 4, 2), (-4, 5, 3), (-4, 5, 3)),
             scale=((1, 1, 1), (1.04, 1.04, 1.05), (1.06, 1.06, .42), (1.02, 1.02, .12), (TINY, TINY, TINY)))


def gable(name, to, x0, x1, y0, y1, z0, z1, c, over=.1, t=.12, along='y'):
    """A pitched roof over a rectangle, with its ridge along X or Y."""
    x0, x1, y0, y1 = x0 - over, x1 + over, y0 - over, y1 + over
    if along == 'y':
        m = (x0 + x1) / 2
        ends = [[(x0, y, z0), (x0, y, z0 + t), (m, y, z1 + t), (x1, y, z0 + t), (x1, y, z0), (m, y, z1 - .02)] for y in (y0, y1)]
    else:
        m = (y0 + y1) / 2
        ends = [[(x, y0, z0), (x, y0, z0 + t), (x, m, z1 + t), (x, y1, z0 + t), (x, y1, z0), (x, m, z1 - .02)] for x in (x0, x1)]
    return prism(name, to, ends[0], ends[1], c, 0, angle=20)


def quonset(name, to, x0, x1, y, r, c, z=.05, high=1., ends='Concrete dark', n=8, **kw):
    """A half-round hall along X with closed ends."""
    arcs = [[(x, y + r * math.cos(math.pi * i / n), z + r * high * math.sin(math.pi * i / n)) for i in range(n + 1)] for x in (x0, x1)]
    prism(name, to, arcs[0], arcs[1], c, 0, angle=30, **kw)
    inner = [(y + r * .93 * math.cos(math.pi * i / n), z + r * .93 * high * math.sin(math.pi * i / n)) for i in range(n + 1)]
    prism(name + ' wall', to, [(x0 - .02, a, b) for a, b in inner], [(x1 + .02, a, b) for a, b in inner], ends, 0, angle=30)


def lattice(to, x, y, z0, z1, w, c='Steel', steps=3, t=.07, top=1.):
    """A square lattice mast with one diagonal on each side of every step."""
    def corner(k, z):
        s = 1 - (1 - top) * (z - z0) / (z1 - z0)
        a, b = ((1, 1), (-1, 1), (-1, -1), (1, -1))[k % 4]
        return Vector((x + a * w / 2 * s, y + b * w / 2 * s, z))
    for k in range(4):
        cyl('Mast leg', to, corner(k, z0), corner(k, z1), t, c, n=4)
        for i in range(steps):
            a, b = z0 + (z1 - z0) * i / steps, z0 + (z1 - z0) * (i + 1) / steps
            cyl('Mast brace', to, corner(k + i % 2, a), corner(k + 1 - i % 2, b), t * .6, c, n=3)


def chimney(to, x, y, z0, z1, r, bands=True):
    lathe('Chimney', to, (x, y, z0), (0, 0, 1), [(0, r * 1.25), ((z1 - z0) * .5, r), (z1 - z0, r * .9), (z1 - z0 + .01, r * .65)], ['Brick', 'Ink'], n=10, mats=[0, 0, 1])
    if bands:
        lathe('Chimney band', to, (x, y, z1 - .42), (0, 0, 1), [(0, r * 1.02), (.2, r * 1.0)], 'Ivory', n=10)
    exhaust(to, (x, y, z1 + .05), (0, 0, 1))


def crates(at, count=2, to='Body'):
    x, y = at
    for i, (dx, dy, dz, s) in enumerate(((0, 0, 0, .5), (.5, .08, 0, .42), (.2, .04, .5, .38))[:count]):
        box('Crate', to, (x + dx, y + dy, .06 + dz + s / 2), (s, s, s), ('Wood', 'Canvas', 'Olive')[i], .02, g=1)
