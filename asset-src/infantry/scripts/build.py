"""Infantry: a helmet and an oversized assault rifle."""
from kit import *
from parts import *

unit('infantry', 'Infantry', .2, domain='foot')
figure(props=('Weapon', 'Flag'))
soldier()
helmet()

pack()
chest_patch()

# Rifle around its grip.
box('Receiver', 'Weapon', (.2, 0, .12), (.82, .17, .26), 'Graphite', .04)
box('Stock', 'Weapon', (-.45, 0, .06), (.56, .15, .28), 'Wood', .05, top=(1, .9))
box('Hand guard', 'Weapon', (.85, 0, .13), (.56, .2, .22), 'Wood', .05)
cyl('Barrel', 'Weapon', (1.1, 0, .15), (1.72, 0, .15), .055, 'Steel', n=8)
cyl('Flash hider', 'Weapon', (1.6, 0, .15), (1.84, 0, .15), .09, 'Graphite', n=8)
box('Magazine', 'Weapon', (.38, 0, -.14), (.2, .13, .4), 'Steel', .03, rot=(0, -14, 0))
box('Grip', 'Weapon', (.0, 0, -.08), (.15, .13, .3), 'Graphite', .03, rot=(0, 14, 0), g=1)
box('Sight', 'Weapon', (.3, 0, .32), (.36, .1, .14), 'Steel', .03)
box('Lens', 'Weapon', (.49, 0, .33), (.03, .08, .08), 'Optics', 0)
flag()
pivot('Muzzle', 'Weapon', (1.86, 0, .15), role='fixed')
weapon('Fire', ['Muzzle'])

low = (.36, -.2, .3, 0, 14, 30, 1, 1)
S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 3, -12), Weapon=low, Flag=HIDDEN, hand_r=('Weapon', 0, -.03, -.05),
                            hand_l=('Weapon', .62, .04, .02), left=(.16, .02, 0), right=(-.14, -.04, 0))
foot_idle()
run_clip(body=(0, 0, 0, 0, 3, -6))
aim = dict(body=(.06, 0, -.16, 0, 8, -34), head=(0, -6, 32), left=(.42, .05, 0), right=(-.36, -.1, 0),
           Weapon=(.42, -.34, 1.98, 0, 0, 0, 1, 0))


def kick(back, up):
    w = aim['Weapon']
    return dict(aim, Weapon=(w[0] - back, w[1], w[2] + up * .01, 0, -up, 0, 1, 0), body=(.06 - back * .5, 0, -.16, 0, 8 - up, -34))


poses('Fire', 1.5, [(0, {}), (.3, aim), (.33, kick(.12, 3)), (.42, aim), (.45, kick(.12, 4)), (.54, aim), (.57, kick(.13, 5)),
                    (.72, aim), (1.1, aim), (1.5, {})], shot=.3, shots=[.3, .42, .54])
foot_end()
finish()
