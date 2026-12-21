"""Validate the exported glTF clip channels using only Python's standard library."""
import json
import math
from pathlib import Path
import struct

raw = (Path(__file__).resolve().parents[1]/'assets/models/howitzer.glb').read_bytes()
end = 20 + struct.unpack_from('<I', raw, 12)[0]
doc = json.loads(raw[20:end])
clips = {a['name']: a for a in doc['animations']}
assert list(clips) == ['Left','Right','Fire','Demo','Move','Turn','Pivot']
materials = {m['name']: m for m in doc['materials']}
assert {'Olive','Sage','Forest','Team'} <= materials.keys()
assert materials['Smoke • soft ash']['alphaMode'] == 'BLEND'
assert 'bufferView' in doc['images'][0]

# The preview rotates local XY cards to the camera after animation.
for node in doc['nodes']:
    if node['name'].startswith('Ash'):
        attrs = doc['meshes'][node['mesh']]['primitives'][0]['attributes']
        assert 'TEXCOORD_0' in attrs
        positions = doc['accessors'][attrs['POSITION']]
        assert positions['min'][1] == positions['max'][1] == 0
        assert positions['min'][2] < 0 < positions['max'][2]


def channels(name):
    clip = clips[name]
    result = {}
    for channel in clip['channels']:
        target = channel['target']
        node = doc['nodes'][target['node']]['name']
        sampler = clip['samplers'][channel['sampler']]
        acc = doc['accessors'][sampler['output']]
        offset = end+8+doc['bufferViews'][acc['bufferView']]['byteOffset']
        width = 4 if target['path']=='rotation' else 3
        result[node,target['path']] = [struct.unpack_from('<%df'%width,raw,offset+i*width*4)
                                        for i in range(acc['count'])]
    return result

left,right,fire,demo,move,turn,pivot = map(channels,clips)
assert len(left)==len(right)==93 and not left.keys() & right.keys()
assert not fire.keys() & (move.keys() | turn.keys() | pivot.keys())
for clip in (left,right,fire,demo,pivot):
    for key,rows in clip.items():
        if key[1]=="rotation" and sum(a*b for a,b in zip(rows[0],rows[-1]))<0:
            rows = [rows[0],tuple(-x for x in rows[-1])]
        assert math.dist(rows[0],rows[-1]) < .0001, key
assert min(row[0] for row in fire['Recoil','translation']) < -.49
assert all(rows[0]==(0,0,0) for (_,prop),rows in fire.items() if prop=='scale')
assert math.isclose(move['Howitzer','translation'][-1][0],11.94933,abs_tol=.0001)
assert abs(turn['Howitzer','rotation'][-1][1]-math.sqrt(.5)) < .0001
assert turn['Wheel L1','rotation'][1][2] * turn['Wheel R1','rotation'][1][2] < 0
assert max(row[2] for row in pivot['Gun','rotation']) > .5
print('Verified seven clips, track directions, recoil, rest poses and materials.')
