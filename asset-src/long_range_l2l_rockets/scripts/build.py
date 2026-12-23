"""Long-range L2L rockets: a long eight-wheeled truck under a bundle of huge round tubes, on jacks when it fires."""
from wheels import *

vehicle('long_range_l2l_rockets', 'Long range l2l rockets', .14)
truck([2.75, 1.5, -1.45, -2.6], .5, y=1.22, length=(3.3, -3.35))
cab_box(3.5, 2.1, .84, 1.86, 1.34, slope=.2, top=.94)
box('Crew cab', 'Hull', (1.55, 0, 1.36), (1.0, 2.5, .94), 'Forest', .06, g=2)
mudguard(-.85, -3.25, 1.24, 1.24, c='Forest')
box('Bed', 'Hull', (-1.2, 0, 1.14), (4.2, 2.0, .16), 'Olive', .03, g=1)
team('Cab roof', 'Hull', [(3.2, -1.05, 1.86), (3.2, 1.05, 1.86), (2.3, 1.05, 1.86), (2.3, -1.05, 1.86)], t=.05, edge=.08)
team('Crew cab paint', 'Hull', [(1.18, 1.25, 1.06), (1.92, 1.25, 1.06), (1.92, 1.25, 1.66), (1.18, 1.25, 1.66)], (0, 1, 0), t=.05, edge=.06, m=True)
for y in (-.5, 0, .5):
    box('Fuel can', 'Hull', (.7, y, 1.4), (.34, .4, .42), 'Sage', .04, g=1)
cyl('Exhaust pipe', 'Hull', (.98, 1.12, 1.3), (.98, 1.12, 2.1), .09, 'Steel', n=8)
exhaust('Hull', (.98, 1.12, 2.13), (-.3, 0, 1))
# Jacks reach the ground for a launch.
pivot('Jacks', 'Hull', (0, 0, 1.0))
for x in (.25, -3.15):
    box('Jack beam', 'Hull', (x, 0, 1.02), (.18, 2.5, .16), 'Steel', 0)
    cyl('Jack', 'Jacks', (x, 1.3, .42), (x, 1.3, 1.1), .1, 'Steel', n=8, m=True)
    cyl('Jack foot', 'Jacks', (x, 1.3, .34), (x, 1.3, .44), .22, 'Hazard', n=8, m=True)
C = (-2.55, 0, 1.75)
pivot('Turret', 'Hull', (-1.9, 0, 1.22), role='aim')
lathe('Ring', 'Turret', (-1.9, 0, 1.2), (0, 0, 1), [(0, .95), (.16, .9)], 'Graphite', n=16)
side('Mount', 'Turret', [(-1.3, 1.34), (-2.1, 1.9), (-2.85, 1.9), (-2.8, 1.34)], -.6, .6, 'Olive', .05)
pivot('Gun', 'Turret', C, role='aim', tilt=9)
pivot('Kick', 'Gun', C)
box('Cradle', 'Kick', (-.9, 0, 1.88), (3.9, 1.5, .14), 'Graphite', .02, g=1)
# Three tubes above four.
for z, ys in ((2.22, (-.84, -.28, .28, .84)), (2.71, (-.56, 0, .56))):
    for i, y in enumerate(ys):
        lathe('Tube', 'Kick', (-3.1, y, z), (1, 0, 0), [(0, .24), (.02, .27), (4.7, .27), (4.72, .2)], ['Olive', 'Ink'], n=10, mats=[1, 0, 1])
        cyl('Warhead', 'Kick', (1.58, y, z), (1.85, y, z), .17, 'Signal', r2=.03, n=8)
for x, c in ((-2.7, 'Sage'), (-.9, 'Forest'), (1.2, 'Sage')):
    plan('Strap', 'Kick', [(x - .12, -1.16), (x + .12, -1.16), (x + .12, 1.16), (x - .12, 1.16)], 1.92, 2.5, c, .04, g=1)
    plan('Strap top', 'Kick', [(x - .12, -.88), (x + .12, -.88), (x + .12, .88), (x - .12, .88)], 2.45, 3.02, c, .04, g=1)
team('Tube paint', 'Kick', [(.95, -.62, 2.985), (.95, .62, 2.985), (-.62, .62, 2.985), (-.62, -.62, 2.985)], t=.05, edge=.08)
team('Side paint', 'Kick', [(.85, 1.12, 2.02), (-.6, 1.12, 2.02), (-.6, 1.12, 2.42), (.85, 1.12, 2.42)], (0, 1, 0), t=.05, edge=.06, m=True)
pivot('Muzzle', 'Gun', (1.9, .28, 2.25), role='fixed')
pivot('Muzzle R', 'Gun', (1.9, -.28, 2.25), role='fixed')

ground_clips(parts=[], idle=[('Kick', (0, 1.8, 2.4, 3.3, 3.9, 6), ((0, 0, 0), (0, 0, 0), (0, -3, 0), (0, -3, 0), (0, 0, 0), (0, 0, 0)))])
shots = [.6, .95, 1.3]
clip('Fire', 2.5, shot=.6, shots=shots)
keys('Jacks', (0, .4, 2.0, 2.4), loc=((0, 0, 0), (0, 0, -.4), (0, 0, -.4), (0, 0, 0)))
for t in shots:
    keys('Kick', (t - .02, t + .05, t + .3), rot=((0, 0, 0), (0, 2.6, 0), (0, 0, 0)), loc=((0, 0, 0), (-.25, 0, 0), (0, 0, 0)))
    keys('Hull', (t - .02, t + .07, t + .3), rot=((0, 0, 0), (0, -1.8, 0), (0, 0, 0)), loc=((0, 0, .06), (0, 0, .04), (0, 0, .06)))
for t, z in ((0, 0), (.4, .06), (2., .06), (2.4, 0)):
    key('Hull', t, loc=(0, 0, z), rot=(0, 0, 0))
weapon('Fire', ['Muzzle', 'Muzzle R'], turrets=['Turret'], guns=['Gun'], elevation=[-6, 50])
finish(view=9.)
