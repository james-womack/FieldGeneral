"""SAM: a six-wheeled truck that carries three big white missiles on an open, raised rail."""
from wheels import *

vehicle('sam', 'Sam', .152)
truck([2.1, -.95, -2.05], .5, y=1.16, length=(2.6, -2.85))
cab_box(2.95, 1.55, .82, 1.92, 1.26, slope=.26, split=False)
mudguard(-.3, -2.7, 1.18, 1.24, c='Olive')
box('Bed', 'Hull', (-.75, 0, 1.14), (3.9, 1.9, .16), 'Forest', .03, g=1)
box('Power unit', 'Hull', (.92, 0, 1.6), (.8, 2.0, .84), 'Olive', .06)
for y in (-.5, -.2, .1, .4):
    box('Vent', 'Hull', (.92, y, 2.03), (.5, .14, .03), 'Graphite', 0)
team('Power unit paint', 'Hull', [(.58, 1.0, 1.32), (1.26, 1.0, 1.32), (1.26, 1.0, 1.88), (.58, 1.0, 1.88)], (0, 1, 0), t=.05, edge=.05, m=True)
team('Cab roof', 'Hull', [(2.58, -.95, 1.92), (2.58, .95, 1.92), (1.75, .95, 1.92), (1.75, -.95, 1.92)], t=.05, edge=.07)
camo('Hull', [[(2.7, 1.26, .92), (2.1, 1.26, .92), (2.3, 1.26, 1.32), (2.85, 1.26, 1.32)]], (0, 1, 0), m=True)
cyl('Exhaust pipe', 'Hull', (1.42, 1.02, 1.6), (1.42, 1.02, 2.3), .08, 'Steel', n=8)
exhaust('Hull', (1.42, 1.02, 2.33), (-.3, 0, 1))
box('Jack', 'Hull', (-2.7, 1.12, .78), (.2, .2, .7), 'Steel', 0, m=True)
C = (-1.7, 0, 1.75)
pivot('Turret', 'Hull', (-1.2, 0, 1.22), role='aim')
lathe('Ring', 'Turret', (-1.2, 0, 1.2), (0, 0, 1), [(0, .88), (.16, .84)], 'Graphite', n=16)
side('Mount', 'Turret', [(-.8, 1.34), (-1.4, 1.95), (-1.95, 1.95), (-2.0, 1.34)], -.42, .42, 'Olive', .05)
pivot('Gun', 'Turret', C, role='aim', tilt=32)
pivot('Kick', 'Gun', C)
for y in (-.62, 0, .62):
    box('Rail', 'Kick', (-.7, y, 1.98), (2.9, .16, .16), 'Graphite', 0)
box('Cross beam', 'Kick', (-1.5, 0, 1.86), (.3, 1.7, .16), 'Forest', .02, g=1)
box('Cross beam', 'Kick', (.1, 0, 1.86), (.3, 1.7, .16), 'Forest', .02, g=1)
box('Blast plate', 'Kick', (-2.3, 0, 2.2), (.1, 1.9, .84), 'Olive', .03, g=1)
team('Blast plate paint', 'Kick', [(-2.35, -.7, 1.96), (-2.35, .7, 1.96), (-2.35, .7, 2.46), (-2.35, -.7, 2.46)], (-1, 0, 0), t=.04, edge=.05)


def missile(to, x, y, z):
    lathe('Missile', to, (x, y, z), (1, 0, 0), [(0, .17), (.08, .2), (2.35, .2), (2.62, .16), (3.05, .02)], ['White', 'Signal', 'Slate'], n=10, mats=[2, 0, 0, 1])
    lathe('Missile band', to, (x + 1.55, y, z), (1, 0, 0), [(0, .215), (.22, .215)], 'Team', n=10)
    for a in (45, 135, 225, 315):
        v = Vector((0, math.cos(math.radians(a)), math.sin(math.radians(a))))
        p = Vector((x, y, z))
        for d, long in ((.05, .5), (1.95, .26)):
            plate('Fin', to, [p + v * .18 + Vector((d, 0, 0)), p + v * .4 + Vector((d, 0, 0)), p + v * .4 + Vector((d + long * .4, 0, 0)), p + v * .18 + Vector((d + long, 0, 0))], .015, 'Signal', v.cross(Vector((1, 0, 0))), sink=.015)


missile('Kick', -2.05, .62, 2.28)
missile('Kick', -2.05, -.62, 2.28)
pivot('Missile', 'Kick', (-.6, 0, 2.28))
missile('Missile', -2.05, 0, 2.28)
pivot('Muzzle', 'Gun', (1.1, 0, 2.28), role='fixed')

ground_clips(parts=[('Missile', (.6, .5, .9), (0, 60, 40))], idle=[('Kick', (0, 1.8, 2.3, 3.2, 3.7, 6), ((0, 0, 0), (0, 0, 0), (0, -3, 0), (0, -3, 0), (0, 0, 0), (0, 0, 0)))])
clip('Fire', 2., shot=.5)
# The middle missile leaves. A new one slides up from behind the plate.
keys('Missile', (0, .3, .5, .54, 1.2, 1.24, 1.6, 2), loc=((0, 0, 0), (0, 0, 0), (2.4, 0, 0), (3., 0, 0), (-1.2, 0, 0), (-1.2, 0, 0), (0, 0, 0), (0, 0, 0)),
     scale=(1, 1, 1, TINY, TINY, .6, 1, 1))
keys('Kick', (0, .3, .42, .75, 1.1), rot=((0, 0, 0), (0, 0, 0), (0, 4, 0), (0, -1.5, 0), (0, 0, 0)))
keys('Hull', (0, .3, .45, .7, 1.), rot=((0, 0, 0), (0, 0, 0), (0, -2.6, 0), (0, 1, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-20, 50])
finish(view=9.)
