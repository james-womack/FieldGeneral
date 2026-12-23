"""Bomber: a long tube with high swept wings, four engine pods and bomb doors in the belly."""
from wings import *

aircraft('bomber', 'Bomber', .148, at=(0, 0, .75), gear=.42, slide=.1)
WR, WT = (1.15, -.35, .4, 1.12, .24), (-.75, -1.3, 3.15, 1.16, .08)
pivot('Elevator L', 'Flight', (-2.75, .3, .98))
pivot('Elevator R', 'Flight', (-2.75, -.3, .98))
pivot('Aileron L', 'Flight', (-.98, 2.2, 1.14))
pivot('Aileron R', 'Flight', (-.98, -2.2, 1.14))
pivot('Bay L', 'Flight', (.2, .36, .22))
pivot('Bay R', 'Flight', (.2, -.36, .22))
for i, x in enumerate((.75, .2, -.35)):
    pivot(f'Bomb {i + 1}', 'Flight', (x, 0, .48))
    lathe('Bomb', f'Bomb {i + 1}', (x - .24, 0, .48), (1, 0, 0), [(0, .06), (.1, .13), (.34, .14), (.48, .03)], ['Graphite', 'Hazard'], n=8, mats=[0, 0, 1])
    for a in (0, 90):
        box('Bomb fin', f'Bomb {i + 1}', (x - .22, 0, .48), (.12, .3, .02), 'Hazard', 0, rot=(a, 0, 0))
pivot('Muzzle', 'Flight', (.2, 0, 0), role='fixed')
loft('Body', 'Flight', [(3.1, .72, .12, .12), (2.85, .74, .3, .3), (2.2, .76, .44, .46), (.5, .74, .46, .5), (-1.2, .76, .44, .46), (-2.4, .92, .24, .28), (-3.1, 1.02, .1, .14)], 'Forest', power=2.8)
side('Cockpit', 'Flight', [(2.9, 1.0), (2.62, 1.26), (2.2, 1.28), (2.15, 1.0)], -.3, .3, 'Canopy', .06, narrow=[.85, .8, .8, 1], g=1)
ball('Nose glass', 'Flight', (3.0, 0, .66), (.18, .17, .15), 'Optics', n=8, rows=5)
wing('Wing', 'Flight', WR, WT, 'Olive')
team('Wing paint', 'Flight', on_wing(WR, WT, [(-.18, 1.8), (-.42, 2.6), (-1.0, 2.6), (-.74, 1.8)]), m=True, t=.05, edge=.07, sink=.06)
box('Aileron', 'Aileron L', (-1.12, 2.3, 1.14), (.3, 1.1, .06), 'Forest', .01, m=True, g=1, rot=(0, 0, 14))
team('Spine paint', 'Flight', [(1.75, -.24, 1.21), (1.75, .24, 1.21), (1.2, .24, 1.22), (1.2, -.24, 1.22)], t=.04, edge=.05, sink=.06)
star('Flight', (-.35, 0, 1.24), .3)
# Engines hang in front of the wing.
for y, x in ((1.3, .62), (2.25, -.02)):
    lathe('Engine', 'Flight', (x + .5, y, .8), (-1, 0, 0), [(0, .17), (.02, .24), (.75, .23), (1.05, .15), (1.06, .1)], ['Sage', 'Ink', 'Signal'], n=10, m=True, mats=[1, 0, 0, 0, 2])
    box('Pylon', 'Flight', (x - .1, y, 1.03), (.6, .08, .2), 'Forest', 0, m=True)
exhaust('Flight', (-.0, 1.3, .8), m=True)
# Tail.
side('Tail', 'Flight', [(-1.95, 1.1), (-2.6, 2.35), (-3.2, 2.35), (-3.05, 1.05)], -.07, .07, 'Forest', .03)
for s in (1, -1):
    team('Tail paint', 'Flight', [(-2.35, .07 * s, 1.55), (-2.68, .07 * s, 2.18), (-3.08, .07 * s, 2.18), (-3.0, .07 * s, 1.55)], (0, s, 0), t=.04, edge=.05)
wing('Elevator', 'Elevator L', (-2.4, -3.0, .12, 1.0, .1), (-2.9, -3.2, 1.3, 1.0, .05), 'Olive')
ball('Tail gun', 'Flight', (-3.12, 0, .92), .1, 'Graphite', n=6, rows=4)
box('Bay', 'Flight', (.2, 0, .27), (1.7, .66, .05), 'Ink', 0)
box('Bay door', 'Bay L', (.2, .18, .21), (1.74, .35, .05), 'Olive', .01, m=True, g=1)
box('Belly', 'Flight', (-1.5, 0, .3), (.5, .5, .18), 'Forest', .05, g=1)
box('Belly', 'Flight', (1.6, 0, .24), (.5, .5, .18), 'Forest', .05, g=1)
team('Belly mark', 'Flight', [(1.8, .16, .14), (1.8, -.16, .14), (1.42, -.16, .14), (1.42, .16, .14)], (0, 0, -1), t=.03, edge=.03)
box('Keel', 'Flight', (1.6, 0, .07), (.3, .1, .14), 'Graphite', 0)
leg(1.95, 0, .35, twin=True)
leg(-1.05, .5, .4, twin=True)

air_clips(speed=12., bob=.05, bank=24)
clip('Fire', 2., shot=.55, shots=[.55, .75, .95])
keys('Bay L', (0, .35, 1.35, 1.7, 2), rot=((0, 0, 0), (-95, 0, 0), (-95, 0, 0), (0, 0, 0), (0, 0, 0)))
keys('Bay R', (0, .35, 1.35, 1.7, 2), rot=((0, 0, 0), (95, 0, 0), (95, 0, 0), (0, 0, 0), (0, 0, 0)))
for i, t in enumerate((.55, .75, .95)):
    keys(f'Bomb {i + 1}', (0, t - .1, t + .1, t + .35, t + .4, t + .5, t + .6, 2), loc=((0, 0, 0), (0, 0, 0), (.1, 0, -.7), (.25, 0, -2.6), (.25, 0, -2.8), (0, 0, 0), (0, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (0, 0, 0), (0, 14, 0), (0, 45, 0), (0, 45, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Flight', (0, .5, 1.1, 1.6, 2), loc=((0, 0, 0), (0, 0, 0), (0, 0, .22), (0, 0, .05), (0, 0, 0)), rot=((0, 0, 0), (0, 2, 0), (0, -3, 0), (0, 0, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'])
finish(view=9.)
