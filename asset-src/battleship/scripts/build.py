"""Battleship: a broad hull with three huge triple turrets around a stepped tower."""
from hulls import *

ship('battleship', 'Battleship', .136)
hull([(3.55, 1.2, .06, .04), (2.9, 1.08, .55, .32), (1.9, .94, 1.06, .76), (.6, .86, 1.24, 1.06), (-1.4, .84, 1.22, 1.06), (-2.7, .84, .96, .8), (-3.5, .84, .6, .46)], 'Slate', deck='Wood')
# Stepped tower.
box('Lower house', 'Hull', (-.25, 0, 1.08), (2.3, 1.35, .52), 'Cloud', .05, g=1)
house((.3, 0, 1.34), (.95, 1.0, .5), 'Cloud', panes=None)
house((.32, 0, 1.84), (.75, .8, .42), 'Cloud')
house((.3, 0, 2.26), (.55, .6, .4), 'Cloud')
box('Range finder', 'Hull', (.3, 0, 2.76), (.24, 1.15, .18), 'Slate', .02, g=1)
cyl('Tower top', 'Hull', (.3, 0, 2.6), (.3, 0, 2.95), .17, 'Slate', n=8)
mast(.22, 2.9, 3.5, wide=.8)
funnel((-.55, 0, 1.3), (.75, .6, 1.15), lean=.22)
mast(-1.2, 1.3, 2.5, wide=.7)
G = dict(barrels=3, long=1.25, r=.08, gap=.26, c='Cloud', tilt=6)
gun((2.35, 0, .98), (1.0, 1.05, .46), names=('Turret', 'Gun', 'Recoil', 'Muzzle'), **G)
lathe('Barbette', 'Hull', (1.35, 0, .86), (0, 0, 1), [(0, .56), (.5, .54)], 'Slate', n=14)
gun((1.35, 0, 1.36), (1.0, 1.05, .46), names=('Turret B', 'Gun B', 'Recoil B', 'Muzzle B'), **G)
gun((-2.15, 0, .88), (1.0, 1.05, .46), names=('Turret C', 'Gun C', 'Recoil C', 'Muzzle C'), turn=180, **G)
# Small guns along the sides. The one that fires turns.
for x in (.35, -.95):
    for s in (1, -1):
        if (x, s) != (.35, -1):
            box('Side turret', 'Hull', (x, .96 * s, 1.0), (.4, .32, .28), 'Cloud', .03, g=1)
            for y in (.89, 1.03):
                cyl('Side gun', 'Hull', (x + .15, y * s, 1.05), (x + .6, y * s, 1.1), .03, 'Steel', n=5)
pivot('Turret2', 'Hull', (.35, -.96, .88), role='aim')
box('Side turret', 'Turret2', (.35, -.96, 1.0), (.4, .32, .28), 'Cloud', .03, g=1)
pivot('Recoil2', 'Turret2', (.5, -.96, 1.05))
for y in (-.89, -1.03):
    cyl('Side gun', 'Recoil2', (.5, y, 1.05), (.95, y, 1.1), .03, 'Steel', n=5)
pivot('Muzzle2', 'Turret2', (.98, -.96, 1.1), role='fixed')
boat(-.3, .82, 1.0)
team('Bow paint', 'Hull', [(3.25, -.16, 1.16), (3.25, .16, 1.16), (3.0, .32, 1.12), (3.0, -.32, 1.12)], t=.06, edge=.03)
team('Side paint', 'Hull', [(.55, 1.19, .34), (-1.35, 1.18, .34), (-1.35, 1.2, .7), (.55, 1.215, .7)], (0, 1, 0), m=True, t=.06, edge=.06, sink=.1)
team('Stern paint', 'Hull', [(-2.95, -.4, .855), (-2.95, .4, .855), (-3.3, .32, .855), (-3.3, -.32, .855)], t=.04, edge=.05)
flag_at(-3.4, .84, .55)
sea_clips(speed=6., roll=1.1, pitch=1.1)
clip('Fire', 2.25, shot=.3, shots=[.3, .5, .7])
for name, t, way in (('Recoil', .3, 1), ('Recoil B', .5, 1), ('Recoil C', .7, -1)):
    keys(name, (0, t, t + .05, t + .9), loc=((0, 0, 0), (0, 0, 0), (-.45 * way, 0, 0), (0, 0, 0)))
keys('Hull', (0, .3, .42, .5, .62, .7, .86, 1.3, 1.7, 2.1), rot=((0, 0, 0), (0, 0, 0), (2.5, -1, 0), (2, -1, 0), (4, -1.5, 0), (3.6, -1, 0), (5, .5, 0), (-2, 0, 0), (.6, 0, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle', 'Muzzle B', 'Muzzle C'], turrets=['Turret', 'Turret B', 'Turret C'], guns=['Gun', 'Gun B', 'Gun C'], elevation=[-6, 40])
clip('Fire2', 1.5, shot=.2, shots=[.2, .4, .6])
for t in (.2, .4, .6):
    keys('Recoil2', (t - .02, t + .03, t + .16), loc=((0, 0, 0), (-.16, 0, 0), (0, 0, 0)))
kick([.2, .4, .6], 1.2)
weapon('Fire2', ['Muzzle2'], turrets=['Turret2'])
finish(view=8.)
