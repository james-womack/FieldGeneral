"""AWACS: a white jetliner under a big round radar that turns."""
from wings import *

aircraft('awacs', 'Awacs', .15, at=(0, 0, .75), gear=.42, slide=.1)
WR, WT = (.95, -.45, .4, .62, .24), (-.75, -1.25, 3.05, .8, .08)
pivot('Radome', 'Flight', (-.75, 0, 1.95))
pivot('Elevator L', 'Flight', (-2.8, .3, 1.05))
pivot('Elevator R', 'Flight', (-2.8, -.3, 1.05))
pivot('Aileron L', 'Flight', (-1.0, 2.2, .76))
pivot('Aileron R', 'Flight', (-1.0, -2.2, .76))
loft('Body', 'Flight', [(3.1, .7, .1, .1), (2.85, .74, .3, .3), (2.2, .82, .46, .46), (-1.3, .84, .48, .48), (-2.4, .98, .28, .3), (-3.15, 1.1, .1, .12)], ['Ivory', 'Cloud'], power=2.2, mats=[1, 0, 0, 0, 1])
side('Cockpit', 'Flight', [(2.88, .92), (2.66, 1.14), (2.36, 1.18), (2.32, .95)], -.34, .34, 'Canopy', .04, narrow=[.7, .8, .8, 1], g=1)
for x in (1.7, 1.25, .8, .35, -.1, -1.0, -1.45):
    plate('Window', 'Flight', [(x + .13, .475, .92), (x - .13, .475, .92), (x - .13, .46, 1.1), (x + .13, .46, 1.1)], .02, 'Canopy', (0, 1, .1), m=True, sink=.08)
wing('Wing', 'Flight', WR, WT, 'Cloud')
team('Wing paint', 'Flight', on_wing(WR, WT, [(-.12, 1.7), (-.38, 2.5), (-.98, 2.5), (-.76, 1.7)]), m=True, t=.05, edge=.07, sink=.06)
box('Aileron', 'Aileron L', (-1.12, 2.25, .76), (.26, 1.0, .06), 'Slate', .01, m=True, g=1, rot=(0, 0, 14))
lathe('Engine', 'Flight', (.95, 1.35, .38), (-1, 0, 0), [(0, .2), (.02, .28), (.75, .27), (1.05, .17), (1.06, .11)], ['Slate', 'Ink', 'Signal', 'Silver'], n=10, m=True, mats=[1, 3, 0, 0, 2])
box('Pylon', 'Flight', (.35, 1.35, .62), (.6, .08, .18), 'Cloud', 0, m=True)
exhaust('Flight', (-.13, 1.35, .38), m=True)
box('Belly', 'Flight', (0, 0, .22), (1.6, .5, .4), 'Cloud', .1, g=1)
box('Belly aerial', 'Flight', (1.5, 0, .2), (.3, .06, .4), 'Graphite', 0)
side('Tail', 'Flight', [(-1.95, 1.2), (-2.6, 2.3), (-3.15, 2.3), (-3.05, 1.15)], -.07, .07, 'Ivory', .03)
for s in (1, -1):
    team('Tail paint', 'Flight', [(-2.35, .07 * s, 1.55), (-2.68, .07 * s, 2.14), (-3.04, .07 * s, 2.14), (-2.98, .07 * s, 1.55)], (0, s, 0), t=.04, edge=.05)
wing('Elevator', 'Elevator L', (-2.45, -3.0, .12, 1.05, .1), (-2.85, -3.15, 1.3, 1.05, .05), 'Cloud')
team('Body paint', 'Flight', [(1.75, -.26, 1.255), (1.75, .26, 1.255), (.85, .26, 1.27), (.85, -.26, 1.27)], t=.04, edge=.06, sink=.08)
# The radar on its two struts.
for x in (-.4, -1.1):
    side('Strut', 'Flight', [(x + .12, 1.2), (x + .02, 1.85), (x - .14, 1.85), (x - .16, 1.2)], .2, .28, 'Slate', 0, m=True)
lathe('Radome', 'Radome', (-.75, 0, 1.82), (0, 0, 1), [(0, .5), (.08, 1.3), (.2, 1.42), (.34, 1.34), (.35, .5)], 'Slate', n=20)
box('Radome band', 'Radome', (-.75, 0, 2.17), (.5, 2.62, .04), 'Ivory', 0)
leg(2.0, 0, .35, twin=True)
leg(-.55, .7, .4, twin=True)
S['meta']['turning'].append('Radome')

air_clips(speed=12., bob=.05, bank=24)
for c in S['clips']:
    if c['name'] in ('Idle', 'Move', 'BankL', 'BankR'):
        S['now'] = c
        spin('Radome', 180 * length(), 2)
S['now'] = S['clips'][-1]
finish(view=9.)
