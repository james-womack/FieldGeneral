"""Heavy lander: a hovercraft on a black skirt with two big fans at the stern and a wide deck for vehicles."""
from hulls import *

ship('heavy_lander', 'Heavy lander', .142, beaches=True)
pivot('Skirt', 'Hull', (0, 0, .1))
pivot('Ramp', 'Hull', (2.55, 0, .42))
pivot('Fan L', 'Hull', (-2.75, .85, 1.45))
pivot('Fan R', 'Hull', (-2.75, -.85, 1.45))
# The rubber skirt in fat folds.
rounded = [(3.0, -1.0), (3.25, -.6), (3.25, .6), (3.0, 1.0), (2.5, 1.45), (-2.6, 1.5), (-3.1, 1.15), (-3.1, -1.15), (-2.6, -1.5), (2.5, -1.45)]
plan('Skirt low', 'Skirt', [(x * .97, y * .94) for x, y in rounded], -DRAFT, -.05, 'Ink', .1, g=2)
plan('Skirt', 'Skirt', rounded, -.1, .42, 'Graphite', .14, g=2)
plan('Deck', 'Hull', [(x * .95, y * .93) for x, y in rounded], .38, .56, 'Deck', .03, g=1)
for s in (1, -1):
    side('Side house', 'Hull', [(2.0, .5), (1.75, 1.15), (-2.1, 1.15), (-2.4, .5)], .9 * s if s > 0 else -1.42, 1.42 if s > 0 else -.9, 'Olive', .06, g=1)
    team('Side paint', 'Hull', [(1.3, 1.42 * s, .62), (-1.2, 1.42 * s, .62), (-1.2, 1.42 * s, 1.03), (1.3, 1.42 * s, 1.03)], (0, s, 0), t=.05, edge=.06)
    team('Roof paint', 'Hull', [(.2, 1.3 * s, 1.15), (-1.0, 1.3 * s, 1.15), (-1.0, 1.02 * s, 1.15), (.2, 1.02 * s, 1.15)], t=.04, edge=.05)
    box('Intake', 'Hull', (-1.6, 1.16 * s, 1.18), (.6, .34, .08), 'Ink', 0)
# Marks on the vehicle deck.
for x in (1.5, .5, -.5, -1.5):
    box('Deck mark', 'Hull', (x, 0, .565), (.4, .1, .02), 'Hazard', 0)
for s in (1, -1):
    box('Deck edge', 'Hull', (0, .8 * s, .565), (4.4, .05, .02), 'Ivory', 0)
# Cabin on the right, in front.
house((1.35, -1.14, 1.12), (.85, .56, .6), 'Sage', top=(.8, .86))
team('Cabin roof', 'Hull', [(1.6, -1.32, 1.72), (1.6, -.96, 1.72), (1.12, -.96, 1.72), (1.12, -1.32, 1.72)], t=.04, edge=.04)
radar((1.0, 1.14, 1.2), .5)
# Fans in their rings, with rudders behind.
for s in (1, -1):
    c = (-2.75, .85 * s, 1.45)
    ring = []
    for i in range(14):
        a0, a1 = 2 * math.pi * i / 14, 2 * math.pi * (i + 1) / 14
        q = [Vector((c[0] + dx, c[1] + math.cos(a) * r, c[2] + math.sin(a) * r)) for a in (a0, a1) for dx, r in ((.16, .68), (.16, .78), (-.16, .78), (-.16, .68))]
        ring += q
    faces = []
    for i in range(14):
        b = i * 8
        for k in range(4):
            j = (k + 1) % 4
            faces.append((b + k, b + j, b + 4 + j, b + 4 + k))
    mesh('Fan ring', 'Hull', ring, faces, 'Team', angle=30)
    box('Fan post', 'Hull', (-2.62, .85 * s, .95), (.2, .16, .9), 'Slate', 0)
    fan = 'Fan L' if s > 0 else 'Fan R'
    for a in range(4):
        box('Fan blade', fan, (c[0], c[1], c[2] + .34), (.05, .17, .6), 'Hazard' if a % 2 else 'Silver', 0, rot=(a * 90, 0, 0), about=c)
    cyl('Fan hub', fan, (c[0] - .12, c[1], c[2]), (c[0] + .14, c[1], c[2]), .11, 'Graphite', n=8)
    box('Rudder', 'Hull', (-3.05, .85 * s, 1.45), (.2, .05, 1.2), 'Olive', 0)
    exhaust('Hull', (-2.35, 1.16 * s, 1.2), (-1, 0, .5))
S['meta']['turning'] += ['Fan L', 'Fan R']
prism('Ramp', 'Ramp', [(2.5, -.78, .42), (2.5, .78, .42), (2.62, .78, .42), (2.62, -.78, .42)], [(2.78, -.78, 1.3), (2.78, .78, 1.3), (2.9, .78, 1.28), (2.9, -.78, 1.28)], 'Olive', 0)
box('Ramp stripe', 'Ramp', (2.84, 0, 1.28), (.14, 1.5, .1), 'Hazard', 0)
team('Ramp paint', 'Ramp', [(2.65, -.5, .55), (2.65, .5, .55), (2.84, .5, 1.12), (2.84, -.5, 1.12)], (1, 0, -.3), t=.04, edge=.06, sink=.06)
flag_at(-2.2, 1.1, .5)


def blow(rate=720):
    """The fans turn and the skirt trembles."""
    spin('Fan L', rate * length(), 0)
    spin('Fan R', -rate * length(), 0)
    n = round(length() * 8)
    for i in range(n + 1):
        key('Skirt', i / 8, scale=(1, 1, 1.04 if i % 2 else 1))


sea_clips(speed=9., roll=1., pitch=.8)
for c in S['clips'][:2]:
    S['now'] = c
    blow(360 if c['name'] == 'Idle' else 720)
S['now'] = S['clips'][-1]
beach_clips(DRAFT)
for c in S['clips']:
    if c['name'] == 'MoveBeached':
        S['now'] = c
        blow()
    if c['name'] == 'Beached':
        # Without air the skirt sags.
        S['now'] = c
        keys('Skirt', (0, .4, 1.6, 2, 3.6, 4), scale=((1, 1, 1), (1, 1, .97), (1, 1, 1), (1, 1, 1), (1, 1, .97), (1, 1, 1)))
S['now'] = S['clips'][-1]
for name in ('Load', 'Unload'):
    clip(name, 1.5)
    keys('Ramp', (0, .35, .45, 1.1, 1.45, 1.5), rot=((0, 0, 0), (0, 84, 0), (0, 80, 0), (0, 80, 0), (0, 0, 0), (0, 0, 0)))
    s = 1 if name == 'Load' else -1
    keys('Hull', (0, .5, .7, .9, 1.5), rot=((0, 0, 0), (0, .5, 0), (0, 1. * s, 0), (0, 0, 0), (0, 0, 0)))
finish(view=8.)
