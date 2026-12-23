"""City: apartment blocks of different heights around a small square with a tree."""
from yard import *

site('city', 'City', tiers=False)
ground('Pave', marks=None, rim='Concrete dark')


def block(x, y, w, d, h, c, floors, top='Slate'):
    box('Block', 'Body', (x, y, h / 2 + .05), (w, d, h), c, .04)
    box('Cornice', 'Body', (x, y, h + .06), (w + .12, d + .12, .12), top, 0)
    step = (h - .5) / floors
    for k in range(floors):
        z = .62 + step * (k + .5)
        # A lit band of glass on each floor, broken by the wall between.
        for i in range(max(1, round(d / .55))):
            n = max(1, round(d / .55))
            box('Window', 'Body', (x + w / 2, y + (i - (n - 1) / 2) * d / n * .92, z), (.06, d / n * .55, step * .52), 'Canopy' if (i + k) % 3 else 'Hazard', 0)
        for i in range(max(1, round(w / .55))):
            n = max(1, round(w / .55))
            box('Window', 'Body', (x + (i - (n - 1) / 2) * w / n * .92, y - d / 2, z), (w / n * .55, .06, step * .52), 'Canopy' if (i + k) % 4 else 'Hazard', 0)


block(-2.2, 2.2, 1.5, 1.5, 3.9, 'Ivory', 5)
block(-2.2, .55, 1.5, 1.5, 2.6, 'Brick', 3, 'Ivory')
block(-2.25, -1.6, 1.4, 2.4, 1.7, 'Sand', 2, 'Brick')
block(-.45, 2.25, 1.6, 1.4, 2.9, 'Cloud', 4)
block(1.75, 2.3, 2.2, 1.3, 1.6, 'Brick', 2, 'Ivory')
roof('Tower roof', 'Body', (-2.75, 1.65), (-1.65, 2.75), 4.03)
roof('Block roof', 'Body', (-2.72, 0), (-1.68, 1.1), 2.73)
roof('Block roof', 'Body', (-1.02, 1.75), (.12, 2.75), 3.03)
roof('Low roof', 'Body', (.9, 1.85), (2.6, 2.75), 1.73)
# Awnings over the shops are in the owner's color too.
for y in (-2.3, -1.6, -.9):
    team('Awning', 'Body', [(-1.55, y - .28, .82), (-1.55, y + .28, .82), (-1.2, y + .28, .64), (-1.2, y - .28, .64)], (1, 0, 1), t=.03, edge=.03)
    box('Shop window', 'Body', (-1.54, y, .42), (.06, .5, .5), 'Optics', 0)
# Square with a tree and lamps.
cyl('Trunk', 'Body', (2.6, .95, .05), (2.6, .95, .6), .07, 'Wood', n=5)
ball('Tree', 'Body', (2.6, .95, .95), (.42, .42, .5), 'Moss', n=8, rows=5, angle=10)
for x, y in ((-.95, -2.75), (-.95, 1.05)):
    cyl('Lamp post', 'Body', (x, y, .05), (x, y, 1.1), .04, 'Graphite', n=5)
    ball('Lamp', 'Body', (x, y, 1.15), .12, 'Hazard', n=6, rows=4)
pivot('Fan', 'Body', (1.1, 2.3, 1.95))
lathe('Fan housing', 'Body', (1.1, 2.3, 1.72), (0, 0, 1), [(0, .3), (.2, .3)], 'Steel', n=10)
for a in (0, 90):
    box('Fan blade', 'Fan', (1.1, 2.3, 1.95), (.5, .1, .03), 'Ink', 0, rot=(0, 0, a))
exhaust('Body', (-.1, 2.6, 3.1), (0, 0, 1))
flagpole((-2.85, 2.85), 5.4)

flag_loop('Idle', 2.)
spin('Fan', 720, 2)
S['meta']['turning'] = ['Fan']
site_clips(5.4, tiers=False)
finish(view=8.)
