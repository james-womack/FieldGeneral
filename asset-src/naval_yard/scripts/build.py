"""Naval yard: a boat hall and offices beside a slipway that runs down to the water. The side at +X faces the water.
The advanced tier adds a tall harbor crane."""
from yard import *

site('naval_yard', 'Naval yard')
ground('Concrete', marks='Ivory')
# Quay edge toward the water, with bollards and tires.
box('Quay', 'Body', (2.95, 0, .02), (.3, 5.6, .2), 'Concrete dark', .02, g=1)
for y in (-2.5, .55):
    lathe('Bollard', 'Body', (2.85, y, .08), (0, 0, 1), [(0, .14), (.2, .1), (.26, .17), (.34, .15)], 'Hazard', n=8)
for y in (-1.9, -1.2, -.5):
    lathe('Fender', 'Body', (3.06, y, -.1), (1, 0, 0), [(0, .2), (.1, .2), (.1, .1)], 'Graphite', n=8)
# Boat hall along the left edge, with rails from its gate to the water.
box('Hall', 'Body', (.55, 2.1, .95), (3.3, 1.75, 1.8), 'Blue steel', .05)
gable('Hall roof', 'Body', -1.1, 2.2, 1.22, 2.98, 1.82, 2.5, 'Slate', along='x', over=.08)
team('Hall roof paint', 'Body', [(-.8, 1.2, 1.985), (1.95, 1.2, 1.985), (1.95, 1.98, 2.59), (-.8, 1.98, 2.59)], (0, -1, 1.3), t=.05, edge=.07)
windows('Body', (.4, 1.21, 1.05), 4, .7, (.42, .42), 0)
box('Hall gate dark', 'Body', (2.2, 2.1, .85), (.08, 1.4, 1.46), 'Ink', 0)
pivot('Door', 'Body', (2.27, 2.1, .1))
for i in range(4):
    box('Hall gate', 'Door', (2.27, 2.1, .28 + i * .37), (.07, 1.4, .34), 'Silver' if i % 2 else 'Cloud', 0)
for y in (1.75, 2.45):
    box('Rail', 'Body', (2.72, y, .09), (.86, .08, .07), 'Steel', 0)
# Offices at the back, under a life ring.
box('Office', 'Body', (-2.2, -.2, .82), (1.4, 4.9, 1.55), 'Concrete', .05)
box('Office trim', 'Body', (-2.2, -.2, 1.62), (1.5, 5.0, .1), 'Slate', 0)
roof('Office roof', 'Body', (-2.72, -2.4), (-1.68, .4), 1.67)
windows('Body', (-1.49, -1.0, .95), 4, .74, (.42, .46), 1)
box('Office door', 'Body', (-1.48, 1.2, .6), (.08, .56, 1.0), 'Wood', 0)
# An anchor on the roof is the sign of the place.
for a, z, s in (((-2.2, 1.35, 1.7), (-2.2, 1.35, 2.75), .08), ((-2.2, 1.0, 2.5), (-2.2, 1.7, 2.5), .07)):
    cyl('Anchor', 'Body', a, z, s, 'Ivory', n=6)
for i in range(6):
    a0, a1 = math.pi * (1.05 + .9 * i / 6), math.pi * (1.05 + .9 * (i + 1) / 6)
    cyl('Anchor arm', 'Body', (-2.2, 1.35 + .52 * math.cos(a0), 2.3 + .52 * math.sin(a0)), (-2.2, 1.35 + .52 * math.cos(a1), 2.3 + .52 * math.sin(a1)), .075, 'Ivory', n=5)
crates((-.9, .55), 2)
chimney('Body', -.6, 2.2, 1.8, 3.3, .2)
flagpole((-2.85, 2.85), 4.6)
# The upgrade: a slewing crane on a lattice tower.
lattice('Advanced', -.75, .85, .05, 3.5, .7, 'Hazard', 3, t=.08)
pivot('Crane', 'Advanced', (-.75, .85, 3.55))
lathe('Crane ring', 'Crane', (-.75, .85, 3.46), (0, 0, 1), [(0, .46), (.14, .46)], 'Graphite', n=12)
box('Crane cabin', 'Crane', (-.6, .85, 3.82), (.8, .7, .5), 'Ivory', .04, g=1)
box('Crane glass', 'Crane', (-.19, .85, 3.86), (.06, .54, .28), 'Canopy', 0)
prism('Crane arm', 'Crane', [(-.55, .67, 4.05), (-.55, 1.03, 4.05), (-.55, 1.03, 4.3), (-.55, .67, 4.3)], [(2.4, .79, 5.0), (2.4, .91, 5.0), (2.4, .91, 5.12), (2.4, .79, 5.12)], 'Hazard', 0)
box('Crane weight', 'Crane', (-1.35, .85, 3.9), (.7, .66, .44), 'Concrete dark', .03, g=1)
cyl('Crane rope', 'Crane', (2.3, .85, 3.2), (2.3, .85, 5.0), .035, 'Ink', n=4)
box('Crane hook', 'Crane', (2.3, .85, 3.1), (.3, .3, .26), 'Orange', .03, g=1)

flag_loop('Idle', 6.)
keys('Crane', (0, .8, 2.4, 3.2, 4.8, 6), rot=((0, 0, 0), (0, 0, 0), (0, 0, 40), (0, 0, 40), (0, 0, 0), (0, 0, 0)))
flag_loop('Produce', 2.)
keys('Crane', (0, .7, 1.1, 1.8, 2), rot=((0, 0, 0), (0, 0, 48), (0, 0, 48), (0, 0, 0), (0, 0, 0)))
for i in range(9):
    key('Body', i / 4, scale=(1, 1, 1.015 if i % 2 else 1))
site_clips(4.6, door=('Door', (0, 0, 1.3), (0, 0, 0)))
finish(view=8.)
