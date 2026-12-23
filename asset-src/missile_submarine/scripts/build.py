"""Missile submarine: longer than the submarine, with its sail far forward and a humped back full of launch
hatches."""
from hulls import *

ship('missile_submarine', 'Missile submarine', .138, dives=1.25)
pivot('Hatches L', 'Hull', (-.7, .34, .92))
pivot('Hatches R', 'Hull', (-.7, -.34, .92))
pivot('Missile', 'Hull', (-.25, .18, .2))
pivot('Screw', 'Hull', (-3.38, 0, .02))
pivot('Torpedo', 'Hull', (2.5, 0, -.12))
pivot('Muzzle', 'Hull', (3.4, 0, -.12), role='fixed')
pivot('Muzzle2', 'Hull', (-.25, .18, 1.05), role='fixed')
loft('Body', 'Hull', [(3.4, 0, .22, .22), (3.1, .02, .5, .46), (2.3, .05, .7, .62), (-1.8, .05, .7, .62), (-2.7, .04, .4, .38), (-3.35, .02, .14, .14)], 'Graphite', n=14)
loft('Belly', 'Hull', [(3.0, -.16, .46, .36), (2.3, -.14, .66, .5), (-1.8, -.14, .66, .5), (-2.6, -.08, .38, .32)], 'Hull red', n=10)
plan('Fore deck', 'Hull', [(2.75, 0), (2.5, .2), (.9, .24), (.9, -.24), (2.5, -.2)], .55, .71, 'Slate', .02, g=1)
# The hump over the missile tubes.
side('Hump', 'Hull', [(.75, .5), (.5, .9), (-1.75, .9), (-2.45, .45)], -.44, .44, 'Slate', .07, narrow=[1.1, .92, .92, .8])
for i in range(4):
    x = .2 - i * .52
    cyl('Tube', 'Hull', (x, .19, .86), (x, .19, .912), .15, 'Ink', n=10, m=True)
    cyl('Hatch', 'Hatches L', (x, .19, .9), (x, .19, .95), .175, 'Ivory', n=10, m=True)
    box('Hatch hinge', 'Hatches L', (x, .355, .92), (.14, .06, .06), 'Hazard', 0, m=True)
lathe('Missile', 'Missile', (-.32, .19, -.35), (0, 0, 1), [(0, .07), (.06, .11), (.85, .11), (1.1, .02)], ['White', 'Signal', 'Slate'], n=8, mats=[2, 0, 1])
# Sail.
plan('Sail', 'Hull', [(2.05, 0), (1.92, .17), (1.4, .22), (1.0, .14), (.85, 0), (1.0, -.14), (1.4, -.22), (1.92, -.17)], .6, 1.55, 'Blue steel', .05, top=.88, g=1)
box('Sail glass', 'Hull', (1.86, 0, 1.36), (.2, .24, .12), 'Canopy', 0)
for s in (1, -1):
    team('Sail paint', 'Hull', [(1.72, .2 * s, .86), (1.1, .175 * s, .86), (1.13, .155 * s, 1.36), (1.68, .185 * s, 1.36)], (0, s, .05), t=.05, edge=.05, sink=.08)
    plate('Plane', 'Hull', [(1.7, .15 * s, 1.12), (1.62, .95 * s, 1.12), (1.28, .95 * s, 1.12), (1.2, .15 * s, 1.12)], .03, 'Slate', sink=.03)
    team('Plane paint', 'Hull', [(1.6, .5 * s, 1.15), (1.55, .88 * s, 1.15), (1.31, .88 * s, 1.15), (1.28, .5 * s, 1.15)], t=.03, edge=.03)
    plate('Tail plane', 'Hull', [(-2.65, .22 * s, .04), (-2.9, .95 * s, .04), (-3.25, .95 * s, .04), (-3.15, .1 * s, .04)], .03, 'Blue steel', sink=.03)
    side('Tail fin', 'Hull', [(-2.8, .0), (-2.95, .55), (-3.22, .55), (-3.2, .0)], .88 * s - .03, .88 * s + .03, 'Blue steel', 0)
team('Hump paint', 'Hull', [(-1.62, -.3, .9), (-1.62, .3, .9), (-1.76, .28, .9), (-1.76, -.28, .9)], t=.03, edge=.02)
team('Bow paint', 'Hull', [(2.45, -.13, .71), (2.45, .13, .71), (2.12, .16, .71), (2.12, -.16, .71)], t=.04, edge=.03)
side('Rudder', 'Hull', [(-2.6, .25), (-2.9, 1.1), (-3.25, 1.1), (-3.2, .1)], -.05, .05, 'Blue steel', .02, g=1)
for s in (1, -1):
    team('Rudder paint', 'Hull', [(-2.88, .05 * s, .7), (-2.98, .05 * s, 1.02), (-3.2, .05 * s, 1.02), (-3.18, .05 * s, .7)], (0, s, 0), t=.03, edge=.02)
for x, h in ((1.5, 2.1), (1.3, 1.9)):
    cyl('Mast', 'Hull', (x, 0, 1.5), (x, 0, h), .035, 'Steel', n=5)
for a in range(5):
    box('Screw blade', 'Screw', (-3.42, 0, .22), (.05, .15, .34), 'Brass', 0, rot=(a * 72, 0, 22), about=(-3.42, 0, .02))
cyl('Screw hub', 'Screw', (-3.5, 0, .02), (-3.3, 0, .02), .07, 'Brass', n=6)
S['meta']['turning'].append('Screw')
torpedo('Torpedo', None, (2.5, 0, -.12), .9, .1)
exhaust('Hull', (.95, 0, 1.58), (-.4, 0, 1))
sea_clips(speed=7., roll=1.8)
S['now'] = S['clips'][1]
spin('Screw', 720, 0)
dive_clips(5.)
spin('Screw', 720, 0)
clip('Fire', 1.75, shot=.35)
keys('Torpedo', (0, .3, .4, .8, .84, 1.2, 1.3, 1.75), loc=((0, 0, 0), (0, 0, 0), (.3, 0, .04), (2.6, 0, .06), (3., 0, .0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Hull', (0, .33, .45, .8, 1.3), loc=((0, 0, 0), (0, 0, 0), (-.16, 0, 0), (.03, 0, 0), (0, 0, 0)), rot=((0, 0, 0), (0, 0, 0), (0, -2, 0), (0, .6, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'])
clip('Fire2', 2.25, shot=.6)
for node, w in (('Hatches L', -1), ('Hatches R', 1)):
    keys(node, (0, .35, 1.5, 1.9, 2.25), rot=((0, 0, 0), (100 * w, 0, 0), (100 * w, 0, 0), (0, 0, 0), (0, 0, 0)))
keys('Missile', (0, .5, .6, .8, 1.1, 1.14, 1.5, 1.6, 2.25), loc=((0, 0, 0), (0, 0, 0), (0, 0, .5), (0, 0, 2.2), (.4, 0, 5.2), (.4, 0, 5.4), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Hull', (0, .55, .72, 1.1, 1.5), loc=((0, 0, 0), (0, 0, 0), (0, 0, -.14), (0, 0, .04), (0, 0, 0)))
weapon('Fire2', ['Muzzle2'])
clip('Scan', 1.75)
keys('Hull', (0, .4, .8, 1.2, 1.75), rot=((0, 0, 0), (0, 0, 3), (0, 0, 0), (0, 0, -3), (0, 0, 0)))
finish(view=8.)
