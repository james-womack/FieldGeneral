"""Build the light game version of the Abrams from the Blue layer of art/abrams-teams.blend.

Keeps the shapes that read at gameplay zoom, the pivots, the `Team` material and the `Fire` clip.
All other paint becomes vertex colors on one material. Each track is one belt whose texture moves.
Run through scripts/rebuild_game.sh, then check with scripts/check_game.py.
"""
import bmesh
import bpy
from math import cos, pi, sin
from mathutils import Matrix, Vector

s = bpy.context.scene
D = bpy.data
out = bpy.path.abspath("//../assets/models/abrams-game.glb")
bpy.context.window.view_layer = s.view_layers['Blue']
s.frame_set(1)

# Too small to see from the match camera.
DROPPED = ('Fastener', 'Hub stud', 'Track shoe', 'Handle', 'Hinge', 'Periscope', 'Tip', 'Bezel.001',
           'Bezel.003', 'Lamp.001', 'Lamp.003', 'Cannon.010', 'Seal', 'Strap', 'Lens', 'Radio')
# Large bodies keep a one-step bevel, since it catches the light. The rest become plain.
BEVELED = ('Hull', 'Wedge', 'Fender', 'Skirt', 'Light guard', 'Mantlet', 'Bustle', 'Stowage', 'Sight',
           'Driver', 'Lid', 'Team panel')

pieces = [o for o in D.collections['M1 Abrams'].all_objects
          if o.name in bpy.context.view_layer.objects and o.type == 'MESH'
          and not o.name.startswith(DROPPED)
          and not (o.parent and o.parent.name.startswith('Wheel'))]
for o in pieces:
    for m in o.modifiers:
        if m.type == 'BEVEL':
            m.segments = 1
            m.show_viewport = o.name.startswith(BEVELED)
bpy.context.view_layer.update()
dg = bpy.context.evaluated_depsgraph_get()


def base_color(material):
    node = next(n for n in material.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    return tuple(node.inputs['Base Color'].default_value)


COLOR = {m.name: base_color(m) for m in D.materials if m.use_nodes and any(
    n.type == 'BSDF_PRINCIPLED' for n in m.node_tree.nodes)}


def material(name, color):
    m = D.materials.new('Game ' + name)
    m.use_nodes = True
    node = m.node_tree.nodes['Principled BSDF']
    node.inputs['Base Color'].default_value = color
    node.inputs['Roughness'].default_value = 0.54
    m.use_backface_culling = True
    return m


paint = material('Paint', (1, 1, 1, 1))
team = material('Team', COLOR['Team'])


class Part:
    """One drawn mesh, collected in the space of its pivot."""

    def __init__(self, origin):
        self.bm = bmesh.new()
        self.color = self.bm.loops.layers.float_color.new('Color')
        self.into = origin.inverted()

    def add(self, points, faces, color, smooth=False):
        verts = [self.bm.verts.new(self.into @ Vector(p)) for p in points]
        for face in faces:
            f = self.bm.faces.new([verts[i] for i in face])
            f.smooth = smooth
            for loop in f.loops:
                loop[self.color] = color

    def add_object(self, ob):
        got = ob.evaluated_get(dg)
        mesh = got.to_mesh()
        points = [ob.matrix_world @ v.co for v in mesh.vertices]
        flip = ob.matrix_world.determinant() < 0
        faces = [tuple(reversed(p.vertices)) if flip else tuple(p.vertices) for p in mesh.polygons]
        name = ob.material_slots[0].material.name
        # Vertex colors multiply the paint, so team parts stay white.
        self.add(points, faces, (1, 1, 1, 1) if name == 'Team' else COLOR[name])
        got.to_mesh_clear()

    def finish(self, name, parent, mat):
        mesh = D.meshes.new(name)
        self.bm.to_mesh(mesh)
        self.bm.free()
        mesh.color_attributes.active_color_index = 0
        mesh.color_attributes.render_color_index = 0  # The one the exporter reads.
        mesh.materials.append(mat)
        return node(name, parent, mesh)


created = []


def node(name, parent, data=None):
    ob = D.objects.new('Game_' + name, data)
    s.collection.objects.link(ob)
    ob.parent = parent
    created.append(ob)
    return ob


def wheel(part, x, side, z, radius):
    """A tire and a lighter disc, open at the back, where the hull hides them."""
    n = 12
    for r, near, far, color in [(radius, 0.99, 1.55, 'Treads'), (radius * .78, 1.5, 1.6, 'Ochre'),
                                (radius * .36, 1.58, 1.66, 'Sunlit trim')]:
        ring = [(x + r*cos(2*pi*i/n), z + r*sin(2*pi*i/n)) for i in range(n)]
        points = [(a, side*y, b) for y in (near, far) for a, b in ring]
        faces = [(i, (i+1) % n, n+(i+1) % n, n+i) for i in range(n)] + [tuple(range(n, 2*n))]
        if side > 0:
            faces = [tuple(reversed(f)) for f in faces]
        part.add(points, faces, COLOR[color])


def belt(name, parent, side):
    """The path of the detailed track links as one closed strip, with one texture row per link."""
    shoes = [o for o in D.objects if o.name.startswith('Track shoe')
             and o.constraints and o.constraints[0].target.name[-1] == side]
    spots = [o.matrix_world.translation.copy() for o in shoes]
    middle = sum(spots, Vector()) / len(spots)
    # Links follow the path in order, but start anywhere.
    order = [spots.pop(0)]
    while spots:
        order.append(spots.pop(min(range(len(spots)), key=lambda i: (spots[i]-order[-1]).length)))
    width = max(o.dimensions.y for o in shoes)
    outer = max(o.dimensions.z for o in shoes) / 2
    inner = .13  # Reaches the wheels, so no ground shows between them.
    print(name, 'links are', [round(v, 2) for v in shoes[0].dimensions])
    y0, y1 = middle.y - width/2, middle.y + width/2
    part = Part(Matrix())
    bm = part.bm
    uv_layer = bm.loops.layers.uv.new('UVMap')
    n = len(order)
    rows = []
    for i, p in enumerate(order):
        along = (order[(i+1) % n] - order[i-1]).normalized()
        outward = Vector((along.z, 0, -along.x))
        if outward.dot(p - middle) < 0:
            outward.negate()
        rows.append([bm.verts.new((q.x, y, q.z)) for q, y in [
            (p - outward*inner, y0), (p + outward*outer, y0),
            (p + outward*outer, y1), (p - outward*inner, y1)]])
    white = (1, 1, 1, 1)
    for i in range(n):
        a, b = rows[i], rows[(i+1) % n]
        for j, (u0, u1) in enumerate([(0, .1), (.1, .9), (.9, 1)]):
            f = bm.faces.new((a[j], a[j+1], b[j+1], b[j]))
            for loop, uv in zip(f.loops, [(u0, i), (u1, i), (u1, i+1), (u0, i+1)]):
                loop[uv_layer].uv = uv
                loop[part.color] = white
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return part.finish(name, parent, material(name, white)), n


def track_image():
    size = 32
    image = D.images.new('Track links', size, size)
    steel, rubber, gap = COLOR['Steel'], COLOR['Treads'], COLOR['Graphite']
    to_srgb = lambda c: 12.92*c if c <= .0031308 else 1.055*c**(1/2.4) - .055
    pixels = []
    for y in range(size):
        for x in range(size):
            c = gap if y < 6 else steel if 12 <= y < 26 and 5 <= x < 27 else rubber
            pixels += [to_srgb(v) for v in c[:3]] + [1]
    image.pixels = pixels
    image.pack()
    return image


def build():
    world = {n: D.objects[n].matrix_world.copy() for n in ('Turret', 'Gun', 'Recoil', 'Muzzle')}
    hull = node('Abrams', None)
    turret = node('Turret', hull)
    turret.location = D.objects['Turret'].location
    aim = node('Gun', turret)
    aim.location = D.objects['Gun'].location
    aim.rotation_euler = D.objects['Gun'].rotation_euler
    kick = node('Kick', aim)
    slide = node('Recoil', kick)
    slide.location = D.objects['Recoil'].location
    muzzle = node('Muzzle', slide)
    muzzle.location = D.objects['Muzzle'].location

    # The mantlet recoils with the barrel, which saves a drawn part.
    for name, pivot, origin, sources in [('Chassis', hull, Matrix(), ('Abrams',)),
                                         ('Turret armor', turret, world['Turret'], ('Turret',)),
                                         ('Barrel', slide, world['Recoil'], ('Gun', 'Recoil'))]:
        plain, marked = Part(origin), Part(origin)
        for ob in pieces:
            if ob.parent and ob.parent.name in sources:
                is_team = ob.material_slots[0].material.name == 'Team'
                (marked if is_team else plain).add_object(ob)
        if name == 'Chassis':
            for w in [o for o in D.objects if o.name.startswith('Wheel ') and o.type == 'EMPTY']:
                at = w.matrix_world.translation
                end = w.name[-1] in '19'
                wheel(plain, at.x, 1 if at.y > 0 else -1, at.z, .325 if end else .305)
        plain.finish(name, pivot, paint)
        marked.finish(name + ' team', pivot, team)

    image = track_image()
    for side, name in [('L', 'Track L'), ('R', 'Track R')]:
        ob, links = belt(name, hull, side)
        m = ob.data.materials[0]
        tex = m.node_tree.nodes.new('ShaderNodeTexImage')
        tex.image = image
        m.node_tree.links.new(tex.outputs[0], m.node_tree.nodes['Principled BSDF'].inputs['Base Color'])
        print(name, links, 'links')

    # The same recoil and pitch as the detailed Fire clip, frames 102 to 144.
    for ob in (slide, kick):
        ob.rotation_mode = 'QUATERNION'
        ob.animation_data_create()
        ob.animation_data.action = D.actions.new('Fire ' + ob.name)
    for key, frame in enumerate(range(102, 145)):
        s.frame_set(frame)
        slide.location = D.objects['Recoil'].location
        pitch = D.objects['Gun'].rotation_euler.y + 8*pi/180
        kick.rotation_quaternion = Matrix.Rotation(pitch, 3, 'Y').to_quaternion()
        slide.keyframe_insert('location', frame=key)
        kick.keyframe_insert('rotation_quaternion', frame=key)
    for ob in (slide, kick):
        action = ob.animation_data.action
        slot = ob.animation_data.action_slot
        ob.animation_data.action = None
        track = ob.animation_data.nla_tracks.new()
        track.name = 'Fire'
        strip = track.strips.new('Fire', 0, action)
        strip.action_slot = slot
    s.frame_set(1)
    slide.location = D.objects['Recoil'].location
    kick.rotation_quaternion = (1, 0, 0, 0)

    bpy.ops.object.select_all(action='DESELECT')
    for ob in created:
        ob.select_set(True)
    # Free the names of the detailed parts, since the game looks for the same ones.
    for things, prefix in [(D.objects, 'Game_'), (D.materials, 'Game ')]:
        ours = [t for t in things if t.name.startswith(prefix)]
        for thing in things:
            if thing not in ours:
                thing.name = 'Detailed ' + thing.name
        for thing in ours:
            thing.name = thing.name.removeprefix(prefix)
    bpy.ops.export_scene.gltf(
        filepath=out, use_selection=True, use_active_scene=True, export_format='GLB',
        export_animation_mode='NLA_TRACKS', export_vertex_color='ACTIVE',
        export_all_vertex_colors=False, export_extras=False)


build()
