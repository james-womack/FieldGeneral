"""Cruiser: a tall block with flat radar faces and a field of launch cells in front. One gun on the bow."""
from hulls import *

ship('cruiser', 'Cruiser', .146)
hull([(3.25, 1.15, .05, .03), (2.5, 1.02, .48, .24), (1.4, .88, .82, .56), (0, .78, .9, .76), (-2.3, .74, .84, .74), (-3.15, .74, .7, .6)], 'Silver')
# Slab-sided house with eight-sided radar faces.
box('Block', 'Hull', (.35, 0, 1.3), (1.4, 1.5, .98), 'Cloud', .05, top=(.86, .82), g=1)
house((.45, 0, 1.78), (.85, 1.0, .46), 'Cloud', top=(.8, .86))
for s in (1, -1):
    lathe('Radar face', 'Hull', (.35, .66 * s, 1.36), (0, s, .14), [(0, .27), (.06, .27)], 'Slate', n=8)
lathe('Radar face', 'Hull', (.95, .0, 1.42), (1, 0, .1), [(0, .24), (.07, .24)], 'Slate', n=8)
side('Mast', 'Hull', [(.45, 2.2), (.25, 3.0), (.08, 3.0), (-.15, 2.2)], -.2, .2, 'Silver', .03, narrow=[1, .45, .45, 1], g=1)
box('Yard', 'Hull', (.16, 0, 2.78), (.08, 1.0, .06), 'Steel', 0)
radar((.16, 0, 3.0), .75)
funnel((-.85, .28, .8), (.6, .36, 1.15), band=True)
funnel((-.85, -.28, .8), (.6, .36, 1.15), band=True)
house((-1.75, 0, .74), (.9, 1.1, .5), 'Cloud', panes=None)
ball('Dome', 'Hull', (-1.7, 0, 1.28), (.26, .26, .3), 'Ivory', n=10, rows=6)
gun((2.25, 0, .98), (.66, .58, .38), 1, .85, .055, names=('Turret2', 'Gun2', 'Recoil', 'Muzzle2'), c='Cloud')
# Launch cells.
box('Cell deck', 'Hull', (1.45, 0, .93), (.72, .96, .14), 'Slate', .02, g=1)
for i in range(3):
    for k in range(4):
        box('Cell', 'Hull', (1.22 + i * .23, -.33 + k * .22, 1.01), (.17, .17, .03), 'Ivory' if (i + k) % 2 else 'Cloud', 0)
pivot('Cell lid', 'Hull', (1.12, -.11, 1.02))
box('Cell lid', 'Cell lid', (1.22, -.11, 1.04), (.18, .18, .03), 'Hazard', 0)
pivot('Missile', 'Hull', (1.22, -.11, .5))
lathe('Missile', 'Missile', (1.22, -.11, -.08), (0, 0, 1), [(0, .05), (.05, .075), (.8, .075), (1.02, .01)], ['White', 'Signal', 'Slate'], n=8, mats=[2, 0, 1])
pivot('Muzzle', 'Hull', (1.22, -.11, 1.1), role='fixed')
team('Bow paint', 'Hull', [(2.95, -.14, 1.12), (2.95, .14, 1.12), (2.66, .28, 1.06), (2.66, -.28, 1.06)], t=.06, edge=.03)
team('Block paint', 'Hull', [(.85, .74, .95), (-.2, .74, .95), (-.2, .71, 1.08), (.85, .71, 1.08)], (0, 1, .1), m=True, t=.05, edge=.03, sink=.08)
team('Side paint', 'Hull', [(-.9, .885, .28), (-2.1, .85, .28), (-2.1, .85, .62), (-.9, .885, .62)], (0, 1, 0), m=True, t=.05, edge=.06, sink=.08)
# Helicopter spot at the stern.
team('Landing spot', 'Hull', [(-2.35, -.5, .755), (-2.35, .5, .755), (-3.0, .46, .755), (-3.0, -.46, .755)], t=.03, edge=.06)
star('Hull', (-2.68, 0, .79), .26)
flag_at(-3.05, .74, .5)
sea_clips(speed=8.)
clip('Fire', 1.75, shot=.35)
keys('Cell lid', (0, .2, 1.1, 1.4, 1.75), rot=((0, 0, 0), (0, -105, 0), (0, -105, 0), (0, 0, 0), (0, 0, 0)))
keys('Missile', (0, .3, .42, .62, .9, .94, 1.2, 1.3, 1.75), loc=((0, 0, 0), (0, 0, 0), (0, 0, .7), (0, 0, 2.4), (.5, 0, 5.4), (.5, 0, 5.5), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Hull', (0, .35, .5, .85, 1.2), rot=((0, 0, 0), (0, 0, 0), (0, 1.6, 0), (0, -.5, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'])
clip('Fire2', 1.5, shot=.2)
keys('Recoil', (0, .2, .24, .6), loc=((0, 0, 0), (0, 0, 0), (-.26, 0, 0), (0, 0, 0)))
kick([.2], 2.5)
weapon('Fire2', ['Muzzle2'], turrets=['Turret2'], guns=['Gun2'], elevation=[-10, 50])
finish(view=8.)
