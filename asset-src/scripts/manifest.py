"""Write assets/models/units.ron and buildings.ron from the game models. Fields: asset-src/README.md."""
import json
import re
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / 'assets' / 'models'
BUILDINGS = ['hq', 'barracks', 'factory', 'airfield', 'naval_yard', 'city', 'refinery', 'radar', 'oil_well', 'work_site']
# The Abrams came before the shared kit, so its notes live here instead of in the model. Its texture rows
# run the other way along the track, hence the minus sign.
TANK = dict(id='tank', scale=.155, domain='ground', track_length=round(-11.94933 / 42, 5), clips=[
    dict(name='Fire', loop=False, shot=.0417), dict(name='Idle', loop=True), dict(name='Move', loop=True, distance=2.8451),
    dict(name='Hit', loop=False), dict(name='Destroyed', loop=False)],
    weapons=[dict(clip='Fire', muzzles=['Muzzle'], turrets=['Turret'], guns=['Gun'], elevation=[-3, 27])])


def read(path):
    raw = path.read_bytes()
    size = struct.unpack_from('<I', raw, 12)[0]
    return json.loads(raw[20:20 + size]), raw[28 + size:]


def number(v):
    text = f'{v:.4f}'.rstrip('0')
    return text + '0' if text.endswith('.') else text


def words(values):
    return '[' + ', '.join(f'"{v}"' for v in values) + ']'


def entry(ident):
    path = MODELS / ('abrams-game.glb' if ident == 'tank' else f'{ident}.glb')
    if not path.exists():
        return None
    doc, _ = read(path)
    info = TANK if ident == 'tank' else doc['nodes'][0]['extras']['unit']
    lengths = {a['name']: max(doc['accessors'][s['input']]['max'][0] for s in a['samplers']) for a in doc.get('animations', [])}
    shots = {c['name']: c.get('shots', [c.get('shot', 0)]) for c in info['clips']}
    out = ['    (', f'        id: "{ident}",', f'        file: "models/{path.name}",', f'        scale: {number(info["scale"])},',
           f'        domain: "{info["domain"]}",', '        clips: [']
    for c in info['clips']:
        out.append(f'            (name: "{c["name"]}", seconds: {number(lengths[c["name"]])}, loops: {str(c["loop"]).lower()}, '
                   f'distance: {number(c.get("distance", 0))}, then: "{c.get("then", "")}"),')
    out += ['        ],', '        weapons: [']
    for w in info.get('weapons', []):
        low, high = w.get('elevation', [0, 0])
        out.append(f'            (clip: "{w["clip"]}", shots: [{", ".join(number(s) for s in shots[w["clip"]])}], muzzles: {words(w["muzzles"])}, '
                   f'turrets: {words(w.get("turrets", []))}, guns: {words(w.get("guns", []))}, elevation: ({number(low)}, {number(high)})),')
    out += ['        ],', f'        track_length: {number(info.get("track_length", 0))},',
            f'        exhausts: {words(sorted(n["name"] for n in doc["nodes"] if n["name"].startswith("Exhaust")))},']
    if info['domain'] == 'building':
        at = next((n['translation'] for n in doc['nodes'] if n['name'] == 'Stand'), (0, 0, 0))
        out += [f'        stand: ({", ".join(number(v) for v in at)}),', f'        stand_scale: {number(info.get("stand_scale", 0))},', f'        tiers: {str(bool(info.get("tiers"))).lower()},']
    return '\n'.join(out + ['    ),'])


def write(name, ids, title):
    entries = [e for e in map(entry, ids) if e]
    (MODELS / name).write_text(f'// {title} Written by asset-src/scripts/manifest.py. Fields: asset-src/README.md.\n[\n' + '\n'.join(entries) + '\n]\n')
    print(name, len(entries), 'of', len(ids))


if __name__ == '__main__':
    roster = re.findall(r'^\s+id: "(\w+)"', (ROOT / 'crates/rules/data/units.ron').read_text(), re.M)
    write('units.ron', roster, 'Models of all units in roster order.')
    write('buildings.ron', BUILDINGS, 'Models of all buildings and of the construction site.')
