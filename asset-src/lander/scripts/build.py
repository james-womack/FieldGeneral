"""Lander: an open steel box with a bow ramp and a small wheelhouse at the stern. Carries two squads."""
from hulls import *

ship('lander', 'Lander', .155, beaches=True)
pivot('Ramp', 'Hull', (2.2, 0, .0))
# A flat bottom and high sides around the hold.
box('Bottom', 'Hull', (-.2, 0, -.2), (4.8, 1.9, .4), 'Hull red', .04, g=1)
box('Water line', 'Hull', (-.2, 0, .05), (4.86, 1.96, .14), 'Ink', 0)
box('Hold floor', 'Hull', (.4, 0, .15), (3.6, 1.5, .08), 'Deck', 0)
for s in (1, -1):
    side('Hull side', 'Hull', [(2.2, .1), (2.45, 1.05), (1.7, .92), (-2.55, .92), (-2.6, .1)], .74 * s if s > 0 else -1.0, 1.0 if s > 0 else -.74, 'Sage', .03, g=1)
    box('Rail', 'Hull', (-.2, .87 * s, .95), (3.6, .3, .06), 'Olive', 0)
    team('Side paint', 'Hull', [(1.3, 1.0 * s, .3), (-.9, 1.0 * s, .3), (-.9, 1.0 * s, .78), (1.3, 1.0 * s, .78)], (0, s, 0), t=.05, edge=.06)
    star('Hull', (.2, 1.0 * s, .54), .2, out=(0, s, 0), up=(0, 0, 1))
    for x in (1.2, .2, -.8):
        lathe('Tire', 'Hull', (x + .5, 1.02 * s, .2), (0, s, 0), [(0, .15), (.07, .15), (.075, .07)], 'Graphite', n=8)
box('Stern', 'Hull', (-2.2, 0, .5), (.8, 1.5, .8), 'Sage', .04, g=1)
for x in (1.4, .8, .2, -.4):
    box('Hold rib', 'Hull', (x, 0, .2), (.06, 1.46, .04), 'Slate', 0)
for s in (1, -1):
    box('Bench', 'Hull', (.5, .6 * s, .34), (2.4, .2, .08), 'Wood', 0)
house((-1.85, .0, .9), (.85, .95, .62), 'Olive', top=(.86, .9))
team('Cabin roof', 'Hull', [(-1.55, -.34, 1.52), (-1.55, .34, 1.52), (-2.15, .34, 1.52), (-2.15, -.34, 1.52)], t=.04, edge=.05)
cyl('Mast', 'Hull', (-2.3, .5, .9), (-2.3, .5, 2.0), .035, 'Steel', n=5)
radar((-1.85, 0, 1.56), .55)
cyl('Exhaust pipe', 'Hull', (-2.4, -.45, .85), (-2.4, -.45, 1.4), .08, 'Steel', n=8)
exhaust('Hull', (-2.4, -.45, 1.43), (-.4, 0, 1))
# The ramp stands up at the bow and lies on the beach when open.
prism('Ramp', 'Ramp', [(2.18, -.76, .0), (2.18, .76, .0), (2.3, .76, .0), (2.3, -.76, .0)], [(2.55, -.76, 1.15), (2.55, .76, 1.15), (2.66, .76, 1.12), (2.66, -.76, 1.12)], 'Olive', 0)
for i in range(3):
    k = .25 + i * .28
    box('Ramp bar', 'Ramp', (2.2 + .37 * k - .02, 0, 1.15 * k), (.06, 1.4, .06), 'Slate', 0)
team('Ramp paint', 'Ramp', [(2.37, -.5, .25), (2.37, .5, .25), (2.61, .5, .95), (2.61, -.5, .95)], (1, 0, -.3), t=.05, edge=.06, sink=.06)
flag_at(-2.5, .92, .6)
sea_clips(speed=7., roll=2.2, pitch=2.)
beach_clips(DRAFT)
for name in ('Load', 'Unload'):
    clip(name, 1.5)
    keys('Ramp', (0, .35, .45, 1.1, 1.45, 1.5), rot=((0, 0, 0), (0, 70, 0), (0, 67, 0), (0, 67, 0), (0, 0, 0), (0, 0, 0)))
    s = -1 if name == 'Load' else 1
    keys('Hull', (0, .5, .7, .9, 1.5), rot=((0, 0, 0), (0, .6, 0), (0, 1.2 * -s, 0), (0, 0, 0), (0, 0, 0)))
finish(view=8.)
