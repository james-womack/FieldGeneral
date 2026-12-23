"""Check a game model against the limits in docs/architecture/client.md (13.46), using only Python."""
import json
import struct
import sys
from pathlib import Path

LIMITS = dict(triangles=6000, parts=8, moving=12, bytes=1_000_000)
models = Path(__file__).resolve().parents[1] / 'assets' / 'models'
path = Path(sys.argv[1]) if len(sys.argv) > 1 else models / 'abrams-game.glb'
raw = path.read_bytes()
doc = json.loads(raw[20:20 + struct.unpack_from('<I', raw, 12)[0]])
parts = [p for n in doc['nodes'] if 'mesh' in n for p in doc['meshes'][n['mesh']]['primitives']]
names = [n['name'] for n in doc['nodes']]
moving = {c['target']['node'] for a in doc['animations'] for c in a['channels']}
moving |= {names.index(n) for n in ('Abrams', 'Turret', 'Gun')}
found = dict(triangles=sum(doc['accessors'][p['indices']]['count'] // 3 for p in parts),
             parts=len(parts), moving=len(moving), bytes=len(raw))
print(found)
problems = [f'{k} {found[k]} is over {LIMITS[k]}' for k in LIMITS if found[k] > LIMITS[k]]
for name in ('Abrams', 'Turret', 'Gun', 'Kick', 'Recoil', 'Muzzle', 'Track L', 'Track R'):
    if names.count(name) != 1:
        problems.append(f'node {name} appears {names.count(name)} times')
if [a['name'] for a in doc['animations']] != ['Fire', 'Idle', 'Move', 'Hit', 'Destroyed']:
    problems.append(f"clips are {[a['name'] for a in doc['animations']]}")
materials = [m['name'] for m in doc['materials']]
if sorted(materials) != ['Paint', 'Team', 'Track L', 'Track R']:
    problems.append(f'materials are {materials}')
for n in doc['nodes']:
    if 'mesh' in n and any('COLOR_0' not in p['attributes'] for p in doc['meshes'][n['mesh']]['primitives']):
        problems.append(f"{n['name']} lost its colors")
if problems:
    sys.exit('\n'.join(problems))
print('ok')
