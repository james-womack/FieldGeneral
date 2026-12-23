"""Armored personnel carrier: a tall tracked box with a sloped nose, a small gun and a rear ramp."""
from wheels import *

vehicle('armored_personnel_carrier', 'Armored personnel carrier', .16)
running_gear([1.45, .5, -.45, -1.4], .36, 1.32, .5, front=(2.3, .86), back=(-2.2, .74), end_r=.32, links=38)
box('Belly', 'Base', (0, 0, .66), (4.3, 2.0, .5), 'Graphite', .05, g=1)
side('Body', 'Hull', [(2.55, .98), (2.66, 1.2), (1.5, 2.22), (-2.4, 2.3), (-2.56, 2.1), (-2.5, .95)], -1.6, 1.6, 'Olive', .07, narrow=[.98, 1, .9, .9, .92, 1])
side('Skirt', 'Hull', [(2.5, .94), (2.3, 1.3), (-2.45, 1.3), (-2.45, .82), (1.9, .82)], 1.56, 1.66, 'Forest', .02, m=True)
plate('Wave board', 'Hull', [(2.5, -1.0, 1.4), (2.5, 1.0, 1.4), (1.98, .95, 1.86), (1.98, -.95, 1.86)], .08, 'Sage', (1, 0, 1), b=.02)
team('Nose paint', 'Hull', [(2.33, -.72, 1.6), (2.33, .72, 1.6), (2.05, .7, 1.845), (2.05, -.7, 1.845)], (1, 0, 1), t=.12, edge=.05)
lamp('Hull', (2.62, 1.26, 1.24), .12)
box('Lamp guard', 'Hull', (2.62, 1.26, 1.42), (.2, .36, .05), 'Graphite', 0, m=True)
team('Side paint', 'Hull', [(.45, 1.55, 1.42), (-1.5, 1.55, 1.42), (-1.45, 1.475, 1.98), (.5, 1.475, 1.98)], (0, 1, .1), t=.05, edge=.06, m=True)
for s in (1, -1):
    star('Hull', (-.5, 1.565 * s, 1.7), .24, out=(0, s, .13), up=(0, 0, 1))
camo('Hull', [[(1.25, 1.58, 1.34), (.75, 1.58, 1.34), (.9, 1.46, 2.1), (1.42, 1.47, 2.05)], [(-1.8, 1.58, 1.34), (-2.4, 1.58, 1.34), (-2.35, 1.46, 2.12), (-1.95, 1.46, 2.12)]], (0, 1, .1), m=True)
team('Roof paint', 'Hull', [(-1.0, -1.1, 2.27), (-1.0, .1, 2.27), (-2.1, .1, 2.29), (-2.1, -1.1, 2.29)], t=.04, edge=.06)
camo('Hull', [[(1.3, -1.3, 2.23), (1.35, -.2, 2.23), (.5, -.35, 2.24), (.3, -1.3, 2.245)]])
# Driver's hatch and engine grille in front.
lathe('Driver hatch', 'Hull', (.95, .8, 2.2), (0, 0, 1), [(0, .36), (.1, .34), (.12, .2)], 'Sage', n=12)
box('Periscope', 'Hull', (1.32, .8, 2.28), (.12, .4, .12), 'Optics', .02, g=1)
for i in range(4):
    box('Grille', 'Hull', (1.2 - i * .2, -.75, 2.26), (.1, .8, .04), 'Graphite', 0)
cyl('Exhaust pipe', 'Hull', (1.3, -1.3, 2.05), (1.18, -1.42, 2.5), .1, 'Steel', n=8)
exhaust('Hull', (1.17, -1.43, 2.52), (-.2, -.3, 1))
# Two leaves over the squad, and the ramp behind.
pivot('Hatch', 'Hull', (-1.05, .98, 2.32))
box('Hatch leaf', 'Hatch', (-1.55, .65, 2.35), (1.1, .66, .08), 'Sage', .02, g=1)
box('Hatch grip', 'Hatch', (-1.55, .5, 2.42), (.3, .06, .05), 'Graphite', 0)
pivot('Ramp', 'Hull', (-2.52, 0, .98))
box('Ramp', 'Ramp', (-2.58, 0, 1.52), (.12, 2.3, 1.08), 'Sage', .03, g=1)
team('Ramp paint', 'Ramp', [(-2.64, -.8, 1.24), (-2.64, .8, 1.24), (-2.64, .8, 1.8), (-2.64, -.8, 1.8)], (-1, 0, 0), t=.04, edge=.05)
box('Inside', 'Hull', (-2.5, 0, 1.52), (.12, 2.1, .96), 'Ink', 0)
box('Tail lamp', 'Hull', (-2.55, 1.38, 1.7), (.08, .16, .2), 'Signal', 0, m=True)
box('Water can', 'Hull', (-2.62, 1.36, 1.24), (.2, .32, .46), 'Forest', .03, g=1, m=True)
lathe('Cupola ring', 'Hull', (0, 0, 2.24), (0, 0, 1), [(0, .62), (.1, .6)], 'Graphite', n=16)
machine_gun('Hull', (0, 0, 2.5), 1.15, shield=False)
lathe('Cupola', 'Turret', (0, 0, 2.32), (0, 0, 1), [(0, .56), (.22, .52), (.32, .36)], 'Olive', n=12)
box('Cupola glass', 'Turret', (.5, 0, 2.45), (.12, .4, .12), 'Optics', 0)
medkit((-.4, 0, 2.6), high=1.5)

ground_clips(parts=[('Ramp', (-.8, .2, .3), (0, -70, 0)), ('Hatch', (-.2, .9, .8), (80, 0, 30))],
             idle=[look_around(yaw=10), ('Hatch', (0, 4.2, 4.5, 5.2, 5.5, 6), ((0, 0, 0), (0, 0, 0), (-28, 0, 0), (-24, 0, 0), (0, 0, 0), (0, 0, 0)))])
shots = [.2, .32, .44, .7, .82, .94]
clip('Fire', 1.5, shot=.2, shots=shots)
recoil_at(shots, back=.14, slow=.09)
hide_kit()
for name in ('Load', 'Unload'):
    clip(name, 1.25)
    keys('Ramp', (0, .35, .85, 1.25), rot=((0, 0, 0), (0, -112, 0), (0, -112, 0), (0, 0, 0)))
    keys('Hatch', (0, .3, .85, 1.2), rot=((0, 0, 0), (-105, 0, 0), (-105, 0, 0), (0, 0, 0)))
    d = -.05 if name == 'Load' else .04
    keys('Hull', (0, .5, .62, .8, 1.25), loc=((0, 0, 0), (0, 0, 0), (0, 0, d), (0, 0, d * .3), (0, 0, 0)))
    hide_kit()
treat()
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-8, 45])
finish()
