"""Engineer: a yellow hard hat and a wrench as long as an arm. A small gun waits at the left hip."""
from kit import *
from parts import *

unit('engineer', 'Engineer', .2, domain='foot')
figure(head=False, props=('Tool', 'Weapon', 'Flag'))
soldier(shirt='Canvas', legs='Olive', vest='Ochre', gloves='Leather', boots='Leather')

# Hard hat with a wide peak and the crest.
at = (-.04, 0, 2.84)
ball('Hard hat', 'Body', at, (.56, .53, .46), 'Hazard', n=14, rows=5, low=-.05)
plan('Peak', 'Body', [(.75, -.22), (.75, .22), (.45, .5), (-.35, .55), (-.62, .3), (-.62, -.3), (-.35, -.55), (.45, -.5)], 2.76, 2.85, 'Hazard', .03)
arc('Crest edge', 'Body', (-.04, 0, 2.75), .59, .32, 'Edge', -72, 60)
arc('Crest', 'Body', (-.04, 0, 2.75), .62, .23, 'Team', -70, 58)
box('Lamp', 'Body', (.5, 0, 2.98), (.14, .2, .16), 'Graphite', .03)
box('Lamp glass', 'Body', (.58, 0, 2.98), (.04, .14, .1), 'Optics', 0)
# Tool boxes on the back and belt.
pack('Brick', at=(-.6, 0, 1.75), size=(.46, .9, .7), roll=None)
box('Handle', 'Body', (-.6, 0, 2.18), (.1, .5, .1), 'Steel', .03, g=1)
box('Tool pouch', 'Body', (.1, -.66, 1.36), (.4, .22, .34), 'Leather', .06)
cyl('Tape', 'Body', (.3, .56, 1.36), (.3, .72, 1.36), .17, 'Hazard', n=10)
chest_patch()

# The wrench, with +X along the handle and a hammer face on its back.
box('Handle', 'Tool', (.55, 0, 0), (1.3, .16, .2), 'Steel', .05)
box('Grip', 'Tool', (.0, 0, 0), (.5, .2, .24), 'Brick', .06)
plan('Jaw', 'Tool', [(1.1, -.2), (1.45, -.46), (1.95, -.42), (1.95, -.18), (1.6, -.14), (1.6, .14), (1.95, .18), (1.95, .42), (1.45, .46), (1.1, .2)],
     -.13, .13, 'Silver', .04, rot=(90, 0, 0), about=(1.4, 0, 0))
ball('Pommel', 'Tool', (-.28, 0, 0), .16, 'Steel', n=8, rows=4)

box('Body', 'Weapon', (.18, 0, .08), (.62, .17, .24), 'Graphite', .04)
box('Grip', 'Weapon', (0, 0, -.12), (.16, .15, .3), 'Graphite', .03, g=1)
box('Clip', 'Weapon', (.26, 0, -.14), (.14, .12, .34), 'Steel', .02, g=1)
cyl('Barrel', 'Weapon', (.46, 0, .1), (.78, 0, .1), .07, 'Steel', n=8)
flag()
pivot('Muzzle', 'Weapon', (.8, 0, .1), role='fixed')
weapon('Fire', ['Muzzle'])

HIP = (.02, .66, .02, 0, 82, 0, 1, 1)
S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 2, 8), Tool=(.42, -.62, .28, 16, -112, 0, 1, 1), Weapon=HIP, Flag=HIDDEN,
                            hand_r=('Tool', 0, 0, 0), hand_l=('Body', .3, .78, .02), left=(.12, .03, 0), right=(-.1, -.03, 0))
foot_idle(check=(.1, .1, .1, 0, 30, 14))
run_clip()
draw = dict(hand_l=('Weapon', 0, 0, -.08))


def aim(back=0., up=0.):
    return dict(draw, Weapon=(.86 - back, .42, 1.92 + up * .008, 0, -up, 0, 1, 0), body=(.04 - back * .4, 0, -.12, 0, 5 - up * .6, 22),
                left=(.34, .06, 0), right=(-.3, -.06, 0))


poses('Fire', 1.5, [(0, {}), (.16, draw), (.4, aim()), (.43, aim(.1, 5)), (.52, aim()), (.55, aim(.1, 6)), (.66, aim()), (1.0, aim()), (1.3, draw), (1.5, {})],
      shot=.4, shots=[.4, .52])

both_on = dict(hand_l=('Tool', .5, 0, 0))


def work(x, y, z, roll, pitch, yaw, **more):
    return dict(both_on, Tool=(x, y, z, roll, pitch, yaw, 1, 0), left=(.34, .08, 0), right=(-.28, -.08, 0), **more)


low = dict(body=(.08, 0, -.24, 0, 22, 4))
high = dict(body=(0, 0, -.06, 0, -4, 4))
up, down = work(.46, -.3, 1.72, 0, -84, 8, **high), work(.72, -.25, 1.1, 0, 24, 8, **low)
poses('Build', 1.25, [(0, {}), (.2, up), (.34, down), (.4, down), (.58, up), (.72, down), (.78, down), (.94, up), (1.25, {})])
sweep = dict(body=(.06, 0, -.22, 0, 20, -34))
back = dict(body=(.06, 0, -.22, 0, 20, 34))
poses('Clear', 1.25, [(0, {}), (.22, work(.42, -.62, 1.05, 90, 26, -58, **sweep)), (.48, work(.5, .28, 1.0, 90, 26, 52, **back)),
                      (.72, work(.42, -.62, 1.05, 90, 26, -58, **sweep)), (.98, work(.5, .28, 1.0, 90, 26, 52, **back)), (1.25, {})])
over = work(.16, -.2, 2.3, 0, -140, 0, body=(-.06, 0, 0, 0, -16, 0))
slam = work(.74, -.12, 1.2, 0, 24, 0, body=(.12, 0, -.34, 0, 34, 0))
poses('Demolish', 1.25, [(0, {}), (.3, over), (.42, over), (.54, slam), (.6, work(.7, -.12, 1.2, 0, 16, 0, body=(.1, 0, -.3, 0, 28, 0))), (.68, slam), (.86, slam), (1.25, {})])
kneel = dict(body=(.06, 0, -.34, 0, 14, 0))


def ratchet(turn):
    return dict(work(.56, -.3, 1.24, turn, -12, 10, **kneel), left=(.42, .08, 0), right=(-.42, -.06, 0))


poses('Repair', 1.25, [(0, {}), (.22, ratchet(-50)), (.38, ratchet(50)), (.5, ratchet(-50)), (.66, ratchet(50)), (.78, ratchet(-50)), (.94, ratchet(50)), (1.25, {})])
foot_end('Tool', hold=(.3, -.7, .15, 0, -80, -14, 1, 1))
finish()
