"""Factory: a brick hall with a saw-tooth roof, a chimney and a rolling gate wide enough for a tank. The advanced
tier adds a second chimney and a yellow gantry crane."""
from yard import *

site('factory', 'Factory')
ground('Concrete')
box('Hall', 'Body', (-2.0, -.1, .95), (2.0, 5.6, 1.8), 'Brick', .05)
box('Hall base', 'Body', (-2.0, -.1, .2), (2.1, 5.7, .32), 'Concrete dark', .03, g=1)
box('Side hall', 'Body', (1.1, 2.15, .75), (4.0, 1.5, 1.4), 'Brick', .05)
box('Side hall base', 'Body', (1.1, 2.15, .2), (4.1, 1.6, .32), 'Concrete dark', .03, g=1)
# Saw teeth along the back hall, with glass on the steep side.
for i in range(3):
    y = -2.85 + i * 1.85
    prism('Roof tooth', 'Body', [(-3.02, y, 1.84), (-3.02, y + 1.82, 1.84), (-3.02, y + 1.82, 2.0), (-3.02, y + .1, 2.55)], [(-.98, y, 1.84), (-.98, y + 1.82, 1.84), (-.98, y + 1.82, 2.0), (-.98, y + .1, 2.55)], 'Slate', 0)
    plate('Roof glass', 'Body', [(-2.85, y + .02, 1.98), (-1.15, y + .02, 1.98), (-1.15, y + .09, 2.44), (-2.85, y + .09, 2.44)], .03, 'Optics', (0, -1, .1))
    team('Roof paint', 'Body', [(-2.85, y + .3, 2.5), (-1.15, y + .3, 2.5), (-1.15, y + 1.62, 2.08), (-2.85, y + 1.62, 2.08)], (0, .3, 1), t=.05, edge=.06)
roof('Side roof', 'Body', (.2, 1.55), (2.8, 2.75), 1.45)
windows('Body', (1.75, 1.39, .9), 3, .72, (.42, .5), 0)
# Gate in the back hall.
box('Gate frame', 'Body', (-.98, -.95, .82), (.16, 2.1, 1.52), 'Graphite', .02, g=1)
box('Gate dark', 'Body', (-.92, -.95, .74), (.1, 1.8, 1.3), 'Ink', 0)
pivot('Door', 'Body', (-.86, -.95, .1))
for i in range(4):
    box('Gate slat', 'Door', (-.86, -.95, .27 + i * .33), (.08, 1.8, .29), 'Silver' if i % 2 else 'Steel', 0)
box('Gate stripe', 'Door', (-.82, -.95, .12), (.08, 1.8, .1), 'Hazard', 0)
chimney('Body', .3, 2.2, 1.4, 3.7, .3)
box('Cooling box', 'Body', (-.45, 2.2, 1.66), (.62, .9, .42), 'Steel', .03, g=1)
crates((2.35, .85), 2)
flagpole((-2.85, 2.85), 4.6)
# The upgrade: a crane that spans the yard side of the hall.
chimney('Advanced', 1.05, 2.3, 1.4, 4.4, .32)
for y in (-2.75, 1.05):
    lattice('Advanced', -.45, y, .05, 3.1, .34, 'Hazard', 3, t=.06)
box('Crane beam', 'Advanced', (-.45, -.85, 3.22), (.4, 4.4, .3), 'Hazard', .03, g=1)
box('Crane cabin', 'Advanced', (-.45, .55, 2.86), (.5, .6, .42), 'Canopy', .03, g=1)
pivot('Hook', 'Advanced', (-.45, -1.6, 3.05))
box('Hook trolley', 'Hook', (-.45, -1.6, 3.02), (.56, .5, .2), 'Graphite', .02, g=1)
cyl('Hook rope', 'Hook', (-.45, -1.6, 2.0), (-.45, -1.6, 3.0), .035, 'Ink', n=4)
box('Hook load', 'Hook', (-.45, -1.6, 1.86), (.34, .5, .26), 'Orange', .03, g=1)

flag_loop('Idle', 4.)
keys('Hook', (0, 1.6, 2.2, 3.6, 4), loc=((0, 0, 0), (0, 1.1, 0), (0, 1.1, 0), (0, 0, 0), (0, 0, 0)))
flag_loop('Produce', 2.)
# The hall thumps with its presses and the crane hurries.
for i in range(9):
    key('Body', i / 4, scale=(1.0, 1.0, 1.025 if i % 2 else 1))
keys('Hook', (0, .45, .8, 1.3, 1.7, 2), loc=((0, 0, 0), (0, 1.4, 0), (0, 1.4, -.25), (0, 0, 0), (0, 0, -.25), (0, 0, 0)))
site_clips(4.6, door=('Door', (0, 0, 1.22), (0, 0, 0)))
finish(view=8.)
