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
