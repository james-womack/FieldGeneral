"""Larger shared pieces: soldiers, vehicle details, missiles, rotors and hulls."""
from kit import *


# Foot units

def soldier(shirt='Olive', legs='Forest', boots='Graphite', gloves='Graphite', sleeves=True, skin='Skin', vest='Moss'):
    """The shared body. Hats, packs and weapons make the role. Team paint sits on the shoulders, the
    chest and the back."""
    head = 'Head' if S['figure']['head'] else 'Body'
    box('Hips', 'Body', (0, 0, 1.2), (.72, .98, .42), legs, .12)
    box('Torso', 'Body', (0, 0, 1.78), (.8, 1.12, .92), shirt, .16, top=(.92, 1.1))
    box('Vest', 'Body', (0, 0, 1.76), (.92, 1.02, .62), vest, .1, top=(.95, 1.05))
    box('Belt', 'Body', (0, 0, 1.4), (.86, 1.1, .16), 'Leather', .04, g=1)
    box('Buckle', 'Body', (.44, 0, 1.4), (.06, .2, .14), 'Brass', .02, g=0)
    for y in (-.3, .3):
        box('Pouch', 'Body', (.48, y, 1.52), (.16, .26, .24), 'Canvas', .04, g=1)
    ball('Face', head, (.02, 0, 2.66), (.46, .46, .44), skin, n=12, rows=6)
    box('Neck', 'Body', (0, 0, 2.27), (.4, .4, .2), 'Skin shade', .04, g=1)
    for y in (-.17, .17):
        box('Eye', head, (.42, y, 2.66), (.07, .1, .17), 'Ink', .02, g=1)
    box('Nose', head, (.5, 0, 2.55), (.12, .12, .1), 'Skin shade', .03, g=0)
    a, b, c = [Vector((BONE[k][0], BONE[k][1], BONE[k][2])) for k in ('shoulder', 'elbow', 'hand')]
    ball('Shoulder', 'Arm L', a, .27, 'Edge', n=10, rows=5, m=True)
    ball('Shoulder pad', 'Arm L', a + Vector((0, .05, .03)), (.3, .3, .29), 'Team', n=10, rows=4, low=-.1, m=True)
    lathe('Sleeve', 'Arm L', a, b - a, [(0, .22), (.35, .21), (.6, .17)], shirt, n=10, m=True)
    ball('Elbow', 'Forearm L', b, .18, shirt if sleeves else skin, n=10, rows=4, m=True)
    lathe('Forearm', 'Forearm L', b, c - b, [(0, .17), (.3, .19), (.46, .17)], shirt if sleeves else skin, n=10, m=True)
    ball('Glove', 'Forearm L', c + Vector((0, 0, .02)), (.2, .19, .2), gloves, n=10, rows=5, m=True)
    a, b, c = [Vector((BONE[k][0], BONE[k][1], BONE[k][2])) for k in ('hip', 'knee', 'ankle')]
    lathe('Thigh', 'Leg L', a + Vector((0, 0, .1)), b - a, [(0, .24), (.2, .28), (.52, .23)], legs, n=10, m=True)
    ball('Knee', 'Shin L', b, .235, legs, n=10, rows=4, m=True)
    lathe('Shin', 'Shin L', b, c - b, [(0, .23), (.3, .25), (.42, .22)], legs, n=10, m=True)
    box('Boot', 'Shin L', (-.02, .34, .28), (.46, .42, .34), boots, .09, m=True)
    box('Toe', 'Shin L', (.14, .34, .13), (.72, .44, .26), boots, .09, m=True, top=(.86, .9))
    box('Sole', 'Shin L', (.13, .34, .03), (.76, .46, .06), 'Treads', 0, m=True, g=0)


def helmet(c='Olive', trim='Forest', stripe=True, r=.55):
    """Worn high and tilted back a little, so that the face shows from the match camera."""
    head = 'Head' if S['figure']['head'] else 'Body'
    at = (-.08, 0, 2.86)
    ball('Helmet', head, at, (r + .03, r, r * .86), c, n=14, rows=5, low=-.1, rot=(0, -10, 0), about=at)
    lathe('Helmet rim', head, (-.08, 0, 2.79), (-.17, 0, 1), [(0, r + .05), (.08, r + .06)], trim, n=14)
    box('Chin strap', head, (.03, 0, 2.46), (.14, .94, .1), 'Leather', .03, g=0)
    if stripe:
        # A crest of the player's color over the top, the part seen best from above.
        at = (-.08, 0, 2.86 - r * .1)
        arc('Crest edge', head, at, r + .025, .34, 'Edge', -72, 42)
        arc('Crest', head, at, r + .055, .25, 'Team', -70, 40)


def arc(name, to, at, r, w, c, a0, a1, steps=6, thick=.08):
    """A band over the top of a ball, from back (negative) to front in degrees."""
    pts, faces = [], []
    for i in range(steps + 1):
        a = math.radians(a0 + (a1 - a0) * i / steps)
        for q in (r - thick, r):
            for y in (-w / 2, w / 2):
                pts.append((at[0] + q * math.sin(a), at[1] + y, at[2] + q * math.cos(a)))
    for i in range(steps):
        k, n = i * 4, i * 4 + 4
        faces += [(k + 2, k + 3, n + 3, n + 2), (k, k + 1, n + 1, n), (k, k + 2, n + 2, n), (k + 1, k + 3, n + 3, n + 1)]
    faces += [(0, 1, 3, 2), (steps * 4, steps * 4 + 1, steps * 4 + 3, steps * 4 + 2)]
    return mesh(name, to, pts, faces, c, angle=50)


def pack(c='Canvas', at=(-.58, 0, 1.8), size=(.42, .86, .74), roll='Forest', patch=True):
    box('Pack', 'Body', at, size, c, .1)
    x, z, h = at[0] - size[0] / 2, at[2], size[2]
    if roll:
        cyl('Bed roll', 'Body', (at[0], -.5, z + h / 2 + .11), (at[0], .5, z + h / 2 + .11), .17, roll, n=10)
    if patch:
        w, h = size[1] * .33, h * .3
        team('Pack patch', 'Body', [(x, -w, z - h), (x, w, z - h), (x, w, z + h), (x, -w, z + h)], (-1, 0, 0))


def chest_patch():
    team('Chest patch', 'Body', [(.46, -.24, 1.74), (.46, .24, 1.74), (.44, .24, 2.04), (.44, -.24, 2.04)], (1, 0, 0),
         t=.06, edge=.04)


def flag():
    """The flag every foot unit plants when it captures. Hidden at rest."""
    cyl('Pole', 'Flag', (0, 0, 0), (0, 0, 3.1), .06, 'Ivory', n=6)
    ball('Finial', 'Flag', (0, 0, 3.16), .13, 'Brass', n=8, rows=4)
    outline = [(-.04, 0, 3.0), (-.7, 0, 2.9), (-1.4, 0, 3.0), (-1.4, 0, 2.1), (-.7, 0, 2.0), (-.04, 0, 2.1)]
    plate('Banner edge', 'Flag', outline, .035, 'Edge', (0, 1, 0), sink=.035, grow=.05)
    plate('Banner', 'Flag', outline, .06, 'Team', (0, 1, 0), sink=.06)


HIDDEN = (.9, .42, 0, 0, 0, 0, 0, 0)


def runs(p, reach=.52, share=.35, lift=.5):
    """Where one foot is during a run. On the ground it moves back evenly, so that it does not slide."""
    if p < share:
        return (reach - 2 * reach * p / share, 0, 0)
    q = (p - share) / (1 - share)
    return (-reach + 2 * reach * smooth(q), 0, lift * math.sin(math.pi * q) ** .8)


def run_clip(seconds=.667, reach=.52, share=.35, lift=.5, lean=9, bob=.09, sway=5, **pose):
    def at(p):
        s = math.sin(4 * math.pi * p + .6)
        turn = math.sin(2 * math.pi * p)
        base = merged(pose)['body']
        out = dict(pose)
        out.update(body=(base[0], base[1], base[2] - .06 + bob * s, base[3], base[4] + lean, base[5] + sway * turn),
                   left=runs((p + .1) % 1, reach, share, lift), right=runs((p + .6) % 1, reach, share, lift))
        return out
    cycle('Move', seconds, [at(p) for p in phases(seconds)], distance=round(2 * reach / share, 3))


def living(name, seconds, steps):
    """A quiet loop: gestures [(seconds, changes from standing)] with breathing on top."""
    clip(name, seconds, True)
    steps = [(t, merged(p)) for t, p in steps]
    breaths = round(seconds / 2.4)
    S['miss'] = 0
    for frame in range(S['now']['end'] - S['now']['start'] + 1):
        t = frame / FPS
        s = math.sin(2 * math.pi * breaths * t / seconds)
        i = max([k for k in range(len(steps)) if steps[k][0] <= t + 1e-6])
        a, z = steps[i], steps[min(i + 1, len(steps) - 1)]
        mix = smooth(min(1, (t - a[0]) / (z[0] - a[0]))) if z[0] > a[0] else 0
        pair = []
        for pose in (a[1], z[1]):
            b = pose['body']
            pair.append(dict(pose, body=(b[0], b[1], b[2] - .012 + .012 * math.cos(2 * math.pi * breaths * t / seconds), b[3], b[4] + 1.3 * s, b[5])))
        record(S['now']['start'] + frame, solve(pair[0], pair[1], mix))
    reached(name)


def foot_idle(grip=(.05, 0, .1, 0, -9, 0), check=(.08, .04, .24, -38, -16, 8), rub=(.2, .5, 1.62)):
    """Idle and Idle2. Both start and end in the standing pose, so the game can change between them.

    `grip` and `check` move the weapon: a quick shift of the hold, and a longer look at it. `rub` is where
    the left hand scratches the helmet, from the waist."""
    stand = merged({})
    b, h = stand['body'], stand['head']
    has_head = S['figure']['head']
    own = [n for n in S['figure']['props'] if stand[n][7] and stand[n][6] > .5]

    def look(yaw, pitch=0, **more):
        """Without a neck the whole upper body turns, but less."""
        extra = 0 if has_head else yaw * .5
        return dict(more, head=(h[0], h[1] + pitch, h[2] + yaw), body=(b[0], b[1], b[2], b[3], b[4] + (0 if has_head else pitch * .4), b[5] + yaw * .12 + extra))

    def moved(by, k=1.):
        return {n: tuple(v + w * k for v, w in zip(stand[n][:6], by)) + tuple(stand[n][6:]) for n in own}
    twitch = dict(look(6, 4), **moved(grip))
    lean = dict(look(-10), body=(b[0], b[1] + .09, b[2] - .03, b[3] - 4, b[4], b[5] + 7))
    living('Idle', 7., [(0, {}), (.7, {}), (1.15, look(40, -2)), (2., look(36, -2)), (2.6, look(-38)), (3.3, look(-34, 3)), (3.8, {}),
                        (4.1, {}), (4.24, twitch), (4.36, dict(twitch, **moved(grip, .3))), (4.5, twitch), (4.8, {}),
                        (5.3, lean), (6.1, lean), (6.6, {}), (7., {})])
    study = dict(look(-16, 20), **moved(check))
    tap = dict(study, **moved(check, 1.18))
    far = look(66, -4)
    far['body'] = (b[0], b[1], b[2], b[3], b[4], b[5] + 26)
    scratch = dict(look(-8, 10), hand_l=('Body',) + rub, elbow_l=(.2, 1, .1))
    again = dict(scratch, hand_l=('Body', rub[0] - .1, rub[1] - .03, rub[2] + .1))
    living('Idle2', 8., [(0, {}), (.5, {}), (1., study), (1.7, study), (1.8, tap), (1.92, study), (2.2, study), (2.8, {}),
                         (3.4, scratch), (3.55, again), (3.7, scratch), (3.85, again), (4., scratch), (4.6, {}),
                         (5.3, far), (6.3, far), (6.9, {}), (8., {})])


def foot_end(free='Weapon', hold=(.34, -.66, .1, 0, -72, -8, 1, 1), also=()):
    """Hit, Capture and Destroyed. `hold` is where the right hand keeps the weapon while the left
    plants the flag. `also` names props that stay in the weapon."""
    stand = merged({})
    b = stand['body']
    poses('Hit', .5, [(0, {}), (.09, dict(body=(b[0] - .2, b[1], b[2] - .1, b[3] + 6, b[4] - 16, b[5] - 12), head=(0, -14, 0),
                                          left=(.12, .05, .0), right=(-.3, -.04, 0))),
                      (.24, dict(body=(b[0] - .08, b[1], b[2] - .1, b[3], b[4] + 8, b[5]), right=(-.2, 0, 0))), (.5, {})])
    with_flag = {free: hold}
    for name in also:
        with_flag[name] = hold
    up = dict(with_flag, Flag=(.75, .55, .75, 0, 8, 0, 1, 0), hand_l=('Flag', 0, 0, .75), body=(0, 0, 0, 0, -6, -10), head=(0, -12, 0))
    down = dict(with_flag, Flag=(.95, .5, 0, 0, 0, 0, 1, 0), hand_l=('Flag', 0, 0, 1.15), body=(.1, 0, -.22, 0, 16, -8),
                left=(.25, .08, 0), right=(-.2, -.08, 0))
    proud = dict(with_flag, Flag=(.95, .5, 0, 0, 0, 0, 1, 0), hand_l=('Flag', 0, 0, 1.75), body=(0, 0, 0, 0, -4, -6), head=(0, -14, 14))
    poses('Capture', 1.25, [(0, {}), (.25, up), (.42, down), (.62, proud), (.95, proud),
                            (1.08, dict(proud, Flag=(.95, .5, 0, 0, 0, 0, .001, 0), hand_l=('Body', .55, .5, .3))), (1.25, {})])
    lying = dict(body=(-.75, 0, -.72, 0, -82, 8), head=(0, -8, 10), left=(.3, .14, .35), right=(.15, -.2, .12), knees=(.4, .3, 1),
                 hand_l=('World', -1.35, 1.35, .3), hand_r=('World', -1.35, -1.3, .3), elbow_l=(0, 1, 0), elbow_r=(0, -1, 0))
    for name in (free,) + tuple(also):
        lying[name] = (.35, -1.15, .22, 90, 0, 25, 1, 0)
    fly = dict(lying, body=(-.45, 0, .1, 0, -40, 4), left=(.4, .1, .5), right=(.3, -.1, .3))
    for name in (free,) + tuple(also):
        fly[name] = (.7, -.7, 1.7, 60, -30, 10, 1, 0)
    poses('Destroyed', 1., [(0, {}), (.22, fly), (.45, lying), (.78, lying), (1., dict(lying, size=(.001,)))])
