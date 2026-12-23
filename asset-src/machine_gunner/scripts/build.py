"""Machine Gunner: bare arms, a beret, ammunition belts and a very large machine gun at the hip."""
from kit import *
from parts import *

unit('machine_gunner', 'Machine Gunner', .2, domain='foot')
figure(props=('Weapon', 'Flag'))
soldier(shirt='Forest', legs='Olive', vest='Forest', sleeves=False)
box('Shoulders', 'Body', (-.04, 0, 2.1), (.74, 1.42, .36), 'Forest', .16)
# Beret in the player's color, pulled to one side.
ball('Hair', 'Head', (-.05, 0, 2.72), (.48, .48, .44), 'Leather', n=12, rows=5, low=.0)
lathe('Beret band', 'Head', (-.05, 0, 2.84), (0, 0, 1), [(0, .47), (.1, .47)], 'Edge', n=12)
ball('Beret', 'Head', (-.1, -.1, 2.98), (.62, .66, .2), 'Team', n=14, rows=5, low=-.7, rot=(9, -6, 0), about=(-.1, 0, 2.98))
ball('Badge', 'Head', (.38, .16, 2.97), .1, 'Brass', n=8, rows=4)
# Two crossed belts of brass rounds.
for s in (1, -1):
    plate('Belt', 'Body', [(.43, .5 * s, 2.16), (.43, .3 * s, 2.2), (.47, -.5 * s, 1.5), (.47, -.34 * s, 1.42)], .06, 'Leather', (1, 0, 0), sink=.04)
    for i in range(5):
        k = (i + .5) / 5
        box('Round', 'Body', (.51 + .02 * k, (.4 - .82 * k) * s, 2.16 - .66 * k), (.1, .08, .2), 'Brass', .02, rot=(38 * s, 0, 0), g=1)
# Ammunition drum on the back.
cyl('Drum', 'Body', (-.5, 0, 1.82), (-.98, 0, 1.82), .5, 'Olive', n=14)
cyl('Drum rim', 'Body', (-.92, 0, 1.82), (-1.02, 0, 1.82), .53, 'Forest', n=14)
team('Drum patch', 'Body', [(-1.02, .3 * math.cos(math.pi * i / 4 + math.pi / 8), 1.82 + .3 * math.sin(math.pi * i / 4 + math.pi / 8)) for i in range(8)], (-1, 0, 0))

box('Receiver', 'Weapon', (.22, 0, .1), (1.0, .32, .42), 'Graphite', .06)
box('Cover', 'Weapon', (.22, 0, .34), (.8, .24, .12), 'Steel', .04)
box('Ammunition box', 'Weapon', (.3, .32, -.08), (.5, .34, .46), 'Olive', .06)
cyl('Jacket', 'Weapon', (.7, 0, .12), (1.5, 0, .12), .17, 'Steel', n=10)
for i in range(3):
    lathe('Jacket ring', 'Weapon', (.84 + i * .24, 0, .12), (1, 0, 0), [(0, .2), (.09, .2)], 'Graphite', n=10)
cyl('Barrel', 'Weapon', (1.5, 0, .12), (1.86, 0, .12), .09, 'Graphite', n=8)
cyl('Flash hider', 'Weapon', (1.82, 0, .12), (2.05, 0, .12), .1, 'Graphite', r2=.17, n=10)
box('Rear grip', 'Weapon', (-.36, 0, .06), (.24, .16, .3), 'Graphite', .04, g=1)
box('Carry handle', 'Weapon', (.52, 0, .5), (.4, .1, .1), 'Graphite', .03, g=1)
box('Carry post', 'Weapon', (.52, 0, .42), (.1, .08, .16), 'Graphite', 0, g=1)
flag()
pivot('Muzzle', 'Weapon', (2.06, 0, .12), role='fixed')
weapon('Fire', ['Muzzle'])

S['figure']['stand'] = dict(body=(0, 0, -.03, 0, 2, -14), Weapon=(.14, -.42, .12, 0, 8, 20, 1, 1), Flag=HIDDEN,
                            hand_r=('Weapon', -.3, 0, .02), hand_l=('Weapon', .5, .06, .44), left=(.24, .1, 0), right=(-.2, -.1, 0))
foot_idle(check=(.02, .02, .16, -24, -10, 6))
run_clip(.75, reach=.44, lift=.36, lean=6, bob=.07)
steps = [(0, {})]
shots = []


def burst(k, kicked):
    back = .1 if kicked else 0
    lean = [0, 1.5, -1, 1, -1.5, 0, 1, -1][k % 8]
    return dict(body=(.04 - back * .6, 0, -.24, 0, 6 - back * 20, -20 + lean), head=(0, 0, 16), Weapon=(.34 - back, -.42, 1.2 + back * .2, 0, -back * 25 + lean * .5, lean * .6, 1, 0),
                left=(.42, .14, 0), right=(-.4, -.14, 0))


for i in range(9):
    t = .3 + i * .1
    steps += [(t, burst(i, False)), (t + .04, burst(i, True))]
    shots.append(round(t, 2))
steps += [(1.3, burst(0, False)), (1.7, {})]
poses('Fire', 1.7, steps, shot=.3, shots=shots)
foot_end(hold=(.1, -.7, .02, 0, 16, 4, 1, 1))
finish()
