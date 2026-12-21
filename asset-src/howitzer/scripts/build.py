"""Run in Blender on the Abrams source. Writes a separate howitzer.blend."""
import bpy
import math
from mathutils import Vector
from pathlib import Path

D = bpy.data
s = bpy.context.scene
s.frame_set(1)
s.render.fps = 24
bpy.context.preferences.filepaths.save_version = 0
out = Path(__file__).resolve().parents[1]/'art/howitzer.blend'
bpy.ops.wm.save_as_mainfile(filepath=str(out))
root, turret, gun, recoil, tip = [D.objects[n] for n in ('Abrams','Turret','Gun','Recoil','Muzzle')]
root.name = 'Howitzer'
unit = D.collections['M1 Abrams']
unit.name = 'Howitzer'
for obj in list(D.objects):
    if obj.type == 'MESH' and obj.parent in (turret, gun, recoil):
        D.objects.remove(obj, do_unlink=True)

def paint(old, name, rgb):
    m = D.materials[old]
    m.name = name
    color = [((c/255+.055)/1.055)**2.4 for c in bytes.fromhex(rgb)] + [1]
    m.diffuse_color = color
    m.node_tree.nodes.get('Principled BSDF').inputs['Base Color'].default_value = color
    return name

olive = paint('Honey sand','Olive','829454')
sage = paint('Sunlit trim','Sage','B5BF76')
forest = paint('Ochre','Forest','465F3D')
ink,steel = 'Graphite','Steel'

def part(name, vertices, faces, pos, mat, parent, bevel, rot=(0,0,0)):
    mesh = D.meshes.new(name)
    mesh.from_pydata(vertices, [], faces)
    mesh.update()
    for team in (s.view_layers.keys() if mat == 'Team' else [None]):
        col = D.collections['Paint • '+team] if team else unit
        ob = D.objects.new(name,mesh)
        col.objects.link(ob)
        ob.parent = parent
        ob.location,ob.rotation_euler = pos,rot
        if not mesh.materials:
            mesh.materials.append(D.materials[mat])
        ob.material_slots[0].link = 'OBJECT'
        ob.material_slots[0].material = D.materials[mat+' • '+team if team and team!='Blue' else mat]
        if bevel:
            mod = ob.modifiers.new('Edge','BEVEL')
            mod.width,mod.segments = bevel,2
            ob.modifiers.new('Normals','WEIGHTED_NORMAL')

def prism(name, points, height, pos, mat, parent=turret, bevel=.035, rot=(0,0,0)):
    n = len(points)
    vertices = [(x,y,z) for z in (-height/2,height/2) for x,y in points]
    faces = [list(reversed(range(n))),list(range(n,n*2))]
    faces.extend((i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n))
    part(name,vertices,faces,pos,mat,parent,bevel,rot)

def box(name,pos,size,mat,parent=turret,b=.035,rot=(0,0,0)):
    x,y,h=size
    prism(name,[(i*x/2,j*y/2) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]],h,pos,mat,parent,b,rot)

def drum(name,pos,r,h,mat,parent=turret,axis='Z',b=.025):
    angles=[math.pi*i/10 for i in range(20)]
    prism(name,[(r*math.cos(a),r*math.sin(a)) for a in angles],h,pos,mat,parent,b,
          (math.pi/2 if axis=='Y' else 0, math.pi/2 if axis=='X' else 0,0))

turret.location=(-.62,0,1.68)
D.objects['Turret bearing'].location=(-.62,0,1.59)
gun.location=(1.29,0,.84)
tip.location=(5.5,0,0)
for ob in root.children:
    if ob.name.startswith('Skirt') and abs(ob.location.x)>1.9:
        ob.active_material=D.materials[forest]
    if ob.name.startswith('Vent'):
        ob.location.x += 3.48
drum('Traverse race',(0,0,.04),1.15,.14,forest)
outline=[(-1.75,-1.04),(-1.52,-1.27),(.62,-1.27),(1.1,-.8),(1.1,.8),(.62,1.27),(-1.52,1.27),(-1.75,1.04)]
prism('Fighting compartment',outline,1.37,(0,0,.78),olive,bevel=.085)
prism('Roof lip',outline,.13,(0,0,1.46),sage)
prism('Lower band',outline,.15,(0,0,.19),forest)
for k in (-1,1):
    box('Rear locker',(-1.86,k*.54,.79),(.44,.99,1.09),forest,b=.06)
    box('Locker cap',(-1.87,k*.54,1.34),(.49,1.04,.14),olive)
    for y in (.28,.8):
        box('Tie down',(-1.88,k*y,.84),(.52,.09,1.18),ink,b=.015)
    box('Unit plate',(-.46,k*1.29,.84),(1.25,.1,.94),'Team',b=.05)
    for z in (.65,.98):
        for j in (-1,1):
            box('Chevron',(-.46+j*.177,k*1.35,z),(.445,.035,.13),'Ivory',b=.009,rot=(0,j*.48,0))
    for x in (-1.32,.39):
        box('Armor strip',(x,k*1.28,.86),(.29,.06,1.14),forest)
        for z in (.43,1.28):
            drum('Bolt',(x,k*1.33,z),.07,.06,steel,axis='Y',b=.009)
    box('Cheek',(1.09,k*.68,.84),(.82,.42,1.1),forest,b=.095)
    drum('Trunnion',(1.29,k*.89,.84),.41,.17,ink,axis='Y')
    drum('Pivot cap',(1.29,k*1,.84),.315,.1,olive,axis='Y')
    drum('Hub',(1.29,k*1.06,.84),.15,.06,sage,axis='Y')
    drum('Buffer',(.63,k*.29,-.22),.119,1.45,steel,gun,'X')
    drum('Buffer jacket',(.38,k*.29,-.22),.15,.91,forest,gun,'X')
    box('Brake rail',(5.01,0,k*.225),(1,.57,.135),ink,recoil,.032)
drum('Breech',(0,0,0),.46,.95,ink,gun,'Y')
drum('Cradle',(.5,0,0),.39,1.04,olive,gun,'X')
drum('Gland',(1,0,0),.355,.16,ink,gun,'X')
for x,length,r,mat in [
    (1.34,.68,.266,steel),(1.8,.45,.32,forest),(2.18,.32,.315,'Team'),
    (2.46,.24,.32,forest),(3.5,1.94,.196,olive),(3.92,.19,.21,sage),
    (4.26,.12,.21,sage),(4.53,.24,.25,ink)]:
    drum('Tube',(x,0,0),r,length,mat,recoil,'X',.014)
for x in (4.65,5.0,5.36):
    box('Brake baffle',(x,0,0),(.165,.55,.42),ink,recoil,.02)
drum('Brake rim',(5.45,0,0),.247,.1,steel,recoil,'X',.01)
drum('Bore',(5.501,0,0),.182,.018,ink,recoil,'X',.005)
drum('Cupola seal',(-.53,-.45,1.56),.53,.1,ink)
drum('Cupola',(-.53,-.45,1.66),.49,.17,'Team')
box('Grab',(-.53,-.45,1.77),(.32,.085,.08),sage)
box('Sight base',(.41,-.67,1.6),(.43,.5,.17),forest)
box('Sight',(.47,-.67,1.75),(.38,.48,.23),ink)
box('Glass',(.67,-.67,1.75),(.035,.36,.13),'Optics',b=.012)
box('Roof marking',(-.48,.62,1.55),(1.42,.72,.085),'Team')
for i in range(6):
    box('Louver',(-.99+i*.2,.62,1.61),(.085,.48,.06),forest,b=.012)
drum('Radio',(-1.35,-.88,1.64),.15,.28,ink)
drum('Whip',(-1.35,-.88,2.36),.028,1.25,steel,b=.005)
drum('Beacon',(-1.35,-.88,3),.052,.11,'Signal',b=.01)

# A short advance, differential turn, traverse, high-angle shot and return.
for ob in (turret,gun,recoil,s.camera,*[o for o in root.children if o.name.startswith('Wheel ')],
           D.objects['Track L'].data,D.objects['Track R'].data):
    ob.animation_data_clear()
for f,d,a in [(1,0,0),(44,2.4,0),(69,2.4,-28),(128,2.4,-28),(145,2.4,0),(169,0,0)]:
    root.location.x=d
    root.rotation_euler.z=math.radians(a)
    root.keyframe_insert('location',frame=f)
    root.keyframe_insert('rotation_euler',frame=f)
    for side,k in [('L',-1),('R',1)]:
        turns=(d+k*1.27*math.radians(a))/11.94933
        rail=D.objects['Track '+side].data
        rail.eval_time=-420*turns
        rail.keyframe_insert('eval_time',frame=f)
        for wheel in root.children:
            if wheel.name.startswith('Wheel '+side):
                wheel.rotation_euler.y=12*math.pi*turns
                wheel.keyframe_insert('rotation_euler',frame=f)
for ob,axis,keys in [
    (turret,2,[(1,0),(44,0),(70,46),(96,23),(144,23),(169,0)]),
    (gun,1,[(1,-24),(40,-9),(64,-12),(96,-43),(102,-43),(104,-46),(113,-43),(144,-43),(169,-24)])]:
    for f,a in keys:
        ob.rotation_euler[axis]=math.radians(a)
        ob.keyframe_insert('rotation_euler',frame=f)
for f,x in [(1,0),(102,0),(105,-.51),(111,-.34),(125,0),(169,0)]:
    recoil.location.x=x
    recoil.keyframe_insert('location',frame=f)
s.camera.location=(9,-16,10)
s.camera.rotation_euler=(Vector((2,0,2.2))-s.camera.location).to_track_quat('-Z','Y').to_euler()
s.camera.data.animation_data_clear()
s.camera.data.type='ORTHO'
s.camera.data.ortho_scale=17

smoke = D.materials['Smoke • soft ash']
smoke.surface_render_method = 'BLENDED'
smoke.use_backface_culling = False
tree = smoke.node_tree
shader = tree.nodes.get('Principled BSDF')
for node in list(tree.nodes):
    if node.type not in ('BSDF_PRINCIPLED','OUTPUT_MATERIAL'):
        tree.nodes.remove(node)
shader.inputs['Base Color'].default_value=(.49,.57,.65,1)
shader.inputs['Roughness'].default_value=.5
texture=tree.nodes.new('ShaderNodeTexImage')
texture.location=(-600,0)
texture.image=D.images.load(str(out.parents[2]/'raptor/art/soft-ash.png'))
texture.image.pack()
tree.links.new(texture.outputs['Alpha'],shader.inputs['Alpha'])
card=D.meshes.new('Smoke card')
card.from_pydata([(-1.25,-1.25,0),(1.25,-1.25,0),(1.25,1.25,0),(-1.25,1.25,0)],[],[(0,1,2,3)])
uv=card.uv_layers.new()
for loop,point in zip(uv.data,[(0,0),(1,0),(1,1),(0,1)]):
    loop.uv=point
card.materials.append(smoke)
for ob in D.collections['Muzzle FX'].objects:
    if ob.name.startswith('Ash'):
        ob.data=card
        face=ob.constraints.new('TRACK_TO')
        face.target=s.camera
        face.track_axis='TRACK_Z'
        face.up_axis='UP_Y'

s.frame_set(1)
bpy.ops.object.select_all(action='DESELECT')
bpy.context.view_layer.objects.active=root
bpy.ops.wm.save_as_mainfile(filepath=str(out),compress=True)
