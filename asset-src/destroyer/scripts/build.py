"""Destroyer: a lean ship with one gun, two funnels, torpedo tubes across the middle and a dipping sonar at the
stern."""
from hulls import *

ship('destroyer', 'Destroyer', .152)
hull([(3.1, 1.0, .05, .03), (2.4, .9, .42, .2), (1.4, .78, .72, .48), (0, .66, .8, .68), (-2.2, .6, .74, .66), (-3.0, .6, .6, .5)], 'Cloud')
house((.75, 0, .72), (1.25, 1.0, .55), 'Silver', panes=None)
house((.85, 0, 1.26), (.75, .8, .42), 'Silver')
box('Bridge roof', 'Hull', (.85, 0, 1.72), (.8, .86, .07), 'Cloud', 0)
for s in (1, -1):
    box('Bridge wing', 'Hull', (.95, .55 * s, 1.3), (.35, .36, .08), 'Slate', 0)
mast(.62, 1.7, 2.75)
radar((.62, 0, 2.72), .8)
funnel((-.1, 0, .66), (.55, .42, .95))
funnel((-.95, 0, .64), (.55, .42, .85))
gun((1.95, 0, .84), (.66, .56, .36), 1, .8, .055, c='Silver')
# Torpedo tubes turn on their own mount.
T = (-1.62, 0, .66)
pivot('Turret2', 'Hull', T, role='aim')
lathe('Tube ring', 'Turret2', T, (0, 0, 1), [(0, .34), (.08, .34)], 'Graphite', n=12)
for y in (-.2, 0, .2):
    lathe('Tube', 'Turret2', (-2.1, y, .86), (1, 0, 0), [(0, .09), (.02, .1), (.96, .1), (.98, .07)], ['Slate', 'Ink'], n=8, mats=[1, 0, 1])
box('Tube cradle', 'Turret2', (-1.62, 0, .8), (.3, .62, .16), 'Hazard', .02, g=1)
pivot('Torpedo', 'Turret2', (-1.6, 0, .86))
torpedo('Torpedo', None, (-1.62, 0, .86), .85, .07)
pivot('Muzzle2', 'Turret2', (-1.05, 0, .86), role='fixed')
# Sonar on an arm that dips behind the stern.
pivot('Sonar', 'Hull', (-2.62, 0, .72))
box('Sonar winch', 'Hull', (-2.55, 0, .74), (.36, .5, .24), 'Slate', .03, g=1)
box('Sonar arm', 'Sonar', (-2.88, 0, .92), (.6, .1, .1), 'Hazard', 0)
cyl('Sonar cable', 'Sonar', (-3.14, 0, .66), (-3.14, 0, .92), .025, 'Ink', n=4)
ball('Sonar', 'Sonar', (-3.14, 0, .6), .13, 'Signal', n=8, rows=5)
team('Bow paint', 'Hull', [(2.65, -.2, .96), (2.65, .2, .96), (2.35, .3, .92), (2.35, -.3, .92)], t=.05, edge=.04)
team('House paint', 'Hull', [(1.3, .5, .8), (.2, .5, .8), (.2, .485, 1.16), (1.3, .485, 1.16)], (0, 1, 0), m=True, t=.04, edge=.05, sink=.08)
team('Side paint', 'Hull', [(-1.2, .775, .24), (-2.0, .75, .24), (-2.0, .76, .5), (-1.2, .79, .5)], (0, 1, 0), m=True, t=.05, edge=.05, sink=.08)
boat(-.5, .62, .78)
flag_at(-2.9, .62, .55)
sea_clips(speed=9., roll=2.)
clip('Fire', 1.5, shot=.2)
keys('Recoil', (0, .2, .24, .6), loc=((0, 0, 0), (0, 0, 0), (-.26, 0, 0), (0, 0, 0)))
kick([.2], 3)
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-10, 50])
clip('Fire2', 2., shot=.3)
# It leaps out of its tube and drops into the water. Then a new one slides in.
keys('Torpedo', (0, .3, .5, .72, .76, 1.4, 1.46, 1.8), loc=((0, 0, 0), (0, 0, 0), (1.1, 0, -.05), (2.0, 0, -.85), (2.0, 0, -.9), (-.0, 0, 0), (0, 0, 0), (0, 0, 0)),
     rot=((0, 0, 0), (0, 0, 0), (0, 12, 0), (0, 36, 0), (0, 36, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, .8, 1))
kick([.3], 2)
weapon('Fire2', ['Muzzle2'], turrets=['Turret2'])
clip('Scan', 1.75)
keys('Sonar', (0, .45, 1.2, 1.65, 1.75), rot=((0, 0, 0), (0, -38, 0), (0, -38, 0), (0, 0, 0), (0, 0, 0)))
keys('Hull', (0, .45, .8, 1.75), rot=((0, 0, 0), (0, -.8, 0), (0, -.5, 0), (0, 0, 0)))
finish(view=8.)
