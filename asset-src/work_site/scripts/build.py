"""Construction site: scaffolding, a small crane and barriers around an open pit. It looks the same whatever is
being built."""
from yard import *

site('work_site', 'Work site', tiers=False)
plan('Plate', 'Body', [(3.1, -2.75), (2.75, -3.1), (-2.75, -3.1), (-3.1, -2.75), (-3.1, 2.75), (-2.75, 3.1), (2.75, 3.1), (3.1, 2.75)], 0, .05, 'Canvas', 0)
# Foundation with bare rods.
box('Foundation', 'Body', (-1.75, .4, .18), (2.2, 4.6, .3), 'Concrete', .04, g=1)
box('Foundation', 'Body', (1.1, 2.0, .18), (3.4, 1.5, .3), 'Concrete', .04, g=1)
for x, y in ((-2.6, -1.6), (-2.6, 0), (-.9, -1.6), (-.9, 0), (.6, 1.5), (.6, 2.5), (2.5, 1.5), (2.5, 2.5)):
    cyl('Rod', 'Body', (x, y, .3), (x, y, .85), .035, 'Orange', n=4)
# Scaffolding under a sheet in the owner's color.
for x in (-2.75, -1.75, -.75):
    for y in (1.35, 2.75):
        cyl('Scaffold', 'Body', (x, y, .05), (x, y, 2.5), .05, 'Steel', n=5)
for z in (1.15, 2.2):
    box('Planks', 'Body', (-1.75, 2.05, z), (2.2, 1.5, .08), 'Wood', 0)
cyl('Scaffold brace', 'Body', (-2.75, 1.35, .1), (-1.75, 1.35, 1.15), .04, 'Steel', n=4)
cyl('Scaffold brace', 'Body', (-1.75, 1.35, 1.15), (-.75, 1.35, 2.2), .04, 'Steel', n=4)
team('Sheet', 'Body', [(-2.7, 1.3, 1.3), (-1.1, 1.3, 1.3), (-1.1, 1.3, 2.1), (-2.7, 1.3, 2.1)], (0, -1, 0), t=.04, edge=.05)
team('Sheet top', 'Body', [(-2.6, 1.5, 2.24), (-.95, 1.5, 2.24), (-.95, 2.6, 2.24), (-2.6, 2.6, 2.24)], t=.04, edge=.07)
# Bricks, a heap of earth and a mixer.
for i in range(3):
    box('Bricks', 'Body', (.9 + i * .06, 2.0, .42 + i * .18), (.8 - i * .12, .5, .17), 'Brick', 0)
lathe('Earth heap', 'Body', (-2.3, -2.3, .04), (0, 0, 1), [(0, .72), (.3, .46), (.52, .08)], 'Leather', n=9, angle=10)
# Barriers.
for x, y, a in ((2.6, .7, 0), (-.5, -2.8, 0)):
    box('Barrier', 'Body', (x, y, .5), (.95, .1, .24), 'Hazard', 0)
    for d in (-.3, 0, .3):
        box('Barrier stripe', 'Body', (x + d, y, .5), (.13, .13, .25), 'Ink', 0)
    for d in (-.36, .36):
        box('Barrier leg', 'Body', (x + d, y, .22), (.07, .34, .38), 'Steel', 0)
# A light crane.
lattice('Body', 2.3, 2.3, .3, 3.3, .4, 'Hazard', 3, t=.05)
pivot('Crane', 'Body', (2.3, 2.3, 3.35))
box('Crane arm', 'Crane', (1.1, 2.3, 3.42), (3.6, .2, .2), 'Hazard', 0)
box('Crane weight', 'Crane', (2.75, 2.3, 3.24), (.4, .42, .4), 'Concrete dark', .03, g=1)
cyl('Crane rope', 'Crane', (-.4, 2.3, 2.9), (-.4, 2.3, 3.35), .03, 'Ink', n=4)
box('Crane load', 'Crane', (-.4, 2.3, 2.8), (.5, .3, .18), 'Wood', 0)

clip('Idle', 4., True)
keys('Crane', (0, .6, 1.8, 2.4, 3.6, 4), rot=((0, 0, 0), (0, 0, 0), (0, 0, 26), (0, 0, 26), (0, 0, 0), (0, 0, 0)))
clip('Construct', 1.)
keys('Body', (0, .12, .65, .82, 1), scale=((.9, .9, TINY), (1, 1, .06), (1, 1, 1.1), (1, 1, .96), (1, 1, 1)))
clip('Hit', .5)
keys('Body', (0, .06, .16, .28, .5), loc=((0, 0, 0), (-.1, .08, 0), (.08, -.06, 0), (-.04, .03, 0), (0, 0, 0)))
clip('Destroyed', 1.)
keys('Body', (0, .12, .5, .8, 1), rot=((0, 0, 0), (2, -2, 0), (-3, 4, 2), (-4, 5, 3), (-4, 5, 3)), scale=((1, 1, 1), (1.04, 1.04, 1.05), (1.02, 1.02, .42), (1, 1, .12), (TINY, TINY, TINY)))
finish(view=8.)
