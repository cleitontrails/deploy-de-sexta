# Encaixa uma malha pronta (GLB) no esqueleto de um personagem do jogo:
# blender -b --factory-startup -P encaixar.py -- antigo.glb malha.glb saida.glb graus_de_giro
import bpy,sys,math,mathutils
V=mathutils.Vector; M=mathutils.Matrix
old,new,out,turn=sys.argv[sys.argv.index('--')+1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=old)
arm=next(o for o in bpy.data.objects if o.type=='ARMATURE'); body=bpy.data.objects['corpo']
oldmeshes=[o for o in bpy.data.objects if o.type=='MESH']
before=set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=new)
mesh=next(o for o in set(bpy.data.objects)-before if o.type=='MESH')
W=mesh.matrix_world.copy(); mesh.parent=None; mesh.matrix_world=M.Identity(4)
mesh.data.transform(M.Rotation(math.radians(float(turn)),4,'Z')@W)
z=[v.co.z for v in mesh.data.vertices]; k=1.86/(max(z)-min(z)); lo=min(z)
mesh.data.transform(M.Scale(k,4)@M.Translation((0,0,-lo)))
co=[v.co.copy() for v in mesh.data.vertices]
# rest pose, no animation
saved=[(t,t.mute) for t in arm.animation_data.nla_tracks]; act=arm.animation_data.action
arm.animation_data.action=None; arm.animation_data.use_nla=False
for pb in arm.pose.bones: pb.matrix_basis=M.Identity(4)
bpy.context.view_layer.update()
def centre(pts): return sum(pts,V())/len(pts)
def aim(bone,child,target):
    bpy.context.view_layer.update()
    pb=arm.pose.bones[bone]; A=arm.matrix_world
    h=A@pb.head; c=A@arm.pose.bones[child].head
    q=(c-h).rotation_difference(target-h)
    pb.matrix=A.inverted()@(M.Translation(h)@q.to_matrix().to_4x4()@M.Translation(-h)@A@pb.matrix)
for s in 'lr':
    sh=arm.matrix_world@arm.data.bones['upperarm_'+s].head_local; sg=1 if sh.x>0 else -1
    side=[p for p in co if p.x*sg>0]; far=max(p.x*sg for p in side)
    wrist=centre([p for p in side if far-.14<p.x*sg<far-.09 and p.z>.7])
    aim('upperarm_'+s,'lowerarm_'+s,sh.lerp(wrist,.5)); aim('lowerarm_'+s,'hand_'+s,wrist)
    ankle=centre([p for p in side if .09<p.z<.15])
    aim('thigh_'+s,'foot_'+s,ankle)
    print(s,'wrist',[round(x,2) for x in wrist],'ankle',[round(x,2) for x in ankle])
bpy.context.view_layer.update()
skin={b.name:arm.matrix_world@arm.pose.bones[b.name].matrix@b.matrix_local.inverted()@arm.matrix_world.inverted() for b in arm.data.bones}
dg=bpy.context.evaluated_depsgraph_get()
posed=bpy.data.meshes.new_from_object(body.evaluated_get(dg))
src=bpy.data.objects.new('src',posed); bpy.context.collection.objects.link(src); src.matrix_world=body.matrix_world
for g in body.vertex_groups: src.vertex_groups.new(name=g.name); mesh.vertex_groups.new(name=g.name)
bpy.ops.object.select_all(action='DESELECT'); bpy.context.view_layer.objects.active=mesh; mesh.select_set(True)
m=mesh.modifiers.new('dt','DATA_TRANSFER'); m.object=src; m.use_vert_data=True; m.data_types_verts={'VGROUP_WEIGHTS'}
m.vert_mapping='POLYINTERP_NEAREST'; m.layers_vgroup_select_src='ALL'; m.layers_vgroup_select_dst='NAME'
bpy.ops.object.modifier_apply(modifier=m.name)
names=[g.name for g in mesh.vertex_groups]; none=0
for v in mesh.data.vertices:
    w=sorted(((g.weight,names[g.group]) for g in v.groups if g.weight>1e-4 and names[g.group] in skin),reverse=True)[:4]
    if not w: none+=1; w=[(1,'spine_02')]
    t=sum(a for a,_ in w); S=M(((0,)*4,)*4)
    for a,n in w:
        for i in range(4):
            for j in range(4): S[i][j]+=skin[n][i][j]*a/t
    v.co=S.inverted()@v.co
    for g in mesh.vertex_groups: g.remove([v.index])
    for a,n in w: mesh.vertex_groups[n].add([v.index],a/t,'REPLACE')
print('sem peso',none)
for o in oldmeshes+[src]: bpy.data.objects.remove(o)
for o in list(bpy.data.objects):
    if o not in (arm,mesh): bpy.data.objects.remove(o)
mesh.name='corpo'; mesh.parent=arm; mesh.matrix_parent_inverse=arm.matrix_world.inverted()
mesh.modifiers.new('a','ARMATURE').object=arm
for im in bpy.data.images:
    if im.size[0]>1024: im.scale(1024,1024); im.pack()
for mt in mesh.data.materials:
    b=mt.node_tree.nodes.get('Principled BSDF')
    for n,val in (('Roughness',1.0),('Metallic',0.0),('IOR',1.05)):
        for l in list(b.inputs[n].links): mt.node_tree.links.remove(l)
        b.inputs[n].default_value=val
arm.animation_data.use_nla=True; arm.animation_data.action=act
for pb in arm.pose.bones: pb.matrix_basis=M.Identity(4)
bpy.ops.export_scene.gltf(filepath=out,export_format='GLB',export_extras=True,export_image_format='JPEG',export_jpeg_quality=92,export_animation_mode='ACTIONS')
