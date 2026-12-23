"""Mortar: carries a fat tube over the shoulder, sets it up on the ground and drops a round into it."""
from kit import *
from parts import *

unit('mortar', 'Mortar', .2, domain='foot')
figure(head=False, props=('Weapon', 'Shell', 'Flag'))
soldier(shirt='Olive', legs='Leather', vest='Canvas', boots='Graphite')
helmet(c='Moss', trim='Leather')
# Ear protectors and a bandolier of rounds.
for y in (-.5, .5):
    cyl('Ear cup', 'Body', (.02, y * .9, 2.62), (.02, y * 1.16, 2.62), .2, 'Signal', n=10)
box('Shell crate', 'Body', (-.6, .16, 1.62), (.44, .72, .56), 'Olive', .06)
for y in (-.02, .34):
    lathe('Spare shell', 'Body', (-.6, y, 1.84), (0, 0, 1), [(0, .14), (.18, .15), (.42, .03)], ['Forest', 'Hazard'], n=8, mats=[0, 1])
team('Crate patch', 'Body', [(-.82, -.12, 1.44), (-.82, .44, 1.44), (-.82, .44, 1.8), (-.82, -.12, 1.8)], (-1, 0, 0))
chest_patch()

# +X runs up the tube, which stands 62 degrees steep when set up.
TILT = 62
lathe('Tube', 'Weapon', (.06, 0, 0), (1, 0, 0), [(0, .14), (.12, .24), (1.5, .24), (1.54, .3), (1.72, .3)], ['Graphite', 'Forest', 'Steel'], n=12, mats=[0, 1, 2, 2])
lathe('Bore', 'Weapon', (1.7, 0, 0), (1, 0, 0), [(0, .2), (.03, .2)], 'Ink', n=12)
lathe('Tube band', 'Weapon', (.66, 0, 0), (1, 0, 0), [(0, .27), (.36, .27)], 'Edge', n=12)
lathe('Tube paint', 'Weapon', (.72, 0, 0), (1, 0, 0), [(0, .29), (.24, .29)], 'Team', n=12)
a = math.radians(TILT)


def planted(x, y, z):
    """A place on the ground beside the standing tube, in the tube's own axes."""
    return Vector((x * math.cos(a) + z * math.sin(a), y, -x * math.sin(a) + z * math.cos(a)))


lathe('Base plate', 'Weapon', planted(0, 0, -.02), planted(0, 0, 1), [(0, .38), (.06, .38), (.12, .2)], 'Steel', n=10, angle=20)
box('Collar', 'Weapon', (1.2, 0, 0), (.2, .62, .3), 'Graphite', .05)
for y in (-1, 1):
    cyl('Leg', 'Weapon', (1.2, y * .26, 0), planted(1.22, y * .48, .03), .055, 'Steel', n=6)
    ball('Foot', 'Weapon', planted(1.22, y * .48, .07), .1, 'Graphite', n=6, rows=3)
lathe('Shell', 'Shell', (-.35, 0, 0), (1, 0, 0), [(0, .13), (.1, .13), (.12, .06), (.2, .06), (.3, .17), (.52, .17), (.8, .03)], ['Steel', 'Olive', 'Hazard'], n=10, mats=[0, 0, 0, 1, 1, 2])
flag()
pivot('Muzzle', 'Weapon', (1.76, 0, 0), role='fixed')
weapon('Fire', ['Muzzle'])

S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 6, 0), Weapon=(.62, -.52, .72, 180, -164, 0, 1, 1), Shell=(.3, .5, .3, 0, -90, 0, 0, 1), Flag=HIDDEN,
                            hand_r=('Weapon', .24, 0, -.18), hand_l=('Body', .3, .76, .02), left=(.14, .04, 0), right=(-.12, -.04, 0))
foot_idle(check=(.04, 0, .1, 0, -8, 4))
run_clip(.75, reach=.44, lift=.36, lean=8, bob=.06)
DOWN = (.5, 0, .02, 0, -TILT, 0, 1, 0)
apart = dict(left=(-.3, .16, 0), right=(-.4, -.12, 0))
place = dict(apart, Weapon=DOWN, body=(-.36, 0, -.3, 0, 30, 0), hand_r=('Weapon', .9, -.25, 0), hand_l=('Weapon', .9, .25, 0))
top = (.5 + 1.72 * math.cos(a), 0, 1.72 * math.sin(a))


def shell(up, size=1):
    """The round on the axis of the tube, `up` above its mouth."""
    return (top[0] + up * math.cos(a), 0, top[2] + up * math.sin(a), 0, 180 - TILT, 0, size, 0)


raised = dict(apart, Weapon=DOWN, body=(-.3, 0, -.04, 0, 6, -18), hand_r=('Weapon', 1.4, -.28, 0), Shell=shell(.75), hand_l=('Shell', 0, .1, 0))
fetch = dict(apart, Weapon=DOWN, body=(-.36, 0, -.1, 0, 8, 10), hand_r=('Weapon', 1.4, -.28, 0), Shell=(-.3, .75, 1.6, 0, -90, 0, 1, 0), hand_l=('Shell', 0, 0, 0))
dropped = dict(raised, Shell=shell(-.5, .9), hand_l=('Weapon', 1.7, .34, .1))
duck = dict(left=(-.42, .16, 0), right=(-.5, -.12, 0), Weapon=DOWN, body=(-.5, 0, -.36, 0, 34, 0), Shell=shell(-.5, 0), hand_r=('Body', .12, -.62, 1.36), hand_l=('Body', .12, .62, 1.36),
            elbow_l=(.4, 1, 0), elbow_r=(.4, -1, 0))
thump = dict(duck, Weapon=(.5, 0, -.05, 0, -TILT - 2, 0, 1, 0), body=(-.52, 0, -.42, 0, 38, 0))
poses('Fire', 2.5, [(0, {}), (.42, place), (.62, dict(fetch, Shell=(-.3, .75, 1.5, 0, -90, 0, 0, 0))), (.68, fetch), (.95, raised), (1.08, dropped), (1.09, dict(dropped, Shell=shell(-.5, 0))),
                    (1.3, duck), (1.34, thump), (1.5, duck), (1.72, duck), (2.05, place), (2.5, {})], shot=1.3)
foot_end(hold=(.62, -.6, .6, 180, -150, 0, 1, 1))
finish()
