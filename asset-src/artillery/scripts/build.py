"""Artillery: a six-wheeled truck with a long howitzer on its back and a spade that digs in before each shot."""
from wheels import *

vehicle('artillery', 'Artillery', .152)
truck([1.95, -1.1, -2.2], .52, y=1.18, length=(2.7, -2.9))
cab_box(2.95, 1.15, .84, 2.2, 1.28, slope=.34)
mudguard(-.45, -2.85, 1.2, 1.28, c='Forest')
box('Bed', 'Hull', (-.9, 0, 1.22), (3.9, 2.0, .16), 'Olive', .03, g=1)
box('Crates', 'Hull', (.62, 0, 1.56), (.72, 2.1, .6), 'Forest', .05)
for y in (-.6, 0, .6):
    lathe('Round', 'Hull', (.62, y, 1.8), (0, 0, 1), [(0, .17), (.28, .17), (.52, .03)], ['Sage', 'Hazard'], n=8, mats=[0, 1])
team('Cab roof', 'Hull', [(2.42, -.95, 2.2), (2.42, .95, 2.2), (1.35, .95, 2.2), (1.35, -.95, 2.2)], t=.05, edge=.08)
star('Hull', (1.88, 0, 2.25), .32)
team('Door paint', 'Hull', [(2.4, 1.28, .98), (1.35, 1.28, .98), (1.35, 1.275, 1.42), (2.4, 1.275, 1.42)], (0, 1, 0), t=.05, edge=.05, m=True)
camo('Hull', [[(-.2, 1.0, 1.13), (-1.4, 1.0, 1.13), (-1.4, 1.0, 1.28), (-.2, 1.0, 1.28)]], (0, 1, 0), m=True)
cyl('Exhaust pipe', 'Hull', (1.0, -1.1, 1.1), (1.0, -1.1, 2.5), .1, 'Steel', n=8)
exhaust('Hull', (1.0, -1.1, 2.54), (-.3, 0, 1))
# Spade at the back.
pivot('Spade', 'Hull', (-2.8, 0, 1.15))
for s in (1, -1):
    box('Spade arm', 'Spade', (-3.0, .62 * s, 1.22), (.62, .16, .16), 'Steel', 0, g=1)
box('Spade blade', 'Spade', (-3.3, 0, 1.24), (.14, 1.7, .66), 'Graphite', .03, g=1)
# Gun on an open mount.
GUN = (-1.2, 0, 2.1)
pivot('Turret', 'Hull', (-1.2, 0, 1.3), role='aim')
lathe('Ring', 'Turret', (-1.2, 0, 1.28), (0, 0, 1), [(0, .85), (.16, .8)], 'Graphite', n=16)
for s in (1, -1):
    side('Trunnion', 'Turret', [(-.65, 1.42), (-.95, 2.35), (-1.5, 2.35), (-1.95, 1.42)], .5 * s - .1, .5 * s + .1, 'Olive', .03)
    team('Trunnion paint', 'Turret', [(-.9, .6 * s, 1.55), (-1.06, .6 * s, 2.2), (-1.42, .6 * s, 2.2), (-1.68, .6 * s, 1.55)], (0, s, 0), t=.05, edge=.05)
pivot('Gun', 'Turret', GUN, role='aim', tilt=18)
pivot('Kick', 'Gun', GUN)
pivot('Recoil', 'Kick', GUN)
pivot('Muzzle', 'Recoil', (3.5, 0, 2.1), role='fixed')
box('Cradle', 'Kick', (-.75, 0, 2.02), (1.7, .56, .44), 'Forest', .05)
cyl('Buffer', 'Kick', (-1.1, 0, 2.42), (.5, 0, 2.42), .13, 'Steel', n=8)
box('Shield', 'Kick', (-.3, 0, 2.2), (.1, 1.5, 1.0), 'Sage', .03, g=1, rot=(0, -14, 0))
box('Breech', 'Recoil', (-1.75, 0, 2.1), (.6, .5, .52), 'Graphite', .05)
cyl('Barrel', 'Recoil', (-1.5, 0, 2.1), (2.95, 0, 2.1), .19, 'Olive', r2=.15, n=12)
cyl('Barrel band', 'Recoil', (1.0, 0, 2.1), (1.5, 0, 2.1), .22, 'Forest', n=12)
box('Brake', 'Recoil', (3.15, 0, 2.1), (.62, .56, .36), 'Graphite', .05)
box('Brake slot', 'Recoil', (3.15, 0, 2.1), (.14, .6, .2), 'Steel', 0)

ground_clips(parts=[('Spade', (-.8, .3, .2), (0, -60, 30))], idle=[('Kick', (0, 2.2, 2.9, 3.9, 4.6, 6), ((0, 0, 0), (0, 0, 0), (0, -2.5, 0), (0, -2.5, 0), (0, 0, 0), (0, 0, 0)))])
clip('Fire', 2.25, shot=.55)
keys('Spade', (0, .35, 1.7, 2.1), rot=((0, 0, 0), (0, -62, 0), (0, -62, 0), (0, 0, 0)))
recoil_at([.55], back=1.1, slow=.8)
keys('Kick', (0, .55, .62, .95, 1.2), rot=((0, 0, 0), (0, 0, 0), (0, -3, 0), (0, .6, 0), (0, 0, 0)))
keys('Hull', (0, .35, .55, .66, .95, 1.25, 1.7, 2.1), rot=((0, 0, 0), (0, 1, 0), (0, 1, 0), (0, -3.4, 0), (0, 1.6, 0), (0, 1, 0), (0, 1, 0), (0, 0, 0)),
     loc=((0, 0, 0), (0, 0, .05), (0, 0, .05), (-.12, 0, -.03), (0, 0, .05), (0, 0, .05), (0, 0, .05), (0, 0, 0)))
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-18, 45])
finish(view=9.)
