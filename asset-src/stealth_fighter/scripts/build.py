"""Stealth fighter: the game version of the Raptor. It keeps the detailed airframe and trades the wing
pylons for belly bays, which open for a launch."""
from pathlib import Path

from borrow import borrow
from wings import *

aircraft('stealth_fighter', 'Stealth fighter', .15, gear=.42)
pivot('Elevator L', 'Flight', (-2.24, 1.13, .57))
pivot('Elevator R', 'Flight', (-2.24, -1.13, .57))
pivot('Aileron L', 'Flight', (-1.14, 2.0, .59))
pivot('Aileron R', 'Flight', (-1.14, -2.0, .59))
pivot('Bay L', 'Flight', (.35, .42, .17))
pivot('Bay R', 'Flight', (.35, -.42, .17))
pivot('Missile', 'Flight', (.35, 0, .3))
pivot('Muzzle', 'Flight', (2.6, 0, -.4), role='fixed')
SKIP = ('Rocket', 'Band', 'Motor', 'Seeker', 'Vane', 'Rail', 'Flame', 'Flare', 'Elevator axle', 'Smoke', 'Spark', 'Puff', 'Burner', 'Yaw bars', 'Squadron')
borrow(str(Path(__file__).resolve().parents[2] / 'raptor' / 'art' / 'raptor.blend'), [
    (SKIP, None, None, 0),
    (('Stabilator', 'Tail stripe'), 'Elevator L', None, 1),
    (('Roll flap', 'Flap trim'), 'Aileron L', None, 1),
    (('Fuselage', 'Engine shoulder', 'Diamond wing', 'Vector nozzle', 'Intake lip', 'Vertical', 'Yaw flap'), 'Flight', None, 2),
    (('',), 'Flight', None, 1),
])
for y in (.3, -.3):
    lathe('Burner', 'Flight', (-2.72, y, .57), (1, 0, 0), [(0, .13), (.06, .13)], 'Signal', n=8)
exhaust('Flight', (-2.75, .3, .57), m=True)
# Two doors hinged at the outside, with the dark bay above them.
box('Bay', 'Flight', (.35, 0, .2), (1.5, .8, .06), 'Ink', 0)
box('Bay door', 'Bay L', (.35, .21, .15), (1.56, .41, .05), 'Blue steel', .02, m=True, g=1)
missile('Missile', 'Missile', (.35, 0, .3), 1.3, .09)
leg(1.55, 0, .3)
leg(-.7, .75, .35)

air_clips(speed=16.)
clip('Fire', 1.75, shot=.6)
keys('Bay L', (0, .25, 1.35, 1.6, 1.75), rot=((0, 0, 0), (-100, 0, 0), (-100, 0, 0), (0, 0, 0), (0, 0, 0)))
keys('Bay R', (0, .25, 1.35, 1.6, 1.75), rot=((0, 0, 0), (100, 0, 0), (100, 0, 0), (0, 0, 0), (0, 0, 0)))
# It drops, lights and leaves. The next one is already waiting when the doors close.
keys('Missile', (0, .25, .48, .6, .64, 1.1, 1.2, 1.75), loc=((0, 0, 0), (0, 0, 0), (0, 0, -.75), (2.2, 0, -.7), (3.4, 0, -.7), (0, 0, 0), (0, 0, 0), (0, 0, 0)),
     scale=(1, 1, 1, 1, TINY, TINY, 1, 1))
keys('Flight', (0, .3, .6, .72, 1.1, 1.75), rot=((0, 0, 0), (0, -10, 0), (0, -12, 0), (0, -14, 0), (0, -3, 0), (0, 0, 0)),
     loc=((0, 0, 0), (0, 0, 0), (0, 0, 0), (-.12, 0, .06), (0, 0, 0), (0, 0, 0)))
surfaces((0, .3, .72, 1.1, 1.75), elevator_l=[0, 8, 10, 0, 0], elevator_r=[0, 8, 10, 0, 0])
weapon('Fire', ['Muzzle'])
finish(view=8.)
