"""Helicopter: a slim gunship with a stepped glass cockpit, rocket pods on stub wings and a gun under the chin."""
from wings import *

aircraft('helicopter', 'Helicopter', .155, slide=.36, at=(0, 0, 1.25), gear=0, rotors=[('Rotor', 2, 90, 1), ('Tail rotor', 1, 90, 1)])
pivot('Rotor', 'Flight', (0, 0, 2.5))
pivot('Tail rotor', 'Flight', (-3.0, .2, 1.95))
pivot('Turret', 'Flight', (1.55, 0, .74), role='aim')
pivot('Gun', 'Turret', (1.6, 0, .56), role='aim')
pivot('Recoil', 'Gun', (1.6, 0, .56))
pivot('Muzzle2', 'Recoil', (2.72, 0, .56), role='fixed')
pivot('Muzzle', 'Flight', (1.0, 1.22, .92), role='fixed')
pivot('Muzzle R', 'Flight', (1.0, -1.22, .92), role='fixed')

# Body and tail boom.
loft('Body', 'Flight', [(2.25, 1.0, .16, .14), (2.0, 1.02, .34, .3), (1.2, 1.08, .48, .42), (.2, 1.2, .56, .58), (-.7, 1.28, .5, .54), (-1.3, 1.38, .3, .34)], 'Blue steel', power=3.2)
loft('Boom', 'Flight', [(-1.15, 1.4, .27, .29), (-2.2, 1.5, .17, .19), (-3.05, 1.62, .1, .15)], 'Slate', n=8, power=3)
side('Chin', 'Flight', [(2.1, .9), (1.3, .62), (.3, .6), (.3, .9)], -.34, .34, 'Slate', .05)
# The pilot sits higher than the gunner in front.
side('Front glass', 'Flight', [(1.95, 1.22), (1.62, 1.62), (1.05, 1.7), (1.0, 1.25)], -.34, .34, 'Canopy', .06, narrow=[.9, .72, .72, 1], g=1)
side('Rear glass', 'Flight', [(1.05, 1.5), (.78, 1.98), (.2, 2.02), (.12, 1.5)], -.36, .36, 'Canopy', .06, narrow=[1, .72, .72, 1], g=1)
plate('Glint', 'Flight', [(1.86, .1, 1.35), (1.7, .1, 1.53), (1.7, .24, 1.53), (1.86, .25, 1.35)], .02, 'Glint', (1, 0, 1), sink=.02)
plate('Glint', 'Flight', [(.99, .08, 1.64), (.84, .08, 1.89), (.84, .22, 1.89), (.99, .24, 1.64)], .02, 'Glint', (1, 0, .6), sink=.02)
box('Frame', 'Flight', (1.03, 0, 1.6), (.08, .62, .3), 'Silver', .02, g=1)
ball('Sight', 'Flight', (2.2, 0, 1.2), .17, 'Graphite', n=10, rows=5)
box('Sight eye', 'Flight', (2.36, 0, 1.22), (.06, .16, .1), 'Optics', 0)
# Engines beside the mast.
loft('Engine', 'Flight', [(.42, 1.72, .17, .18), (.3, 1.72, .25, .26), (-.8, 1.72, .25, .25), (-1.1, 1.72, .17, .17)], ['Slate', 'Ink'], n=8, power=3, y=.52, m=True, mats=[1, 0, 0])
exhaust('Flight', (-1.14, .52, 1.72), (-1, 0, .3), m=True)
box('Cowling', 'Flight', (-.35, 0, 1.86), (1.2, .7, .4), 'Blue steel', .08, top=(.8, .8))
team('Engine paint', 'Flight', [(.18, .36, 1.985), (.18, .68, 1.985), (-.72, .68, 1.975), (-.72, .36, 1.975)], m=True, t=.04, edge=.05)
cyl('Mast', 'Flight', (0, 0, 1.95), (0, 0, 2.42), .1, 'Steel', n=8)
# Rotor.
lathe('Hub', 'Rotor', (0, 0, 2.38), (0, 0, 1), [(0, .16), (.08, .24), (.18, .24), (.26, .1)], 'Graphite', n=10)
for i in range(4):
    a = math.pi / 4 + math.pi / 2 * i
    u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))
    for name, r0, r1, w, c in (('Blade root', .15, .5, .08, 'Steel'), ('Blade', .45, 2.4, .15, 'Graphite'), ('Blade tip', 2.4, 2.72, .15, 'Hazard')):
        plate(name, 'Rotor', [u * r0 - v * w + Vector((0, 0, 2.5)), u * r1 - v * w + Vector((0, 0, 2.5)), u * r1 + v * w + Vector((0, 0, 2.5)), u * r0 + v * w + Vector((0, 0, 2.5))], .025, c, sink=.025)
# Tail.
FIN = ((-2.55, -3.1, 1.5, 0, .16), (-3.0, -3.36, 2.55, 0, .1))
side('Fin', 'Flight', [(-2.5, 1.55), (-2.98, 2.6), (-3.36, 2.6), (-3.2, 1.45)], -.07, .07, 'Blue steel', .03)
for s in (1, -1):
    team('Fin paint', 'Flight', [(-2.72, .07 * s, 1.82), (-2.98, .07 * s, 2.38), (-3.27, .07 * s, 2.38), (-3.2, .07 * s, 1.82)], (0, s, 0), t=.04, edge=.05)
wing('Stabilizer', 'Flight', (-2.7, -3.15, .06, 1.5, .1), (-2.85, -3.18, .95, 1.5, .06), 'Slate')
lathe('Tail hub', 'Tail rotor', (-3.0, .14, 1.95), (0, 1, 0), [(0, .08), (.14, .08)], 'Steel', n=8)
for a in (0, 90, 180, 270):
    box('Tail blade', 'Tail rotor', (-3.0, .24, 2.24), (.13, .03, .52), 'Graphite', 0, rot=(0, a, 0), about=(-3.0, .24, 1.95))
# Stub wings and weapons.
WR, WT = (.6, -.45, .4, 1.12, .16), (.45, -.4, 1.5, 1.2, .1)
wing('Stub wing', 'Flight', WR, WT, 'Blue steel')
team('Wing paint', 'Flight', on_wing(WR, WT, [(.3, .78), (.27, 1.38), (-.24, 1.38), (-.26, .78)]), m=True, t=.05, edge=.05, sink=.05)
lathe('Rocket pod', 'Flight', (-.52, 1.22, .84), (1, 0, 0), [(0, .13), (.1, .23), (1.4, .23), (1.42, .17)], ['Silver', 'Ink'], n=10, m=True, mats=[0, 0, 1])
for y, z in ((0, .1), (.09, -.05), (-.09, -.05)):
    cyl('Rocket', 'Flight', (.85, 1.22 + y, .84 + z), (.96, 1.22 + y, .84 + z), .05, 'Orange', r2=.02, n=6, m=True)
lathe('Rocket pod band', 'Flight', (.4, 1.22, .84), (1, 0, 0), [(0, .24), (.12, .24)], 'Hazard', n=10, m=True)
box('Pylon', 'Flight', (.1, 1.22, 1.08), (.5, .09, .16), 'Slate', 0, m=True)
# Chin gun.
lathe('Gun ring', 'Turret', (1.55, 0, .7), (0, 0, -1), [(0, .2), (.12, .2), (.2, .12)], 'Graphite', n=10)
box('Gun block', 'Recoil', (1.62, 0, .56), (.42, .2, .18), 'Steel', .03, g=1)
cyl('Gun barrel', 'Recoil', (1.8, 0, .56), (2.6, 0, .56), .05, 'Graphite', n=8)
cyl('Gun tip', 'Recoil', (2.56, 0, .56), (2.72, 0, .56), .08, 'Graphite', n=8)
# Fixed wheels.
box('Leg', 'Flight', (.62, .6, .5), (.12, .12, .62), 'Steel', 0, m=True, rot=(20, 0, 0))
lathe('Wheel', 'Flight', (.62, .64, .22), (0, 1, 0), [(0, .16), (.05, .22), (.15, .22), (.2, .16)], 'Graphite', n=12, m=True)
cyl('Tail leg', 'Flight', (-2.75, 0, 1.45), (-2.85, 0, .14), .05, 'Steel', n=6)
lathe('Tail wheel', 'Flight', (-2.85, -.06, .13), (0, 1, 0), [(0, .1), (.03, .13), (.09, .13), (.12, .1)], 'Graphite', n=10)

air_clips(speed=9., nose=11, bank=26)
clip('Fire', 1.5, shot=.3, shots=[.3, .42, .54, .66])
keys('Flight', (0, .22, .32, .38, .44, .5, .56, .62, .7, 1.1, 1.5), loc=((0, 0, 0), (0, 0, 0), (-.12, 0, 0), (-.05, 0, 0), (-.14, 0, 0), (-.06, 0, 0), (-.15, 0, 0), (-.08, 0, 0), (-.16, 0, 0), (.04, 0, 0), (0, 0, 0)),
     rot=((0, 0, 0), (0, 6, 0), (1, 3, 0), (0, 5, 0), (-1, 3, 0), (0, 5, 0), (1, 3, 0), (0, 5, 0), (-1, 2, 0), (0, 1, 0), (0, 0, 0)))
turn_rotors()
clip('Fire2', 1.5, shot=.25, shots=[.25, .4, .55, .7, .85])
for t in (.25, .4, .55, .7, .85):
    keys('Recoil', (t - .02, t + .02, t + .12), loc=((0, 0, 0), (-.16, 0, 0), (0, 0, 0)))
keys('Flight', (0, .25, .9, 1.2, 1.5), rot=((0, 0, 0), (0, 3, 0), (0, 2, 0), (0, 0, 0), (0, 0, 0)))
turn_rotors()
weapon('Fire', ['Muzzle', 'Muzzle R'])
weapon('Fire2', ['Muzzle2'], turrets=['Turret'], guns=['Gun'], elevation=[-45, 10])
finish(view=8.)
