"""HQ: a concrete command bunker with a watch tower, a dish and the tallest flag on the board."""
from kit import *
from parts import *
from yard import *

site('hq', 'Hq', tiers=False)
ground()
# The two wings along the back and the left edge, with sloped walls.
box('Back wing', 'Body', (-2.0, .1, .85), (2.0, 5.6, 1.6), 'Concrete', .1, top=(.9, .97))
box('Left wing', 'Body', (1.0, 2.0, .7), (4.0, 1.9, 1.3), 'Concrete', .1, top=(.97, .88))
box('Back base', 'Body', (-2.0, .1, .22), (2.12, 5.7, .36), 'Concrete dark', .05)
box('Left base', 'Body', (1.05, 2.0, .22), (4.1, 2.02, .36), 'Concrete dark', .05)
roof('Back roof', 'Body', (-2.72, -2.4), (-1.28, .55), 1.65)
roof('Left roof', 'Body', (.0, 1.35), (2.7, 2.62), 1.35)
star('Body', (-2.0, -.92, 1.73), .56, up=(1, 0, 0), t=.03)
# Slits that look over the yard, and an entrance.
box('Slit', 'Body', (-1.0, -1.1, 1.12), (.14, 2.3, .26), 'Ink', .02, g=1)
box('Slit hood', 'Body', (-.98, -1.1, 1.32), (.34, 2.5, .12), 'Forest', .03)
box('Slit', 'Body', (1.5, 1.05, .98), (1.8, .14, .24), 'Ink', .02, g=1)
box('Slit hood', 'Body', (1.5, 1.02, 1.16), (2.0, .34, .12), 'Forest', .03)
box('Door frame', 'Body', (-.95, .42, .68), (.18, 1.0, 1.2), 'Forest', .04)
pivot('Door', 'Body', (-.86, .0, .1))
box('Door leaf', 'Door', (-.84, .42, .62), (.1, .78, 1.0), 'Steel', .03)
box('Door bar', 'Door', (-.78, .42, .66), (.05, .5, .1), 'Hazard', 0)
# The tower in the corner.
box('Tower', 'Body', (-1.9, 1.95, 1.9), (1.7, 1.7, 2.6), 'Concrete', .1, top=(.84, .84))
box('Lookout', 'Body', (-1.9, 1.95, 3.36), (1.9, 1.9, .5), 'Canopy', .06)
box('Tower roof', 'Body', (-1.9, 1.95, 3.72), (2.2, 2.2, .24), 'Forest', .07, top=(.9, .9))
roof('Tower paint', 'Body', (-2.62, 1.23), (-1.18, 2.67), 3.83)
for a in (-1, 1):
    for b in (-1, 1):
        box('Post', 'Body', (-1.9 + a * .86, 1.95 + b * .86, 3.36), (.16, .16, .52), 'Ivory', 0)
pivot('Dish', 'Body', (-.55, 2.1, 1.35))
cyl('Mast', 'Dish', (-.55, 2.1, 1.3), (-.55, 2.1, 1.95), .07, 'Steel', n=8)
lathe('Dish', 'Dish', (-.55, 2.1, 1.98), (.8, 0, .6), [(0, .1), (.1, .36), (.26, .56), (.3, .56), (.16, .3)], 'Silver', n=12, angle=25)
cyl('Feed', 'Dish', (-.55, 2.1, 1.98), (-.17, 2.1, 2.27), .04, 'Signal', n=6)
# Sandbags at the open corners.
for x, y, a in ((-.35, -2.75, 90), (.1, -2.75, 90), (2.75, .55, 0), (2.75, .1, 0)):
    ball('Sandbag', 'Body', (x, y, .17), (.26, .2, .13) if a else (.2, .26, .13), 'Canvas', n=8, rows=4)
for x, y in ((-.13, -2.75), (2.75, .32)):
    ball('Sandbag', 'Body', (x, y, .4), (.24, .2, .12) if y < 0 else (.2, .24, .12), 'Canvas', n=8, rows=4)
for y in (-1.9, -1.3):
    box('Vent', 'Body', (-2.99, y, .9), (.16, .4, .4), 'Graphite', .02, g=1)
flagpole((-2.85, 2.85), 6.0, 1.15)

flag_loop('Idle', 4.)
for i in range(17):
    key('Dish', length() * i / 16, rot=(0, 0, 40 * math.sin(2 * math.pi * i / 16)))
site_clips(6.0, door=('Door', (0, 0, 0), (0, 0, -100)), tiers=False, build=False, breakable=False)
finish(view=8.)
