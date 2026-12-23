"""Heavy transport copter: a long box with a rotor at each end and a ramp at the back. Carries two squads or a
vehicle."""
from wings import *

aircraft('heavy_transport_copter', 'Heavy transport copter', .148, slide=.0, at=(0, 0, 1.2), gear=0, rotors=[('Rotor', 2, 120, 1), ('Rear rotor', 2, 120, -1)])
pivot('Rotor', 'Flight', (1.6, 0, 2.35))
pivot('Rear rotor', 'Flight', (-1.75, 0, 3.0))
pivot('Ramp', 'Flight', (-1.95, 0, .5))
loft('Body', 'Flight', [(3.05, .85, .3, .24), (2.75, .98, .58, .5), (2.1, 1.12, .78, .74), (-1.9, 1.12, .8, .74), (-2.0, 1.15, .78, .7)], 'Forest', power=5)
side('Rear body', 'Flight', [(-1.9, 1.85), (-1.9, .95), (-2.85, 1.3), (-3.0, 1.85)], -.74, .74, 'Forest', .05)
side('Front tower', 'Flight', [(2.3, 1.75), (1.95, 2.22), (1.2, 2.22), (.6, 1.75)], -.4, .4, 'Olive', .06, narrow=[1, .75, .75, 1])
side('Rear tower', 'Flight', [(-.75, 1.75), (-1.35, 2.85), (-2.15, 2.85), (-2.95, 1.75)], -.36, .36, 'Olive', .06, narrow=[1.1, .75, .75, 1.1])
for s in (1, -1):
    team('Tower paint', 'Flight', [(-1.25, .38 * s, 2.0), (-1.52, .31 * s, 2.62), (-2.08, .31 * s, 2.62), (-2.42, .38 * s, 2.0)], (0, s, .1), t=.05, edge=.06, sink=.08)
side('Windshield', 'Flight', [(3.08, 1.02), (2.82, 1.5), (2.42, 1.74), (2.2, 1.74), (2.2, 1.02)], -.6, .6, 'Canopy', .04, narrow=[.55, .92, 1.05, 1.1, 1.36], g=1)
box('Window post', 'Flight', (2.72, 0, 1.55), (.62, .07, .05), 'Forest', 0, rot=(0, 34, 0))
plate('Glint', 'Flight', [(2.96, .14, 1.28), (2.85, .14, 1.48), (2.85, .34, 1.48), (2.96, .32, 1.28)], .03, 'Glint', (1, 0, .6), sink=.04)
for x in (1.5, .75, 0, -.75, -1.5):
    lathe('Porthole', 'Flight', (x, .77, 1.35), (0, 1, 0), [(0, .16), (.05, .16)], 'Canopy', n=8, m=True)
team('Side paint', 'Flight', [(1.75, .79, .62), (.2, .79, .62), (.2, .79, 1.05), (1.75, .79, 1.05)], (0, 1, 0), m=True, t=.05, edge=.06)
team('Roof paint', 'Flight', [(.45, -.5, 1.86), (.45, .5, 1.86), (-.6, .5, 1.86), (-.6, -.5, 1.86)], t=.05, edge=.07, sink=.05)
star('Flight', (-.08, 0, 1.91), .32)
box('Tank', 'Flight', (-.1, .86, .5), (3.1, .34, .4), 'Olive', .08, m=True)
lathe('Engine', 'Flight', (-1.3, .62, 2.12), (-1, 0, 0), [(0, .16), (.02, .23), (1.0, .23), (1.25, .16), (1.26, .1)], ['Sage', 'Ink'], n=10, m=True, mats=[1, 0, 0, 0, 1])
exhaust('Flight', (-2.6, .62, 2.12), (-1, 0, .2), m=True)
cyl('Mast', 'Flight', (1.6, 0, 2.1), (1.6, 0, 2.3), .12, 'Steel', n=8)
cyl('Mast', 'Flight', (-1.75, 0, 2.75), (-1.75, 0, 2.95), .12, 'Steel', n=8)
rotor('Rotor', (1.6, 0, 2.35), 3, 1.72, w=.17, turn=0)
rotor('Rear rotor', (-1.75, 0, 3.0), 3, 1.72, w=.17, turn=60)
box('Hold', 'Flight', (-1.98, 0, 1.0), (.12, 1.36, .94), 'Ink', 0)
prism('Ramp', 'Ramp', [(-1.95, -.66, .44), (-1.95, .66, .44), (-1.95, .66, .54), (-1.95, -.66, .54)], [(-2.8, -.66, 1.22), (-2.8, .66, 1.22), (-2.84, .66, 1.32), (-2.84, -.66, 1.32)], 'Sage', 0)
box('Ramp stripe', 'Ramp', (-2.8, 0, 1.26), (.1, 1.2, .12), 'Hazard', 0)
for x in (1.55, -1.45):
    box('Leg', 'Flight', (x, .74, .32), (.12, .12, .3), 'Steel', 0, m=True)
    wheel_at(x, .84, .2, .22)

air_clips(speed=9., nose=7, bank=18)
for name in ('Load', 'Unload'):
    clip(name, 1.25)
    keys('Ramp', (0, .3, .9, 1.2, 1.25), rot=((0, 0, 0), (0, -62, 0), (0, -62, 0), (0, 0, 0), (0, 0, 0)))
    keys('Flight', (0, .4, .58, .75, 1.25), rot=((0, 0, 0), (0, 0, 0), (0, -2.5 if name == 'Load' else 2, 0), (0, .8, 0), (0, 0, 0)))
finish(view=8.)
