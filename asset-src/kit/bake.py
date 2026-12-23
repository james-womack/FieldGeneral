"""Bake the open blend into its game version. Run through asset-src/scripts/rebuild.sh.

blender -b asset-src/<id>/art/<id>.blend -P asset-src/kit/bake.py
"""
import json
import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import glb  # noqa: E402

FPS = 24


def base(material):
    node = next(n for n in material.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    return tuple(node.inputs['Base Color'].default_value)


def triangles(ob, dg, into):
    """Yield (material, corners) for the evaluated object, moved by the matrix `into`."""
    got = ob.evaluated_get(dg)
    mesh = got.to_mesh()
    mesh.calc_loop_triangles()
    normals = into.to_3x3().inverted().transposed()
    uv = mesh.uv_layers.active
    points = [into @ v.co for v in mesh.vertices]
    for t in mesh.loop_triangles:
        material = ob.material_slots[t.material_index].material
        # Vertex colors multiply the paint, so team parts stay white.
        color = (1, 1, 1, 1) if material.name == 'Team' or uv else base(material)
        yield material.name, [(tuple(points[v]), tuple((normals @ mesh.corner_normals[l].vector).normalized()), color,
                               tuple(uv.data[l].uv) if uv else None) for v, l in zip(t.vertices, t.loops)]
    got.to_mesh_clear()


def image_bytes(material):
    node = next(n for n in material.node_tree.nodes if n.type == 'TEX_IMAGE')
    return bytes(node.image.packed_file.data)


def rest(ob):
    loc, rot, scale = ob.matrix_basis.decompose()
    return tuple(loc), tuple(rot), tuple(scale)


def sample_clips(model, scene, pivots, clips):
    for clip in clips:
        frames = range(clip['start'], clip['end'] + 1)
        channels = {(n, p): ([], []) for n in clip['owns'] for p in ('translation', 'rotation', 'scale')}
        last = {}
        for frame in frames:
            scene.frame_set(frame)
            for name in clip['owns']:
                loc, rot, scale = pivots[name].matrix_basis.decompose()
                q = glb.quat(rot)
                if name in last and sum(a * b for a, b in zip(q, last[name])) < 0:
                    q = tuple(-v for v in q)
                last[name] = q
                for path, value in (('translation', glb.yup(loc)), ('rotation', q), ('scale', (scale[0], scale[2], scale[1]))):
                    times, values = channels[name, path]
                    times.append((frame - clip['start']) / FPS)
                    values.append(tuple(value))
        # Nodes that never change size need no scale channel.
        model.clips.append(dict(name=clip['name'], loop=clip['loop'], seconds=(clip['end'] - clip['start']) / FPS, channels=channels))
    for path in ('translation', 'rotation', 'scale'):
        for name in {n for c in clips for n in c['owns']}:
            still = glb.yup(pivots_rest[name][0]) if path == 'translation' else glb.quat(pivots_rest[name][1]) if path == 'rotation' else (
                pivots_rest[name][2][0], pivots_rest[name][2][2], pivots_rest[name][2][1])
            if all(max(abs(a - b) for a, b in zip(v, still)) < 1e-4 for c in model.clips if (name, path) in c['channels'] for v in c['channels'][name, path][1]):
                for c in model.clips:
                    if len(c['channels']) > 1:
                        c['channels'].pop((name, path), None)


pivots_rest = {}


def main():
    scene = bpy.context.scene
    scene.frame_set(0)
    root = next(o for o in bpy.data.objects if 'unit' in o)
    info = json.loads(root['unit'])
    pivots = {o.name: o for o in [root, *root.children_recursive] if o.type == 'EMPTY'}
    pieces = [o for o in root.children_recursive if o.type == 'MESH' and o['game'] > 0]
    for ob in pieces:
        for m in ob.modifiers:
            m.segments = 1
            m.show_viewport = ob['game'] == 2
        if ob['game'] == 1 and ob.modifiers:
            ob.data.set_sharp_from_angle(angle=.6)
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    clips = info.pop('clips')
    info['clips'] = [{k: v for k, v in c.items() if k not in ('start', 'end', 'owns')} for c in clips]
    model = glb.Model(root.name, info)
    model.team = base(bpy.data.materials['Team'])
    for name, ob in pivots.items():
        pivots_rest[name] = rest(ob)
        if ob is not root:
            model.pivot(name, ob.parent.name, rest(ob))
    for ob in pieces:
        for material, corners in triangles(ob, dg, ob.matrix_basis):
            track = material.startswith('Track')
            if track and material not in model.images:
                model.images[material] = image_bytes(bpy.data.materials[material])
            model.triangle(ob.parent.name, material if track or material == 'Team' else 'Paint', corners)
    sample_clips(model, scene, pivots, clips)
    info['states'] = {c['name']: [n for n in c['owns'] if pivots[n]['role'] == 'state'] for c in clips if any(pivots[n]['role'] == 'state' for n in c['owns'])}
    info['roles'] = {n: pivots[n]['role'] for n in pivots if pivots[n] is not root}
    folder = Path(bpy.data.filepath).resolve().parents[1]
    out = folder / 'assets' / 'models' / Path(bpy.data.filepath).with_suffix('.glb').name
    out.parent.mkdir(parents=True, exist_ok=True)
    glb.write(model, str(out), rigid=info.pop('rigid', None))


main()
