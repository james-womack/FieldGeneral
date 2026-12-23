"""Check every game model against docs/architecture/client.md (13.46), the model guide and the manifests.

    python3 asset-src/scripts/check.py [id…]

Uses only Python. It cannot judge looks: open the viewer for that.
"""
import hashlib
import json
import re
import struct
import sys
from math import hypot
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / 'assets' / 'models'
LIMITS = dict(triangles=6000, parts=8, moving=12, bytes=1_000_000)
ALL = ['Idle', 'Move', 'Hit', 'Destroyed']
CARRIERS = ['humvee', 'armored_personnel_carrier', 'transport_copter', 'heavy_transport_copter', 'lander', 'heavy_lander']
CLIPS = {
    'foot': ['Idle2', 'Capture'], 'air': ['Parked', 'TakeOff', 'Land', 'BankL', 'BankR'], 'engineer': ['Build', 'Clear', 'Demolish', 'Repair'],
    'humvee': ['Repair'], 'armored_personnel_carrier': ['Repair'],
    'submarine': ['Dive', 'Surface', 'Submerged', 'MoveSubmerged', 'Scan'], 'missile_submarine': ['Dive', 'Surface', 'Submerged', 'MoveSubmerged', 'Scan'],
    'destroyer': ['Scan'], 'carrier': ['Launch', 'Recover', 'Repair'],
    'lander': ['Beach', 'Refloat', 'Beached', 'MoveBeached'], 'heavy_lander': ['Beach', 'Refloat', 'Beached', 'MoveBeached'],
}
# Fenders hang over the quay and piles stand in the water.
DEEP = {'naval_yard': .35, 'oil_well': 1.25}
FORMATS = {5120: 'b', 5121: 'B', 5122: 'h', 5123: 'H', 5125: 'I', 5126: 'f'}
SIZES = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4, MAT4=16)


class Glb:
    def __init__(self, path):
        raw = path.read_bytes()
        n = struct.unpack_from('<I', raw, 12)[0]
        self.doc, self.data, self.size = json.loads(raw[20:20 + n]), raw[28 + n:], len(raw)
        self.nodes = self.doc['nodes']
        self.names = [x.get('name') for x in self.nodes]
        self.parent = {c: i for i, x in enumerate(self.nodes) for c in x.get('children', [])}
        self.cache = {}

    def read(self, i):
        if i not in self.cache:
            a = self.doc['accessors'][i]
            v = self.doc['bufferViews'][a['bufferView']]
            n, code = SIZES[a['type']], FORMATS[a['componentType']]
            step = v.get('byteStride', n * struct.calcsize(code))
            start = v.get('byteOffset', 0) + a.get('byteOffset', 0)
            self.cache[i] = [struct.unpack_from(f'<{n}{code}', self.data, start + k * step) for k in range(a['count'])]
        return self.cache[i]

    def rest(self, node):
        x = self.nodes[node]
        return dict(translation=tuple(x.get('translation', (0, 0, 0))), rotation=tuple(x.get('rotation', (0, 0, 0, 1))), scale=tuple(x.get('scale', (1, 1, 1))))

    def sample(self, clip, t):
        """Local transforms of all nodes at a time in a clip."""
        pose = [self.rest(i) for i in range(len(self.nodes))]
        for c in clip['channels'] if clip else []:
            s = clip['samplers'][c['sampler']]
            times, values = self.read(s['input']), self.read(s['output'])
            k = max([i for i, v in enumerate(times) if v[0] <= t + 1e-6], default=0)
            value = values[k]
            if k + 1 < len(times) and t > times[k][0]:
                m = (t - times[k][0]) / (times[k + 1][0] - times[k][0])
                other = values[k + 1]
                if c['target']['path'] == 'rotation' and sum(a * b for a, b in zip(value, other)) < 0:
                    other = tuple(-v for v in other)
                value = tuple(a + (b - a) * m for a, b in zip(value, other))
            if c['target']['path'] == 'rotation':
                size = sum(v * v for v in value) ** .5
                value = tuple(v / size for v in value)
            pose[c['target']['node']][c['target']['path']] = value
        return pose

    def points(self, pose):
        """All vertices in world space, in model units."""
        world = {}

        def matrix(i):
            if i not in world:
                p = pose[i]
                x, y, z, w = p['rotation']
                r = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
                m = [[r[a][b] * p['scale'][b] for b in range(3)] + [p['translation'][a]] for a in range(3)]
                world[i] = times(matrix(self.parent[i]), m) if i in self.parent else m
            return world[i]
        out = []
        for i, node in enumerate(self.nodes):
            if 'mesh' not in node:
                continue
            for p in self.doc['meshes'][node['mesh']]['primitives']:
                places = self.read(p['attributes']['POSITION'])
                if 'skin' in node:
                    skin = self.doc['skins'][node['skin']]
                    binds = self.read(skin['inverseBindMatrices'])
                    bones = [times(matrix(j), [[b[r + 4 * c] for c in range(4)] for r in range(3)]) for j, b in zip(skin['joints'], binds)]
                    joints = self.read(p['attributes']['JOINTS_0'])
                    out += [(move(bones[j[0]], v), self.names[skin['joints'][j[0]]]) for v, j in zip(places, joints)]
                else:
                    out += [(move(matrix(i), v), self.names[i]) for v in places]
        return out


def times(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) + (a[i][3] if j == 3 else 0) for j in range(4)] for i in range(3)]


def move(m, v):
    return tuple(m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2] + m[i][3] for i in range(3))


def far(a, b, path):
    if path == 'rotation' and sum(x * y for x, y in zip(a, b)) < 0:
        b = tuple(-v for v in b)
    return max(abs(x - y) for x, y in zip(a, b))


def parse(text):
    """Read the small part of RON that the manifests use."""
    text = re.sub(r'//.*', '', text)
    text = re.sub(r'(\w+): ', r'"\1": ', text)
    out = []
    for block in re.findall(r'^    \(\n(.*?)^    \),', text, re.M | re.S):
        # Records become objects, and tuples of numbers lists.
        block = re.sub(r'\((-?[\d., -]+)\)', r'[\1]', block).replace('(', '{').replace(')', '}')
        out.append(json.loads(re.sub(r',(\s*[\]}])', r'\1', '{' + block.strip().rstrip(',') + '}')))
    return out


def check(entry, folder):
    problems, notes = [], []
    ident, domain = entry['id'], entry['domain']
    g = Glb(ROOT / 'assets' / entry['file'])
    clips = {a['name']: a for a in g.doc['animations']}
    known = {c['name']: c for c in entry['clips']}
    info = g.nodes[0].get('extras', {}).get('unit', {})
    states = info.get('states', {})
    parts = [p for x in g.nodes if 'mesh' in x for p in g.doc['meshes'][x['mesh']]['primitives']]
    moving = {c['target']['node'] for a in clips.values() for c in a['channels']}
    aims = {n for w in entry['weapons'] for n in w['turrets'] + w['guns']}
    moving |= {g.names.index(n) for n in aims if n in g.names}
    found = dict(triangles=sum(g.doc['accessors'][p['indices']]['count'] // 3 for p in parts), parts=len(parts), moving=len(moving), bytes=g.size)
    problems += [f'{k} {found[k]} is over {LIMITS[k]}' for k in LIMITS if found[k] > LIMITS[k]]

    if domain == 'building':
        needed = ['Idle', 'Hit', 'Captured'] if ident != 'work_site' else ['Idle']
    else:
        needed = ALL + CLIPS.get(domain, []) + (['Load', 'Unload'] if ident in CARRIERS else [])
    needed = needed + CLIPS.get(ident, []) + [w['clip'] for w in entry['weapons']]
    problems += [f'clip {n} is missing' for n in dict.fromkeys(needed) if n not in clips]
    if set(clips) != set(known):
        problems.append(f'manifest clips differ: {set(clips) ^ set(known)}')
    for name in [m for w in entry['weapons'] for m in w['muzzles']] + sorted(aims) + entry['exhausts'] + (['Stand'] if entry.get('stand_scale') else []) + (['Advanced'] if entry.get('tiers') else []):
        if g.names.count(name) != 1:
            problems.append(f'node {name} appears {g.names.count(name)} times')
    for name in {n for n in g.names if n}:
        if g.names.count(name) > 1:
            problems.append(f'node name {name} is not unique')
    materials = {m['name'] for m in g.doc['materials']}
    if 'Team' not in materials:
        problems.append('no Team material')
    if materials - {'Paint', 'Team', 'Track L', 'Track R'}:
        problems.append(f'unexpected materials {materials}')
    if ('Track L' in materials) != (entry['track_length'] != 0):
        problems.append('track material and track_length disagree')

    rest = g.sample(None, 0)
    kept = {n for names in states.values() for n in names}
    for name, clip in clips.items():
        if name not in known:
            continue
        end = max(g.read(s['input'])[-1][0] for s in clip['samplers'])
        if abs(end - known[name]['seconds']) > .01:
            problems.append(f"{name} lasts {end:.3f}, not {known[name]['seconds']}")
        first, last = g.sample(clip, 0), g.sample(clip, end)
        for i in {c['target']['node'] for c in clip['channels']}:
            for path in ('translation', 'rotation', 'scale'):
                if known[name]['loops'] and far(first[i][path], last[i][path], path) > .004:
                    # A wheel may end a whole number of its own repeats further on.
                    if not (path == 'rotation' and g.names[i] in info.get('turning', [])):
                        problems.append(f'{name} jumps at its seam: {g.names[i]} {path}')
                if not known[name]['loops'] and g.names[i] not in kept and not known[name]['then']:
                    for moment, pose in (('starts', first), ('ends', last)):
                        # The Fire clip of the Abrams is older than this rule and ends within a hair of rest.
                        # A building rises out of nothing, and so does its second tier.
                        if name in ('Construct', 'Upgrade') and moment == 'starts' or name == 'Destroyed' and moment == 'ends' or ident == 'tank' and name == 'Fire':
                            continue
                        if far(pose[i][path], rest[i][path], path) > .004 and g.names[i] not in info.get('turning', []):
                            problems.append(f'{name} {moment} away from rest: {g.names[i]} {path}')
        if name.startswith('Move') and known[name]['distance'] <= 0:
            problems.append(f'{name} has no distance')
    for w in entry['weapons']:
        if w['clip'] in known and not all(0 <= s < known[w['clip']]['seconds'] for s in w['shots']):
            problems.append(f"{w['clip']} shoots outside its clip")

    # Ground contact and size, at rest.
    pose = g.sample(clips.get('Parked') if domain == 'air' else clips.get('Idle'), 0)
    places = g.points(pose)
    low, high = min(p[1] for p, _ in places), max(p[1] for p, _ in places)
    if domain == 'sea':
        if not low < 0 < high:
            problems.append(f'the waterline is not between {low:.2f} and {high:.2f}')
    elif low < -DEEP.get(ident, .05) or low > .05:
        problems.append(f'stands at {low:.3f}, not on the ground')
    scale = entry['scale']
    # Guns may turn over the neighboring tiles, everything else stays on its own.
    def aimed(name):
        i = g.names.index(name)
        while i in g.parent and g.names[i] not in aims:
            i = g.parent[i]
        return g.names[i] in aims
    loose = {n for _, n in places if aimed(n)}
    reach = [max(abs(p[k]) for p, n in places if n not in loose) * scale for k in (0, 2)]
    over = max([abs(p[k]) for p, n in places if n in loose for k in (0, 2)], default=0) * scale
    if max(reach) > (.505 if domain == 'building' else .56):
        problems.append(f'reaches {reach[0]:.2f} by {reach[1]:.2f} from the middle of its tile')
    elif max(*reach, over) > .505:
        notes.append(f'overhangs its tile by {max(*reach, over) - .5:.2f}')
    if domain in ('foot', 'ground'):
        for name, clip in clips.items():
            if name == 'Destroyed' or name not in known:
                continue
            deep = min(min(p[1] for p, _ in g.points(g.sample(clip, known[name]['seconds'] * k / 7))) for k in range(8))
            if deep < -.12:
                problems.append(f'{name} goes {-deep:.2f} into the ground')
    if folder.exists() and hashlib.md5(folder.read_bytes()).digest() != hashlib.md5((ROOT / 'assets' / entry['file']).read_bytes()).digest():
        problems.append('assets/ holds another version than asset-src/')
    print(f"{ident:26} {found['triangles']:5} triangles {found['parts']} parts {found['moving']:2} moving {found['bytes'] // 1000:4} kB "
          f"{len(clips):2} clips  {2 * reach[0]:.2f} x {2 * reach[1]:.2f} x {high * scale:.2f}", '; '.join(notes))
    for p in problems:
        print('    PROBLEM', p)
    return len(problems)


TILES = {'Forest': 1400, 'Urban': 800, 'Mountain': 900, 'Water': 320, 'Hill': 450, 'Swamp': 320, 'Beach': 420}
LEAST = {'Forest': 8, 'Mountain': 7, 'Hill': 6}


def check_land():
    """Pieces of the board: files, triangles, borders that join, variants, and names used by the scatter lists."""
    text = (MODELS / 'terrain.ron').read_text()
    problems, files, borders, kinds, most = [], {}, {}, {}, {}
    row = r'\(mesh: "([^"]+)", file: "([^"]+)", terrain: "(\w*)", kind: "(\w+)", sides: \(([^)]*)\), weight: ([\d.]+), turns: (\d)(?:, stand: ([\d.]+))?\)'
    pieces = re.findall(row, text)
    props = re.findall(r'\(mesh: "([^"]+)", file: "([^"]+)", scale:', text)
    for name, file, *rest in pieces + props:
        g = files.setdefault(file, Glb(ROOT / 'assets' / file))
        if name not in g.names:
            problems.append(f'{file} has no {name}')
            continue
        part = g.doc['meshes'][g.nodes[g.names.index(name)]['mesh']]['primitives']
        if len(part) != 1:
            problems.append(f'{name} has {len(part)} parts')
        places, colors = g.read(part[0]['attributes']['POSITION']), g.read(part[0]['attributes']['COLOR_0'])
        count = g.doc['accessors'][part[0]['indices']]['count'] // 3
        terrain, kind = rest[:2] if rest else ('', 'prop')
        most[terrain or kind] = max(count, most.get(terrain or kind, 0))
        if count > TILES.get(terrain, 160 if '/trees' in file else 200):
            problems.append(f'{name} has {count} triangles')
        if kind == 'ground':
            kinds[terrain] = kinds.get(terrain, 0) + 1
            edge = [(round(p[1], 4), c) for p, c in zip(places, colors) if abs(max(abs(p[0]), abs(p[2])) - .5) < 1e-5 and p[1] < .002]
            borders.setdefault(terrain, set()).update(c for _, c in edge)
            if any(z for z, _ in edge):
                problems.append(f'{name} is not level at its border')
        if kind == 'water':
            for k, joined in enumerate(rest[2].split(', ')):
                way, across = ((0, 1), (2, 1), (0, -1), (2, -1))[k], 2 if k % 2 == 0 else 0
                for p in places:
                    if abs(p[way[0]] * way[1] - .5) < 1e-4 and abs(p[across]) < .2 and abs(p[1] - (0 if joined == 'true' else .07)) > .001:
                        problems.append(f'{name} does not join on side {k}')
                        break
        if kind in ('ground', 'path', 'water', 'deck') and max(max(abs(p[0]), abs(p[2])) for p in places) > .5 + (.12 if terrain in ('Forest', 'Urban', 'Beach', 'Swamp', 'Hill', 'Mountain') else .02):
            problems.append(f'{name} leaves its tile')
        if kind == 'ground':
            stand, high = float(rest[5] or 0), terrain in ('Hill', 'Mountain')
            middle = [p[1] - stand for p in places if hypot(p[0], p[2]) < .2]
            # Undergrowth of a forest reaches into its clearing, trees do not.
            if max(map(abs, middle)) > (.03 if high else .2 if terrain == 'Forest' else .06):
                problems.append(f'{name} has something in the middle')
            if high and stand == 0 or max(p[1] for p in places) > (1.45 if terrain == 'Forest' else 1.15):
                problems.append(f'{name} has a wrong height')
    for terrain, colors in borders.items():
        if len(colors) > 1:
            problems.append(f'the tiles of {terrain} have {len(colors)} border colors')
        if kinds[terrain] < LEAST.get(terrain, 4):
            problems.append(f'{terrain} has only {kinds[terrain]} variants')
    known = {name for name, _ in props}
    scatter = re.findall(r'\("([\w-]+)", [\d.]+\)', text)
    problems += [f'scatter names an unknown {name}' for name in sorted(set(scatter) - known)]
    problems += [f'{file} is {g.size} bytes' for file, g in files.items() if g.size > LIMITS['bytes']]
    print(f'terrain: {len(pieces)} pieces, {len(props)} props, {sum(g.size for g in files.values()) // 1000} kB, most triangles', most)
    for p in problems:
        print('    PROBLEM', p)
    return len(problems)


def main():
    wanted = sys.argv[1:]
    bad = 0
    for name in ('units.ron', 'buildings.ron'):
        entries = parse((MODELS / name).read_text())
        order = [e['id'] for e in entries]
        if name == 'units.ron':
            roster = re.findall(r'^\s+id: "(\w+)"', (ROOT / 'crates/rules/data/units.ron').read_text(), re.M)
            if order != [i for i in roster if i in order]:
                bad += 1
                print('PROBLEM units.ron is not in roster order')
            if order != roster and not wanted:
                bad += 1
                print('PROBLEM no model for', ', '.join(i for i in roster if i not in order))
        for e in entries:
            if not wanted or e['id'] in wanted:
                own = 'abrams/assets/models/abrams-game.glb' if e['id'] == 'tank' else f"{e['id']}/assets/models/{e['id']}.glb"
                if e['id'] == 'howitzer':
                    own = 'howitzer/assets/models/howitzer-game.glb'
                bad += check(e, ROOT / 'asset-src' / own)
    if not wanted or 'terrain' in wanted:
        bad += check_land()
    sys.exit(f'{bad} problems' if bad else print('ok'))


if __name__ == '__main__':
    main()
