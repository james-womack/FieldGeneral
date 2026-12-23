"""Barracks: two long huts with pitched roofs around a drill yard. The advanced tier adds an upper floor with a
tall radio mast."""
from yard import *

site('barracks', 'Barracks')
ground('Earth yard', marks='Ivory')
# Huts along the back and the left edge.
box('Back hut', 'Body', (-2.1, -.3, .75), (1.5, 5.0, 1.4), 'Olive', .05)
gable('Back roof', 'Body', -2.85, -1.35, -2.8, 2.2, 1.45, 2.15, 'Forest')
box('Left hut', 'Body', (1.2, 2.15, .7), (3.4, 1.4, 1.3), 'Olive', .05)
gable('Left roof', 'Body', -.5, 2.9, 1.45, 2.85, 1.35, 1.98, 'Forest', along='x')
box('Corner', 'Body', (-1.3, 2.15, .62), (2.0, 1.2, 1.15), 'Sage', .05)
team('Roof paint', 'Body', [(-1.32, -2.55, 1.61), (-1.32, -.2, 1.61), (-2.0, -.2, 2.23), (-2.0, -2.55, 2.23)], (1, 0, 1), t=.05, edge=.07)
team('Roof paint', 'Body', [(-2.88, -2.55, 1.61), (-2.88, -.2, 1.61), (-2.2, -.2, 2.23), (-2.2, -2.55, 2.23)], (-1, 0, 1), t=.05, edge=.07)
team('Left roof paint', 'Body', [(.2, 1.46, 1.52), (2.6, 1.46, 1.52), (2.6, 2.06, 2.06), (.2, 2.06, 2.06)], (0, -1, 1), t=.05, edge=.07)
star('Body', (-1.62, -1.38, 1.99), .34, out=(.66, 0, .72), up=(-1, 0, 1))
windows('Body', (-1.34, -1.65, .9), 3, .75, (.4, .42), 1)
windows('Body', (1.5, 1.44, .84), 3, .75, (.4, .4), 0)
box('Door frame', 'Body', (-1.33, .55, .62), (.12, .96, 1.18), 'Ivory', 0)
pivot('Door', 'Body', (-1.25, .15, .1))
box('Door leaf', 'Door', (-1.25, .55, .6), (.09, .78, 1.04), 'Wood', .02, g=1)
box('Door knob', 'Door', (-1.18, .82, .6), (.06, .08, .08), 'Brass', 0)
# Things soldiers train on, out of the way of the standing place.
for x in (-.75, -.35):
    cyl('Post', 'Body', (x, -2.75, .05), (x, -2.75, .62), .05, 'Wood', n=5)
cyl('Bar', 'Body', (-.75, -2.75, .6), (-.35, -2.75, .6), .04, 'Steel', n=5)
crates((-.35, 1.1), 2)
flagpole((-2.85, 2.85), 4.6)
# The upgrade.
box('Upper floor', 'Advanced', (-1.55, 2.05, 1.75), (2.3, 1.5, 1.2), 'Concrete', .06)
box('Upper trim', 'Advanced', (-1.55, 2.05, 2.37), (2.44, 1.64, .12), 'Hazard', 0)
roof('Upper roof', 'Advanced', (-1.5, 1.42), (-.55, 2.68), 2.42)
windows('Advanced', (-.39, 2.05, 1.85), 2, .62, (.36, .42), 1)
windows('Advanced', (-1.5, 1.29, 1.85), 3, .62, (.36, .42), 0)
lattice('Advanced', -2.15, 2.05, 2.4, 5.0, .5, 'Steel', 4, top=.3)
for z in (3.6, 4.4):
    box('Mast arm', 'Advanced', (-2.15, 2.05, z), (.08, 1.0, .08), 'Ivory', 0)
ball('Mast light', 'Advanced', (-2.15, 2.05, 5.08), .13, 'Signal', n=6, rows=4)

flag_loop('Idle', 2.)
flag_loop('Produce', 2.)
# Boots stamp inside: the huts hop in step.
for i in range(9):
    key('Body', i / 4, loc=(0, 0, .035 if i % 2 else 0), scale=(1, 1, 1.012 if i % 2 else 1))
site_clips(4.6, door=('Door', (0, 0, 0), (0, 0, -100)))
finish(view=8.)
