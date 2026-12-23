"""Shared pieces and clips of ground vehicles.

`Base` carries the whole vehicle, wheels included. `Hull` rides on it, so it can rock over still wheels.
"""
from kit import *
from parts import *


def vehicle(ident, title, scale=.155, **meta):
    unit(ident, title, scale, domain='ground', turning=[], **meta)
    S['axles'] = []
    pivot('Base')
    pivot('Hull', 'Base', (0, 0, .9))


def axle(name, x, r, y, w=.42, hub='Sage'):
    """A pair of wheels that turn together."""
    pivot(name, 'Base', (x, 0, r))
    wheel(name, (x, y, r), r, w, hub)
    S['axles'].append((name, r))
    S['meta']['turning'].append(name)


def sprocket(name, x, z, r, y, w=.3, teeth=6):
    """The toothed wheel at the end of a track. It turns with the track."""
    pivot(name, 'Base', (x, 0, z))
    lathe(name, name, (x, y - w / 2, z), (0, 1, 0), [(0, r * .7), (w * .6, r * .7), (w, r * .3)], 'Steel', n=teeth * 2, m=True)
    for i in range(teeth):
        a = 2 * math.pi * i / teeth
        box('Tooth', name, (x + math.cos(a) * r * .75, y + w * .2, z + math.sin(a) * r * .75), (r * .24, w * .5, r * .24), 'Graphite', 0, m=True, rot=(0, -math.degrees(a), 0))
    S['axles'].append((name, r))
    S['meta']['turning'].append(name)


def running_gear(xs, r, y, w=.55, z=None, front=None, back=None, end_r=.4, links=40, c='Forest'):
    """Tracks around plain road wheels. `front` and `back` are the (x, z) of the end wheels."""
    z = z or r + .1
    circles = [(x, z, r + .1) for x in xs] + [(front[0], front[1], end_r + .1), (back[0], back[1], end_r + .1)]
    tracks('Base', circles, y, w, links=links)
    for x in xs:
        lathe('Road wheel', 'Base', (x, y - w * .3, z), (0, 1, 0), [(0, r * .9), (w * .5, r), (w * .72, r * .92), (w * .72, r * .62), (w * .6, r * .5), (w * .84, r * .24)], ['Treads', c], n=12, m=True, mats=[0, 0, 1, 1, 1], g=1)
    sprocket('Sprocket', front[0], front[1], end_r, y + w * .1, w * .8)
    sprocket('Idler', back[0], back[1], end_r, y + w * .1, w * .8)


def camo(to, outlines, out=(0, 0, 1), c='Forest', t=.02, m=False):
    """Large patches of a darker paint."""
    for pts in outlines:
        plate('Camouflage', to, pts, t, c, out, m=m, g=1)


def lamp(to, at, r=.11, m=True, c='Ivory'):
    x, y, z = at
    cyl('Lamp rim', to, (x - .08, y, z), (x + .02, y, z), r * 1.3, 'Graphite', n=8, m=m)
    cyl('Lamp', to, (x, y, z), (x + .05, y, z), r, c, n=8, m=m)


def machine_gun(host, at, size=1., shield=True, turret='Turret', gun='Gun', muzzle='Muzzle', recoil='Recoil'):
    """A gun on its own mount: yaw, elevation, recoil and muzzle."""
    x, y, z = at
    h = z + .36 * size
    pivot(turret, host, at, role='aim')
    pivot(gun, turret, (x + .1 * size, y, h), role='aim')
    pivot(recoil, gun, (x + .1 * size, y, h))
    pivot(muzzle, recoil, (x + 1.32 * size, y, h), role='fixed')
    cyl('Mount', turret, (x, y, z - .02), (x, y, z + .28 * size), .15 * size, 'Graphite', r2=.1 * size, n=8)
    box('Receiver', recoil, (x + .12 * size, y, h), (.7 * size, .17 * size, .2 * size), 'Graphite', .02, g=1)
    cyl('Barrel', recoil, (x + .4 * size, y, h), (x + 1.22 * size, y, h), .055 * size, 'Steel', n=8)
    cyl('Barrel tip', recoil, (x + 1.16 * size, y, h), (x + 1.32 * size, y, h), .085 * size, 'Graphite', n=8)
    box('Ammunition', gun, (x + .06 * size, y + .22 * size, h - .02), (.3 * size, .24 * size, .26 * size), 'Forest', .02, g=1)
    if shield:
        for s in (1, -1):
            plate('Shield', gun, [(x + .4 * size, y + .09 * s * size, h - .22 * size), (x + .28 * size, y + .52 * s * size, h - .22 * size),
                                  (x + .28 * size, y + .46 * s * size, h + .32 * size), (x + .4 * size, y + .09 * s * size, h + .36 * size)], .03, 'Olive', (1, 0, 0), sink=.03)


def medkit(at, to='Hull', high=1.):
    """A first aid case that appears over the vehicle while it treats soldiers."""
    x, y, z = at
    pivot('Medkit', to, at)
    box('Medkit', 'Medkit', (x, y, z), (.9, .62, .66), 'White', .07)
    box('Medkit handle', 'Medkit', (x, y, z + .4), (.36, .1, .14), 'Graphite', .02, g=1)
    for w, h in ((.42, .15), (.15, .42)):
        box('Medkit cross', 'Medkit', (x, y, z), (.94, w, h), 'Orange', 0)
        box('Medkit cross', 'Medkit', (x, y, z), (h, .66, w), 'Orange', 0)
    S['medkit'] = high


def hide_kit():
    if 'medkit' in S:
        key('Medkit', 0, scale=TINY)


def roll(distance):
    """Wheels turn by whole gaps between their lugs, so a loop drives a matching distance."""
    for name, r in S['axles']:
        spin(name, math.degrees(distance / r))


def fidget(rows):
    """Small movements in a quiet loop: (node, seconds, turns)."""
    for name, times, turns in rows:
        keys(name, times, rot=turns)


# The gun crew looks along another line now and then. It moves below the aim nodes, which belong to the game.
def look_around(node='Recoil', yaw=9, lift=3):
    return (node, (0, 1.4, 1.8, 2.7, 3.1, 4.1, 4.5, 6),
            ((0, 0, 0), (0, 0, 0), (0, -lift, yaw), (0, -lift, yaw), (0, 0, -yaw * .7), (0, 0, -yaw * .7), (0, 0, 0), (0, 0, 0)))


def ground_clips(seconds=1., steps=4, rock=.8, hover=.035, lean=5, parts=(), sink=.3, idle=()):
    """Idle, Move, Hit and Destroyed. `steps` counts the gaps between lugs that the first wheel turns in
    Move. `parts` are nodes that fly off when the vehicle is destroyed: (node, offset, turn). `idle` lists
    small movements for `fidget`."""
    clip('Idle', 6., True)
    # The engine shakes the hull and hiccups once in a while.
    for i in range(73):
        t = i / 12
        k = 1.9 if 3.4 < t < 3.9 else 1
        a = (0, 1, 0, -1)[i % 4] * k
        key('Hull', t, loc=(0, 0, .011 * a), rot=(.16 * (0, 0, 1, 0, 0, -1)[i % 6] * k, .1 * a, 0))
    fidget(idle)
    hide_kit()
    tracked = 'track_length' in S['meta']
    r = S['axles'][0][1]
    gap = 60 if tracked else 120
    distance = math.radians(gap) * r * steps
    clip('Move', seconds, True, distance=round(distance, 4))
    for i in range(13):
        a = 2 * math.pi * i / 12
        key('Hull', seconds * i / 12, loc=(0, 0, hover * (.5 + .5 * math.sin(2 * a))), rot=(rock * .6 * math.sin(a), rock * math.sin(2 * a + 1), 0))
    roll(distance)
    hide_kit()
    clip('Hit', .5)
    keys('Base', (0, .08, .22, .36, .5), loc=((0, 0, 0), (-.2, .05, 0), (.06, 0, 0), (-.02, 0, 0), (0, 0, 0)))
    keys('Hull', (0, .08, .2, .34, .5), loc=((0, 0, 0), (0, 0, .06), (0, 0, 0), (0, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (lean * .8, -lean, 0), (-lean * .4, lean * .5, 0), (lean * .2, 0, 0), (0, 0, 0)))
    hide_kit()
    wreck('Base', sink=sink, lean=(11, -8, 0), parts=parts)
    hide_kit()


def treat(seconds=1.25):
    """Repair: the case jumps up over the roof, sways and drops back."""
    clip('Repair', seconds)
    h = S['medkit']
    keys('Medkit', (0, .22, .34, .6, .85, 1.02, seconds), scale=(TINY, 1.15, 1, 1, 1, 1.1, TINY),
         loc=((0, 0, 0), (0, 0, h), (0, 0, h * .9), (0, 0, h), (0, 0, h * .9), (0, 0, h * .8), (0, 0, 0)),
         rot=((0, 0, 0), (0, 0, 70), (0, 0, 60), (0, 0, 85), (0, 0, 60), (0, 0, 60), (0, 0, 0)))
    keys('Hull', (0, .15, .3, .45, seconds), loc=((0, 0, 0), (0, 0, -.05), (0, 0, .03), (0, 0, 0), (0, 0, 0)))


def recoil_at(times, name='Recoil', back=.3, quick=.03, slow=.3):
    for t in times:
        keys(name, (max(0, t - .01), t + quick, t + slow), loc=((0, 0, 0), (-back, 0, 0), (0, 0, 0)))


def cab_glass(to, front, sides=(), c='Canopy'):
    """Window panels: front ones face forward, side ones are mirrored."""
    for pts in front:
        plate('Window seal', to, pts, .015, 'Graphite', (1, 0, .3), grow=.05)
        plate('Window', to, pts, .035, c, (1, 0, .3))
    for pts in sides:
        plate('Window seal', to, pts, .015, 'Graphite', (0, 1, 0), grow=.05, m=True)
        plate('Window', to, pts, .035, c, (0, 1, 0), m=True)


def truck(axles, r, y=1.2, length=(2.7, -2.7), w=.42, high=1.05, hub='Sage', wide=1.2):
    """A ladder frame on wheels with mudguards. `axles` are their x places from front to back."""
    names = ('Wheels 1', 'Wheels 2', 'Wheels 3', 'Wheels 4')
    for name, x in zip(names, axles):
        axle(name, x, r, y, w, hub)
        cyl('Axle', 'Base', (x, -y, r), (x, y, r), .1, 'Steel', n=6)
    mid, long = (length[0] + length[1]) / 2, length[0] - length[1]
    box('Frame', 'Hull', (mid, 0, high - .16), (long, 1.0, .3), 'Graphite', .04, g=1)
    return names[:len(axles)]


def mudguard(x0, x1, y, z, w=.5, c='Olive'):
    side('Mudguard', 'Hull', [(x0, z - .34), (x0 - .14, z), (x1 + .14, z), (x1, z - .34), (x1 + .1, z - .34), (x1 + .22, z - .09), (x0 - .22, z - .09), (x0 - .1, z - .34)], y - w / 2, y + w / 2, c, 0, m=True)


def cab_box(x0, x1, z0, z1, half, c='Olive', slope=.3, top=.9, split=True):
    """A cab over the front axle from x1 forward to x0, with windshield, side windows and lamps."""
    mid = z0 + (z1 - z0) * .48
    side('Cab', 'Hull', [(x0, z0), (x0 + .04, mid), (x0 - slope, z1), (x1, z1), (x1, z0)], -half, half, c, .07, narrow=[1, 1, top, top, 1])

    def front(y, k):
        """A point on the windshield, k from its lower to its upper edge."""
        return (x0 + .04 - (slope + .04) * k, y * (1 - (1 - top) * k), mid + (z1 - mid) * k)
    panes = ((.05, half * .9), (-half * .9, -.05)) if split else ((-half * .9, half * .9),)
    cab_glass('Hull', [[front(a, .12), front(b, .12), front(b, .84), front(a, .84)] for a, b in panes])
    deep = x0 - slope - x1

    def flank(x, k):
        return (x, half * (1 - (1 - top) * k), mid + (z1 - mid) * k)
    cab_glass('Hull', [], [[flank(x0 - slope * .5 - .08, .1), flank(x1 + deep * .3, .1), flank(x1 + deep * .3, .8), flank(x0 - slope - .06, .8)]])
    lamp('Hull', (x0, half * .72, z0 + .24), .12)
    box('Bumper', 'Hull', (x0 + .03, 0, z0 - .02), (.2, half * 2 + .06, .26), 'Graphite', .03, g=1)
    box('Grille', 'Hull', (x0 + .02, 0, z0 + .32), (.06, half * .9, .26), 'Graphite', 0)
    for s in (1, -1):
        box('Mirror', 'Hull', (x0 - .1, s * (half + .16), mid + .22), (.06, .14, .34), 'Graphite', 0)
    return mid


def raised(rows):
    """Outriggers: (node, seconds, offsets)."""
    for name, times, offsets in rows:
        keys(name, times, loc=offsets)
