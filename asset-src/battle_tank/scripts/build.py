"""Battle tank: heavier than the tank, in green, with an arrow-shaped turret, armored skirts, a huge slotted
muzzle brake and a second gun on the roof."""
from wheels import *

vehicle('battle_tank', 'Battle tank', .152)
running_gear([1.95, 1.17, .39, -.39, -1.17, -1.95], .37, 1.52, .66, front=(2.78, .92), back=(-2.72, .86), end_r=.36, links=46)
box('Belly', 'Base', (0, 0, .72), (5.4, 2.3, .56), 'Graphite', .05, g=1)
side('Hull', 'Hull', [(2.98, .86), (3.12, 1.14), (1.55, 1.62), (-2.86, 1.66), (-3.0, 1.45), (-2.8, .8)], -1.2, 1.2, 'Olive', .06)
plan('Deck', 'Hull', both([(2.8, 1.5), (1.4, 1.88), (-2.9, 1.88), (-3.02, 1.7)]), 1.3, 1.62, 'Olive', .06, top=(.97, .97))
# Skirts in thick blocks.
for i, x in enumerate((1.98, 1.02, .06, -.9, -1.86)):
    box('Skirt', 'Hull', (x, 1.93, 1.06), (.9, .14, .62), ('Forest', 'Olive', 'Team', 'Olive', 'Forest')[i], .03, m=True, g=1)
box('Skirt edge', 'Hull', (.06, 1.915, 1.06), (.99, .13, .71), 'Edge', 0, m=True)
plate('Glacis', 'Hull', [(2.98, -1.0, 1.2), (2.98, 1.0, 1.2), (1.75, 1.0, 1.58), (1.75, -1.0, 1.58)], .05, 'Forest', (.3, 0, 1), g=1)
for x in (2.75, 2.45, 2.15):
    box('Armor block', 'Hull', (x, 0, 1.5 - (x - 1.75) * .3 + .1), (.22, 1.7, .1), 'Sage', .02, g=1, rot=(0, 17, 0))
camo('Hull', [[(1.9, 1.1, 1.6), (1.2, 1.8, 1.615), (.45, 1.8, 1.615), (.9, 1.1, 1.615)], [(-1.9, 1.1, 1.615), (-1.5, 1.8, 1.615), (-2.5, 1.8, 1.615), (-2.75, 1.1, 1.615)]], m=True)
lamp('Hull', (2.86, 1.22, 1.42), .12)
box('Exhaust pipe', 'Hull', (-3.02, .75, 1.34), (.12, .7, .3), 'Graphite', .02, m=True, g=1)
exhaust('Hull', (-3.1, .75, 1.36), (-1, 0, .3), m=True)
for i in range(5):
    box('Grille', 'Hull', (-2.75 + i * .2, 0, 1.68), (.1, 1.5, .05), 'Graphite', 0)
# Turret: long wedge cheeks that meet at the gun.
pivot('Turret', 'Hull', (-.3, 0, 1.66), role='aim')
lathe('Ring', 'Turret', (-.3, 0, 1.6), (0, 0, 1), [(0, 1.2), (.14, 1.2)], 'Graphite', n=18)
WEDGE = both([(1.75, .3), (.75, 1.42), (-1.35, 1.5), (-2.05, 1.2)])
plan('Turret armor', 'Turret', WEDGE, 1.74, 2.42, 'Olive', .06, top=(.78, .8), shift=(-.16, 0))
plan('Turret skirt', 'Turret', [(x * 1.03, y * 1.03) for x, y in WEDGE], 1.72, 1.92, 'Forest', .04)
for s in (1, -1):
    team('Cheek paint', 'Turret', [(-.05, 1.36 * s, 2.0), (-1.25, 1.4 * s, 2.0), (-1.2, 1.235 * s, 2.34), (-.12, 1.215 * s, 2.34)], (0, s, .3), t=.06, edge=.05)
    star('Turret', (-.68, 1.385 * s, 2.17), .16, out=(0, s, .45), up=(0, 0, 1))
box('Bustle', 'Turret', (-2.0, 0, 2.08), (.7, 1.9, .42), 'Forest', .05, g=1)
for y in (-.6, 0, .6):
    box('Bustle strap', 'Turret', (-2.0, y, 2.31), (.72, .08, .05), 'Canvas', 0)
team('Roof paint', 'Turret', [(-.75, -.95, 2.4), (-.75, .1, 2.4), (-1.45, .1, 2.4), (-1.45, -.95, 2.4)], t=.055, edge=.06)
camo('Turret', [[(-.9, -.98, 2.41), (-1.0, -1.08, 2.41), (-1.7, -.9, 2.41), (-1.65, .2, 2.41), (-1.52, .2, 2.41), (-1.52, -.98, 2.41)], [(.5, .2, 2.41), (.3, .8, 2.41), (-.3, .95, 2.41), (-.1, .2, 2.41)]])
lathe('Commander hatch', 'Turret', (-.95, .68, 2.38), (0, 0, 1), [(0, .38), (.16, .36), (.2, .24)], 'Sage', n=12)
box('Sight', 'Turret', (.1, -.62, 2.52), (.36, .32, .26), 'Graphite', .03, g=1)
box('Sight eye', 'Turret', (.29, -.62, 2.54), (.04, .22, .14), 'Optics', 0)
for s in (1, -1):
    for i in range(3):
        cyl('Smoke tube', 'Turret', (.32 - i * .24, (1.14 + i * .05) * s, 2.24), (.42 - i * .24, (1.34 + i * .05) * s, 2.4), .075, 'Graphite', n=6)
# Main gun.
pivot('Gun', 'Turret', (1.05, 0, 2.08), role='aim')
pivot('Kick', 'Gun', (1.05, 0, 2.08))
pivot('Recoil', 'Kick', (1.05, 0, 2.08))
pivot('Muzzle', 'Recoil', (4.95, 0, 2.08), role='fixed')
box('Mantlet', 'Kick', (1.3, 0, 2.08), (.8, .66, .5), 'Forest', .06, top=(.8, .9))
cyl('Barrel', 'Recoil', (1.5, 0, 2.08), (4.3, 0, 2.08), .17, 'Olive', r2=.15, n=12)
cyl('Sleeve', 'Recoil', (1.6, 0, 2.08), (2.3, 0, 2.08), .23, 'Sage', n=12)
cyl('Extractor', 'Recoil', (2.8, 0, 2.08), (3.35, 0, 2.08), .24, 'Forest', n=12)
box('Brake', 'Recoil', (4.55, 0, 2.08), (.78, .6, .42), 'Graphite', .05)
for x in (4.4, 4.68):
    box('Brake slot', 'Recoil', (x, 0, 2.08), (.13, .64, .24), 'Steel', 0)
cyl('Bore', 'Recoil', (4.9, 0, 2.08), (4.96, 0, 2.08), .13, 'Ink', n=10)
machine_gun('Turret', (-.95, .68, 2.56), .95, shield=True, turret='Turret2', gun='Gun2', muzzle='Muzzle2', recoil='Recoil2')
cyl('Aerial', 'Turret', (-2.1, -.8, 2.2), (-2.3, -.8, 3.9), .025, 'Graphite', n=5)

ground_clips(steps=5, idle=[look_around('Recoil2', 18, 4), ('Kick', (0, 2.6, 3.1, 3.9, 4.4, 6), ((0, 0, 0), (0, 0, 0), (0, -2.2, 0), (0, -2.2, 0), (0, 0, 0), (0, 0, 0)))])
clip('Fire', 1.75, shot=.12)
recoil_at([.12], back=.85, slow=.75)
keys('Kick', (0, .12, .19, .5, .8), rot=((0, 0, 0), (0, 0, 0), (0, -2.5, 0), (0, .5, 0), (0, 0, 0)))
keys('Hull', (0, .12, .22, .45, .7, 1.), rot=((0, 0, 0), (0, 0, 0), (0, -3.4, 0), (0, 1.1, 0), (0, -.3, 0), (0, 0, 0)), loc=((0, 0, 0), (0, 0, 0), (-.16, 0, .02), (0, 0, 0), (0, 0, 0), (0, 0, 0)))
shots = [.2, .32, .44, .7, .82, .94]
clip('Fire2', 1.5, shot=.2, shots=shots)
recoil_at(shots, 'Recoil2', back=.12, slow=.09)
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-5, 24])
weapon('Fire2', ['Muzzle2'], turrets=['Turret2'], guns=['Gun2'], elevation=[-8, 50])
finish(view=8.)
