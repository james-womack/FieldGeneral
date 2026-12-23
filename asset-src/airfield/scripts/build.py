"""Airfield: a round hangar and a wind sock beside an open apron with runway marks. The advanced tier adds a tall
control tower with a turning radar."""
from yard import *

site('airfield', 'Airfield', stand=.66)
ground('Asphalt pad', marks=None, rim='Concrete')
# Runway marks run across the apron.
for x in (-.35, .45, 1.25, 2.05):
    box('Center line', 'Body', (x + .2, -1.2, .06), (.5, .12, .02), 'Ivory', 0)
for y in (-2.1, -1.8, -1.5, -.9, -.6, -.3):
    box('Threshold', 'Body', (2.75, y, .06), (.36, .14, .02), 'Ivory', 0)
for x in (-.55, .5, 1.55, 2.6):
    for y in (-2.78, .38):
        ball('Edge light', 'Body', (x, y, .06), .09, 'Optics' if y < 0 else 'Signal', n=6, rows=3, low=0)
# Hangar at the back, open toward +X.
quonset('Hangar', 'Body', -3.0, -1.05, -1.2, 1.55, 'Silver', high=1.12, ends='Slate')
for x in (-2.95, -2.0, -1.12):
    quonset('Hangar rib', 'Body', x - .06, x + .06, -1.2, 1.62, 'Steel', high=1.12, ends='Steel')
box('Hangar dark', 'Body', (-1.02, -1.2, .7), (.06, 2.1, 1.24), 'Ink', 0)
pivot('Door', 'Body', (-.96, -1.2, .1))
for i in range(4):
    box('Hangar door', 'Door', (-.96, -1.2, .24 + i * .31), (.08, 2.1, .28), 'Cloud' if i % 2 else 'Blue steel', 0)
for s in (1, -1):
    a0, a1 = math.radians(48), math.radians(74)
    p = [(-1.2 + s * 1.55 * math.cos(a), .05 + 1.12 * 1.55 * math.sin(a)) for a in (a0, a1)]
    team('Hangar paint', 'Body', [(-1.25, p[0][0], p[0][1]), (-2.85, p[0][0], p[0][1]), (-2.85, p[1][0], p[1][1]), (-1.25, p[1][0], p[1][1])], (0, s, 1.2), t=.06, edge=.06)
# Offices along the left edge.
box('Office', 'Body', (.9, 2.2, .62), (3.6, 1.3, 1.14), 'Concrete', .05)
roof('Office roof', 'Body', (-.6, 1.72), (2.35, 2.68), 1.2)
windows('Body', (.9, 1.53, .72), 4, .8, (.52, .4), 0)
box('Fuel tank', 'Body', (-1.9, 1.5, .3), (1.2, .5, .4), 'Concrete dark', .02, g=1)
lathe('Fuel tank', 'Body', (-2.55, 1.5, .72), (1, 0, 0), [(0, .2), (.1, .36), (1.2, .36), (1.3, .2)], 'Ivory', n=10)
lathe('Fuel band', 'Body', (-2.0, 1.5, .72), (1, 0, 0), [(0, .375), (.2, .375)], 'Signal', n=10)
# Wind sock.
cyl('Sock pole', 'Body', (2.8, 2.75, 1.0), (2.8, 2.75, 2.7), .05, 'Ivory', n=6)
for i, c in enumerate(('Orange', 'White', 'Orange')):
    cyl('Wind sock', 'Body', (2.8 - i * .3, 2.75, 2.62), (2.5 - i * .3, 2.75, 2.62 - .02), .2 - i * .04, c, r2=.16 - i * .04, n=8)
flagpole((-2.85, 2.85), 4.6)
# The upgrade.
box('Tower', 'Advanced', (-1.0, 2.2, 1.9), (1.0, 1.0, 3.7), 'Concrete', .06, top=(.86, .86))
box('Tower band', 'Advanced', (-1.0, 2.2, 3.4), (1.3, 1.3, .14), 'Hazard', 0)
plan('Tower glass', 'Advanced', [(-1.0 + .72 * math.cos(a * math.pi / 4 + .39), 2.2 + .72 * math.sin(a * math.pi / 4 + .39)) for a in range(8)], 3.46, 4.02, 'Canopy', .03, top=1.2)
plan('Tower roof', 'Advanced', [(-1.0 + .96 * math.cos(a * math.pi / 4 + .39), 2.2 + .96 * math.sin(a * math.pi / 4 + .39)) for a in range(8)], 4.02, 4.2, 'Team', .04, top=.86)
pivot('Radar', 'Advanced', (-1.0, 2.2, 4.2))
cyl('Radar mast', 'Radar', (-1.0, 2.2, 4.15), (-1.0, 2.2, 4.5), .07, 'Steel', n=6)
side('Radar bar', 'Radar', [(-.86, 4.45), (-.96, 4.6), (-.86, 4.8), (-.94, 4.8), (-1.06, 4.6), (-.94, 4.45)], 1.5, 2.9, 'Ivory', 0)

for name, seconds in (('Idle', 4.), ('Produce', 2.)):
    flag_loop(name, seconds)
    spin('Radar', 360, 2)
    if name == 'Produce':
        for i in range(9):
            key('Body', i / 4, scale=(1, 1, 1.015 if i % 2 else 1))
S['meta']['turning'] = ['Radar']
site_clips(4.6, door=('Door', (0, 0, 1.0), (0, 0, 0)))
finish(view=8.)
