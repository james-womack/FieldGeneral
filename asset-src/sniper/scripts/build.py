"""Sniper: a wide hat and a leafy cape, with a rifle longer than the soldier is tall."""
from kit import *
from parts import *

unit('sniper', 'Sniper', .2, domain='foot')
figure(props=('Weapon', 'Flag'))
soldier(shirt='Moss', legs='Forest', vest='Moss', boots='Leather')
# Wide-brimmed hat with leaves and a band.
lathe('Hat', 'Head', (-.06, 0, 2.8), (-.1, 0, 1), [(0, .82), (.07, .84), (.09, .5), (.4, .44), (.46, .3)], 'Moss', n=14, angle=30)
lathe('Hat edge', 'Head', (-.065, 0, 2.87), (-.1, 0, 1), [(0, .515), (.2, .5)], 'Edge', n=14)
lathe('Hat band', 'Head', (-.07, 0, 2.9), (-.1, 0, 1), [(0, .54), (.14, .52)], 'Team', n=14)
for x, y, z, a in ((-.4, .42, 2.96, 30), (-.5, -.3, 3.0, 140), (.12, -.52, 2.95, 250)):
    for k in (0, 50):
        plate('Leaf', 'Head', [(x, y, z), (x + .12, y + .1, z + .22), (x, y, z + .5), (x - .12, y - .1, z + .22)], .03, 'Sage' if k else 'Forest', (1, -1, 0), sink=.02,
              rot=(20 if k else -16, 14, a + k), about=(x, y, z))
# Ragged cape.
prism('Cape', 'Body', [(-.5, .74, 1.12), (-.72, .3, .98), (-.74, -.3, 1.1), (-.5, -.74, .96), (-.3, -.7, 1.1), (-.42, 0, 1.1), (-.3, .7, 1.1)],
      [(-.2, .6, 2.32), (-.42, .3, 2.36), (-.42, -.3, 2.36), (-.2, -.6, 2.32), (.2, -.5, 2.3), (-.1, 0, 2.3), (.2, .5, 2.3)], 'Forest', .04)
for i, (y, z) in enumerate(((.42, 1.3), (0, 1.24), (-.42, 1.34), (.5, 1.98), (-.5, 1.96))):
    plate('Tuft', 'Body', [(-.62, y - .2, z), (-.66, y, z - .26), (-.62, y + .2, z), (-.56, y, z + .2)], .06, 'Sage' if i % 2 else 'Olive', (-1, 0, .2), sink=.12)
team('Cape patch', 'Body', [(-.655, -.26, 1.5), (-.655, .26, 1.5), (-.56, .26, 1.92), (-.56, -.26, 1.92)], (-1, 0, .2), t=.08)

box('Stock', 'Weapon', (-.42, 0, .04), (.7, .15, .26), 'Olive', .05, top=(1, .9))
box('Cheek rest', 'Weapon', (-.44, 0, .2), (.4, .13, .1), 'Forest', .03, g=1)
box('Receiver', 'Weapon', (.3, 0, .12), (.9, .17, .22), 'Olive', .04)
box('Magazine', 'Weapon', (.3, 0, -.06), (.24, .12, .22), 'Graphite', .02, g=1)
box('Grip', 'Weapon', (0, 0, -.1), (.14, .13, .28), 'Graphite', .03, g=1)
cyl('Barrel', 'Weapon', (.7, 0, .15), (2.05, 0, .15), .06, 'Graphite', n=8)
box('Muzzle brake', 'Weapon', (2.1, 0, .15), (.26, .2, .16), 'Graphite', .03)
lathe('Scope', 'Weapon', (-.08, 0, .42), (1, 0, 0), [(0, .11), (.16, .11), (.2, .075), (.54, .075), (.62, .15), (.86, .15)], 'Graphite', n=10)
lathe('Scope glass', 'Weapon', (.77, 0, .42), (1, 0, 0), [(0, .12), (.03, .12)], 'Optics', n=10)
box('Scope mount', 'Weapon', (.24, 0, .3), (.3, .08, .16), 'Steel', 0, g=1)
flag()
pivot('Muzzle', 'Weapon', (2.24, 0, .15), role='fixed')
weapon('Fire', ['Muzzle'])

S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 2, -8), Weapon=(.4, -.34, .2, 0, -58, 34, 1, 1), Flag=HIDDEN, hand_r=('Weapon', 0, -.02, -.04),
                            hand_l=('Weapon', .52, .02, .05), left=(.12, .02, 0), right=(-.12, -.04, 0))
foot_idle()
run_clip(lean=13, bob=.06, body=(0, 0, -.06, 0, 4, -4))


def aim(back=0., up=0.):
    return dict(body=(.0 - back * .6, 0, -.38, 0, 12 - up, -38), head=(8, -8, 34), left=(.5, .08, 0), right=(-.5, -.12, 0), knees=(1, .05, 0),
                Weapon=(.3 - back, -.3, 1.7 + up * .012, 0, -up, 0, 1, 0))


poses('Fire', 1.9, [(0, {}), (.45, aim()), (.8, aim()), (.84, aim(.24, 9)), (1.05, aim(.05, 2)), (1.2, aim()), (1.5, aim()), (1.9, {})], shot=.8)
foot_end(hold=(.32, -.62, .1, 0, -74, -10, 1, 1))
finish()
