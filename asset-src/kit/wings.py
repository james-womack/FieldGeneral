"""Shared pieces and clips of aircraft. They rest in flight with the gear away and the lowest part at zero."""
from kit import *
from parts import *


def aircraft(ident, title, scale, at=(0, 0, .57), gear=.5, rotors=(), slide=0., **meta):
    """Pivots every aircraft has. `gear` is the height of the legs below zero, or 0 for fixed wheels.
    `slide` moves everything forward, to center long tails on the tile.
    `rotors` lists (node, axis, degrees between blades, direction)."""
    unit(ident, title, scale, domain='air', turning=[r[0] for r in rotors], **meta)
    S['gear'], S['rotors'] = gear, list(rotors)
    if gear:
        # Lifts the aircraft onto its legs. Only the clips that change the state touch these two.
        pivot('Stance', role='state')
    pivot('Flight', 'Stance' if gear else '', at)
    S['pivots']['Flight'].location.x += slide
    if gear:
        pivot('Gear', 'Flight', (at[0], at[1], .3), role='state')


def leg(x, y, top, r=.17, w=.14, twin=False):
    """A strut with its wheel, on both sides when y is not 0."""
    low = -S['gear']
    m = abs(y) > .01
    cyl('Strut', 'Gear', (x, y, top), (x, y, low + r), .06, 'Silver', n=6, m=m)
    for s in ((-1, 1) if twin else (0,)):
        lathe('Gear wheel', 'Gear', (x, y + s * w * .8 - w / 2, low + r), (0, 1, 0), [(0, r * .7), (w * .25, r), (w * .75, r), (w, r * .7)], 'Graphite', n=10, m=m)


def wing(name, to, root, tip, c, m=True, b=0., up=(0, 0, 1), **kw):
    """A tapered wing. Root and tip are (leading x, trailing x, y, z, thickness). With `up` along Y it
    becomes a fin, where y and z swap their places."""
    points = []
    for x0, x1, y, z, t in (root, tip):
        # Sharp edges in front and behind, thickest a third of the way back.
        for share, h in ((0, 0), (.3, .5), (.75, .32), (1, .06), (1, -.06), (.75, -.32), (.3, -.5)):
            x, d = x0 + (x1 - x0) * share, h * t
            points.append((x, y + d * up[1], z + d * up[2]))
    n = 7
    faces = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    kw.setdefault('angle', 24)
    return mesh(name, to, points, faces, c, b, m=m, **kw)


def across(root, tip, x, y):
    """Height of the upper face of a wing at a place, for panels that lie on it."""
    k = (y - root[2]) / (tip[2] - root[2])
    x0, x1, _, z, t = [a + (b - a) * k for a, b in zip(root, tip)]
    s = (x - x0) / (x1 - x0)
    h = s / .3 * .5 if s < .3 else .5 - (s - .3) / .45 * .18 if s < .75 else .32 - (s - .75) / .25 * .26
    return z + h * t


def on_wing(root, tip, corners):
    """Corners [(x, y)] raised onto the wing."""
    return [(x, y, across(root, tip, x, y)) for x, y in corners]


def turn_rotors(how='fly', rate=1080):
    """Rotors turn in every flying clip, always by whole gaps between blades so that clips join up."""
    for name, axis, gap, way in S['rotors']:
        whole = rate * length() * (1 if how == 'fly' else .5)
        whole = round(whole / gap) * gap * way
        steps = round(length() * 12)
        for i in range(steps + 1):
            s = i / steps
            s = s * s if how == 'up' else 1 - (1 - s) * (1 - s) if how == 'down' else s
            rot = [0, 0, 0]
            rot[axis] = whole * s
            key(name, length() * i / steps, rot=rot, line=True)


def state(flying):
    """Keys for the state nodes of a loop."""
    if S['gear']:
        key('Stance', 0, loc=(0, 0, 0) if flying else (0, 0, S['gear']))
        key('Gear', 0, scale=TINY if flying else 1)


def surfaces(times, **turns):
    """Degrees for the control surfaces that this aircraft has: left_up=[…] and so on."""
    for name in turns:
        node = {'elevator': 'Elevator', 'elevator_l': 'Elevator L', 'elevator_r': 'Elevator R', 'aileron_l': 'Aileron L', 'aileron_r': 'Aileron R'}[name]
        for real in ([node + ' L', node + ' R'] if node == 'Elevator' and 'Elevator L' in S['pivots'] else [node]):
            if real in S['pivots']:
                keys(real, times, rot=[(0, v, 0) for v in turns[name]])


def air_clips(speed=12., bob=.07, nose=0., bank=34, still=('Parked',), climb=11):
    """All clips but the weapons. `nose` tips it forward in Move, as helicopters do."""
    fixed = not S['gear']
    clip('Idle', 2., True)
    wave('Flight', loc=(0, 0, bob), rot=(1.5, 0, 0))
    turn_rotors()
    state(True)
    clip('Move', 1., True, distance=speed)
    for i in range(9):
        a = 2 * math.pi * i / 8
        key('Flight', i / 8, loc=(0, 0, bob * .5 * math.sin(a)), rot=(1.2 * math.sin(a), nose, 0))
    turn_rotors()
    state(True)
    for name, s in (('BankL', -1), ('BankR', 1)):
        clip(name, 1.)
        keys('Flight', (0, .28, .7, 1), rot=((0, 0, 0), (s * bank, -4, 0), (s * bank, -4, 0), (0, 0, 0)))
        surfaces((0, .12, .3, .62, .78, 1), aileron_l=[0, -s * 20, 0, 0, s * 20, 0], aileron_r=[0, s * 20, 0, 0, -s * 20, 0],
                 elevator_l=[0, 8, 10, 10, 8, 0], elevator_r=[0, 8, 10, 10, 8, 0], elevator=[0, 8, 10, 10, 8, 0])
        turn_rotors()
    clip('Hit', .5)
    keys('Flight', (0, .08, .22, .36, .5), loc=((0, 0, 0), (-.14, .08, -.1), (.05, -.04, .05), (0, 0, 0), (0, 0, 0)),
         rot=((0, 0, 0), (13, -6, 4), (-8, 3, -2), (3, 0, 0), (0, 0, 0)))
    turn_rotors()
    clip('Destroyed', 1.)
    keys('Flight', (0, .15, .5, .8, 1), loc=((0, 0, 0), (0, 0, .15), (.5, 0, -.5), (.9, 0, -1.3), (.9, 0, -1.3)),
         rot=((0, 0, 0), (-18, -6, 0), (-95, 16, 30), (-170, 28, 55), (-170, 28, 55)), scale=(1, 1.03, .95, .8, TINY))
    turn_rotors(rate=540)
    clip('Parked', 2., True)
    keys('Flight', (0, 1, 2), rot=((0, 0, 0), (0, .3, 0), (0, 0, 0)))
    state(False)
    # Taking off and landing happen in place: the game changes the altitude at the same time.
    clip('TakeOff', 1.5, then='Idle')
    lift = S['gear']
    if fixed:
        keys('Flight', (0, .75, 1.05, 1.5), loc=((0, 0, 0), (0, 0, 0), (0, 0, .15), (0, 0, 0)), rot=((0, 0, 0), (0, 0, 0), (0, nose * .8, 0), (0, 0, 0)))
    else:
        keys('Stance', (0, .7, 1.2, 1.5), loc=((0, 0, lift), (0, 0, lift), (0, 0, 0), (0, 0, 0)))
        keys('Gear', (0, .7, 1.15, 1.5), scale=(1, 1, TINY, TINY), loc=((0, 0, 0), (0, 0, 0), (0, 0, .1), (0, 0, .1)))
        keys('Flight', (0, .35, .75, 1.1, 1.5), rot=((0, 0, 0), (0, 0, 0), (0, -climb, 0), (0, -climb * .7, 0), (0, 0, 0)))
        surfaces((0, .3, .5, .9, 1.5), elevator=[0, 14, 14, 0, 0], elevator_l=[0, 14, 14, 0, 0], elevator_r=[0, 14, 14, 0, 0])
    turn_rotors('up')
    clip('Land', 1.5, then='Parked')
    if fixed:
        keys('Flight', (0, .4, .8, .95, 1.1, 1.5), loc=((0, 0, 0), (0, 0, .1), (0, 0, 0), (0, 0, -.06), (0, 0, 0), (0, 0, 0)),
             rot=((0, 0, 0), (0, -nose * .7, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)))
    else:
        keys('Stance', (0, .2, .8, .95, 1.1, 1.5), loc=((0, 0, 0), (0, 0, 0), (0, 0, lift), (0, 0, lift - .07), (0, 0, lift), (0, 0, lift)))
        keys('Gear', (0, .1, .6, 1.5), scale=(TINY, TINY, 1, 1), loc=((0, 0, .1), (0, 0, .1), (0, 0, 0), (0, 0, 0)))
        keys('Flight', (0, .35, .8, 1.15, 1.5), rot=((0, 0, 0), (0, -climb * .6, 0), (0, -climb * .5, 0), (0, 1, 0), (0, 0, 0)))
        surfaces((0, .3, .8, 1.1, 1.5), elevator=[0, 10, 10, 0, 0], elevator_l=[0, 10, 10, 0, 0], elevator_r=[0, 10, 10, 0, 0])
    turn_rotors('down')
    if S['rotors']:
        # The other one-shots turn the rotors, so a hit on the ground needs its own clip.
        clip('HitParked', .5, then='Parked')
        keys('Flight', (0, .08, .22, .36, .5), rot=((0, 0, 0), (4, -3, 0), (-3, 1, 0), (1, 0, 0), (0, 0, 0)))


def missile(name, to, at, size, r=.1, c='White', tip='Orange', fins=True):
    """A missile that points forward. `at` is its middle."""
    x, y, z = at
    h = size / 2
    lathe(name, to, (x - h, y, z), (1, 0, 0), [(0, r * .75), (size * .04, r), (size * .8, r), (size * .92, r * .6), (size, r * .1)],
          [c, tip, 'Slate'], n=8, mats=[2, 0, 1, 1], g=1)
    if fins:
        for i in range(4):
            a = math.pi / 4 + math.pi / 2 * i
            v = Vector((0, math.cos(a), math.sin(a)))
            p = Vector((x - h, y, z))
            plate(name + ' fin', to, [p + v * r * .8 + Vector((size * .02, 0, 0)), p + v * r * 2.4 + Vector((size * .02, 0, 0)), p + v * r * 2.4 + Vector((size * .12, 0, 0)),
                                      p + v * r * .8 + Vector((size * .24, 0, 0))], .015, tip, v.cross(Vector((1, 0, 0))), sink=.015, g=1)


def rotor(node, at, count, reach, w=.15, tip='Hazard', turn=45.):
    """A main rotor with straight blades."""
    x, y, z = at
    lathe('Hub', node, (x, y, z - .12), (0, 0, 1), [(0, .16), (.08, .24), (.18, .24), (.26, .1)], 'Graphite', n=10)
    c = Vector(at)
    for i in range(count):
        a = math.radians(turn + 360 * i / count)
        u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0)) * w
        for name, r0, r1, k, paint in (('Blade root', .15, .5, .55, 'Steel'), ('Blade', .45, reach - .3, 1, 'Graphite'), ('Blade tip', reach - .3, reach, 1, tip)):
            plate(name, node, [c + u * r0 - v * k, c + u * r1 - v * k, c + u * r1 + v * k, c + u * r0 + v * k], .025, paint, sink=.025)


def wheel_at(x, y, r=.22, w=.2):
    """A fixed wheel on both sides."""
    lathe('Wheel', 'Flight', (x, y - w / 2, r), (0, 1, 0), [(0, r * .72), (w * .25, r), (w * .75, r), (w, r * .72)], 'Graphite', n=10, m=abs(y) > .01)
