"""Battle cruiser: two towers, twin guns at both ends and big slanted missile tubes along its sides."""
from hulls import *

ship('battle_cruiser', 'Battle cruiser', .141)
hull([(3.4, 1.2, .05, .03), (2.7, 1.06, .5, .26), (1.6, .92, .92, .62), (0, .82, 1.02, .86), (-2.3, .8, .94, .82), (-3.35, .8, .72, .6)], 'Blue steel')
box('Lower house', 'Hull', (0, 0, 1.0), (3.1, 1.05, .4), 'Cloud', .04, g=1)
house((.95, 0, 1.18), (.95, .95, .6), 'Cloud', panes=None)
house((1.0, 0, 1.76), (.68, .8, .4), 'Cloud')
side('Fore tower', 'Hull', [(1.2, 2.1), (1.02, 3.0), (.8, 3.0), (.62, 2.1)], -.26, .26, 'Blue steel', .03, narrow=[1, .5, .5, 1], g=1)
radar((.9, 0, 3.0), 1.0)
house((-1.05, 0, 1.18), (.75, .85, .55), 'Cloud', panes=None)
side('Aft tower', 'Hull', [(-.8, 1.7), (-.95, 2.35), (-1.15, 2.35), (-1.35, 1.7)], -.22, .22, 'Blue steel', .03, narrow=[1, .5, .5, 1], g=1)
ball('Dome', 'Hull', (-1.05, 0, 2.45), .2, 'Ivory', n=10, rows=6)
funnel((.05, 0, 1.18), (.75, .55, 1.0), lean=.2)
# Slanted tubes, four on each side.
for i in range(4):
    x = .95 - i * .62
    d = Vector((.9, 0, .38)).normalized()
    p = Vector((x - .35, .74, .92))
    lathe('Missile tube', 'Hull', p, d, [(0, .15), (.02, .17), (.92, .17), (.94, .13)], ['Sage', 'Signal', 'Graphite'], n=8, m=True, mats=[2, 0, 1])
    box('Tube frame', 'Hull', (x + .1, .74, .95), (.12, .4, .28), 'Graphite', 0, m=True)
for name, s in (('Missile L', 1), ('Missile R', -1)):
    pivot(name, 'Hull', (.95, .74 * s, 1.1))
    d = Vector((.9, 0, .38)).normalized()
    lathe('Missile', name, Vector((.62, .74 * s, .94)), d, [(0, .06), (.05, .1), (.7, .1), (.86, .02)], ['White', 'Signal', 'Slate'], n=8, mats=[2, 0, 1])
pivot('Muzzle', 'Hull', (1.5, .74, 1.3), role='fixed')
pivot('Muzzle R', 'Hull', (1.5, -.74, 1.3), role='fixed')
gun((2.25, 0, 1.02), (.8, .74, .4), 2, .95, .06, names=('Turret2', 'Gun2', 'Recoil', 'Muzzle2'), c='Cloud', gap=.26)
gun((-2.15, 0, .82), (.8, .74, .4), 2, .95, .06, names=('Turret2 B', 'Gun2 B', 'Recoil B', 'Muzzle2 B'), c='Cloud', gap=.26, turn=180)
team('Bow paint', 'Hull', [(3.1, -.14, 1.17), (3.1, .14, 1.17), (2.82, .3, 1.11), (2.82, -.3, 1.11)], t=.06, edge=.03)
team('Side paint', 'Hull', [(1.1, .97, .32), (-1.6, .97, .32), (-1.6, .975, .66), (1.1, .975, .66)], (0, 1, 0), m=True, t=.06, edge=.06, sink=.1)
team('Stern paint', 'Hull', [(-2.8, -.4, .82), (-2.8, .4, .82), (-3.15, .36, .82), (-3.15, -.36, .82)], t=.04, edge=.05)
flag_at(-3.25, .8, .5)
sea_clips(speed=7.5, roll=1.4)
clip('Fire', 2., shot=.3, shots=[.3, .6])
for name, t in (('Missile L', .3), ('Missile R', .6)):
    keys(name, (0, t - .02, t + .15, t + .4, t + .44, t + 1.0, t + 1.06, 2), loc=((0, 0, 0), (0, 0, 0), (.9, 0, .38), (3.6, 0, 1.7), (3.8, 0, 1.8), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Hull', (0, .3, .42, .6, .72, 1.05, 1.4), rot=((0, 0, 0), (0, 0, 0), (-2, .8, 0), (0, 0, 0), (2, .8, 0), (-.6, 0, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle', 'Muzzle R'])
clip('Fire2', 1.5, shot=.2, shots=[.2, .34])
for name, t, way in (('Recoil', .2, 1), ('Recoil B', .34, -1)):
    keys(name, (0, t, t + .04, t + .42), loc=((0, 0, 0), (0, 0, 0), (-.28 * way, 0, 0), (0, 0, 0)))
kick([.2, .34], 2.5)
weapon('Fire2', ['Muzzle2', 'Muzzle2 B'], turrets=['Turret2', 'Turret2 B'], guns=['Gun2', 'Gun2 B'], elevation=[-8, 45])
finish(view=8.)
