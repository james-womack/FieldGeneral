"""Transport copter: a rounded cabin with big sliding side doors, one broad rotor and a slim tail. Carries one squad."""
from wings import *

aircraft('transport_copter', 'Transport copter', .15, slide=.55, at=(0, 0, 1.2), gear=0, rotors=[('Rotor', 2, 90, 1), ('Tail rotor', 1, 90, 1)])
pivot('Rotor', 'Flight', (.1, 0, 2.55))
pivot('Tail rotor', 'Flight', (-3.35, .2, 2.05))
pivot('Door L', 'Flight', (.25, .76, 1.1))
pivot('Door R', 'Flight', (.25, -.76, 1.1))
loft('Body', 'Flight', [(2.2, .9, .3, .28), (1.95, 1.0, .52, .5), (1.4, 1.15, .7, .7), (-.7, 1.15, .72, .7), (-1.4, 1.3, .5, .5)], 'Olive', power=4)
loft('Boom', 'Flight', [(-1.2, 1.5, .36, .34), (-2.4, 1.62, .2, .2), (-3.4, 1.72, .12, .16)], 'Forest', n=8, power=3)
side('Windshield', 'Flight', [(2.25, 1.12), (2.02, 1.52), (1.56, 1.82), (1.4, 1.82), (1.4, 1.12)], -.5, .5, 'Canopy', .04, narrow=[.62, 1.0, 1.05, 1.1, 1.48], g=1)
box('Window post', 'Flight', (1.9, 0, 1.6), (.7, .07, .05), 'Olive', 0, rot=(0, 34, 0))
plate('Glint', 'Flight', [(2.12, .12, 1.37), (1.98, .12, 1.58), (1.98, .28, 1.58), (2.12, .26, 1.37)], .03, 'Glint', (1, 0, .6), sink=.04)
# The cabin is dark behind the doors.
box('Cabin', 'Flight', (.25, .715, 1.1), (1.3, .04, .96), 'Ink', 0, m=True)
box('Door', 'Door L', (.25, .755, 1.1), (1.24, .05, .92), 'Sage', .02, m=True, g=1)
box('Door window', 'Door L', (.52, .79, 1.32), (.4, .03, .3), 'Canopy', 0, m=True)
box('Door window', 'Door L', (-.02, .79, 1.32), (.4, .03, .3), 'Canopy', 0, m=True)
team('Door paint', 'Door L', [(.8, .78, .7), (-.3, .78, .7), (-.3, .78, 1.05), (.8, .78, 1.05)], (0, 1, 0), m=True, t=.035, edge=.05)
box('Rail', 'Flight', (-.3, .75, 1.6), (2.4, .05, .05), 'Steel', 0, m=True)
box('Step', 'Flight', (.25, .8, .5), (1.2, .22, .06), 'Graphite', 0, m=True)
loft('Engine', 'Flight', [(.75, 1.98, .15, .14), (.62, 1.98, .24, .22), (-.7, 1.98, .24, .22), (-1.0, 1.98, .15, .14)], ['Forest', 'Ink'], n=8, power=3, y=.4, m=True, mats=[1, 0, 0])
exhaust('Flight', (-1.05, .4, 1.98), (-1, 0, .3), m=True)
box('Cowling', 'Flight', (.05, 0, 2.02), (1.2, .5, .5), 'Olive', .08, top=(.7, .7))
cyl('Mast', 'Flight', (.1, 0, 2.1), (.1, 0, 2.5), .1, 'Steel', n=8)
rotor('Rotor', (.1, 0, 2.55), 4, 2.8, w=.17, tip='Ivory')
side('Fin', 'Flight', [(-2.9, 1.65), (-3.3, 2.6), (-3.65, 2.6), (-3.55, 1.6)], -.07, .07, 'Olive', .03)
for s in (1, -1):
    team('Fin paint', 'Flight', [(-3.12, .07 * s, 1.85), (-3.34, .07 * s, 2.45), (-3.57, .07 * s, 2.45), (-3.52, .07 * s, 1.85)], (0, s, 0), t=.04, edge=.05)
wing('Stabilizer', 'Flight', (-2.9, -3.3, .1, 1.7, .1), (-3.0, -3.3, .95, 1.7, .06), 'Forest')
lathe('Tail hub', 'Tail rotor', (-3.35, .14, 2.05), (0, 1, 0), [(0, .08), (.14, .08)], 'Steel', n=8)
for a in (0, 90, 180, 270):
    box('Tail blade', 'Tail rotor', (-3.35, .24, 2.35), (.13, .03, .54), 'Graphite', 0, rot=(0, a, 0), about=(-3.35, .24, 2.05))
team('Roof paint', 'Flight', [(1.35, -.36, 1.84), (1.35, .36, 1.84), (.8, .4, 1.86), (.8, -.4, 1.86)], t=.04, edge=.06, sink=.08)
team('Boom paint', 'Flight', [(-1.6, -.18, 1.86), (-1.6, .18, 1.86), (-2.2, .14, 1.84), (-2.2, -.14, 1.84)], t=.04, edge=.05, sink=.1)
for x in (1.2, -.95):
    box('Leg', 'Flight', (x, .62, .42), (.1, .1, .4), 'Steel', 0, m=True)
    wheel_at(x, .72)

air_clips(speed=10., nose=9, bank=24)
for name, a, b in (('Load', .3, 1.0), ('Unload', .3, 1.0)):
    clip(name, 1.25)
    for node in ('Door L', 'Door R'):
        w = 1 if node == 'Door L' else -1
        keys(node, (0, .06, a, b, 1.2, 1.25), loc=((0, 0, 0), (0, .06 * w, 0), (-1.18, .06 * w, 0), (-1.18, .06 * w, 0), (0, .06 * w, 0), (0, 0, 0)))
    # It dips when the squad steps in and rises when it leaves.
    keys('Flight', (0, .45, .6, .75, 1.25), rot=((0, 0, 0), (0, 0, 0), (2.5 if name == 'Load' else -2.5, 0, 0), (-1, 0, 0), (0, 0, 0)))
finish(view=8.)
