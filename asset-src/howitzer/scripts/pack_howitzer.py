"""Convert the Blender bake into standard glTF animation clips."""
import json
import math
from pathlib import Path
import struct

models = Path(__file__).resolve().parents[1] / 'assets' / 'models'
raw = (models / 'howitzer-bake.glb').read_bytes()
end = 20 + struct.unpack_from('<I', raw, 12)[0]
doc = json.loads(raw[20:end])
data = bytearray(raw[end+8:])


def append(blob):
    index = len(doc['bufferViews'])
    doc['bufferViews'].append(dict(buffer=0, byteOffset=len(data), byteLength=len(blob)))
    data.extend(blob)
    data.extend(bytes(-len(data) % 4))
    return index


def floats(values, width):
    view = append(struct.pack('<%df' % len(values), *values))
    item = dict(bufferView=view, componentType=5126, count=len(values)//width,
                type='SCALAR' if width == 1 else 'VEC%d' % width)
    if width == 1:
        item.update(min=[min(values)], max=[max(values)])
    doc['accessors'].append(item)
    return len(doc['accessors']) - 1


clips = {name: dict(name=name, samplers=[], channels=[]) for name in ['Left', 'Right', 'Fire', 'Demo', 'Move', 'Turn', 'Pivot']}
doc['animations'] = list(clips.values())
times = {n: floats([i/24 for i in range(n)], 1) for n in (97, 43, 169)}
travel = next(n['extras'] for n in doc['nodes'] if n['name'] == 'Bake_Howitzer')


def channel(clip, node, prop, rows):
    anim = clips[clip]
    anim['channels'].append(dict(sampler=len(anim['samplers']), target=dict(node=node, path=prop)))
    anim['samplers'].append(dict(input=times[len(rows)], interpolation='LINEAR',
                                 output=floats([v for row in rows for v in row], len(rows[0]))))


def interpolate(rows, t):
    pos = max(0, min(96, t*96))
    i = min(int(pos), 95)
    result = [a+(b-a)*(pos-i) for a,b in zip(rows[i], rows[i+1])]
    if len(result) == 4:
        length = math.hypot(*result)
        return [v/length for v in result]
    return result


for idx, node in enumerate(doc['nodes']):
    node['name'] = node['name'].removeprefix('Bake_')
    extras = node.pop('extras', {})
    for key, values in extras.items():
        if key in ('side', 'left', 'right'):
            continue
        kind, prop = key.split('_')
        width = 4 if prop == 'rotation' else 3
        rows = [values[i:i+width] for i in range(0, len(values), width)]
        if width == 4:
            for i in range(1, len(rows)):
                if sum(a*b for a,b in zip(rows[i-1], rows[i])) < 0:
                    rows[i] = [-v for v in rows[i]]
        if kind == 'drive':
            node[prop] = rows[0]
            channel('Left' if extras['side'] == 'L' else 'Right', idx, prop, rows)
            direction = -1 if extras['side'] == 'L' else 1
            distances = travel['left' if direction == -1 else 'right']
            channel('Demo', idx, prop, [interpolate(rows, t) for t in distances])
            channel('Move', idx, prop, rows)
            channel('Turn', idx, prop, [interpolate(rows, (direction*i*math.pi*1.27/2/11.94933/96)%1)
                                        for i in range(97)])
        elif kind == 'fire':
            # Return invisible particles to their emission transforms for replay.
            if node["name"] not in ("Kick","Recoil"):
                rows[-1] = rows[0]
            channel('Fire', idx, prop, rows)
            # The original gun curve already includes the kick.
            if node['name'] != 'Kick':
                channel('Demo', idx, prop, [rows[0]]*101 + rows + [rows[-1]]*25)
        else:
            channel('Demo', idx, prop, rows)

    if node['name'] == 'Howitzer':
        channel('Move', idx, 'translation', [(11.94933*i/96,0,0) for i in range(97)])
        channel('Turn', idx, 'rotation', [(0,math.sin(i*math.pi/384),0,math.cos(i*math.pi/384)) for i in range(97)])
    if node['name'] in ('Gun','Turret'):
        pivot = []
        for i in range(97):
            a = math.radians(24+38*math.sin(i*math.pi/96)**2 if node['name']=='Gun'
                             else 48*math.sin(i*math.pi/48))/2
            pivot.append((0,0,math.sin(a),math.cos(a)) if node['name']=='Gun'
                         else (0,math.sin(a),0,math.cos(a)))
        channel('Pivot', idx, 'rotation', pivot)

doc['buffers'][0]['byteLength'] = len(data)
header = json.dumps(doc, separators=(',', ':')).encode()
header += b' ' * (-len(header) % 4)
glb = (struct.pack('<4s4I', b'glTF', 2, 28+len(header)+len(data), len(header), 0x4e4f534a)
       + header + struct.pack('<I4s', len(data), b'BIN\0') + data)
(models / 'howitzer.glb').write_bytes(glb)
print({name: len(clip['channels']) for name,clip in clips.items()})
