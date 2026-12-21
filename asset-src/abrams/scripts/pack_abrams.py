"""Convert the Blender bake into four independent, standard glTF animation clips."""
import json
import math
from pathlib import Path
import struct
import zlib

models = Path(__file__).resolve().parents[1] / 'assets' / 'models'
raw = (models / 'abrams-bake.glb').read_bytes()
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


def smoke_texture():
    # Replace Cycles' procedural smoke opacity with a feathered radial alpha map.
    def chunk(tag, content):
        return struct.pack('>I', len(content)) + tag + content + struct.pack('>I', zlib.crc32(tag+content))

    pixels = bytearray()
    for y in range(64):
        pixels.append(0)
        for x in range(64):
            r = math.hypot(x-31.5, y-31.5)/28
            pixels.extend([255, 255, 255, int(145*max(0, 1-r*r)**2)])
    png = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>2I5B', 64, 64, 8, 6, 0, 0, 0))
           + chunk(b'IDAT', zlib.compress(pixels)) + chunk(b'IEND', b''))
    doc['images'] = [dict(bufferView=append(png), mimeType='image/png')]
    doc['textures'] = [dict(source=0)]
    for mat in doc['materials']:
        if mat['name'].startswith('Smoke'):
            mat['pbrMetallicRoughness']['baseColorTexture'] = dict(index=0)
    for node in doc['nodes']:
        if node['name'].startswith('Bake_Ash'):
            attrs = doc['meshes'][node['mesh']]['primitives'][0]['attributes']
            pos = doc['accessors'][attrs['POSITION']]
            offset = doc['bufferViews'][pos['bufferView']]['byteOffset'] + pos.get('byteOffset', 0)
            uv = []
            for i in range(pos['count']):
                x, _, z = struct.unpack_from('<3f', data, offset+12*i)
                uv.extend([.5+x*.4, .5+z*.4])
            attrs['TEXCOORD_0'] = floats(uv, 2)


smoke_texture()
clips = {name: dict(name=name, samplers=[], channels=[]) for name in ['Left', 'Right', 'Fire', 'Demo']}
doc['animations'] = list(clips.values())
times = {n: floats([i/24 for i in range(n)], 1) for n in (97, 43, 169)}
travel = next(n['extras']['travel'] for n in doc['nodes'] if n['name'] == 'Bake_Abrams')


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
        if key in ('side', 'travel'):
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
            channel('Demo', idx, prop, [interpolate(rows, t) for t in travel])
        elif kind == 'fire':
            channel('Fire', idx, prop, rows)
            # The original gun curve already includes the kick.
            if node['name'] != 'Kick':
                channel('Demo', idx, prop, [rows[0]]*101 + rows + [rows[-1]]*25)
        else:
            channel('Demo', idx, prop, rows)

doc['buffers'][0]['byteLength'] = len(data)
header = json.dumps(doc, separators=(',', ':')).encode()
header += b' ' * (-len(header) % 4)
glb = (struct.pack('<4s4I', b'glTF', 2, 28+len(header)+len(data), len(header), 0x4e4f534a)
       + header + struct.pack('<I4s', len(data), b'BIN\0') + data)
(models / 'abrams-rigged.glb').write_bytes(glb)
print({name: len(clip['channels']) for name,clip in clips.items()})
