"""Bake every tile of the open terrain blend into one GLB per terrain, and write terrain.ron.

blender -b asset-src/terrain/art/terrain.blend -P asset-src/kit/bake_land.py
"""
import json
import struct
from math import sqrt
from pathlib import Path

import bpy

FOLDER = Path(bpy.data.filepath).resolve().parents[1]
MODELS = FOLDER.parents[1] / 'assets' / 'models' / 'terrain'


def base(material):
    node = next(n for n in material.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    return tuple(node.inputs['Base Color'].default_value)


def corners(ob, dg):
    got = ob.evaluated_get(dg)
    data = got.to_mesh()
    data.calc_loop_triangles()
    into, turn = ob.matrix_basis, ob.matrix_basis.to_3x3()
    layer = data.color_attributes.get('Color')
    for t in data.loop_triangles:
        paint = None if layer else base(ob.material_slots[t.material_index].material)
        for v, l in zip(t.vertices, t.loops):
            p, n = into @ data.vertices[v].co, (turn @ data.corner_normals[l].vector).normalized()
            c = tuple(layer.data[v].color) if layer else paint
            yield (round(p.x, 5), round(p.z, 5), round(-p.y, 5)), (round(n.x, 3), round(n.z, 3), round(-n.y, 3)), tuple(round(min(1, k) * 65535) for k in c)
    got.to_mesh_clear()


def write(path, tiles):
    data = bytearray()
    doc = dict(asset=dict(version='2.0', generator='Field General asset-src/kit/bake_land.py'), scene=0, scenes=[dict(nodes=[])],
               nodes=[], meshes=[], accessors=[], bufferViews=[],
               materials=[dict(name='Ground', pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=.95))])

    def accessor(rows, code, kind, component, target, **more):
        while len(data) % 4:
            data.append(0)
        raw = b''.join(struct.pack(f'<{len(r)}{code}', *r) for r in rows)
        doc['bufferViews'].append(dict(buffer=0, byteOffset=len(data), byteLength=len(raw), target=target))
        data.extend(raw)
        doc['accessors'].append(dict(more, bufferView=len(doc['bufferViews']) - 1, componentType=component, count=len(rows), type=kind))
        return len(doc['accessors']) - 1
    for name, rows in tiles:
        seen, order = {}, []
        for row in rows:
            order.append(seen.setdefault(row, len(seen)))
        places = [struct.unpack('<3f', struct.pack('<3f', *r[0])) for r in seen]
        normals = [tuple(v / (sqrt(sum(k * k for k in r[1])) or 1) for v in r[1]) for r in seen]
        doc['nodes'].append(dict(name=name, mesh=len(doc['meshes'])))
        doc['scenes'][0]['nodes'].append(len(doc['nodes']) - 1)
        doc['meshes'].append(dict(name=name, primitives=[dict(material=0, attributes=dict(
            POSITION=accessor(places, 'f', 'VEC3', 5126, 34962, min=[min(c) for c in zip(*places)], max=[max(c) for c in zip(*places)]),
            NORMAL=accessor(normals, 'f', 'VEC3', 5126, 34962),
            COLOR_0=accessor([r[2] for r in seen], 'H', 'VEC4', 5123, 34962, normalized=True)),
            indices=accessor([(i,) for i in order], 'H', 'SCALAR', 5123, 34963))]))
    while len(data) % 4:
        data.append(0)
    doc['buffers'] = [dict(byteLength=len(data))]
    text = json.dumps(doc, separators=(',', ':')).encode()
    text += b' ' * (-len(text) % 4)
    path.write_bytes(struct.pack('<4sII', b'glTF', 2, 28 + len(text) + len(data)) + struct.pack('<I4s', len(text), b'JSON') + text + struct.pack('<I4s', len(data), b'BIN\0') + data)
    print(f"{path.name}: {len(tiles)} pieces, at most {max(len(r) // 3 for _, r in tiles)} triangles, {28 + len(text) + len(data)} bytes")


def names(values):
    return '[' + ', '.join(f'"{v}"' for v in values) + ']'


def manifest(info, pieces):
    """assets/models/terrain.ron. The fields are explained in asset-src/README.md."""
    out = ['// Tiles, edges and props. Written by asset-src/kit/bake_land.py. Fields: asset-src/README.md.', '(',
           f"    level: {info['level']},", f"    water: {info['water']},", f"    spread: {names(info['spread'])},", '    pieces: [']
    for p in pieces:
        if p['kind'] != 'prop':
            sides = ', '.join('true' if v else 'false' for v in p.get('sides', (0, 0, 0, 0)))
            out.append(f'        (mesh: "{p["mesh"]}", file: "models/terrain/{p["file"]}.glb", terrain: "{p["terrain"]}", kind: "{p["kind"]}", '
                       f'sides: ({sides}), weight: {float(p["weight"])}, turns: {p["turns"]}'
                       + (f', stand: {float(p.get("stand", 0))}' if p['kind'] == 'ground' else '') + '),')
    out += ['    ],', '    props: [']
    for p in pieces:
        if p['kind'] == 'prop':
            out.append(f'        (mesh: "{p["mesh"]}", file: "models/terrain/{p["file"]}.glb", scale: ({float(p["scale"][0])}, {float(p["scale"][1])})),')
    out += ['    ],', '    scatter: [']
    for terrain, count, props in info['scatter']:
        rows = ', '.join(f'("{name}", {float(weight)})' for name, weight in props.items())
        out.append(f'        (terrain: "{terrain}", count: ({count[0]}, {count[1]}), props: [{rows}]),')
    (MODELS.parent / 'terrain.ron').write_text('\n'.join(out + ['    ],', ')', '']))


def main():
    dg = bpy.context.evaluated_depsgraph_get()
    root = next(o for o in bpy.data.objects if 'unit' in o)
    files, pieces = {}, []
    # Custom order: the shelf runs from left to right and from back to front.
    for tile in sorted((o for o in root.children if 'tile' in o), key=lambda o: (round(-o.location.y, 2), o.location.x)):
        info = json.loads(tile['tile'])
        rows = [c for ob in tile.children if ob.type == 'MESH' for c in corners(ob, dg)]
        files.setdefault(info['file'], []).append((tile.name, rows))
        pieces.append(dict(info, mesh=tile.name))
    MODELS.mkdir(parents=True, exist_ok=True)
    for file, tiles in files.items():
        write(MODELS / f'{file}.glb', tiles)
    manifest(json.loads(root['unit']), pieces)


main()
