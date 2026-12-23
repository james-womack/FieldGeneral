"""Radar: one huge curved antenna that turns on a squat concrete base."""
from yard import *

site('radar', 'Radar', tiers=False)
ground('Concrete', marks='Ivory')
C = (-1.45, 1.45)
plan('Base', 'Body', [(C[0] + 1.45 * math.cos(math.pi * (i + .5) / 4), C[1] + 1.45 * math.sin(math.pi * (i + .5) / 4)) for i in range(8)], .04, 1.0, 'Concrete', .06, top=.86)
plan('Base step', 'Body', [(C[0] + 1.56 * math.cos(math.pi * (i + .5) / 4), C[1] + 1.56 * math.sin(math.pi * (i + .5) / 4)) for i in range(8)], .04, .3, 'Concrete dark', .03, g=1)
for i in (0, 1, 2, 3, 4, 5, 6, 7):
    a, b = math.pi * (i - .32) / 4, math.pi * (i + .32) / 4
    out = Vector((math.cos(math.pi * i / 4), math.sin(math.pi * i / 4), .16))
    pts = [(C[0] + out.x * 1.3 + q * -out.y * .34, C[1] + out.y * 1.3 + q * out.x * .34, z) for q, z in ((-1, .42), (1, .42))]
    lift = [(C[0] + out.x * 1.215 + q * -out.y * .3, C[1] + out.y * 1.215 + q * out.x * .3, .84) for q in (1, -1)]
    if i % 2 == 0:
        team('Base paint', 'Body', pts + lift, out, t=.05, edge=.05, sink=.06)
box('Hut', 'Body', (-2.3, -1.3, .55), (1.3, 2.0, 1.0), 'Olive', .05)
roof('Hut roof', 'Body', (-2.8, -2.1), (-1.8, -.5), 1.05)
windows('Body', (-1.64, -1.55, .66), 2, .6, (.36, .34), 1)
pivot('Door', 'Body', (-1.6, -.75, .1))
box('Hut door', 'Door', (-1.6, -.55, .5), (.08, .44, .84), 'Sage', 0)
box('Generator', 'Body', (1.7, 2.35, .42), (1.5, .8, .74), 'Olive', .05)
box('Generator vent', 'Body', (1.7, 1.94, .46), (1.0, .04, .36), 'Graphite', 0)
box('Generator stripe', 'Body', (1.7, 2.35, .82), (1.3, .5, .05), 'Hazard', 0)
cyl('Generator pipe', 'Body', (2.2, 2.55, .8), (2.2, 2.55, 1.3), .08, 'Steel', n=6)
exhaust('Body', (2.2, 2.55, 1.34), (0, 0, 1))
cyl('Cable', 'Body', (-.2, 2.0, .1), (1.0, 2.3, .1), .06, 'Graphite', n=5)
# Antenna.
pivot('Antenna', 'Body', (C[0], C[1], 1.0))
lathe('Turntable', 'Antenna', (C[0], C[1], 1.0), (0, 0, 1), [(0, .62), (.2, .56), (.2, .3), (1.1, .24)], 'Slate', n=12)
n, half, high = 6, 1.62, .82
Z = 2.75
front, back = [], []
for i in range(n + 1):
    y = -half + 2 * half * i / n
    x = .28 + .5 * (y / half) ** 2
    front.append((x, y))
for k, (z0, z1, lean) in enumerate(((-high, -high * .33, .2), (-high * .33, high * .33, 0), (high * .33, high, .2))):
    for i in range(n):
        (xa, ya), (xb, yb) = front[i], front[i + 1]
        la, lb = (lean, 0) if k == 0 else (0, lean) if k == 2 else (0, 0)
        edge = i in (0, n - 1) or False
        plate('Dish', 'Antenna', [(C[0] + xa + la, C[1] + ya, Z + z0), (C[0] + xb + la, C[1] + yb, Z + z0), (C[0] + xb + lb, C[1] + yb, Z + z1), (C[0] + xa + lb, C[1] + ya, Z + z1)], .02,
              'Team' if k == 1 and i in (1, 2, 3, 4) else 'Ivory', (1, 0, 0), sink=.06)
box('Dish spine', 'Antenna', (C[0] + .12, C[1], Z), (.2, 2.4, .16), 'Steel', 0)
box('Dish spine', 'Antenna', (C[0] + .1, C[1], Z - .3), (.22, .2, 1.5), 'Steel', 0)
for y in (-.7, .7):
    cyl('Feed arm', 'Antenna', (C[0] + .3, C[1] + y, Z - .7), (C[0] + 1.45, C[1], Z), .045, 'Steel', n=5)
box('Feed', 'Antenna', (C[0] + 1.45, C[1], Z), (.26, .3, .3), 'Signal', .03, g=1)
box('Counterweight', 'Antenna', (C[0] - .5, C[1], Z - .55), (.6, .7, .5), 'Graphite', .04, g=1)
flagpole((-2.85, -.05), 4.0)

flag_loop('Idle', 4.)
spin('Antenna', 360, 2)
S['meta']['turning'] = ['Antenna']
site_clips(4.0, tiers=False, door=('Door', (0, 0, 0), (0, 0, -100)))
finish(view=8.)
