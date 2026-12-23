"""Add Idle, Move, Hit and Destroyed to the game version, after its own Fire clip.

They move the root node `Abrams`, and put `Kick` and `Recoil` back at rest. Everything already in the
file stays as it is. Running this again replaces the four clips.
"""
import json
import struct
from math import cos, pi, radians, sin
from pathlib import Path

path = Path(__file__).resolve().parents[1] / 'assets/models/abrams-game.glb'
raw = path.read_bytes()
size = struct.unpack_from('<I', raw, 12)[0]
doc = json.loads(raw[20:20 + size])
data = bytearray(raw[28 + size:])
names = [n.get('name') for n in doc['nodes']]
if len(doc['animations']) > 1:
    first = doc['animations'][0]['samplers']
    keep = 1 + max(max(s['input'], s['output']) for s in first)
    keep = max([keep] + [1 + a for m in doc['meshes'] for p in m['primitives'] for a in [p['indices'], *p['attributes'].values()]])
    views = 1 + max([a['bufferView'] for a in doc['accessors'][:keep]] + [i['bufferView'] for i in doc.get('images', [])])
    doc['accessors'], doc['bufferViews'], doc['animations'] = doc['accessors'][:keep], doc['bufferViews'][:views], doc['animations'][:1]
    data = data[:max(v['byteOffset'] + v['byteLength'] for v in doc['bufferViews'])]


def accessor(rows, bounds=False):
    while len(data) % 4:
        data.append(0)
    blob = b''.join(struct.pack('<%df' % len(r), *r) for r in rows)
    doc['bufferViews'].append(dict(buffer=0, byteOffset=len(data), byteLength=len(blob)))
    data.extend(blob)
    out = dict(bufferView=len(doc['bufferViews']) - 1, componentType=5126, count=len(rows),
               type={1: 'SCALAR', 3: 'VEC3', 4: 'VEC4'}[len(rows[0])])
    if bounds:
        out['min'], out['max'] = list(struct.unpack('<f', blob[:4])), list(struct.unpack('<f', blob[-4:]))
    doc['accessors'].append(out)
    return len(doc['accessors']) - 1


def turn(roll, pitch):
    """Degrees. Positive pitch raises the nose."""
    a, b = radians(roll) / 2, radians(pitch) / 2
    return (sin(a) * cos(b), sin(a) * sin(b), cos(a) * sin(b), cos(a) * cos(b))


def clip(name, keys):
    """Keys of the root: (seconds, (x, y, z), (roll, pitch), scale)."""
    times = accessor([(k[0],) for k in keys], True)
    start = accessor([(0.,)], True)
    out = dict(name=name, samplers=[], channels=[])

    def add(node, prop, clock, rows):
        out['samplers'].append(dict(input=clock, output=accessor(rows), interpolation='LINEAR'))
        out['channels'].append(dict(sampler=len(out['samplers']) - 1, target=dict(node=names.index(node), path=prop)))
    add('Abrams', 'translation', times, [k[1] for k in keys])
    add('Abrams', 'rotation', times, [turn(*k[2]) for k in keys])
    add('Abrams', 'scale', times, [(k[3],) * 3 for k in keys])
    add('Kick', 'rotation', start, [doc['nodes'][names.index('Kick')].get('rotation', (0, 0, 0, 1))])
    add('Recoil', 'translation', start, [doc['nodes'][names.index('Recoil')].get('translation', (0, 0, 0))])
    doc['animations'].append(out)


def eased(steps):
    """Fill in smooth samples between keys at 24 frames per second."""
    out = []
    for a, z in zip(steps, steps[1:]):
        n = max(1, round((z[0] - a[0]) * 24))
        for i in range(n):
            s = i / n
            s = s * s * (3 - 2 * s)
            mix = [tuple(u + (v - u) * s for u, v in zip(p, q)) for p, q in zip(a[1:3], z[1:3])]
            out.append((a[0] + (z[0] - a[0]) * i / n, *mix, a[3] + (z[3] - a[3]) * s))
    return out + [steps[-1]]


O = (0, 0, 0)
clip('Idle', [(i / 12, (0, .012 * (1 - cos(2 * pi * i / 6)) / 2, 0), (.12 * sin(2 * pi * i / 12), 0), 1) for i in range(25)])
# Ten track links per cycle.
clip('Move', [(i / 24, (0, .02 * (1 - cos(4 * pi * i / 24)) / 2, 0), (.5 * sin(2 * pi * i / 24), .5 * sin(4 * pi * i / 24)), 1) for i in range(25)])
clip('Hit', eased([(0, O, (0, 0), 1), (.08, (-.16, .06, 0), (3, 4), 1), (.22, (.05, .02, 0), (-2, -2), 1), (.36, (-.02, 0, 0), (0, .6), 1), (.5, O, (0, 0), 1)]))
clip('Destroyed', eased([(0, O, (0, 0), 1), (.12, (0, .3, 0), (4.5, 3.5), 1.04), (.38, (0, -.18, 0), (10, 8), .97), (.75, (0, -.35, 0), (9, 7), .92),
                         (1, (0, -.35, 0), (9, 7), .001)]))
while len(data) % 4:
    data.append(0)
doc['buffers'][0]['byteLength'] = len(data)
text = json.dumps(doc, separators=(',', ':')).encode()
text += b' ' * (-len(text) % 4)
path.write_bytes(struct.pack('<4sII', b'glTF', 2, 28 + len(text) + len(data)) + struct.pack('<I4s', len(text), b'JSON') + text
                 + struct.pack('<I4s', len(data), b'BIN\0') + data)
