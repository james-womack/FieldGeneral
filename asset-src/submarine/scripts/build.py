"""Submarine: a round, dark hull with a tall sail in the middle. It fires torpedoes from the bow."""
from hulls import *

ship('submarine', 'Submarine', .155, dives=1.2)
pivot('Scope', 'Hull', (.25, 0, 1.5))
pivot('Screw', 'Hull', (-2.95, 0, .02))
pivot('Tube doors', 'Hull', (2.6, 0, -.05))
pivot('Torpedo', 'Hull', (2.0, 0, -.12))
pivot('Muzzle', 'Hull', (2.9, 0, -.12), role='fixed')
loft('Body', 'Hull', [(2.9, .0, .2, .2), (2.6, .02, .46, .42), (1.9, .05, .64, .58), (-1.2, .05, .64, .58), (-2.3, .04, .36, .34), (-2.9, .02, .13, .13)], 'Slate', n=14)
loft('Belly', 'Hull', [(2.5, -.16, .42, .34), (1.9, -.14, .6, .46), (-1.2, -.14, .6, .46), (-2.2, -.08, .34, .3)], 'Hull red', n=10)
plan('Deck', 'Hull', [(2.2, -.14), (2.35, 0), (2.2, .14), (1.8, .24), (-1.4, .24), (-2.1, .1), (-2.1, -.1), (-1.4, -.24), (1.8, -.24)], .5, .66, 'Graphite', .02, g=1)
# Sail with diving planes.
plan('Sail', 'Hull', [(.85, 0), (.7, .17), (.1, .23), (-.5, .15), (-.75, 0), (-.5, -.15), (.1, -.23), (.7, -.17)], .55, 1.5, 'Blue steel', .05, top=.88, g=1)
box('Sail glass', 'Hull', (.62, 0, 1.3), (.22, .24, .12), 'Canopy', 0)
for s in (1, -1):
    team('Sail paint', 'Hull', [(.45, .222 * s, .82), (-.38, .2 * s, .82), (-.34, .175 * s, 1.32), (.4, .2 * s, 1.32)], (0, s, .05), t=.05, edge=.05, sink=.08)
team('Sail top', 'Hull', [(.05, -.12, 1.5), (.05, .12, 1.5), (-.42, .09, 1.5), (-.42, -.09, 1.5)], t=.04, edge=.02)
wing_y = .95
for s in (1, -1):
    plate('Plane', 'Hull', [(.55, .15 * s, 1.08), (.45, wing_y * s, 1.08), (.1, wing_y * s, 1.08), (.02, .15 * s, 1.08)], .03, 'Slate', sink=.03)
    plate('Tail plane', 'Hull', [(-2.25, .2 * s, .04), (-2.5, .85 * s, .04), (-2.85, .85 * s, .04), (-2.75, .1 * s, .04)], .03, 'Blue steel', sink=.03)
    team('Plane paint', 'Hull', [(.42, .5 * s, 1.11), (.36, .88 * s, 1.11), (.13, .88 * s, 1.11), (.1, .5 * s, 1.11)], t=.03, edge=.03)
side('Rudder', 'Hull', [(-2.2, .2), (-2.5, .95), (-2.85, .95), (-2.8, .1)], -.05, .05, 'Blue steel', .02, g=1)
team('Bow paint', 'Hull', [(1.75, -.16, .66), (1.75, .16, .66), (1.1, .16, .66), (1.1, -.16, .66)], t=.04, edge=.04)
team('Stern paint', 'Hull', [(-.95, -.16, .66), (-.95, .16, .66), (-1.5, .16, .66), (-1.5, -.16, .66)], t=.04, edge=.04)
cyl('Periscope', 'Scope', (.25, 0, 1.3), (.25, 0, 2.25), .04, 'Steel', n=6)
box('Periscope head', 'Scope', (.28, 0, 2.27), (.16, .1, .14), 'Graphite', .01, g=1)
box('Periscope eye', 'Scope', (.37, 0, 2.28), (.03, .07, .08), 'Optics', 0)
cyl('Aerial', 'Hull', (-.2, 0, 1.45), (-.2, 0, 1.95), .025, 'Steel', n=5)
for a in range(5):
    box('Screw blade', 'Screw', (-2.98, 0, .2), (.05, .14, .3), 'Brass', 0, rot=(a * 72, 0, 22), about=(-2.98, 0, .02))
cyl('Screw hub', 'Screw', (-3.06, 0, .02), (-2.86, 0, .02), .07, 'Brass', n=6)
S['meta']['turning'].append('Screw')
for y in (-.2, .2):
    cyl('Tube door', 'Tube doors', (2.62, y, .1), (2.82, y, .1), .09, 'Ink', n=8)
torpedo('Torpedo', None, (2.0, 0, -.12), .9, .1)
exhaust('Hull', (-.62, 0, 1.52), (-.4, 0, 1))
sea_clips(speed=7., roll=2.2, idle=[('Scope', (0, 1.2, 2.2, 3.2, 4.4, 6), ((0, 0, 0), (0, 0, 50), (0, 0, 50), (0, 0, -45), (0, 0, 0), (0, 0, 0)))])
S['now'] = S['clips'][1]
spin('Screw', 720, 0)
dive_clips()
spin('Screw', 720, 0)
S['now'] = S['clips'][-2]
keys('Scope', (0, 1.2, 2.2, 3.2, 4.4, 6), rot=((0, 0, 0), (0, 0, 50), (0, 0, 50), (0, 0, -45), (0, 0, 0), (0, 0, 0)))
clip('Fire', 1.75, shot=.35)
keys('Torpedo', (0, .3, .4, .8, .84, 1.2, 1.3, 1.75), loc=((0, 0, 0), (0, 0, 0), (.3, 0, .04), (2.6, 0, .06), (3., 0, .0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Hull', (0, .33, .45, .8, 1.3), loc=((0, 0, 0), (0, 0, 0), (-.16, 0, 0), (.03, 0, 0), (0, 0, 0)), rot=((0, 0, 0), (0, 0, 0), (0, -2.5, 0), (0, .8, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'])
clip('Scan', 1.75)
keys('Scope', (0, .3, .6, 1.2, 1.5, 1.75), loc=((0, 0, 0), (0, 0, .25), (0, 0, .25), (0, 0, .25), (0, 0, 0), (0, 0, 0)), rot=((0, 0, 0), (0, 0, 0), (0, 0, 120), (0, 0, 360), (0, 0, 360), (0, 0, 360)))
S['meta']['turning'].append('Scope')
finish(view=8.)
