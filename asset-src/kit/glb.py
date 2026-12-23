"""Write game models: joins the parts under each pivot, stores paint as vertex colors and samples the
clips. Used by bake.py and by the units that start from another blend."""
import json
import struct
from math import sqrt

DROP = 1e-5


def yup(v):
    return (v[0], v[2], -v[1])


def quat(q):
    """Blender's (w, x, y, z) to glTF's (x, y, z, w) with Y up."""
    return (q[1], q[3], -q[2], q[0])


class Model:
    """Everything in one unit, in Blender axes. Pivots are listed with parents first."""

    def __init__(self, title, info):
        self.title, self.info = title, info
        self.pivots = [dict(name=title, parent=None, rest=((0, 0, 0), (1, 0, 0, 0), (1, 1, 1)))]
        self.parts = {}   # (pivot, material) -> list of triangles, each three (position, normal, color, uv)
        self.images = {}  # material -> PNG bytes
        self.clips = []   # dict(name, loop, seconds, channels={(pivot, path): ([times], [values])})

    def pivot(self, name, parent, rest):
        self.pivots.append(dict(name=name, parent=parent, rest=rest))

    def triangle(self, pivot, material, corners):
        self.parts.setdefault((pivot, material), []).append(corners)


def thin(times, values):
    """Drop keys that lie on the line between their neighbors."""
    if all(max(abs(a - b) for a, b in zip(v, values[0])) < 1e-4 for v in values):
        return times[:1], values[:1]
    keep = [0]
    i = 0
    while i < len(values) - 1:
        j = i + 1
        while j + 1 < len(values):
            n = j + 1
            ok = True
            for k in range(i + 1, n):
                s = (times[k] - times[i]) / (times[n] - times[i])
                mid = [a + (b - a) * s for a, b in zip(values[i], values[n])]
                if len(mid) == 4:
                    size = sqrt(sum(m * m for m in mid)) or 1
                    if size < .97:
                        ok = False
                        break
                    mid = [m / size for m in mid]
                if max(abs(a - b) for a, b in zip(mid, values[k])) > 6e-4:
                    ok = False
                    break
            if not ok:
                break
            j = n
        keep.append(j)
        i = j
    return [times[k] for k in keep], [values[k] for k in keep]


def matmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]


def matrix(t, q, s=(1, 1, 1)):
    x, y, z, w = q
    r = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
         [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
         [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
    return [[r[i][j] * s[j] for j in range(3)] + [t[i]] for i in range(3)] + [[0, 0, 0, 1]]


def rigid_inverse(m):
    r = [[m[j][i] for j in range(3)] for i in range(3)]
    return [r[i] + [-sum(r[i][k] * m[k][3] for k in range(3))] for i in range(3)] + [[0, 0, 0, 1]]


def apply(m, p, w=1):
    return tuple(sum(m[i][k] * p[k] for k in range(3)) + m[i][3] * w for i in range(3))


def write(model, path, parts_limit=8, rigid=None):
    """Rigid meshes on their nodes when they stay within the limit of drawn parts, else one skinned mesh."""
    data = bytearray()
    doc = dict(asset=dict(version='2.0', generator='Field General asset-src/kit/glb.py'), scene=0,
               scenes=[dict(name=model.title, nodes=[0])], nodes=[], meshes=[], accessors=[], bufferViews=[],
               materials=[], animations=[])

    def view(raw, target=None):
        while len(data) % 4:
            data.append(0)
        doc['bufferViews'].append(dict(buffer=0, byteOffset=len(data), byteLength=len(raw)))
        if target:
            doc['bufferViews'][-1]['target'] = target
        data.extend(raw)
        return len(doc['bufferViews']) - 1

    def accessor(rows, code, kind, component, target=None, bounds=False, normalized=False):
        n = len(rows[0])
        raw = b''.join(struct.pack('<%d%s' % (n, code), *r) for r in rows)
        out = dict(bufferView=view(raw, target), componentType=component, count=len(rows), type=kind)
        if normalized:
            out['normalized'] = True
        if bounds:
            packed = [struct.unpack('<%df' % n, struct.pack('<%df' % n, *r)) for r in rows]
            out['min'] = [min(c) for c in zip(*packed)]
            out['max'] = [max(c) for c in zip(*packed)]
        doc['accessors'].append(out)
        return len(doc['accessors']) - 1

    index, bind = {}, {}
    for p in model.pivots:
        t, q, s = yup(p['rest'][0]), quat(p['rest'][1]), p['rest'][2]
        s = (s[0], s[2], s[1])
        node = dict(name=p['name'])
        if max(map(abs, t)) > DROP:
            node['translation'] = [round(v, 6) for v in t]
        if abs(abs(q[3]) - 1) > 1e-7:
            node['rotation'] = list(q)
        if max(abs(v - 1) for v in s) > 1e-6:
            node['scale'] = list(s)
        index[p['name']] = len(doc['nodes'])
        doc['nodes'].append(node)
        here = matrix(t, q)
        if p['parent']:
            doc['nodes'][index[p['parent']]].setdefault('children', []).append(index[p['name']])
            here = matmul(bind[p['parent']], here)
        bind[p['name']] = here  # Without scale, so that hidden parts can be bound too.
    doc['nodes'][0]['extras'] = dict(unit=model.info)

    names = sorted({m for _, m in model.parts}, key=lambda m: (m != 'Paint', m != 'Team', m))
    for name in names:
        look = dict(name=name, pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=.54))
        if name == 'Team':
            look['pbrMetallicRoughness']['baseColorFactor'] = model.team
        if name in model.images:
            doc.setdefault('samplers', [dict(magFilter=9729, minFilter=9987, wrapS=10497, wrapT=10497)])
            doc.setdefault('images', []).append(dict(bufferView=view(model.images[name]), mimeType='image/png', name=name))
            doc.setdefault('textures', []).append(dict(source=len(doc['images']) - 1, sampler=0))
            look['pbrMetallicRoughness']['baseColorTexture'] = dict(index=len(doc['textures']) - 1)
        doc['materials'].append(look)

    if rigid is None:
        rigid = len(model.parts) <= parts_limit
    joints = [] if rigid else [p['name'] for p in model.pivots if any(k[0] == p['name'] and k[1] not in model.images for k in model.parts)]

    def primitive(triangles, name, skinned):
        """triangles: [(corner, corner, corner, pivot)]"""
        seen, rows, order = {}, [], []
        for tri in triangles:
            pivot = tri[3]
            for p, n, c, uv in tri[:3]:
                p, n = yup(p), yup(n)
                if skinned:
                    p, n = apply(bind[pivot], p), apply(bind[pivot], n, 0)
                row = (tuple(round(v, 5) for v in p), tuple(round(v, 3) for v in n),
                       tuple(round(v, 4) for v in c), uv and tuple(round(v, 5) for v in uv), pivot)
                if row not in seen:
                    seen[row] = len(rows)
                    rows.append(row)
                order.append(seen[row])

        def unit(n):
            size = sqrt(sum(v * v for v in n)) or 1
            return tuple(v / size for v in n)
        attributes = dict(POSITION=accessor([r[0] for r in rows], 'f', 'VEC3', 5126, 34962, True),
                          NORMAL=accessor([unit(r[1]) for r in rows], 'f', 'VEC3', 5126, 34962))
        if name not in model.images:
            attributes['COLOR_0'] = accessor([tuple(round(min(1, v) * 65535) for v in r[2]) for r in rows], 'H', 'VEC4', 5123, 34962, normalized=True)
        else:
            attributes['TEXCOORD_0'] = accessor([(r[3][0], 1 - r[3][1]) for r in rows], 'f', 'VEC2', 5126, 34962)
        if skinned:
            attributes['JOINTS_0'] = accessor([(joints.index(r[4]), 0, 0, 0) for r in rows], 'B', 'VEC4', 5121, 34962)
            attributes['WEIGHTS_0'] = accessor([(255, 0, 0, 0)] * len(rows), 'B', 'VEC4', 5121, 34962, normalized=True)
        small = len(rows) < 65536
        return dict(attributes=attributes, material=names.index(name),
                    indices=accessor([(i,) for i in order], 'H' if small else 'I', 'SCALAR', 5123 if small else 5125, 34963))

    groups = {}
    for (pivot, name), triangles in model.parts.items():
        skinned = not rigid and name not in model.images
        where = (None, name) if skinned else (pivot, name)
        groups.setdefault(where, []).extend([tuple(t) + (pivot,) for t in triangles])
    for pivot in dict.fromkeys(k[0] for k in groups):
        prims = [primitive(groups[k], k[1], pivot is None) for k in sorted(groups, key=lambda k: names.index(k[1])) if k[0] == pivot]
        doc['meshes'].append(dict(name=(pivot or model.title) + ' mesh', primitives=prims))
        if pivot is None:
            binds = [[m for col in zip(*rigid_inverse(bind[j])) for m in col] for j in joints]
            doc['skins'] = [dict(joints=[index[j] for j in joints], skeleton=0, inverseBindMatrices=accessor(binds, 'f', 'MAT4', 5126))]
            doc['nodes'].append(dict(name=model.title + ' mesh', mesh=len(doc['meshes']) - 1, skin=0))
            doc['nodes'][0].setdefault('children', []).append(len(doc['nodes']) - 1)
        else:
            doc['nodes'][index[pivot]]['mesh'] = len(doc['meshes']) - 1

    clocks = {}
    for clip in model.clips:
        out = dict(name=clip['name'], samplers=[], channels=[])
        for (pivot, path_), (times, values) in clip['channels'].items():
            times, values = thin(times, values)
            clock = tuple(round(t, 5) for t in times)
            if clock not in clocks:
                clocks[clock] = accessor([(t,) for t in clock], 'f', 'SCALAR', 5126, bounds=True)
            kind = 'VEC4' if path_ == 'rotation' else 'VEC3'
            out['samplers'].append(dict(input=clocks[clock], output=accessor(values, 'f', kind, 5126), interpolation='LINEAR'))
            out['channels'].append(dict(sampler=len(out['samplers']) - 1, target=dict(node=index[pivot], path=path_)))
        # A clip lasts as long as its last key, so keep one there even when nothing moves at the end.
        last = max(doc['accessors'][s['input']]['max'][0] for s in out['samplers'])
        if last < clip['seconds'] - 1e-4:
            (pivot, path_), (times, values) = next(iter(clip['channels'].items()))
            ends = [values[0], values[-1]]
            out['samplers'][0] = dict(input=accessor([(0.,), (clip['seconds'],)], 'f', 'SCALAR', 5126, bounds=True),
                                      output=accessor(ends, 'f', 'VEC4' if path_ == 'rotation' else 'VEC3', 5126), interpolation='LINEAR')
        doc['animations'].append(out)
    if not doc['animations']:
        del doc['animations']

    while len(data) % 4:
        data.append(0)
    doc['buffers'] = [dict(byteLength=len(data))]
    text = json.dumps(doc, separators=(',', ':')).encode()
    text += b' ' * (-len(text) % 4)
    with open(path, 'wb') as f:
        f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(text) + len(data)))
        f.write(struct.pack('<I4s', len(text), b'JSON') + text + struct.pack('<I4s', len(data), b'BIN\0') + data)
    triangles = sum(len(t) for t in model.parts.values())
    print('%s: %d triangles, %d drawn parts, %s, %d clips, %d bytes' % (
        model.info['id'], triangles, sum(len(m['primitives']) for m in doc['meshes']),
        'rigid' if rigid else 'skinned', len(model.clips), 28 + len(text) + len(data)))
