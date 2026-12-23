"""L2L rockets: a six-wheeled truck with an armored nose and a square block of twelve rocket tubes."""
from wheels import *

vehicle('l2l_rockets', 'L2l rockets', .155)
truck([1.85, -.95, -2.05], .54, y=1.16, length=(2.4, -2.8))
# A long armored nose and narrow windows.
side('Cab', 'Hull', [(2.9, .92), (2.86, 1.36), (2.05, 1.62), (1.62, 2.2), (.72, 2.2), (.66, .92)], -1.24, 1.24, 'Forest', .07, narrow=[.9, .92, 1, .86, .86, 1])
cab_glass('Hull', [[(1.94, .08, 1.74), (1.94, .98, 1.74), (1.72, .92, 2.05), (1.72, .08, 2.05)], [(1.94, -.98, 1.74), (1.94, -.08, 1.74), (1.72, -.08, 2.05), (1.72, -.92, 2.05)]],
          [[(1.6, 1.2, 1.68), (.9, 1.2, 1.68), (.9, 1.12, 2.04), (1.45, 1.12, 2.04)]])
lamp('Hull', (2.86, .86, 1.2), .12)
box('Bumper', 'Hull', (2.94, 0, .86), (.2, 2.3, .28), 'Graphite', .03, g=1)
box('Grille', 'Hull', (2.9, 0, 1.18), (.06, 1.1, .24), 'Graphite', 0)
team('Hood paint', 'Hull', [(2.72, -.7, 1.405), (2.72, .7, 1.405), (2.18, .74, 1.58), (2.18, -.74, 1.58)], (.3, 0, 1), t=.05, edge=.06)
team('Door paint', 'Hull', [(1.75, 1.24, 1.04), (.82, 1.24, 1.04), (.82, 1.24, 1.5), (1.75, 1.24, 1.5)], (0, 1, 0), t=.05, edge=.05, m=True)
mudguard(-.25, -2.75, 1.18, 1.3, c='Olive')
box('Bed', 'Hull', (-1.1, 0, 1.18), (3.3, 1.9, .16), 'Olive', .03, g=1)
box('Locker', 'Hull', (.3, 0, 1.5), (.6, 2.1, .5), 'Olive', .05)
cyl('Exhaust pipe', 'Hull', (.52, -1.08, 1.5), (.52, -1.08, 2.4), .08, 'Steel', n=8)
exhaust('Hull', (.52, -1.08, 2.43), (-.3, 0, 1))
C = (-1.9, 0, 1.75)
pivot('Turret', 'Hull', (-1.35, 0, 1.26), role='aim')
lathe('Ring', 'Turret', (-1.35, 0, 1.24), (0, 0, 1), [(0, .86), (.16, .82)], 'Graphite', n=16)
side('Mount', 'Turret', [(-.95, 1.38), (-1.5, 1.85), (-2.1, 1.85), (-2.1, 1.38)], -.5, .5, 'Forest', .04)
pivot('Gun', 'Turret', C, role='aim', tilt=20)
pivot('Kick', 'Gun', C)
box('Launcher', 'Kick', (-1.15, 0, 2.3), (2.5, 1.9, 1.06), 'Olive', .06)
box('Launcher rim', 'Kick', (.02, 0, 2.3), (.2, 2.02, 1.18), 'Sage', .04, g=1)
box('Launcher rim', 'Kick', (-2.32, 0, 2.3), (.2, 2.02, 1.18), 'Sage', .04, g=1)
for i in range(4):
    for k in range(3):
        y, z = -.69 + i * .46, 1.96 + k * .34
        cyl('Tube', 'Kick', (.08, y, z), (.135, y, z), .15, 'Ink', n=8)
        cyl('Rocket', 'Kick', (.1, y, z), (.24, y, z), .1, 'Signal', r2=.02, n=6)
team('Launcher paint', 'Kick', [(-.3, .95, 1.98), (-1.95, .95, 1.98), (-1.95, .95, 2.62), (-.3, .95, 2.62)], (0, 1, 0), t=.05, edge=.06, m=True)
team('Launcher roof', 'Kick', [(-.35, -.66, 2.83), (-.35, .66, 2.83), (-1.1, .66, 2.83), (-1.1, -.66, 2.83)], t=.05, edge=.07)
camo('Kick', [[(-1.4, -.93, 2.83), (-1.25, .2, 2.83), (-1.7, .93, 2.83), (-2.2, .93, 2.83), (-2.2, -.93, 2.83)]])
pivot('Muzzle', 'Gun', (.3, .3, 2.3), role='fixed')
pivot('Muzzle R', 'Gun', (.3, -.3, 2.3), role='fixed')

ground_clips(idle=[('Kick', (0, 1.8, 2.3, 3.2, 3.7, 6), ((0, 0, 0), (0, 0, 0), (0, -3, 0), (0, -3, 0), (0, 0, 0), (0, 0, 0)))])
shots = [.3, .46, .62, .78, .94, 1.1]
clip('Fire', 2., shot=.3, shots=shots)
for t in shots:
    keys('Kick', (t - .02, t + .04, t + .13), rot=((0, 0, 0), (0, 2.4, 0), (0, 0, 0)), loc=((0, 0, 0), (-.14, 0, 0), (0, 0, 0)))
    keys('Hull', (t - .02, t + .05, t + .14), rot=((0, -.6, 0), (0, -2, 0), (0, -.6, 0)))
for t in (0, 1.6):
    key('Hull', t, rot=(0, 0, 0))
weapon('Fire', ['Muzzle', 'Muzzle R'], turrets=['Turret'], guns=['Gun'], elevation=[-15, 45])
finish(view=9.)
