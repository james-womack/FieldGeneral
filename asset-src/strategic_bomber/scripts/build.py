"""Strategic bomber: a dark flying wing with a saw-tooth back edge, no tail and two bomb bays."""
from wings import *

aircraft('strategic_bomber', 'Strategic bomber', .148, at=(0, 0, .5), gear=.42, slide=-.15)
TOP = .5
# Center body between two swept wings.
side_points = [(1.95, 0), (.9, .85), (-1.55, 3.2), (-1.98, 3.02), (-1.2, 2.02), (-1.85, 1.38), (-1.25, .72), (-2.0, 0)]
outline = side_points + [(x, -y) for x, y in side_points[1:-1]][::-1]
plan('Wing', 'Flight', outline, .42, .58, 'Slate', .05, g=1, top=.985)
loft('Body', 'Flight', [(1.92, .52, .05, .05), (1.4, .56, .4, .2), (.5, .6, .72, .36), (-.6, .58, .68, .3), (-1.7, .52, .3, .1)], 'Graphite', n=12, power=2.2)
loft('Belly', 'Flight', [(1.3, .42, .3, .12), (.4, .32, .6, .3), (-.7, .36, .55, .24), (-1.3, .45, .3, .1)], 'Slate', n=10, power=2.6)
side('Cockpit', 'Flight', [(1.42, .72), (1.08, .98), (.6, 1.0), (.55, .8)], -.36, .36, 'Canopy', .06, narrow=[.6, .75, .7, .9], g=1)
for s in (1, -1):
    loft('Engine', 'Flight', [(.42, .68, .2, .1), (.3, .7, .3, .2), (-.5, .7, .3, .18), (-1.15, .58, .22, .06)], ['Blue steel', 'Ink'], n=8, power=3, y=.98 * s, mats=[1, 0, 0])
box('Slot', 'Flight', (-1.18, .98, .62), (.22, .4, .03), 'Signal', 0, m=True)
exhaust('Flight', (-1.35, .98, .64), m=True)
team('Wing paint', 'Flight', [(-.42, 1.62, .585), (-1.02, 2.3, .585), (-1.38, 2.05, .585), (-1.05, 1.62, .585)], m=True, t=.05, edge=.07, sink=.05)
team('Edge paint', 'Flight', [(-1.3, 2.78, .585), (-1.6, 3.02, .585), (-1.86, 2.92, .585), (-1.52, 2.62, .585)], m=True, t=.05, edge=.05, sink=.05)
team('Back paint', 'Flight', [(-.45, -.24, .9), (-.45, .24, .9), (-1.15, .2, .76), (-1.15, -.2, .76)], (-.2, 0, 1), t=.05, edge=.06, sink=.08)
star('Flight', (-.1, 0, .95), .3)
pivot('Flap L', 'Flight', (-1.5, 1.05, .5))
pivot('Flap R', 'Flight', (-1.5, -1.05, .5))
pivot('Aileron L', 'Flight', (-1.55, 2.46, .5))
pivot('Aileron R', 'Flight', (-1.55, -2.46, .5))
box('Flap', 'Flap L', (-1.58, 1.06, .5), (.22, .72, .07), 'Blue steel', .01, m=True, g=1, rot=(0, 0, -43))
box('Aileron', 'Aileron L', (-1.62, 2.52, .5), (.24, .95, .07), 'Blue steel', .01, m=True, g=1, rot=(0, 0, 38))
pivot('Bay L', 'Flight', (.0, .58, .05))
pivot('Bay R', 'Flight', (.0, -.58, .05))
box('Bay', 'Flight', (.0, 0, .06), (1.3, 1.1, .05), 'Ink', 0)
box('Bay door', 'Bay L', (.0, .29, .025), (1.34, .57, .05), 'Graphite', .01, m=True, g=1)
for i, s in enumerate((1, -1)):
    pivot(f'Bomb {i + 1}', 'Flight', (0, .28 * s, .3))
    lathe('Bomb', f'Bomb {i + 1}', (-.5, .28 * s, .3), (1, 0, 0), [(0, .1), (.15, .19), (.75, .19), (1.0, .03)], ['White', 'Signal'], n=10, mats=[0, 0, 1])
    for a in (45, 135):
        box('Bomb fin', f'Bomb {i + 1}', (-.44, .28 * s, .3), (.18, .5, .025), 'Signal', 0, rot=(a, 0, 0), about=(-.44, .28 * s, .3))
pivot('Muzzle', 'Flight', (0, 0, -.1), role='fixed')
leg(1.1, 0, .3, twin=True)
leg(-.75, .95, .4, twin=True)

air_clips(speed=12., bob=.05, bank=26)
for name in ('BankL', 'BankR'):
    S['now'] = next(c for c in S['clips'] if c['name'] == name)
    s = 1 if name == 'BankR' else -1
    for node, w in (('Flap L', 1), ('Flap R', -1)):
        keys(node, (0, .15, .3, .7, .85, 1), rot=((0, 0, 0), (0, -14 * s * w, 0), (0, 0, 0), (0, 0, 0), (0, 14 * s * w, 0), (0, 0, 0)))
S['now'] = S['clips'][-1]
clip('Fire', 2.25, shot=.6, shots=[.6, .95])
keys('Bay L', (0, .4, 1.5, 1.9, 2.25), rot=((0, 0, 0), (-95, 0, 0), (-95, 0, 0), (0, 0, 0), (0, 0, 0)))
keys('Bay R', (0, .4, 1.5, 1.9, 2.25), rot=((0, 0, 0), (95, 0, 0), (95, 0, 0), (0, 0, 0), (0, 0, 0)))
for i, t in enumerate((.6, .95)):
    keys(f'Bomb {i + 1}', (0, t - .1, t + .12, t + .4, t + .45, t + .6, t + .7, 2.25), loc=((0, 0, 0), (0, 0, 0), (.1, 0, -.7), (.3, 0, -2.8), (.3, 0, -3), (0, 0, 0), (0, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (0, 0, 0), (0, 12, 0), (0, 40, 0), (0, 40, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Flight', (0, .5, .8, 1.15, 1.7, 2.25), loc=((0, 0, 0), (0, 0, 0), (0, 0, .15), (0, 0, .3), (0, 0, .05), (0, 0, 0)), rot=((0, 0, 0), (0, 2, 0), (-3, -2, 0), (3, -3, 0), (0, 0, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'])
finish(view=9.)
