"""Take parts from another blend, for the game versions of the detailed reference models."""
from kit import *


def borrow(path, place, tilted=()):
    """Copy meshes into the current model. `place` lists (words, pivot, color, bevel): the first row whose
    words start the name of an object decides. A pivot of None leaves the object out, a color of None keeps
    its own material, and bevel says what the game version keeps (see `mesh`). `tilted` lists (pivot,
    center, degrees) of parts that were modeled raised: they are laid level first."""
    stores = (bpy.data.meshes, bpy.data.materials, bpy.data.actions, bpy.data.images, bpy.data.cameras, bpy.data.lights)
    before = [set(store) for store in stores]
    with bpy.data.libraries.load(path) as (there, here):
        here.objects = list(there.objects)
    shed = bpy.data.collections.new('Borrowed')
    bpy.context.scene.collection.children.link(shed)
    loaded = [o for o in here.objects if o]
    for ob in loaded:
        if ob.name not in shed.objects:
            shed.objects.link(ob)
    bpy.context.view_layer.update()
    names = {}
    for ob in loaded:
        if ob.type != 'MESH':
            continue
        row = next((r for r in place if any(ob.name.startswith(w) for w in r[0])), None)
        if not row or not row[1]:
            continue
        data = ob.data
        points = [ob.matrix_world @ v.co for v in data.vertices]
        for name, at, degrees in tilted:
            if row[1] == name:
                turn = Matrix.Rotation(math.radians(degrees), 3, 'Y')
                points = [turn @ (p - Vector(at)) + Vector(at) for p in points]
        faces = [tuple(p.vertices) for p in data.polygons]
        look = ob.material_slots[0].material.name.split('.')[0]
        look = row[2] or SAME.get(look, look)
        if look not in SWATCH:
            continue
        bevel = max([m.width for m in ob.modifiers if m.type == 'BEVEL'] or [0])
        middle = sum((p.y for p in points)) / len(points)
        host = row[1]
        if host.endswith(' L') and middle < 0:
            host = host[:-1] + 'R'
        names.setdefault(host, []).append((ob.name.split('.')[0], points, faces, look, bevel, row[3]))
    for ob in loaded:
        bpy.data.objects.remove(ob)
    bpy.data.collections.remove(shed)
    # Otherwise our own paint would get a number behind its name.
    for store, old in zip(stores, before):
        for thing in set(store) - old:
            store.remove(thing)
    for host in names:
        for name, points, faces, look, bevel, keep in names[host]:
            mesh(name, host, points, faces, look, bevel if keep == 2 or keep == 1 else 0, g=keep)


SAME = {'Steel': 'Blue steel', 'Glass': 'Canopy', 'Sky': 'Cyan', 'Snow': 'White', 'Signal': 'Orange', 'Hot': 'Signal'}
