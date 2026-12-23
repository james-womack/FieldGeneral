"""Rocket Man: a launcher tube on the shoulder and a rack of spare rockets on the back."""
from kit import *
from parts import *

unit('rocket_man', 'Rocket Man', .2, domain='foot')
figure(head=False, props=('Weapon', 'Rocket', 'Flag'))
soldier(shirt='Olive', legs='Moss', vest='Forest')
helmet(c='Forest', trim='Graphite')
box('Goggles', 'Body', (.42, 0, 2.7), (.12, .66, .24), 'Graphite', .05)
box('Goggle glass', 'Body', (.47, 0, 2.7), (.08, .54, .16), 'Optics', .03)
chest_patch()


def rocket(to, at, way, k=1.):
    lathe('Rocket', to, at, way, [(0, .1 * k), (.12 * k, .1 * k), (.12 * k, .15 * k), (.62 * k, .15 * k), (.66 * k, .23 * k), (.86 * k, .23 * k), (1.12 * k, .02)],
          ['Steel', 'Ivory', 'Signal'], n=10, mats=[0, 0, 1, 1, 2, 2])


box('Rack', 'Body', (-.56, .12, 1.66), (.4, .86, .6), 'Canvas', .08)
for y in (-.14, .16, .46):
    rocket('Body', (-.6, y, 1.6), (-.16, 0, 1), .95)
team('Rack patch', 'Body', [(-.76, -.2, 1.44), (-.76, .44, 1.44), (-.76, .44, 1.84), (-.76, -.2, 1.84)], (-1, 0, 0))

# The tube lies on the shoulder, above the grip.
lathe('Tube', 'Weapon', (-1.15, 0, .5), (1, 0, 0), [(0, .32), (.24, .2), (1.9, .2), (1.96, .25), (2.1, .25)], ['Graphite', 'Olive', 'Forest'], n=12, mats=[0, 1, 2, 2])
lathe('Tube band', 'Weapon', (-.36, 0, .5), (1, 0, 0), [(0, .23), (.3, .23)], 'Edge', n=12)
lathe('Tube paint', 'Weapon', (-.31, 0, .5), (1, 0, 0), [(0, .25), (.2, .25)], 'Team', n=12)
box('Grip', 'Weapon', (0, 0, .12), (.16, .14, .44), 'Graphite', .03)
box('Front grip', 'Weapon', (.48, 0, .16), (.14, .14, .36), 'Graphite', .03)
box('Sight', 'Weapon', (.2, .27, .66), (.34, .14, .24), 'Graphite', .04)
box('Sight glass', 'Weapon', (.39, .27, .68), (.04, .1, .14), 'Optics', 0)
rocket('Rocket', (.34, 0, .5), (1, 0, 0), 1.15)
flag()
pivot('Muzzle', 'Weapon', (1.0, 0, .5), role='fixed')
weapon('Fire', ['Muzzle'])

carry = (.42, -.56, .5, 0, -8, 4, 1, 1)
S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 2, -6), Weapon=carry, Rocket=carry, Flag=HIDDEN, hand_r=('Weapon', 0, 0, .02),
                            hand_l=('Body', .44, .6, .16), left=(.16, .04, 0), right=(-.14, -.06, 0))
foot_idle(check=(.02, -.06, .1, 0, -10, 6))
run_clip(lean=7)


def aim(back=0., up=0., **more):
    w = (.38 - back, -.42, 1.62 + up * .01, 0, -up, 0, 1, 0)
    return dict(dict(hand_l=('Weapon', .46, 0, .04), body=(-back * .7, 0, -.3, 0, 4 - up, -44), Weapon=w, Rocket=w, left=(.46, .08, 0), right=(-.46, -.1, 0)), **more)


def gone(pose):
    return dict(pose, Rocket=tuple(pose['Rocket'][:6]) + (0, pose['Rocket'][7]))


reach_back = dict(gone(aim(up=8)), hand_l=('Body', -.5, .72, .8), Rocket=(-.6, .6, 2.0, 0, -80, 0, .001, 0))
taken = dict(aim(up=8), hand_l=('Rocket', .7, 0, .5), Rocket=(-.1, .9, 1.9, 0, -60, 30, 1, 0))
w = aim(up=16)['Weapon']
front = dict(aim(up=16), hand_l=('Rocket', .8, 0, .42), Rocket=(w[0] + .5, w[1], w[2] + .14, 0, -16, 0, 1, 0))
poses('Fire', 2.0, [(0, {}), (.32, aim()), (.5, aim()), (.52, gone(aim(.06, 2))), (.58, gone(aim(.2, 9))), (.8, gone(aim())), (1.0, reach_back), (1.06, dict(taken, Rocket=(-.5, .75, 1.9, 0, -80, 10, 1, 0))),
                    (1.32, front), (1.52, dict(aim(up=16), hand_l=('Rocket', .8, 0, .42))), (2.0, {})], shot=.5)
hold = (.42, -.6, .46, 0, -26, 0, 1, 1)
foot_end(hold=hold, also=('Rocket',))
finish()
