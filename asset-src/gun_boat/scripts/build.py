"""Gun boat: a small, fast boat with a raked bow, one cannon in front and a wheelhouse under a radar arch."""
from hulls import *

ship('gun_boat', 'Gun boat', .15)
hull([(2.5, .95, .06, .03), (1.9, .88, .5, .2), (1.1, .78, .78, .5), (0, .68, .86, .68), (-1.6, .62, .82, .7), (-2.2, .62, .76, .66)], 'Blue steel', low='Slate')
house((-.15, 0, .68), (1.3, 1.15, .62), 'Cloud', top=(.72, .86))
box('Cabin roof', 'Hull', (-.2, 0, 1.34), (1.25, 1.1, .08), 'Blue steel', .02, g=1)
team('Roof paint', 'Hull', [(.3, -.4, 1.38), (.3, .4, 1.38), (-.68, .4, 1.38), (-.68, -.4, 1.38)], t=.04, edge=.06)
star('Hull', (-.2, 0, 1.43), .24)
# Arch with lights and the radar.
for s in (1, -1):
    cyl('Arch', 'Hull', (-.95, .6 * s, .66), (-1.05, .42 * s, 1.75), .06, 'Steel', n=6)
box('Arch top', 'Hull', (-1.05, 0, 1.76), (.2, .96, .08), 'Steel', 0)
radar((-1.05, 0, 1.8), .8)
gun((1.15, 0, .82), (.72, .66, .42), 1, .95, .07, c='Cloud')
for s in (1, -1):
    team('Side paint', 'Hull', [(.3, .845 * s, .3), (-1.4, .8 * s, .3), (-1.4, .815 * s, .56), (.3, .855 * s, .56)], (0, s, 0), t=.05, edge=.05, sink=.08)
# Engine boxes and outlets at the stern.
box('Engine box', 'Hull', (-1.6, 0, .78), (.7, .9, .28), 'Slate', .04, g=1)
for y in (-.2, .2):
    box('Grille', 'Hull', (-1.6, y, .93), (.5, .22, .03), 'Ink', 0)
cyl('Outlet', 'Hull', (-2.1, .45, .36), (-2.32, .45, .36), .1, 'Steel', n=8, m=True)
exhaust('Hull', (-2.34, .45, .38), (-1, 0, .2), m=True)
lathe('Ring buoy', 'Hull', (-.1, .585, .98), (0, 1, 0), [(0, .13), (.04, .15), (.08, .13)], 'Orange', n=10, m=True)
flag_at(-2.05, .62, .6)
sea_clips(speed=10., roll=2.4, pitch=2.2)
clip('Fire', 1.5, shot=.2)
keys('Recoil', (0, .2, .24, .6), loc=((0, 0, 0), (0, 0, 0), (-.3, 0, 0), (0, 0, 0)))
kick([.2], 0, -4)
weapon('Fire', ['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-10, 45])
finish(view=8.)
