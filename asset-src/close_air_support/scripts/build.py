"""Close air support: a stubby jet with straight wings, two fat engines on its back, twin tails and a big nose
cannon."""
from wings import *

aircraft('close_air_support', 'Close air support', .155, at=(0, 0, .8), gear=.42, slide=.05)
WR, WT = (.75, -.5, .4, .7, .24), (.5, -.4, 2.95, .86, .12)
pivot('Elevator L', 'Flight', (-2.75, .55, .98))
pivot('Elevator R', 'Flight', (-2.75, -.55, .98))
pivot('Aileron L', 'Flight', (-.38, 2.1, .8))
pivot('Aileron R', 'Flight', (-.38, -2.1, .8))
pivot('Barrel', 'Flight', (2.7, 0, .58))
pivot('Muzzle', 'Flight', (3.25, 0, .58), role='fixed')
loft('Body', 'Flight', [(2.85, .7, .16, .16), (2.55, .74, .32, .32), (1.6, .78, .4, .42), (0, .78, .4, .42), (-1.6, .86, .3, .32), (-2.95, .98, .14, .16)], 'Sage', power=3)
loft('Canopy', 'Flight', [(2.35, 1.0, .12, .06), (1.95, 1.2, .25, .25), (1.35, 1.24, .25, .25), (.95, 1.12, .12, .12)], 'Canopy', n=10)
plate('Glint', 'Flight', [(2.05, .06, 1.38), (1.7, .07, 1.49), (1.7, .2, 1.43), (2.05, .17, 1.34)], .02, 'Glint', (.2, .3, 1), sink=.02)
# A row of teeth under the nose, like the old ground attackers.
for s in (1, -1):
    prism('Mouth', 'Flight', [(2.72, .24 * s, .5), (1.95, .375 * s, .5), (1.95, .375 * s, .72), (2.72, .26 * s, .66)], [(2.72, .28 * s, .5), (1.95, .42 * s, .5), (1.95, .42 * s, .72), (2.72, .3 * s, .66)], 'Signal', 0)
    for i in range(3):
        x = 2.55 - i * .24
        y = .3 + (2.72 - x) * .165
        mesh('Tooth', 'Flight', [(x, y * s, .7), (x - .2, (y + .035) * s, .71), (x - .1, (y + .02) * s, .54), (x - .1, (y - .08) * s, .66)], [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)] if s < 0 else [(2, 1, 0), (1, 3, 0), (2, 3, 1), (0, 3, 2)], 'White')
for i in range(7):
    a = 2 * math.pi * i / 7
    cyl('Barrel', 'Barrel', (2.6, .09 * math.cos(a), .58 + .09 * math.sin(a)), (3.2, .09 * math.cos(a), .58 + .09 * math.sin(a)), .038, 'Steel', n=5)
lathe('Barrel ring', 'Barrel', (3.02, 0, .58), (1, 0, 0), [(0, .14), (.08, .14)], 'Graphite', n=10)
lathe('Cannon base', 'Flight', (2.5, 0, .58), (1, 0, 0), [(0, .22), (.24, .2), (.25, .12)], 'Graphite', n=10)
wing('Wing', 'Flight', WR, WT, 'Olive')
team('Wing paint', 'Flight', on_wing(WR, WT, [(.4, 1.75), (.34, 2.65), (-.18, 2.65), (-.2, 1.75)]), m=True, t=.05, edge=.07, sink=.06)
star('Flight', (.08, 2.2, .95), .2, m=True)
box('Aileron', 'Aileron L', (-.5, 2.1, .8), (.26, 1.3, .07), 'Forest', .01, m=True, g=1)
loft('Wheel pod', 'Flight', [(.95, .55, .06, .06), (.6, .52, .16, .18), (-.5, .52, .16, .18), (-.9, .56, .06, .06)], 'Forest', n=8, y=.95, m=True)
# Engines.
lathe('Engine', 'Flight', (-.5, .66, 1.36), (-1, 0, 0), [(0, .3), (.02, .4), (.25, .42), (1.0, .38), (1.3, .26), (1.31, .16)], ['Forest', 'Ink', 'Signal', 'Silver'], n=12, m=True, mats=[1, 3, 0, 0, 0, 2])
box('Engine arm', 'Flight', (-1.0, .36, 1.18), (.7, .3, .2), 'Sage', 0, m=True)
exhaust('Flight', (-1.86, .66, 1.38), m=True)
team('Engine paint', 'Flight', [(-.8, .5, 1.775), (-.8, .82, 1.775), (-1.3, .82, 1.74), (-1.3, .5, 1.74)], (0, 0, 1), m=True, t=.05, edge=.05, sink=.08)
# Twin tail.
box('Tailplane', 'Flight', (-2.55, 0, .98), (.6, 2.3, .09), 'Olive', .02, g=1)
box('Elevator', 'Elevator L', (-2.9, .57, .98), (.28, 1.0, .06), 'Forest', .01, m=True, g=1)
side('Tail', 'Flight', [(-2.15, .7), (-2.35, 1.95), (-2.85, 1.95), (-3.0, .7)], 1.12, 1.22, 'Olive', .03, m=True)
team('Tail paint', 'Flight', [(-2.35, 1.22, 1.15), (-2.47, 1.22, 1.8), (-2.8, 1.22, 1.8), (-2.88, 1.22, 1.15)], (0, 1, 0), m=True, t=.04, edge=.05)
# Bombs under the wings.
for y in (1.45, 2.0):
    lathe('Bomb', 'Flight', (-.35, y, .4), (1, 0, 0), [(0, .05), (.2, .13), (.6, .13), (.85, .03)], ['Graphite', 'Hazard'], n=8, m=True, mats=[0, 0, 1])
    box('Pylon', 'Flight', (.05, y, .58), (.4, .06, .16), 'Forest', 0, m=True)
box('Belly', 'Flight', (-.3, 0, .2), (1.4, .4, .4), 'Olive', .1, g=1)
leg(1.55, 0, .4)
leg(.1, .95, .4)
S['meta']['turning'].append('Barrel')

air_clips(speed=11., bank=36)
clip('Fire', 1.75, shot=.35, shots=[.35 + .1 * i for i in range(9)])
spin('Barrel', 360 * 4, 0)
keys('Flight', (0, .3, .35, 1.2, 1.4, 1.75), rot=((0, 0, 0), (0, 13, 0), (0, 13, 0), (0, 11, 0), (0, -2, 0), (0, 0, 0)))
for i in range(9):
    key('Flight', .35 + i * .1, loc=(-.06 if i % 2 else -.14, 0, .03 if i % 2 else 0))
for t in (0, .3, 1.4, 1.75):
    key('Flight', t, loc=(0, 0, 0))
surfaces((0, .2, .4, 1.2, 1.4, 1.75), elevator_l=[0, -10, 0, 0, 10, 0], elevator_r=[0, -10, 0, 0, 10, 0])
weapon('Fire', ['Muzzle'])
finish(view=8.)
