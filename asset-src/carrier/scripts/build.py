"""Carrier: one long flat deck with a slanted runway, and the island on its right side."""
from hulls import *

ship('carrier', 'Carrier', .132)
hull([(3.5, .95, .3, .06), (2.7, .95, .7, .4), (1.4, .95, .92, .74), (-1.8, .95, .94, .8), (-3.4, .95, .8, .62)], 'Slate', deck='Graphite')
Z = 1.12
outline = [(3.62, .1), (3.62, .62), (1.9, .98), (.9, 1.42), (-1.9, 1.42), (-2.6, 1.05), (-3.6, 1.0), (-3.6, -.9), (-1.5, -1.05), (-1.2, -1.4), (1.1, -1.4), (1.5, -1.05), (2.6, -.95), (3.62, -.5)]
plan('Flight deck', 'Hull', outline, .93, Z, 'Deck', .03, g=1)
box('Deck side', 'Hull', (-.5, 1.3, .8), (2.4, .22, .3), 'Slate', 0)
box('Deck side', 'Hull', (0, -1.2, .8), (2.2, .4, .3), 'Slate', 0)
# The slanted runway and its marks.
a = math.radians(9)
u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))
mid = Vector((-1.15, .52, Z))
plate('Runway', 'Hull', [mid + u * 2.4 - v * .42, mid + u * 2.4 + v * .42, mid - u * 2.4 + v * .42, mid - u * 2.4 - v * .42], .012, 'Slate', sink=.01)
for s in (1, -1):
    plate('Runway edge', 'Hull', [mid + u * 2.4 + v * .42 * s, mid + u * 2.4 + v * .36 * s, mid - u * 2.4 + v * .36 * s, mid - u * 2.4 + v * .42 * s], .02, 'Ivory', sink=.01)
for i in range(6):
    p = mid + u * (-2.1 + i * .82)
    plate('Runway mark', 'Hull', [p + u * .2 - v * .035, p + u * .2 + v * .035, p - u * .2 + v * .035, p - u * .2 - v * .035], .02, 'Hazard', sink=.01)
for y in (.32, -.3):
    plate('Catapult', 'Hull', [(3.45, y - .03, Z), (3.45, y + .03, Z), (1.7, y + .03, Z), (1.7, y - .03, Z)], .02, 'Ivory', sink=.01)
team('Bow paint', 'Hull', [(3.45, -.02, Z), (3.45, .54, Z), (3.05, .6, Z), (3.05, -.02, Z)][::-1], t=.03, edge=.05, sink=.02)
team('Stern paint', 'Hull', [(-3.1, -.75, Z), (-3.1, -.3, Z), (-3.5, -.3, Z), (-3.5, -.75, Z)], t=.03, edge=.05, sink=.02)
star('Hull', (-2.55, -.52, Z + .02), .3)
# Island.
house((.35, -1.12, Z), (1.15, .42, .55), 'Cloud', panes=None)
house((.5, -1.12, Z + .55), (.7, .42, .4), 'Cloud')
team('Island paint', 'Hull', [(.85, -.91, 1.24), (-.1, -.91, 1.24), (-.1, -.92, 1.56), (.85, -.92, 1.56)], (0, 1, 0), t=.04, edge=.05, sink=.08)
team('Island paint', 'Hull', [(.85, -1.33, 1.24), (-.1, -1.33, 1.24), (-.1, -1.32, 1.56), (.85, -1.32, 1.56)], (0, -1, 0), t=.04, edge=.05, sink=.08)
team('Island roof', 'Hull', [(.76, -1.27, 2.07), (.76, -.97, 2.07), (.26, -.97, 2.07), (.26, -1.27, 2.07)], t=.03, edge=.04)
cyl('Mast', 'Hull', (.1, -1.12, 1.6), (.1, -1.12, 2.8), .05, 'Steel', n=6)
box('Yard', 'Hull', (.1, -1.12, 2.55), (.06, .6, .05), 'Steel', 0)
radar((.1, -1.12, 2.78), .7)
cyl('Funnel', 'Hull', (-.12, -1.12, 1.6), (-.2, -1.12, 2.05), .16, 'Slate', n=8)
cyl('Funnel top', 'Hull', (-.2, -1.12, 2.05), (-.215, -1.12, 2.13), .165, 'Ink', n=8)
exhaust('Hull', (-.22, -1.12, 2.18), (-.5, 0, 1))


def jet(to, x, y, z, turn=0., c='Silver', fins='Team'):
    """A folded little jet, only big enough to read as one."""
    e = math.radians(turn)
    f, l = Vector((math.cos(e), math.sin(e), 0)), Vector((-math.sin(e), math.cos(e), 0))
    p = Vector((x, y, z))

    def at(k, q, h):
        return p + f * k + l * q + Vector((0, 0, h))
    prism('Jet', to, [at(.42, -.02, .1), at(.42, .02, .1), at(-.32, .08, .06), at(-.32, -.08, .06)], [at(.4, -.015, .13), at(.4, .015, .13), at(-.32, .06, .2), at(-.32, -.06, .2)], c, 0)
    plate('Jet wing', to, [at(.1, 0, .11), at(-.18, .34, .11), at(-.3, .34, .11), at(-.28, 0, .11), at(-.3, -.34, .11), at(-.18, -.34, .11)], .015, c, sink=.015)
    for s in (1, -1):
        plate('Jet fin', to, [at(-.16, .07 * s, .16), at(-.3, .11 * s, .34), at(-.38, .11 * s, .34), at(-.33, .07 * s, .16)], .012, fins, l, sink=.012)
    plate('Jet glass', to, [at(.24, -.025, .165), at(.24, .025, .165), at(.05, .035, .19), at(.05, -.035, .19)], .02, 'Canopy', sink=.02)
    for k, q in ((.2, 0), (-.2, .07), (-.2, -.07)):
        box('Jet leg', to, at(k, q, .03), (.04, .03, .07), 'Ink', 0)


# Two wait beside the runway, one stands on the lift in front and does the flying.
jet('Hull', -1.55, -.62, Z, 60)
jet('Hull', -.95, -.62, Z, 60)
LIFT = (1.75, -.62)
box('Lift hole', 'Hull', (LIFT[0], LIFT[1], Z + .002), (.96, .7, .012), 'Ink', 0)
pivot('Lift', 'Hull', (LIFT[0], LIFT[1], Z))
box('Lift', 'Lift', (LIFT[0], LIFT[1], Z - .02), (.9, .64, .08), 'Blue steel', 0)
for s in (1, -1):
    box('Lift edge', 'Lift', (LIFT[0], LIFT[1] + .29 * s, Z + .025), (.9, .05, .012), 'Hazard', 0)
pivot('Jet', 'Hull', (LIFT[0], LIFT[1], Z + .03))
jet('Jet', LIFT[0], LIFT[1], Z + .03, 0)
# Deck cart with a crane, for repairs.
pivot('Cart', 'Hull', (-2.35, -.72, Z))
box('Cart', 'Cart', (-2.35, -.78, Z + .12), (.42, .24, .16), 'Hazard', .02, g=1)
box('Cart cab', 'Cart', (-2.24, -.78, Z + .25), (.14, .2, .14), 'Canopy', 0)
for k in (-.12, .12):
    cyl('Cart wheel', 'Cart', (-2.35 + k, -.92, Z + .06), (-2.35 + k, -.64, Z + .06), .06, 'Ink', n=6)
cyl('Cart arm', 'Cart', (-2.48, -.78, Z + .2), (-2.05, -.78, Z + .56), .03, 'Orange', n=5)
# Anti-air gun on a sponson at the left bow.
box('Sponson', 'Hull', (2.15, .98, .86), (.66, .4, .14), 'Slate', .02, g=1)
gun((2.15, 1.0, .95), (.36, .34, .26), 2, .55, .035, c='Cloud', gap=.12, tilt=30)
sea_clips(speed=7., roll=.8, pitch=.8)
clip('Fire', 1.5, shot=.2, shots=[.2 + .12 * i for i in range(7)])
for i in range(7):
    t = .2 + .12 * i
    keys('Recoil', (t - .01, t + .02, t + .08), loc=((0, 0, 0), (-.1, 0, 0), (0, 0, 0)))
key('Hull', 0, rot=(0, 0, 0))
keys('Hull', (.6, 1.1, 1.5), rot=((-.6, 0, 0), (.2, 0, 0), (0, 0, 0)))
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-35, 50])
# The jet runs to the bow and climbs away. The next one comes up on the lift.
clip('Launch', 2.)
keys('Jet', (0, .2, .45, .8, 1.0, 1.04, 1.24, 1.28, 1.8, 2), loc=((0, 0, 0), (.1, .15, 0), (.5, .32, 0), (1.9, .32, .05), (4.2, .32, 1.4), (4.4, .32, 1.5), (0, 0, -.55), (0, 0, -.55), (0, 0, 0), (0, 0, 0)),
     rot=((0, 0, 0), (0, 0, 14), (0, 0, 0), (0, -8, 0), (0, -28, 0), (0, -28, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)), scale=(1, 1, 1, 1, 1, TINY, TINY, 1, 1, 1))
keys('Lift', (0, 1.04, 1.24, 1.8, 2), loc=((0, 0, 0), (0, 0, 0), (0, 0, -.55), (0, 0, 0), (0, 0, 0)))
keys('Hull', (0, .8, 1., 1.5), rot=((0, 0, 0), (0, .8, 0), (0, -.3, 0), (0, 0, 0)))
# The one on the lift goes below first, then the returning jet lands from the stern and rolls to the lift.
clip('Recover', 2.25)
keys('Lift', (0, .3, .5, 2.25), loc=((0, 0, 0), (0, 0, -.55), (0, 0, 0), (0, 0, 0)))
keys('Jet', (0, .3, .34, .4, .44, .95, 1.4, 1.9, 2.25), loc=((0, 0, 0), (0, 0, -.55), (0, 0, -.55), (-7.0, .55, 1.8), (-6.8, .55, 1.7), (-3.9, .85, .0), (-1.2, 1.1, 0), (-.0, .0, 0), (0, 0, 0)),
     rot=((0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 4, 9), (0, 4, 9), (0, -5, 9), (0, 0, 6), (0, 0, -20), (0, 0, 0)), scale=(1, 1, TINY, TINY, 1, 1, 1, 1, 1))
clip('Repair', 2.)
keys('Cart', (0, .35, .7, .95, 1.2, 1.6, 2), loc=((0, 0, 0), (.3, 0, 0), (.3, 0, 0), (.3, 0, 0), (.3, 0, 0), (0, 0, 0), (0, 0, 0)), rot=((0, 0, 0), (0, 0, 0), (0, 0, 14), (0, 0, -10), (0, 0, 8), (0, 0, 0), (0, 0, 0)))
finish(view=9.)
