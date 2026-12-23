"""Howitzer: the game version of the detailed model in art/howitzer.blend. It takes the armor from there and
gets the shared running gear with a moving track texture."""
from pathlib import Path

from borrow import borrow
from wheels import *

vehicle('howitzer', 'Howitzer', .155)
running_gear([1.85, 1.11, .37, -.37, -1.11, -1.85], .32, 1.27, .56, z=.42, front=(2.28, .8), back=(-2.28, .8), end_r=.3, links=40)
TURRET, GUN, TILT = (-.62, 0, 1.68), (.67, 0, 2.52), 24
pivot('Turret', 'Hull', TURRET, role='aim')
pivot('Gun', 'Turret', GUN, role='aim', tilt=TILT)
pivot('Kick', 'Gun', GUN)
pivot('Recoil', 'Kick', GUN)
pivot('Muzzle', 'Recoil', (6.21, 0, 2.52), role='fixed')
SKIP = ('Armor', 'Bolt', 'Fastener', 'Hub', 'Axle', 'Idler', 'Rim', 'Road wheel', 'Track', 'Tie down', 'Hinge', 'Wheel', 'Cinder', 'Bezel', 'Beacon', 'Whip', 'Lens', 'Periscope', 'Grab', 'Turret bearing', 'Vent', 'Traverse', 'Radio', 'Gland')
borrow(str(Path(__file__).resolve().parents[1] / 'art' / 'howitzer.blend'), [
    (SKIP, None, None, 0),
    (('Hull', 'Fender'), 'Hull', None, 2),
    (('Skirt', 'Suspension', 'Driver', 'Lamp', 'Vent'), 'Hull', None, 1),
    (('Fighting', 'Roof lip', 'Rear locker'), 'Turret', None, 2),
    (('Lower band', 'Locker', 'Cheek', 'Chevron', 'Cupola', 'Louver', 'Pivot cap', 'Radio', 'Sight', 'Traverse', 'Trunnion', 'Glass'), 'Turret', None, 1),
    (('Breech', 'Buffer', 'Cradle', 'Gland'), 'Kick', None, 1),
    (('Tube', 'Bore', 'Brake'), 'Recoil', None, 1),
], tilted=[('Kick', GUN, TILT), ('Recoil', GUN, TILT)])
cyl('Aerial', 'Turret', (-1.97, -.88, 3.4), (-2.1, -.88, 4.6), .03, 'Graphite', n=5)
team('Side paint', 'Turret', [(-1.62, 1.275, 2.12), (-.52, 1.275, 2.12), (-.52, 1.275, 2.94), (-1.62, 1.275, 2.94)], (0, 1, 0), t=.05, edge=.07, m=True)
team('Nose paint', 'Hull', [(2.5, -.62, 1.33), (2.5, .62, 1.33), (2.2, .62, 1.41), (2.2, -.62, 1.41)], (.25, 0, 1), t=.07, edge=.06)
exhaust('Hull', (1.1, -1.05, 1.56), (-.2, -.5, 1))

ground_clips(steps=5, idle=[('Kick', (0, 2.2, 2.9, 3.9, 4.6, 6), ((0, 0, 0), (0, 0, 0), (0, -2, .8), (0, -2, .8), (0, 0, 0), (0, 0, 0)))])
clip('Fire', 1.75, shot=.12)
recoil_at([.12], back=1.05, slow=.85)
keys('Kick', (0, .12, .19, .5, .8), rot=((0, 0, 0), (0, 0, 0), (0, -3, 0), (0, .6, 0), (0, 0, 0)))
keys('Hull', (0, .12, .24, .5, .75, 1.05), rot=((0, 0, 0), (0, 0, 0), (0, -4, 0), (0, 1.4, 0), (0, -.4, 0), (0, 0, 0)),
     loc=((0, 0, 0), (0, 0, 0), (-.2, 0, -.04), (0, 0, 0), (0, 0, 0), (0, 0, 0)))
# The angle of the gun at rest is in its node. The range counts from there.
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-24, 41])
finish(view=9.)
