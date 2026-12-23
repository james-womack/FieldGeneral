"""Oil well: a nodding pump on a steel deck. Its piles reach down, so it also stands in shallow water."""
from yard import *

site('oil_well', 'Oil well', tiers=False, stand=.62)
# A deck of planks with an open rim instead of the concrete of the buildings.
plan('Deck', 'Body', [(3.0, -3.0), (3.0, 3.0), (-3.0, 3.0), (-3.0, -3.0)], -.06, .05, 'Deck', 0)
for i in range(7):
    box('Seam', 'Body', (0, -2.55 + i * .85, .052), (5.7, .05, .02), 'Slate', 0)
for x in (-2.8, 2.8):
    for y in (-2.8, 2.8):
        cyl('Pile', 'Body', (x, y, -1.2), (x, y, .3), .14, 'Steel', n=6)
        cyl('Pile cap', 'Body', (x, y, .28), (x, y, .36), .2, 'Hazard', n=6)
Y = 1.9
box('Skid', 'Body', (-.35, Y, .16), (4.4, 1.1, .2), 'Graphite', .03, g=1)
# Frame of the pump.
for s in (1, -1):
    for x in (-.95, .35):
        cyl('A-frame', 'Body', (x, Y + s * .42, .2), (-.3, Y + s * .12, 2.3), .08, 'Olive', n=6)
box('A-frame bar', 'Body', (-.3, Y, 1.2), (.7, .5, .1), 'Olive', 0)
pivot('Beam', 'Body', (-.3, Y, 2.35))
box('Beam', 'Beam', (-.3, Y, 2.42), (3.6, .24, .3), 'Hazard', .03, g=1)
team('Beam paint', 'Beam', [(-1.7, Y - .12, 2.3), (.7, Y - .12, 2.3), (.7, Y - .12, 2.54), (-1.7, Y - .12, 2.54)], (0, -1, 0), t=.05, edge=.04)
team('Beam paint', 'Beam', [(-1.7, Y + .12, 2.3), (.7, Y + .12, 2.3), (.7, Y + .12, 2.54), (-1.7, Y + .12, 2.54)], (0, 1, 0), t=.05, edge=.04)
side('Horse head', 'Beam', [(1.35, 2.95), (1.85, 2.72), (1.98, 2.35), (1.85, 1.95), (1.45, 1.75), (1.35, 2.2)], Y - .2, Y + .2, 'Signal', .03, g=1)
cyl('Rod', 'Beam', (1.9, Y, .9), (1.9, Y, 2.2), .04, 'Steel', n=5)
lathe('Well head', 'Body', (1.9, Y, .1), (0, 0, 1), [(0, .3), (.3, .3), (.32, .16), (.75, .16), (.76, .07), (.95, .07)], 'Steel', n=10)
pivot('Crank', 'Body', (-1.75, Y, .95))
for s in (1, -1):
    box('Crank arm', 'Crank', (-1.75, Y + s * .4, .8), (.3, .12, .86), 'Graphite', .02, g=1)
    lathe('Weight', 'Crank', (-1.75, Y + s * .4 - .1, .5), (0, 1, 0), [(0, .32), (.2, .32)], 'Orange', n=10)
pivot('Link', 'Beam', (-2.0, Y, 2.35))
box('Link', 'Link', (-1.95, Y, 1.75), (.1, .5, 1.25), 'Steel', 0)
box('Gear case', 'Body', (-1.75, Y, .62), (.6, .5, .8), 'Olive', .04, g=1)
box('Motor', 'Body', (-2.45, Y, .5), (.6, .6, .5), 'Forest', .04, g=1)
exhaust('Body', (-2.5, Y + .2, .85), (0, 0, 1))
# Drums and a pipe.
for x, y in ((-2.55, .75), (-2.05, .7), (-2.35, .28)):
    lathe('Drum', 'Body', (x, y, .05), (0, 0, 1), [(0, .22), (.62, .22), (.63, .17)], ['Signal', 'Ink'], n=10, mats=[0, 1])
cyl('Pipe', 'Body', (1.9, Y - .2, .3), (1.9, .6, .3), .08, 'Steel', n=6)
cyl('Pipe', 'Body', (1.9, .6, .3), (2.9, .6, .3), .08, 'Steel', n=6)
flagpole((-2.75, 2.75), 4.0)

flag_loop('Idle', 2.)
for i in range(17):
    a = 2 * math.pi * i / 16
    key('Beam', i / 8, rot=(0, 13 * math.sin(a), 0))
    key('Link', i / 8, rot=(0, -13 * math.sin(a) + 5 * (math.cos(a) - 1), 0))
spin('Crank', 360, 1)
S['meta']['turning'] = ['Crank']
site_clips(4.0, tiers=False, build=False, breakable=False)
finish(view=8.)
