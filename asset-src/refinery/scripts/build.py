"""Refinery: silver columns, two fat storage tanks and a flare stack, joined by pipes."""
from yard import *

site('refinery', 'Refinery', tiers=False)
ground('Concrete', marks='Ivory')


def tank(x, y, r, h):
    lathe('Tank', 'Body', (x, y, .05), (0, 0, 1), [(0, r), (h, r), (h + .22, r * .5)], 'Silver', n=16)
    lathe('Tank ring', 'Body', (x, y, .05 + h * .62), (0, 0, 1), [(0, r * 1.03), (.16, r * 1.03)], 'Edge', n=16)
    lathe('Tank paint', 'Body', (x, y, .05 + h * .3), (0, 0, 1), [(0, r * 1.025), (h * .32, r * 1.025)], 'Team', n=16)
    lathe('Tank lid', 'Body', (x, y, .05 + h + .1), (0, 0, 1), [(0, r * .8), (.14, r * .46)], 'Team', n=16)
    for i in range(4):
        box('Rung', 'Body', (x + r * .72, y - r * .72, .3 + i * h / 4), (.3, .3, .05), 'Graphite', 0, rot=(0, 0, 45))


tank(-2.1, -1.95, .9, 1.35)
tank(-2.1, .0, .9, 1.35)
# Columns in the corner.
for x, y, r, h, c in ((-2.2, 1.75, .42, 3.6, 'Cloud'), (-1.25, 2.3, .34, 2.9, 'Silver'), (-.45, 2.35, .3, 2.2, 'Cloud')):
    lathe('Column', 'Body', (x, y, .05), (0, 0, 1), [(0, r * 1.2), (.25, r), (h, r), (h + .22, r * .4)], c, n=12)
    for k in (.35, .62, .88):
        lathe('Column deck', 'Body', (x, y, h * k), (0, 0, 1), [(0, r * 1.5), (.07, r * 1.5)], 'Hazard' if k > .8 else 'Graphite', n=10)
box('Pump house', 'Body', (1.6, 2.3, .6), (2.3, 1.2, 1.1), 'Brick', .05)
roof('Pump house roof', 'Body', (.65, 1.9), (2.55, 2.72), 1.16)
windows('Body', (1.6, 1.69, .7), 3, .66, (.4, .36), 0)
# Pipes on low bridges.
for z, c, y in ((.42, 'Signal', 1.45), (.62, 'Steel', 1.2)):
    cyl('Pipe', 'Body', (-2.1, y, z), (2.6, y, z), .09, c, n=8)
    cyl('Pipe riser', 'Body', (2.6, y, z), (2.6, y, .05), .09, c, n=8)
for x in (-.8, .6, 2.0):
    box('Pipe bridge', 'Body', (x, 1.32, .28), (.14, .6, .46), 'Graphite', 0)
cyl('Pipe', 'Body', (-2.1, 1.75, 2.6), (-1.25, 2.3, 2.6), .08, 'Steel', n=6)
cyl('Pipe', 'Body', (-1.25, 2.3, 1.9), (-.45, 2.35, 1.9), .08, 'Steel', n=6)
pivot('Valve', 'Body', (.6, 1.08, .62))
lathe('Valve wheel', 'Valve', (.6, 1.04, .62), (0, -1, 0), [(0, .28), (.06, .28)], 'Signal', n=6)
box('Valve spoke', 'Valve', (.6, .97, .62), (.46, .03, .09), 'Ivory', 0)
# Flare.
lattice('Body', .35, 2.65, 1.0, 3.9, .3, 'Steel', 4, t=.045, top=.5)
cyl('Flare pipe', 'Body', (.35, 2.65, 1.0), (.35, 2.65, 4.15), .08, 'Steel', n=6)
lathe('Flare tip', 'Body', (.35, 2.65, 4.1), (0, 0, 1), [(0, .1), (.2, .16), (.21, .1)], ['Graphite', 'Signal'], n=8, mats=[0, 1])
exhaust('Body', (.35, 2.65, 4.36), (0, 0, 1))
flagpole((-2.85, 2.85), 4.8)

flag_loop('Idle', 2.)
spin('Valve', 360, 1)
S['meta']['turning'] = ['Valve']
site_clips(4.8, tiers=False)
finish(view=8.)
