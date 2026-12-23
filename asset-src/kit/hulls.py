"""Shared pieces and clips of ships. The waterline is at zero and the bow points along +X."""
from kit import *
from parts import *

DRAFT = .4


def ship(ident, title, scale, dives=0., beaches=False, **meta):
    """Pivots every ship has. `dives` is how far a submarine goes down. `beaches` adds the pivot that lifts
    a lander out of the water."""
    unit(ident, title, scale, domain='sea', turning=[], **meta)
    S['dives'], S['beaches'] = dives, beaches
    parent = ''
    if dives:
        parent = pivot_named('Depth')
    if beaches:
        parent = pivot_named('Beach')
    pivot('Hull', parent)


def pivot_named(name):
    pivot(name, role='state')
    return name


def hull(stations, c='Cloud', deck='Deck', low='Hull red', line='Ink', draft=DRAFT, rim=.07):
    """A hull through stations (x, deck height, half width at the deck, half width at the waterline) from the
    bow to the stern, with a painted bottom, a dark line at the water and a deck inside a low rim."""
    n = len(stations)

    def rows(which):
        out = []
        for x, z, w, v in stations:
            out.append({'keel': (x, v * .72, -draft), 'wet': (x, v * .96, -.06), 'line': (x, v + (w - v) * .12 / max(z, .2), .09), 'deck': (x, w, z)}[which])
        return out
    for a, b, paint in (('keel', 'wet', low), ('wet', 'line', line), ('line', 'deck', c)):
        down, up = rows(a), rows(b)
        pts = [(x, y, z) for x, y, z in down] + [(x, y, z) for x, y, z in up] + [(x, -y, z) for x, y, z in down] + [(x, -y, z) for x, y, z in up]
        faces = []
        for i in range(n - 1):
            faces += [(i, n + i, n + i + 1, i + 1), (2 * n + i, 2 * n + i + 1, 3 * n + i + 1, 3 * n + i)]
        # Bow and stern.
        faces += [(2 * n, 3 * n, n, 0), (n - 1, 2 * n - 1, 4 * n - 1, 3 * n - 1)]
        mesh('Hull side', 'Hull', pts, faces, paint, angle=28)
    top = rows('deck')
    ring = [(x, y, z) for x, y, z in top] + [(x, -y, z) for x, y, z in top[::-1]]
    prism('Hull edge', 'Hull', [(x, y, z - .04) for x, y, z in ring], ring, c, 0, angle=10)
    inner = []
    for i, (x, y, z) in enumerate(top):
        inner.append((x - (rim * 2.2 if i == 0 else 0) + (rim if i == n - 1 else 0), max(.02, y - rim), z + .015))
    ring = inner + [(x, -y, z) for x, y, z in inner[::-1]]
    prism('Deck', 'Hull', [(x, y, z - .04) for x, y, z in ring], ring, deck, 0, angle=10)


def house(at, size, c='Cloud', to='Hull', panes='front', top=(.94, .94), b=.04):
    """A deckhouse with a dark band of windows. `at` is the middle of its floor."""
    x, y, z = at
    a, d, h = size
    box('House', to, (x, y, z + h / 2), size, c, b, top=top, g=1)
    if panes:
        k = 1 - (1 - top[0]) * .62
        q = 1 - (1 - top[1]) * .62
        box('Bridge glass', to, (x, y, z + h * .64), (a * k + .05, d * q + .05, h * .26), 'Canopy', 0)


def funnel(at, size, lean=.12, c='Cloud', to='Hull', band=True):
    """An oval funnel with a team band and a dark top. `at` is the middle of its foot."""
    x, y, z = at
    a, d, h = size
    for z0, z1, paint, grow in ((0, .8, c, 1), (.8, 1, 'Ink', 1.02)) + (((.42, .7, 'Team', 1.06),) if band else ()):
        ring = [[(x - lean * k + a / 2 * grow * math.cos(math.pi * i / 5), y + d / 2 * grow * math.sin(math.pi * i / 5), z + h * k) for i in range(10)] for k in (z0, z1)]
        prism('Funnel', to, ring[0], ring[1], paint, 0, angle=40)
    exhaust(to, (x - lean, y, z + h + .04), (-.5, 0, 1))


def mast(x, z0, z1, to='Hull', arms=2, wide=.7, c='Steel'):
    cyl('Mast', to, (x, 0, z0), (x, 0, z1), .05, c, r2=.03, n=6)
    for i in range(arms):
        z = z1 - .16 - i * .24
        box('Yard', to, (x, 0, z), (.06, wide * (1 - .25 * i), .05), c, 0)


def radar(at, wide=.8, to='Hull', name='Radar', c='Ivory'):
    """A turning bar aerial."""
    x, y, z = at
    pivot(name, to, at)
    cyl('Radar foot', name, (x, y, z - .02), (x, y, z + .12), .06, 'Steel', n=6)
    side('Radar bar', name, [(x + .06, z + .08), (x - .04, z + .2), (x + .06, z + .34), (x, z + .34), (x - .1, z + .2), (x, z + .08)], y - wide / 2, y + wide / 2, c, 0)
    S['meta']['turning'].append(name)


def gun(at, size, barrels=1, long=1., r=.05, names=('Turret', 'Gun', 'Recoil', 'Muzzle'), c='Cloud', gap=.16, turn=0., paint=True, recoil=True, tilt=4):
    """A turret with its own pivots. `at` is the middle of its foot, `size` its length, width and height.
    `turn` 180 faces the stern."""
    x, y, z = at
    a, d, h = size
    way = -1 if turn else 1
    turret, tube, back, muzzle = names
    pivot(turret, 'Hull', at, role='aim')
    lathe('Turret ring', turret, (x, y, z - .02), (0, 0, 1), [(0, d * .52), (.06, d * .5)], 'Graphite', n=12)
    outline = [(x + way * a * .5, z + .05), (x + way * a * .42, z + h * .62), (x + way * a * .12, z + h), (x - way * a * .5, z + h), (x - way * a * .56, z + .05)]
    side('Turret', turret, outline if way > 0 else outline[::-1], y - d / 2, y + d / 2, c, .04, narrow=[.8, .74, .78, .82, .9] if way > 0 else [.9, .82, .78, .74, .8], g=1)
    if paint:
        x0, x1 = sorted((x + way * a * .08, x - way * a * .46))
        team('Turret paint', turret, [(x1, y - d * .3, z + h), (x1, y + d * .3, z + h), (x0, y + d * .3, z + h), (x0, y - d * .3, z + h)], t=.04, edge=.04)
    g = (x + way * a * .34, y, z + h * .5)
    pivot(tube, turret, g, role='aim', tilt=tilt * way)
    hold = tube
    if recoil:
        pivot(back, tube, g)
        hold = back
    for i in range(barrels):
        q = y + (i - (barrels - 1) / 2) * gap
        cyl('Gun barrel', hold, (g[0], q, g[2]), (g[0] + way * long, q, g[2]), r, 'Steel', r2=r * .8, n=7)
        cyl('Gun tip', hold, (g[0] + way * (long - .1), q, g[2]), (g[0] + way * long, q, g[2]), r * 1.35, 'Graphite', n=7)
        box('Gun sleeve', hold, (g[0] + way * .06, q, g[2]), (.26, r * 3, r * 3), 'Slate', 0)
    pivot(muzzle, hold if recoil else tube, (g[0] + way * long, y, g[2]), role='fixed')


def flag_at(x, z, high=.5, to='Hull'):
    """An ensign at the stern, in the owner's color."""
    x += .3  # It must not hang over the tile behind.
    cyl('Flagstaff', to, (x, 0, z), (x - .1, 0, z + high), .02, 'Ivory', n=4)
    team('Ensign', to, [(x - .1, .015, z + high), (x - .1, .015, z + high - .26), (x - .5, .015, z + high - .3), (x - .5, .015, z + high - .04)], (0, 1, 0), t=.03, edge=.0)


def boat(x, y, z, c='Orange'):
    """A lifeboat on both sides."""
    loft('Boat', 'Hull', [(x + .3, z + .04, .02, .05), (x + .16, z, .08, .08), (x - .2, z, .08, .08), (x - .28, z + .02, .05, .06)], c, n=6, y=y, m=True)


def rock(seconds, roll=1.6, heave=.035, pitch=.6, steps=16):
    """The swell. It starts and ends upright."""
    for i in range(steps + 1):
        a = 2 * math.pi * i / steps
        key('Hull', seconds * i / steps, loc=(0, 0, heave * math.sin(a)), rot=(roll * math.sin(a), pitch * math.sin(2 * a), 0))


def turn_radars(rate=180):
    for name in S['meta']['turning']:
        if name.startswith('Radar'):
            spin(name, round(rate * length() / 360) * 360, 2)


def sea_clips(speed=8., roll=1.6, pitch=1.6, idle=()):
    """Clips of every ship. `idle` lists (node, times, turns) that move now and then."""
    clip('Idle', 6., True)
    rock(6., roll)
    turn_radars(120)
    for name, times, turns in idle:
        keys(name, times, rot=turns)
    clip('Move', 2., True, distance=speed * 2)
    for i in range(17):
        a = 2 * math.pi * i / 16
        # The bow lifts a little and works through the waves.
        key('Hull', i / 8, loc=(0, 0, .03 * math.sin(a) + .02), rot=(roll * .5 * math.sin(a), -1.2 - pitch * math.sin(a), 0))
    turn_radars(180)
    clip('Hit', .5)
    keys('Hull', (0, .07, .2, .34, .5), loc=((0, 0, 0), (-.1, .06, -.05), (.04, 0, .03), (0, 0, 0), (0, 0, 0)), rot=((0, 0, 0), (9, -2, 0), (-5, 1, 0), (2, 0, 0), (0, 0, 0)))
    clip('Destroyed', 1.)
    keys('Hull', (0, .14, .5, .82, 1), loc=((0, 0, 0), (0, 0, .1), (0, 0, -.25), (.2, 0, -1.5), (.2, 0, -1.5)),
         rot=((0, 0, 0), (-9, 2, 0), (22, -8, 0), (38, -26, 0), (38, -26, 0)), scale=(1, 1, 1, .9, TINY))


def kick(times, roll=3., pitch=0., node='Hull'):
    """The hull answers a shot and swings back. Give all shots of a clip at once."""
    key(node, 0, loc=(0, 0, 0), rot=(0, 0, 0))
    for t in times:
        key(node, t, loc=(0, 0, 0), rot=(0, 0, 0))
        key(node, t + .1, rot=(roll, pitch, 0))
    end = times[-1]
    keys(node, (end + .4, end + .65), rot=((-roll * .4, -pitch * .4, 0), (0, 0, 0)), loc=((0, 0, 0), (0, 0, 0)))


def torpedo(name, to, at, size=.9, r=.09, c='Olive'):
    x, y, z = at
    lathe('Torpedo', name if to is None else to, (x - size / 2, y, z), (1, 0, 0), [(0, r * .5), (size * .12, r), (size * .85, r), (size, r * .3)], [c, 'Signal', 'Steel'], n=8, mats=[2, 0, 1])


def dive_clips(nod=7.):
    """The states of a submarine. Only these touch the Depth pivot, so any other clip plays at either depth."""
    down = -S['dives']
    clip('Dive', 1.5, then='Submerged')
    keys('Depth', (0, .25, 1.2, 1.5), loc=((0, 0, 0), (0, 0, 0), (0, 0, down), (0, 0, down)))
    keys('Hull', (0, .3, .7, 1.1, 1.5), rot=((0, 0, 0), (0, nod, 0), (0, nod, 0), (0, nod * .3, 0), (0, 0, 0)))
    clip('Surface', 1.5, then='Idle')
    keys('Depth', (0, .2, 1.05, 1.25, 1.5), loc=((0, 0, down), (0, 0, down), (0, 0, .08), (0, 0, -.03), (0, 0, 0)))
    keys('Hull', (0, .3, .7, 1.1, 1.5), rot=((0, 0, 0), (0, -nod, 0), (0, -nod, 0), (0, nod * .3, 0), (0, 0, 0)))
    clip('Submerged', 6., True)
    key('Depth', 0, loc=(0, 0, down))
    rock(6., .8, .05, .4)
    clip('MoveSubmerged', 2., True, distance=12.)
    key('Depth', 0, loc=(0, 0, down))
    rock(2., 1., .03, .6)


def beach_clips(up=DRAFT):
    """The states of a lander. On the beach its bottom stands on the sand."""
    clip('Beach', 1.25, then='Beached')
    keys('Beach', (0, .45, .8, 1.25), loc=((0, 0, 0), (0, 0, up * .7), (0, 0, up), (0, 0, up)))
    keys('Hull', (0, .35, .6, .85, 1.05, 1.25), rot=((0, 0, 0), (0, -5, 0), (0, -3, 0), (0, 1.2, 0), (0, 0, 0), (0, 0, 0)))
    clip('Beached', 4., True)
    key('Beach', 0, loc=(0, 0, up))
    keys('Hull', (0, 2, 4), rot=((0, 0, 0), (.25, 0, 0), (0, 0, 0)))
    clip('MoveBeached', 1., True, distance=5.)
    key('Beach', 0, loc=(0, 0, up))
    keys('Hull', (0, .25, .5, .75, 1), rot=((0, 0, 0), (.8, -1, 0), (0, .6, 0), (-.8, -1, 0), (0, 0, 0)), loc=((0, 0, 0), (0, 0, .05), (0, 0, 0), (0, 0, .05), (0, 0, 0)))
    clip('Refloat', 1.25, then='Idle')
    keys('Beach', (0, .3, .85, 1.05, 1.25), loc=((0, 0, up), (0, 0, up * .9), (0, 0, -.06), (0, 0, .03), (0, 0, 0)))
    keys('Hull', (0, .3, .6, .9, 1.25), rot=((0, 0, 0), (0, -4, 0), (0, 3, 0), (0, -1, 0), (0, 0, 0)))
