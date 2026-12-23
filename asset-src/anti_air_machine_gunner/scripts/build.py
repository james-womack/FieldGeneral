"""Anti-air machine gunner: a small pickup with four long barrels on the bed and a search radar over the cab."""
from wheels import *

vehicle('anti_air_machine_gunner', 'Anti-air machine gunner', .165, )
R = .55
axle('Front wheels', 1.6, R, 1.12, .44, 'Ivory')
axle('Rear wheels', -1.55, R, 1.12, .44, 'Ivory')
box('Frame', 'Base', (0, 0, .6), (4.4, 1.5, .3), 'Graphite', .04, g=1)
for x in (1.6, -1.55):
    cyl('Axle', 'Base', (x, -1.0, R), (x, 1.0, R), .1, 'Steel', n=6)
side('Nose', 'Hull', [(2.45, .78), (2.5, 1.22), (2.3, 1.42), (1.2, 1.58), (1.2, .78)], -1.1, 1.1, 'Sage', .06)
side('Cab', 'Hull', [(1.5, 1.45), (1.02, 2.2), (.9, 2.26), (.05, 2.26), (-.02, 2.18), (-.05, .78), (1.5, .78)], -1.1, 1.1, 'Olive', .06, narrow=[1, .86, .85, .85, .86, 1, 1])
cab_glass('Hull', [[(1.41, -.9, 1.6), (1.41, .9, 1.6), (1.1, .8, 2.09), (1.1, -.8, 2.09)]],
          [[(1.15, 1.09, 1.54), (.18, 1.09, 1.54), (.18, .985, 2.06), (.88, .985, 2.06)]])
team('Hood paint', 'Hull', [(2.2, -.72, 1.43), (2.2, .72, 1.43), (1.6, .72, 1.52), (1.6, -.72, 1.52)], t=.05, edge=.06)
team('Door paint', 'Hull', [(1.05, 1.1, .92), (.1, 1.1, .92), (.1, 1.1, 1.34), (1.05, 1.1, 1.34)], (0, 1, 0), t=.05, edge=.05, m=True)
for x in (1.6, -1.55):
    mudguard(x + .82, x - .82, 1.18, 1.3, .34, 'Forest')
box('Bed floor', 'Hull', (-1.2, 0, .98), (2.3, 2.1, .14), 'Forest', .02, g=1)
box('Bed wall', 'Hull', (-1.2, 1.02, 1.2), (2.3, .1, .4), 'Olive', .02, m=True, g=1)
box('Tailgate', 'Hull', (-2.32, 0, 1.2), (.1, 2.1, .4), 'Olive', .02, g=1)
team('Tailgate paint', 'Hull', [(-2.37, -.6, 1.08), (-2.37, .6, 1.08), (-2.37, .6, 1.34), (-2.37, -.6, 1.34)], (-1, 0, 0), t=.04, edge=.04)
lamp('Hull', (2.46, .78, 1.12), .13)
box('Bumper', 'Hull', (2.5, 0, .8), (.18, 2.2, .24), 'Graphite', .03, g=1)
box('Tail lamp', 'Hull', (-2.4, .88, .98), (.05, .18, .12), 'Signal', 0, m=True)
cyl('Exhaust pipe', 'Hull', (-2.2, -.6, .72), (-2.5, -.6, .74), .08, 'Steel', n=8)
exhaust('Hull', (-2.52, -.6, .75), (-1, 0, .15))
# Radar above the cab, low enough for the barrels to pass on both sides.
pivot('Radar', 'Hull', (.45, 0, 2.3))
cyl('Radar mast', 'Hull', (.45, 0, 2.2), (.45, 0, 2.44), .1, 'Steel', n=8)
side('Radar dish', 'Radar', [(.4, 2.42), (.5, 2.62), (.4, 2.84), (.3, 2.84), (.4, 2.62), (.3, 2.42)], -.46, .46, 'Ivory', 0)
cyl('Radar feed', 'Radar', (.42, 0, 2.62), (.74, 0, 2.62), .05, 'Signal', n=6)
# Gun mount.
C = (-1.3, 0, 2.2)
pivot('Turret', 'Hull', (-1.2, 0, 1.05), role='aim')
lathe('Ring', 'Turret', (-1.2, 0, 1.04), (0, 0, 1), [(0, .8), (.14, .76)], 'Graphite', n=16)
box('Mount', 'Turret', (-1.42, 0, 1.66), (.8, .44, 1.1), 'Olive', .05, top=(.7, 1))
box('Seat', 'Turret', (-1.95, 0, 1.75), (.24, .5, .5), 'Leather', .04, g=1)
pivot('Gun', 'Turret', C, role='aim', tilt=38)
box('Cross beam', 'Gun', (-1.3, 0, 2.2), (.34, 1.5, .3), 'Forest', .04)
box('Sight', 'Gun', (-1.12, 0, 2.47), (.14, .34, .3), 'Graphite', .02, g=1)
box('Sight eye', 'Gun', (-1.04, 0, 2.49), (.03, .22, .16), 'Optics', 0)
for n, s in ((1, 1), (2, -1)):
    name = 'Recoil L' if s > 0 else 'Recoil R'
    pivot(name, 'Gun', (-1.3, .62 * s, 2.2))
    for z in (2.05, 2.37):
        box('Receiver', name, (-1.3, .62 * s, z), (.86, .2, .22), 'Graphite', .02, g=1)
        cyl('Barrel', name, (-.8, .62 * s, z), (.72, .62 * s, z), .06, 'Steel', n=8)
        cyl('Flash cone', name, (.62, .62 * s, z), (.86, .62 * s, z), .06, 'Graphite', r2=.12, n=8)
    box('Drum', 'Gun', (-1.35, .9 * s, 2.2), (.44, .3, .5), 'Hazard', .04, g=1)
    pivot('Muzzle' if s > 0 else 'Muzzle R', 'Gun', (.9, .62 * s, 2.21), role='fixed')
S['meta']['turning'].append('Radar')

ground_clips()
S['now'] = S['clips'][0]
spin('Radar', 720, 2)
S['now'] = S['clips'][1]
spin('Radar', 0, 2)
S['now'] = S['clips'][-1]
left, right = [.2, .4, .6, .9, 1.1, 1.3], [.3, .5, .7, 1., 1.2, 1.4]
clip('Fire', 1.75, shot=.2, shots=sorted(left + right))
recoil_at(left, 'Recoil L', back=.2, slow=.12)
recoil_at(right, 'Recoil R', back=.2, slow=.12)
for i in range(13):
    key('Hull', .2 + i * .1, rot=(.5 * (-1) ** i if i < 12 else 0, -.8 if i < 12 else 0, 0))
key('Hull', 0, rot=(0, 0, 0))
key('Hull', 1.7, rot=(0, 0, 0))
weapon('Fire', ['Muzzle', 'Muzzle R'], turrets=['Turret'], guns=['Gun'], elevation=[-30, 55])
finish()
