"""Run on the Blue layer of art/howitzer.blend, then run pack_howitzer.py."""
import bpy
from math import pi
from mathutils import Matrix

s = bpy.context.scene
D = bpy.data
out = bpy.path.abspath("//../assets/models/howitzer-bake.glb")
bpy.context.window.view_layer = s.view_layers['Blue']
s.frame_set(1)
dg = bpy.context.evaluated_depsgraph_get()
root = D.objects['Howitzer']
gun = D.objects['Gun']
tip = D.objects['Muzzle']
pieces = [o for o in D.collections['Howitzer'].all_objects
          if o.name in bpy.context.view_layer.objects and o.type == 'MESH']
effects = [o for o in D.collections['Muzzle FX'].objects if o.type == 'MESH']
created = []


def add(name, parent, data=None):
    ob = D.objects.new('Bake_' + name, data)
    s.collection.objects.link(ob)
    ob.parent = parent
    created.append(ob)
    return ob


def combine(name, parent, sources, origin):
    # Apply bevels before joining the rigid parts under each pivot.
    bpy.ops.object.select_all(action='DESELECT')
    group = []
    for src in sources:
        mesh = D.meshes.new_from_object(src.evaluated_get(dg))
        mesh.materials[0] = src.active_material
        mesh.transform(origin.inverted() @ src.matrix_world)
        ob = D.objects.new('Part', mesh)
        s.collection.objects.link(ob)
        ob.select_set(True)
        group.append(ob)
    bpy.context.view_layer.objects.active = group[0]
    if len(group) > 1:
        bpy.ops.object.join()
    ob = group[0]
    ob.name = 'Bake_' + name
    ob.parent = parent
    created.append(ob)
    return ob


def sample(ob, channel, values):
    # Store the raw bake as extras for conversion to glTF animation samplers.
    ob[channel] = [v for row in values for v in row]


def xyz(v):
    return (v.x, v.z, -v.y)


def quat(q):
    return (q.x, q.z, -q.y, q.w)


def build():
    hull = add('Howitzer', None)
    turret = add('Turret', hull)
    turret.location = D.objects['Turret'].location
    aim = add('Gun', turret)
    aim.location = gun.location
    aim.rotation_euler = gun.rotation_euler
    kick = add('Kick', aim)
    slide = add('Recoil', kick)
    muzzle = add('Muzzle', slide)
    muzzle.location = tip.location
    for name, pivot, label in [('Howitzer', hull, 'Chassis'), ('Turret', turret, 'Turret armor'),
                               ('Gun', kick, 'Mantlet armor'), ('Recoil', slide, 'Barrel')]:
        src = D.objects[name]
        combine(label, pivot, [o for o in pieces if o.parent == src], src.matrix_world)
    wheels = [o for o in root.children if o.name.startswith('Wheel ')]
    for wheel in wheels:
        ob = combine(wheel.name, hull, list(wheel.children), wheel.matrix_world)
        ob.location = wheel.location
        ob['side'] = wheel.name[6]
        sample(ob, 'drive_rotation', [quat(Matrix.Rotation(12*pi*i/96, 3, 'Y').to_quaternion())
                                     for i in range(97)])

    shoes = [o for o in pieces if o.name.startswith('Track shoe')]
    rails = [D.objects['Track '+side].data for side in 'RL']
    tracks = []
    for i, shoe in enumerate(shoes):
        ob = add('Link %02d' % i, hull, D.meshes.new_from_object(shoe.evaluated_get(dg)))
        ob.location, ob.rotation_quaternion, ob.scale = shoe.matrix_world.decompose()
        ob.rotation_mode = 'QUATERNION'
        ob['side'] = shoe.constraints[0].target.name[-1]
        tracks.append((ob, shoe, [], []))
    # Resample the two cyclic paths at uniform travel intervals, independent of easing.
    for i in range(97):
        for rail in rails:
            rail.eval_time = -420*i/96
        bpy.context.view_layer.update()
        for ob, shoe, positions, rotations in tracks:
            positions.append(xyz(shoe.matrix_world.translation))
            rotations.append(quat(shoe.matrix_world.to_quaternion()))
    for ob, shoe, positions, rotations in tracks:
        sample(ob, 'drive_translation', positions)
        sample(ob, 'drive_rotation', rotations)
    s.frame_set(1)
    particles = []
    for src in effects:
        ob = add(src.name, muzzle, src.data)
        ob.scale = (0, 0, 0)
        particles.append((ob, src, [], [], []))
    recoil, pitch, yaw, elevation, travel = [], [], [], [], []
    positions, headings, right = [], [], []
    for frame in range(1, 170):
        s.frame_set(frame)
        yaw.append(quat(D.objects['Turret'].rotation_euler.to_quaternion()))
        elevation.append(quat(gun.rotation_euler.to_quaternion()))
        positions.append(xyz(root.location))
        headings.append(quat(root.rotation_euler.to_quaternion()))
        right.append(-rails[0].eval_time / 420)
        travel.append(-rails[1].eval_time / 420)
        if 102 <= frame <= 144:
            recoil.append(xyz(D.objects['Recoil'].location))
            pitch.append(quat(Matrix.Rotation(gun.rotation_euler.y + 43*pi/180, 3, 'Y').to_quaternion()))
            for ob, src, pos, rot, scale in particles:
                pos.append(xyz(src.location))
                rot.append(quat(src.rotation_euler.to_quaternion()))
                scale.append((src.scale.x, src.scale.z, src.scale.y))
    sample(turret, 'demo_rotation', yaw)
    sample(aim, 'demo_rotation', elevation)
    hull['left'] = travel
    hull['right'] = right
    sample(hull, 'demo_translation', positions)
    sample(hull, 'demo_rotation', headings)
    sample(slide, 'fire_translation', recoil)
    sample(kick, 'fire_rotation', pitch)
    for ob, src, pos, rot, scale in particles:
        sample(ob, 'fire_translation', pos)
        sample(ob, 'fire_rotation', rot)
        sample(ob, 'fire_scale', scale)
    s.frame_set(1)
    bpy.ops.object.select_all(action='DESELECT')
    for ob in created:
        ob.select_set(True)
    print(bpy.ops.export_scene.gltf(filepath=out, use_selection=True, use_active_scene=True,
          export_extras=True, export_animations=False, export_format='GLB'))


try:
    build()
finally:
    for obj in reversed(created):
        D.objects.remove(obj, do_unlink=True)
    s.frame_set(1)
    bpy.context.view_layer.objects.active = root
