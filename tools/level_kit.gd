extends Node3D
## Base of the level builder: materials, meshes, colliders and saving. No layout here.

const HEIGHT: float = 2.7
const DOOR_HEIGHT: float = 2.2
const DOOR_WIDTH: float = 1.2
const LAYER_WORLD: int = 1
const LAYER_PLAYER: int = 2
const LAYER_MANAGER: int = 4
const LAYER_DOORS: int = 8
const LAYER_INTERACT: int = 16
const LAYER_GLASS: int = 32 ## Stops bodies and sound, not sight.
const LAYER_COVER: int = 64 ## Stops only sight: monitors and leaves above the desks.

const GREEN: Color = Color(0.26, 0.5, 0.24)
const RED_LEAF: Color = Color(0.85, 0.1, 0.09)

var _materials: Dictionary[String, ShaderMaterial] = {}
var _meshes: Dictionary[String, Mesh] = {}


func _make_materials() -> void:
	DirAccess.make_dir_recursive_absolute("res://assets/materials")
	# name: texture, tint, uv_scale, emission, energy, fit (texture spans the given size)
	_material("carpet", "carpet", Color(1.3, 1.2, 1.05), Vector2(0.5, 0.5))
	_material("planks", "planks", Color.WHITE, Vector2(0.5, 0.5))
	_material("ceiling", "ceiling", Color.WHITE, Vector2(0.5, 0.5))
	_material("wall_white", "wall", Color(1.25, 1.27, 1.35), Vector2(0.5, 0.5))
	_material("wall_meeting", "wall", Color(0.95, 0.95, 0.95), Vector2(0.5, 0.5))
	_material("wall_office", "wall", Color(0.9, 0.62, 0.5), Vector2(0.5, 0.5))
	_material("panelling", "panelling", Color.WHITE, Vector2(1.25, 1.25))
	_material("tile", "tile", Color.WHITE, Vector2.ONE)
	_material("tile_wall", "tile", Color(0.85, 0.95, 0.9), Vector2(1.4, 1.4))
	_material("concrete", "plain", Color(0.5, 0.52, 0.5), Vector2.ONE)
	_material("wood", "wood", Color.WHITE, Vector2.ONE)
	_material("wood_dark", "wood", Color(0.55, 0.42, 0.38), Vector2.ONE)
	_material("metal", "metal", Color(0.7, 0.74, 0.78), Vector2.ONE)
	_material("locker", "metal", Color(0.5, 0.62, 0.66), Vector2(1.4, 0.55))
	_material("fabric_dark", "fabric", Color(0.45, 0.4, 0.42), Vector2.ONE)
	_material("plastic_dark", "plain", Color(0.14, 0.14, 0.16), Vector2.ONE)
	_material("plastic_light", "plain", Color(0.8, 0.8, 0.76), Vector2.ONE)
	_material("paint", "plain", Color.WHITE, Vector2.ONE) # Coloured by the vertices.
	_material("suit", "suit", Color.WHITE, Vector2(2, 2))
	_material("plaid", "plaid", Color.WHITE, Vector2(3, 3))
	_material("skin", "skin", Color.WHITE, Vector2(2, 2), Color(1, 0.9, 0.8), 0.05)
	_material("paper", "plain", Color(1.0, 1.0, 0.94), Vector2.ONE)
	_material("receipt", "plain", Color(1.0, 1.0, 0.94), Vector2.ONE, Color(1.0, 0.98, 0.88), 0.5)
	_material("tube", "plain", Color(0.9, 0.95, 0.9), Vector2.ONE, Color(0.85, 1.0, 0.92), 2.2)
	_material("water", "plain", Color(0.35, 0.55, 0.75), Vector2.ONE)
	_material("battery", "plain", Color(0.9, 0.6, 0.12), Vector2.ONE, Color(1.0, 0.6, 0.1), 0.35)
	_material("reader", "plain", Color(0.2, 0.2, 0.22), Vector2.ONE)
	_material("warm_bulb", "plain", Color.WHITE, Vector2.ONE, Color(1.0, 0.75, 0.4), 1.6)
	_material("bulb", "plain", Color.WHITE, Vector2.ONE, Color.WHITE, 2.4)
	_material("night_window", "night_window", Color.WHITE, Vector2(0.5, 1.0 / HEIGHT),
			Color.WHITE, 0.9, Vector2(0.0, 0.5))
	_material("door", "door", Color.WHITE, Vector2(1.0 / DOOR_WIDTH, 1.0 / DOOR_HEIGHT),
			Color.BLACK, 0.0, Vector2(0.5, 0.5))
	_material("exit_door", "metal", Color(0.75, 0.42, 0.36), Vector2(0.84, 0.46),
			Color.BLACK, 0.0, Vector2(0.5, 0.5))
	_material("vending", "vending", Color.WHITE, Vector2(1.0, 0.5), Color(1, 1, 1), 0.75,
			Vector2(0.5, 0.5))
	var glass: ShaderMaterial = _material("glass", "glass", Color(0.62, 0.74, 0.8),
			Vector2(0.4, 1.0 / HEIGHT), Color.BLACK, 0.02, Vector2(0.0, 0.5))
	glass.shader = load("res://assets/shaders/psx_glass.gdshader") as Shader
	glass.set_shader_parameter(&"opacity", 0.8)
	_store_material("glass", glass)
	# These use the UV of the mesh.
	_quad_material("face", "face", Color(0.78, 0.76, 0.74), 0.12)
	for look: String in ["face_hooded", "face_stubble", "face_longbeard", "face_young"]:
		_quad_material(look, look, Color(0.82, 0.8, 0.78), 0.03)
	_quad_material("shirt", "shirt", Color.WHITE, 0.05)
	_quad_material("vest", "vest", Color.WHITE, 0.0)
	_quad_material("leaf", "leaf", Color.WHITE, 0.02)
	_quad_material("balloon", "balloon", Color.WHITE, 0.0)
	_quad_material("screen", "monitor", Color.WHITE, 1.5)
	_quad_material("poster", "poster", Color.WHITE, 0.0)
	_quad_material("whiteboard", "whiteboard", Color.WHITE, 0.0)
	_quad_material("badge", "badge", Color.WHITE, 0.45)
	_beacon_material("exit_sign", "exit_sign", Color.WHITE, 1.5)
	_beacon_material("telao", "plain", Color(0.09, 0.22, 0.44), 1.0)
	_beacon_material("screen_blank", "plain", Color(0.06, 0.13, 0.2), 1.0)


func _beacon_material(id: String, texture: String, tint: Color, energy: float) -> void:
	_quad_material(id, texture, tint, energy)
	_materials[id].shader = load("res://assets/shaders/psx_beacon.gdshader") as Shader
	_store_material(id, _materials[id])


func _material(id: String, texture: String, tint: Color, uv_scale: Vector2,
		emission: Color = Color.BLACK, energy: float = 0.0,
		uv_offset: Vector2 = Vector2.ZERO) -> ShaderMaterial:
	var material: ShaderMaterial = ShaderMaterial.new()
	material.shader = load("res://assets/shaders/psx.gdshader") as Shader
	material.set_shader_parameter(&"albedo_texture", load("res://assets/textures/%s.png" % texture))
	material.set_shader_parameter(&"tint", tint)
	material.set_shader_parameter(&"uv_scale", uv_scale)
	material.set_shader_parameter(&"uv_offset", uv_offset)
	material.set_shader_parameter(&"emission", emission)
	material.set_shader_parameter(&"emission_energy", energy)
	material.set_shader_parameter(&"box_projection", true)
	return _store_material(id, material)


func _quad_material(id: String, texture: String, tint: Color, energy: float) -> void:
	var material: ShaderMaterial = _material(id, texture, tint, Vector2.ONE, Color.WHITE, energy)
	material.set_shader_parameter(&"box_projection", false)
	_store_material(id, material)


func _store_material(id: String, material: ShaderMaterial) -> ShaderMaterial:
	var path: String = "res://assets/materials/%s.tres" % id
	ResourceSaver.save(material, path)
	material.take_over_path(path)
	_materials[id] = material
	return material


func _save(root: Node, path: String) -> void:
	_limit_reach(root, 18.0)
	_own(root, root)
	var packed: PackedScene = PackedScene.new()
	var error: Error = packed.pack(root)
	if error == OK:
		error = ResourceSaver.save(packed, path)
	print("%s: %s" % [path, error_string(error)])
	packed.take_over_path(path)
	root.free()


## Sets the owner of everything that is not inside an instanced scene.
func _own(node: Node, root: Node) -> void:
	for child: Node in node.get_children():
		if child.owner == null:
			child.owner = root
		if child is AudioStreamPlayer3D:
			# Leaving the tree after the bake pauses the sounds.
			(child as AudioStreamPlayer3D).stream_paused = false
		if child.scene_file_path.is_empty():
			_own(child, root)


func _instance(parent: Node, path: String, id: String, position_: Vector3,
		yaw: float = 0.0) -> Node3D:
	var packed: PackedScene = load(path) as PackedScene
	var node: Node3D = packed.instantiate(PackedScene.GEN_EDIT_STATE_INSTANCE) as Node3D
	node.name = id
	node.position = position_
	node.rotation_degrees.y = yaw
	parent.add_child(node, true)
	return node


func _pivot(parent: Node, id: String, position_: Vector3, yaw: float = 0.0) -> Node3D:
	var node: Node3D = Node3D.new()
	node.name = id
	node.position = position_
	node.rotation_degrees.y = yaw
	parent.add_child(node, true)
	return node


## Box mesh, tessellated every metre so that snapping and affine mapping stay under control.
func _box(parent: Node, id: String, size: Vector3, center: Vector3, material: String,
		layers: int = 1) -> MeshInstance3D:
	var key: String = "%s|%s" % [size, material]
	if not _meshes.has(key):
		var mesh: BoxMesh = BoxMesh.new()
		mesh.size = size
		mesh.subdivide_width = maxi(0, ceili(size.x) - 1)
		mesh.subdivide_height = maxi(0, ceili(size.y) - 1)
		mesh.subdivide_depth = maxi(0, ceili(size.z) - 1)
		mesh.material = _materials[material]
		_meshes[key] = mesh
	return _mesh(parent, id, _meshes[key], center, layers)


func _quad(parent: Node, id: String, size: Vector2, center: Vector3, material: String,
		yaw: float = 0.0, layers: int = 1) -> MeshInstance3D:
	var mesh: QuadMesh = QuadMesh.new()
	mesh.size = size
	mesh.material = _materials[material]
	var node: MeshInstance3D = _mesh(parent, id, mesh, center, layers)
	node.rotation_degrees.y = yaw
	return node


func _mesh(parent: Node, id: String, mesh: Mesh, center: Vector3, layers: int) -> MeshInstance3D:
	var node: MeshInstance3D = MeshInstance3D.new()
	node.name = id
	node.mesh = mesh
	node.position = center
	node.layers = layers
	parent.add_child(node, true)
	return node


func _collider(parent: Node, id: String, size: Vector3, center: Vector3,
		layer: int = LAYER_WORLD) -> StaticBody3D:
	var body: StaticBody3D = StaticBody3D.new()
	body.name = id
	body.position = center
	body.collision_layer = layer
	body.collision_mask = 0
	parent.add_child(body, true)
	_shape(body, size)
	return body


func _shape(parent: Node, size: Vector3, center: Vector3 = Vector3.ZERO) -> void:
	var shape: CollisionShape3D = CollisionShape3D.new()
	shape.name = "Shape"
	var box: BoxShape3D = BoxShape3D.new()
	box.size = size
	shape.shape = box
	shape.position = center
	parent.add_child(shape, true)


func _solid(parent: Node, id: String, size: Vector3, center: Vector3, material: String,
		layers: int = 1) -> void:
	_box(parent, id, size, center, material, layers)
	_collider(parent, id + "Body", size, center)


func _area(parent: Node, id: String, size: Vector3, center: Vector3, layer: int,
		mask: int) -> Area3D:
	var area: Area3D = Area3D.new()
	area.name = id
	area.position = center
	area.collision_layer = layer
	area.collision_mask = mask
	parent.add_child(area, true)
	_shape(area, size)
	return area


func _interactable(parent: Node, id: String, size: Vector3, center: Vector3,
		prompt: String) -> void:
	var area: Area3D = _area(parent, id, size, center, LAYER_INTERACT, 0)
	area.monitoring = false
	area.set_script(load("res://scenes/level/interactable.gd"))
	area.set(&"prompt", prompt)


func _sound(parent: Node, id: String, stream: String, volume: float, unit_size: float,
		reach: float, center: Vector3 = Vector3.ZERO, autoplay: bool = false) -> void:
	var player: AudioStreamPlayer3D = AudioStreamPlayer3D.new()
	player.name = id
	player.stream = load("res://assets/sounds/%s.wav" % stream) as AudioStream
	player.volume_db = volume
	player.unit_size = unit_size
	player.max_distance = reach
	player.position = center
	player.bus = &"World"
	player.autoplay = autoplay
	parent.add_child(player, true)


func _omni(parent: Node, id: String, center: Vector3, color: Color, energy: float, reach: float,
		layers: int) -> OmniLight3D:
	var light: OmniLight3D = OmniLight3D.new()
	light.name = id
	light.position = center
	light.light_color = color
	light.light_energy = energy
	light.light_specular = 0.0
	light.omni_range = reach
	light.light_cull_mask = layers
	parent.add_child(light, true)
	return light


func _marker(parent: Node, id: String, center: Vector3, yaw: float = 0.0) -> Marker3D:
	var marker: Marker3D = Marker3D.new()
	marker.name = id
	marker.position = center
	marker.rotation_degrees.y = yaw
	parent.add_child(marker, true)
	return marker


func _scripted(id: String, script: String) -> Node3D:
	var root: Node3D = Node3D.new()
	root.name = id
	root.set_script(load(script))
	return root


## One piece of a merged mesh. [param source] may be any primitive; [param color] paints it.
func _part(source: PrimitiveMesh, at: Transform3D, material: String,
		color: Color = Color.WHITE) -> Dictionary:
	return {"arrays": source.get_mesh_arrays(), "at": at, "material": material, "color": color}


func _block(size: Vector3, center: Vector3, color: Color, material: String = "paint",
		degrees: Vector3 = Vector3.ZERO) -> Dictionary:
	var box: BoxMesh = BoxMesh.new()
	box.size = size
	var turn: Basis = Basis.from_euler(degrees * PI / 180.0)
	return _part(box, Transform3D(turn, center), material, color)


func _panel(size: Vector2, center: Vector3, material: String, yaw: float = 180.0) -> Dictionary:
	var quad: QuadMesh = QuadMesh.new()
	quad.size = size
	return _part(quad, Transform3D(Basis(Vector3.UP, deg_to_rad(yaw)), center), material)


## Broad leaf growing along -Z and bending down, visible from both sides.
func _leaf(length: float, width: float, droop: float, at: Transform3D, color: Color) -> Dictionary:
	var vertices: PackedVector3Array = PackedVector3Array()
	var normals: PackedVector3Array = PackedVector3Array()
	var uvs: PackedVector2Array = PackedVector2Array()
	var indices: PackedInt32Array = PackedInt32Array()
	var widths: Array[float] = [0.25, 1.0, 0.85, 0.08]
	for face: int in 2:
		for i: int in widths.size():
			var t: float = float(i) / (widths.size() - 1)
			for side: int in [-1, 1]:
				vertices.append(Vector3(side * width * 0.5 * widths[i], -droop * t * t, -length * t))
				normals.append(Vector3.UP if face == 0 else Vector3.DOWN)
				uvs.append(Vector2(0.5 + 0.5 * side * widths[i], 1.0 - t))
		for i: int in widths.size() - 1:
			var a: int = face * widths.size() * 2 + i * 2
			var order: Array[int] = [a, a + 2, a + 1, a + 1, a + 2, a + 3]
			if face == 1:
				order.reverse()
			indices.append_array(PackedInt32Array(order))
	var arrays: Array = []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TEX_UV] = uvs
	arrays[Mesh.ARRAY_INDEX] = indices
	return {"arrays": arrays, "at": at, "material": "leaf", "color": color}


## Merges the parts into one mesh with a surface per material: one draw call each.
func _merged(parts: Array[Dictionary]) -> ArrayMesh:
	var groups: Dictionary[String, Array] = {}
	for part: Dictionary in parts:
		var id: String = part["material"]
		if not groups.has(id):
			groups[id] = []
		groups[id].append(part)
	var mesh: ArrayMesh = ArrayMesh.new()
	for id: String in groups:
		var vertices: PackedVector3Array = PackedVector3Array()
		var normals: PackedVector3Array = PackedVector3Array()
		var uvs: PackedVector2Array = PackedVector2Array()
		var colors: PackedColorArray = PackedColorArray()
		var indices: PackedInt32Array = PackedInt32Array()
		for part: Dictionary in groups[id]:
			var arrays: Array = part["arrays"]
			var at: Transform3D = part["at"]
			var color: Color = part["color"]
			var first: int = vertices.size()
			var part_vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
			var part_normals: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
			var painted: Variant = arrays[Mesh.ARRAY_COLOR]
			for i: int in part_vertices.size():
				vertices.append(at * part_vertices[i])
				normals.append((at.basis * part_normals[i]).normalized())
				colors.append((painted as PackedColorArray)[i] if painted is PackedColorArray else color)
			uvs.append_array(arrays[Mesh.ARRAY_TEX_UV] as PackedVector2Array)
			for index: int in arrays[Mesh.ARRAY_INDEX] as PackedInt32Array:
				indices.append(first + index)
		var surface: Array = []
		surface.resize(Mesh.ARRAY_MAX)
		surface[Mesh.ARRAY_VERTEX] = vertices
		surface[Mesh.ARRAY_NORMAL] = normals
		surface[Mesh.ARRAY_TEX_UV] = uvs
		surface[Mesh.ARRAY_COLOR] = colors
		surface[Mesh.ARRAY_INDEX] = indices
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, surface)
		mesh.surface_set_material(mesh.get_surface_count() - 1, _materials[id])
	return mesh


func _shape_mesh(parent: Node, id: String, parts: Array[Dictionary],
		center: Vector3 = Vector3.ZERO, layers: int = 1) -> MeshInstance3D:
	return _mesh(parent, id, _merged(parts), center, layers)


## Many copies of a mesh in one draw call. The buffer is written by hand because the headless
## renderer does not keep what set_instance_transform() stores. Drawn between the two distances.
func _multi(parent: Node, id: String, mesh: Mesh, places: Array[Transform3D], layers: int,
		near: float = 0.0, reach: float = 0.0,
		shadow: GeometryInstance3D.ShadowCastingSetting = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
		) -> void:
	if places.is_empty():
		return
	var buffer: PackedFloat32Array = PackedFloat32Array()
	for at: Transform3D in places:
		for row: int in 3:
			buffer.append_array(PackedFloat32Array([at.basis.x[row], at.basis.y[row],
					at.basis.z[row], at.origin[row]]))
	var multimesh: MultiMesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = mesh
	multimesh.instance_count = places.size()
	multimesh.buffer = buffer
	var node: MultiMeshInstance3D = MultiMeshInstance3D.new()
	node.name = id
	node.multimesh = multimesh
	node.layers = layers
	node.visibility_range_begin = near
	node.visibility_range_end = reach
	node.cast_shadow = shadow
	parent.add_child(node, true)


## Replaces the static meshes below [param group] by a single one, with a surface per material.
## With software rendering the number of draw calls weighs more than anything else.
## The origin stays at half the height of the walls, which fit their textures from there.
func _fuse(group: Node3D, layers: int, reach: float) -> void:
	var parts: Array[Dictionary] = []
	var origin: Vector3 = Vector3(0, HEIGHT * 0.5, 0)
	_collect(group, Transform3D(Basis.IDENTITY, -origin), parts)
	var fused: MeshInstance3D = _mesh(group, "Fused", _merged(parts), origin, layers)
	var center: Vector3 = fused.mesh.get_aabb().get_center()
	fused.visibility_range_end = reach
	# The distance counts from the node, so it has to be in the middle of the room.
	var shift: Vector3 = Vector3(roundf(center.x * 0.5) * 2.0, 0, roundf(center.z * 0.5) * 2.0)
	var moved: Array[Dictionary] = []
	for part: Dictionary in parts:
		part["at"] = (part["at"] as Transform3D).translated(-shift)
		moved.append(part)
	fused.mesh = _merged(moved)
	fused.position = origin + shift


## Stops drawing what the fog already hides. Lit tubes, the big screen and the exit signs have no
## limit: they are what guides the player from afar.
func _limit_reach(node: Node, fog_reach: float) -> void:
	for child: Node in node.get_children():
		if child.scene_file_path.is_empty():
			_limit_reach(child, fog_reach)
		var drawn: GeometryInstance3D = child as GeometryInstance3D
		if drawn == null or drawn.visibility_range_end > 0.0 or drawn is Label3D:
			continue
		var solid: MeshInstance3D = child as MeshInstance3D
		if solid != null and solid.mesh != null:
			var guides: bool = false
			for i: int in solid.mesh.get_surface_count():
				guides = guides or solid.mesh.surface_get_material(i) in [_materials["telao"],
						_materials["exit_sign"], _materials["tube"]]
			if guides:
				continue
		var size: Vector3 = drawn.get_aabb().size
		drawn.visibility_range_end = (15.0 if size.length() < 2.5 else fog_reach) + size.length() * 0.5


func _collect(node: Node, at: Transform3D, parts: Array[Dictionary]) -> void:
	for child: Node in node.get_children():
		if not child is Node3D or not child.scene_file_path.is_empty() or child.get_script() != null:
			continue
		var place: Transform3D = at * (child as Node3D).transform
		_collect(child, place, parts)
		var solid: MeshInstance3D = child as MeshInstance3D
		if solid == null:
			continue
		var kept: bool = false
		for i: int in solid.mesh.get_surface_count():
			var id: String = _materials.find_key(solid.mesh.surface_get_material(i)
					if solid.mesh is ArrayMesh else (solid.mesh as PrimitiveMesh).material)
			if id == "vending":
				kept = true # Its texture fits the whole box.
				continue
			parts.append({"arrays": solid.mesh.surface_get_arrays(i), "at": place, "material": id,
					"color": Color.WHITE})
		if kept:
			continue
		# What hangs from the mesh (colliders) stays.
		var stand_in: Node3D = Node3D.new()
		stand_in.transform = solid.transform
		stand_in.name = solid.name
		for grandchild: Node in solid.get_children():
			solid.remove_child(grandchild)
			stand_in.add_child(grandchild, true)
		node.remove_child(solid)
		if stand_in.get_child_count() > 0:
			node.add_child(stand_in, true)
		else:
			stand_in.free()
		solid.free()


## Flat floor or ceiling seen from one side, tessellated every metre.
func _slab(parent: Node, id: String, rect: Rect2, y: float, material: String, layers: int,
		facing_down: bool = false) -> void:
	var plane: PlaneMesh = PlaneMesh.new()
	plane.size = rect.size
	plane.subdivide_width = maxi(0, ceili(rect.size.x) - 1)
	plane.subdivide_depth = maxi(0, ceili(rect.size.y) - 1)
	plane.material = _materials[material]
	var middle: Vector2 = rect.get_center()
	var node: MeshInstance3D = _mesh(parent, id, plane, Vector3(middle.x, y, middle.y), layers)
	if facing_down:
		node.rotation_degrees.x = 180.0


## Text in the world, always filled from the names resource when the level opens.
func _text(parent: Node, id: String, template: String, position_: Vector3, yaw: float,
		pixel: float, color: Color, centered: bool = false) -> Label3D:
	var label: Label3D = Label3D.new()
	label.name = id
	label.set_script(load("res://scenes/level/world_text.gd"))
	label.set(&"template", template)
	label.position = position_
	label.rotation_degrees.y = yaw
	label.pixel_size = pixel
	label.modulate = color
	label.font = load("res://assets/fonts/deploy_pixel.fnt") as Font
	label.font_size = 12
	label.outline_size = 0
	label.line_spacing = 0.0
	label.double_sided = false
	label.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	label.alpha_cut = Label3D.ALPHA_CUT_DISCARD
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER if centered \
			else HORIZONTAL_ALIGNMENT_LEFT
	label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER if centered else VERTICAL_ALIGNMENT_TOP
	label.visibility_range_end = 12.0
	parent.add_child(label, true)
	return label
