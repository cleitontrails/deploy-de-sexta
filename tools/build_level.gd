extends Node3D
## Builds the block geometry of the slice and saves it as scenes, with the navmesh already baked.
## Usage: godot --headless res://tools/build_level.tscn
## Everything here is layout; behaviour lives in the scripts of each scene.

const HEIGHT: float = 2.7
const DOOR_HEIGHT: float = 2.2
const DOOR_WIDTH: float = 1.2
const WALL: float = 0.1 ## Half wall: each room builds its own side.
const LAYER_WORLD: int = 1
const LAYER_DOORS: int = 8
const LAYER_INTERACT: int = 16
const LAYER_PLAYER: int = 2
const LAYER_MANAGER: int = 4

## Rooms as Rect2 on the XZ plane. Each one has its own render layer, so that its lamps
## do not leak through the walls (omni lights here cast no shadows).
const CORRIDOR: Rect2 = Rect2(-1.5, -30.0, 3.0, 30.0)
const CUBICLES: Rect2 = Rect2(-11.7, -15.0, 10.0, 13.0)
const PANTRY: Rect2 = Rect2(1.7, -10.0, 6.5, 7.0)
const MEETING: Rect2 = Rect2(1.7, -20.2, 8.0, 10.0)
const OFFICE: Rect2 = Rect2(-8.7, -25.0, 7.0, 8.0)
const STAIRS: Rect2 = Rect2(-1.5, -33.0, 3.0, 2.8)
const CABIN: Rect2 = Rect2(-1.0, 0.2, 2.0, 2.0)

const L_CORRIDOR: int = 1 << 1
const L_CUBICLES: int = 1 << 2
const L_PANTRY: int = 1 << 3
const L_MEETING: int = 1 << 4
const L_OFFICE: int = 1 << 5
const L_STAIRS: int = 1 << 6
const L_CABIN: int = 1 << 7

const PATROL_POINTS: Array[Vector3] = [
	Vector3(0, 0, -3), Vector3(0, 0, -14.5), Vector3(0, 0, -27.5),
	Vector3(-9.2, 0, -4), Vector3(-9.2, 0, -11), Vector3(-3.8, 0, -9), Vector3(-6.0, 0, -13.7),
	Vector3(3.2, 0, -5.2), Vector3(6.2, 0, -8.4),
	Vector3(3.2, 0, -13), Vector3(8.4, 0, -15.5), Vector3(4.5, 0, -18.8),
	Vector3(-3.6, 0, -19), Vector3(-7.8, 0, -23.4)]

var _materials: Dictionary[String, ShaderMaterial] = {}
var _meshes: Dictionary[String, Mesh] = {}


func _ready() -> void:
	_make_materials()
	_save(_build_manager_body(), "res://scenes/manager/manager_body.tscn")
	_save(_build_door(), "res://scenes/level/door.tscn")
	_save(_build_lamp(), "res://scenes/level/fluorescent_lamp.tscn")
	_save(_build_pickup(), "res://scenes/level/pickup.tscn")
	_save(_build_locker(), "res://scenes/level/hiding_locker.tscn")
	_save(_build_hiding_desk(), "res://scenes/level/hiding_desk.tscn")
	_save(_build_elevator(), "res://scenes/level/elevator.tscn")
	_save(_build_exit(), "res://scenes/level/exit_door.tscn")
	# Only the static geometry enters the tree to be baked: the scripts of player, Manager and
	# sounds must not run here, or their runtime state would be saved with the scene.
	var region: NavigationRegion3D = _build_region()
	add_child(region)
	await get_tree().physics_frame
	await get_tree().physics_frame
	region.bake_navigation_mesh(false)
	print("navmesh: %d polygons" % region.navigation_mesh.get_polygon_count())
	remove_child(region)
	var level: Node3D = _scripted("Office", "res://scenes/level/office.gd")
	level.add_child(region)
	_place_actors(level)
	_save(level, "res://scenes/level/office.tscn")
	get_tree().quit(0)


# --- Helpers

func _make_materials() -> void:
	DirAccess.make_dir_recursive_absolute("res://assets/materials")
	# name: texture, tint, uv_scale, emission, energy, fit (texture spans the given size)
	_material("carpet", "carpet", Color.WHITE, Vector2(0.5, 0.5))
	_material("ceiling", "ceiling", Color(0.8, 0.8, 0.8), Vector2(0.5, 0.5))
	_material("wall_corridor", "wall", Color(0.78, 0.86, 0.8), Vector2(0.5, 0.5))
	_material("wall_cubicles", "wall", Color(0.78, 0.82, 0.95), Vector2(0.5, 0.5))
	_material("wall_meeting", "wall", Color(0.9, 0.85, 0.72), Vector2(0.5, 0.5))
	_material("wall_office", "wall", Color(0.9, 0.62, 0.5), Vector2(0.5, 0.5))
	_material("tile", "tile", Color.WHITE, Vector2.ONE)
	_material("tile_wall", "tile", Color(0.85, 0.95, 0.9), Vector2(1.4, 1.4))
	_material("concrete", "plain", Color(0.5, 0.52, 0.5), Vector2.ONE)
	_material("wood", "wood", Color.WHITE, Vector2.ONE)
	_material("wood_dark", "wood", Color(0.55, 0.42, 0.38), Vector2.ONE)
	_material("metal", "metal", Color(0.7, 0.74, 0.78), Vector2.ONE)
	_material("locker", "metal", Color(0.5, 0.62, 0.66), Vector2(1.4, 0.55))
	_material("fabric", "fabric", Color.WHITE, Vector2.ONE)
	_material("fabric_dark", "fabric", Color(0.45, 0.4, 0.42), Vector2.ONE)
	_material("plastic_dark", "plain", Color(0.14, 0.14, 0.16), Vector2.ONE)
	_material("plastic_light", "plain", Color(0.8, 0.8, 0.76), Vector2.ONE)
	_material("plant", "plant", Color.WHITE, Vector2(1.5, 1.5))
	_material("pot", "plain", Color(0.45, 0.25, 0.18), Vector2.ONE)
	_material("suit", "suit", Color.WHITE, Vector2(1.5, 1.5))
	_material("skin", "skin", Color.WHITE, Vector2(2, 2), Color(1, 0.9, 0.8), 0.05)
	_material("shoe", "plain", Color(0.07, 0.06, 0.06), Vector2.ONE)
	_material("paper", "plain", Color(1.0, 1.0, 0.94), Vector2.ONE)
	_material("tube", "plain", Color(0.9, 0.95, 0.9), Vector2.ONE, Color(0.85, 1.0, 0.92), 2.2)
	_material("water", "plain", Color(0.35, 0.55, 0.75), Vector2.ONE)
	_material("battery", "plain", Color(0.9, 0.6, 0.12), Vector2.ONE, Color(1.0, 0.6, 0.1), 0.35)
	_material("reader", "plain", Color(0.2, 0.2, 0.22), Vector2.ONE)
	_material("warm_bulb", "plain", Color.WHITE, Vector2.ONE, Color(1.0, 0.75, 0.4), 1.6)
	_material("door", "door", Color.WHITE, Vector2(1.0 / DOOR_WIDTH, 1.0 / DOOR_HEIGHT),
			Color.BLACK, 0.0, Vector2(0.5, 0.5))
	_material("exit_door", "metal", Color(0.75, 0.42, 0.36), Vector2(0.84, 0.46),
			Color.BLACK, 0.0, Vector2(0.5, 0.5))
	_material("vending", "vending", Color.WHITE, Vector2(1.0, 0.5), Color(1, 1, 1), 0.75,
			Vector2(0.5, 0.5))
	# Quads use their own UV.
	_quad_material("face", "face", Color(0.72, 0.7, 0.68), 0.12)
	_quad_material("shirt", "shirt", Color.WHITE, 0.05)
	_quad_material("screen", "monitor", Color.WHITE, 1.5)
	_quad_material("screen_off", "monitor", Color(0.12, 0.12, 0.14), 0.0)
	_quad_material("poster", "poster", Color.WHITE, 0.0)
	_quad_material("whiteboard", "whiteboard", Color.WHITE, 0.0)
	_quad_material("exit_sign", "exit_sign", Color.WHITE, 1.6)
	_quad_material("badge", "badge", Color.WHITE, 0.45)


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


# --- Pieces with behaviour

func _build_manager_body() -> Node3D:
	var root: Node3D = _scripted("ManagerBody", "res://scenes/manager/manager_body.gd")
	# Origin at the feet, facing -Z, 2.15 m tall.
	for side: int in [-1, 1]:
		var leg: Node3D = _pivot(root, "LeftLeg" if side < 0 else "RightLeg",
				Vector3(0.12 * side, 1.02, 0))
		_box(leg, "Trouser", Vector3(0.17, 0.96, 0.19), Vector3(0, -0.48, 0), "suit")
		_box(leg, "Shoe", Vector3(0.16, 0.09, 0.33), Vector3(0, -0.975, -0.06), "shoe")
	var torso: Node3D = _pivot(root, "Torso", Vector3(0, 1.02, 0))
	_box(torso, "Jacket", Vector3(0.52, 0.7, 0.26), Vector3(0, 0.35, 0), "suit")
	_box(torso, "Shoulders", Vector3(0.62, 0.12, 0.28), Vector3(0, 0.66, 0), "suit")
	_quad(torso, "Shirt", Vector2(0.5, 0.68), Vector3(0, 0.37, -0.145), "shirt", 180.0)
	_box(torso, "Neck", Vector3(0.11, 0.12, 0.11), Vector3(0, 0.76, 0), "skin")
	var head: Node3D = _pivot(torso, "Head", Vector3(0, 0.8, 0))
	_box(head, "Skull", Vector3(0.25, 0.33, 0.25), Vector3(0, 0.165, 0), "skin")
	_box(head, "Hair", Vector3(0.27, 0.07, 0.27), Vector3(0, 0.32, 0.005), "shoe")
	_quad(head, "Face", Vector2(0.25, 0.33), Vector3(0, 0.165, -0.13), "face", 180.0)
	for side: int in [-1, 1]:
		var arm: Node3D = _pivot(torso, "LeftArm" if side < 0 else "RightArm",
				Vector3(0.33 * side, 0.68, 0))
		_box(arm, "Sleeve", Vector3(0.12, 0.72, 0.14), Vector3(0, -0.34, 0), "suit")
		_box(arm, "Hand", Vector3(0.09, 0.16, 0.1), Vector3(0, -0.78, 0), "skin")
		if side > 0:
			_box(arm, "Phone", Vector3(0.09, 0.03, 0.17), Vector3(0, -0.88, 0), "tube")
	# The phone's cold light on his face is what makes him readable in the dark.
	var glow: OmniLight3D = _omni(torso, "PhoneGlow", Vector3(0.12, 0.72, -0.5),
			Color(0.6, 0.8, 1.0), 0.55, 1.6, 0xFFFFF)
	glow.omni_attenuation = 1.2
	return root


func _build_door() -> Node3D:
	var root: Node3D = _scripted("Door", "res://scenes/level/door.gd")
	var hinge: Node3D = _pivot(root, "Hinge", Vector3(-DOOR_WIDTH * 0.5, 0, 0))
	var center: Vector3 = Vector3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0)
	var size: Vector3 = Vector3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.05)
	_box(hinge, "Leaf", size, center, "door")
	_collider(hinge, "Body", size, center, LAYER_DOORS)
	_interactable(hinge, "Handle", Vector3(DOOR_WIDTH, DOOR_HEIGHT, 0.22), center, "Abrir porta")
	_area(root, "Doorway", Vector3(DOOR_WIDTH, 2.0, 0.5), Vector3(0, 1.0, 0), 0,
			LAYER_PLAYER | LAYER_MANAGER)
	_sound(root, "OpenSound", "door_open", 0.0, 5.0, 26.0, Vector3(0, 1.1, 0))
	_sound(root, "CloseSound", "door_close", 0.0, 6.0, 28.0, Vector3(0, 1.1, 0))
	return root


func _build_lamp() -> Node3D:
	var root: Node3D = _scripted("FluorescentLamp", "res://scenes/level/fluorescent_lamp.gd")
	_box(root, "Fixture", Vector3(0.34, 0.06, 1.3), Vector3(0, -0.03, 0), "plastic_light")
	_box(root, "Tube", Vector3(0.14, 0.04, 1.2), Vector3(0, -0.08, 0), "tube")
	var light: OmniLight3D = _omni(root, "Light", Vector3(0, -0.45, 0), Color(0.78, 0.95, 0.82),
			1.1, 5.5, 0xFFFFF)
	light.omni_attenuation = 1.1
	_sound(root, "Hum", "lamp_hum", -20.0, 2.2, 9.0, Vector3.ZERO, true)
	_sound(root, "Crackle", "lamp_flicker", -8.0, 3.5, 18.0)
	return root


func _build_pickup() -> Node3D:
	var root: Node3D = _scripted("Pickup", "res://scenes/level/pickup.gd")
	var badge: Node3D = _pivot(root, "Badge", Vector3.ZERO)
	var card: MeshInstance3D = _quad(badge, "Card", Vector2(0.2, 0.26), Vector3(0, 0.015, 0), "badge")
	card.rotation_degrees.x = -90.0
	_box(badge, "Strap", Vector3(0.03, 0.01, 0.3), Vector3(0.06, 0.008, -0.24), "exit_door")
	var batteries: Node3D = _pivot(root, "Batteries", Vector3.ZERO)
	for i: int in 2:
		_box(batteries, "Cell", Vector3(0.06, 0.17, 0.06), Vector3(-0.05 + 0.1 * i, 0.085, 0),
				"battery")
	_interactable(root, "Interactable", Vector3(0.55, 0.4, 0.55), Vector3(0, 0.12, 0), "Pegar")
	return root


func _build_locker() -> Node3D:
	var root: Node3D = _scripted("HidingLocker", "res://scenes/level/hiding_spot.gd")
	var w: float = 0.8
	var h: float = 1.95
	var d: float = 0.62
	_box(root, "Back", Vector3(w, h, 0.03), Vector3(0, h * 0.5, -d * 0.5 + 0.015), "locker")
	_box(root, "Left", Vector3(0.03, h, d), Vector3(-w * 0.5, h * 0.5, 0), "locker")
	_box(root, "Right", Vector3(0.03, h, d), Vector3(w * 0.5, h * 0.5, 0), "locker")
	_box(root, "Top", Vector3(w, 0.03, d), Vector3(0, h, 0), "locker")
	var front: float = d * 0.5 - 0.02
	_box(root, "FrontLow", Vector3(w - 0.04, 1.3, 0.03), Vector3(0, 0.65, front), "locker")
	_box(root, "FrontHigh", Vector3(w - 0.04, 0.24, 0.03), Vector3(0, 1.82, front), "locker")
	_box(root, "Seam", Vector3(0.025, h, 0.035), Vector3(0, h * 0.5, front + 0.002), "plastic_dark")
	for i: int in 3:
		_box(root, "Slat", Vector3(w - 0.04, 0.035, 0.02), Vector3(0, 1.385 + 0.095 * i, front),
				"locker")
	_collider(root, "Body", Vector3(w, h, d), Vector3(0, h * 0.5, 0))
	_interactable(root, "Interactable", Vector3(w, h, d), Vector3(0, h * 0.5, 0.08),
			"Esconder no armário")
	_marker(root, "View", Vector3(0, 1.48, -0.08), 180.0)
	_marker(root, "Entrance", Vector3(0, 0.02, d * 0.5 + 0.55))
	_sound(root, "Sound", "locker", -4.0, 4.0, 16.0, Vector3(0, 1, 0))
	return root


func _desk_mesh(root: Node3D, width: float, material: String, layers: int) -> void:
	_box(root, "Top", Vector3(width, 0.04, 0.72), Vector3(0, 0.74, 0), material, layers)
	_box(root, "SideL", Vector3(0.04, 0.72, 0.68), Vector3(-width * 0.5 + 0.02, 0.36, 0),
			material, layers)
	_box(root, "SideR", Vector3(0.04, 0.72, 0.68), Vector3(width * 0.5 - 0.02, 0.36, 0),
			material, layers)
	_box(root, "Panel", Vector3(width - 0.08, 0.6, 0.03), Vector3(0, 0.42, -0.32), material, layers)


func _build_hiding_desk() -> Node3D:
	var root: Node3D = _scripted("HidingDesk", "res://scenes/level/hiding_spot.gd")
	_desk_mesh(root, 1.6, "wood", 1)
	_collider(root, "Body", Vector3(1.6, 0.76, 0.72), Vector3(0, 0.38, 0))
	_interactable(root, "Interactable", Vector3(1.5, 0.62, 0.8), Vector3(0, 0.34, 0.14),
			"Esconder embaixo da mesa")
	_marker(root, "View", Vector3(0, 0.5, -0.12), 180.0)
	_marker(root, "Entrance", Vector3(0, 0.02, 0.95))
	_sound(root, "Sound", "step_player_1", -2.0, 4.0, 14.0, Vector3(0, 0.4, 0))
	return root


func _build_elevator() -> Node3D:
	var root: Node3D = _scripted("Elevator", "res://scenes/level/elevator.gd")
	for side: int in [-1, 1]:
		var panel: Node3D = _pivot(root, "Left" if side < 0 else "Right", Vector3(0.35 * side, 0, 0))
		_box(panel, "Leaf", Vector3(0.7, DOOR_HEIGHT, 0.05), Vector3(0, DOOR_HEIGHT * 0.5, 0), "metal")
		_collider(panel, "Body", Vector3(0.7, DOOR_HEIGHT, 0.05), Vector3(0, DOOR_HEIGHT * 0.5, 0),
				LAYER_DOORS)
	# Cabin and doorway: the doors do not close with the player here.
	_area(root, "Cabin", Vector3(2.0, 2.0, 2.3), Vector3(0, 1.0, 0.95), 0, LAYER_PLAYER)
	_omni(root, "CabinLight", Vector3(0, 2.1, 0.8), Color(1.0, 0.86, 0.62), 2.2, 6.0,
			1 | L_CABIN | L_CORRIDOR)
	_sound(root, "Sound", "elevator", 4.0, 12.0, 60.0, Vector3(0, 1.5, 0))
	return root


func _build_exit() -> Node3D:
	var root: Node3D = _scripted("ExitDoor", "res://scenes/level/exit_door.gd")
	root.set(&"tuning", load("res://resources/tuning/slice.tres"))
	var hinge: Node3D = _pivot(root, "Hinge", Vector3(-DOOR_WIDTH * 0.5, 0, 0))
	var center: Vector3 = Vector3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0)
	var size: Vector3 = Vector3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.07)
	_box(hinge, "Leaf", size, center, "exit_door")
	_box(hinge, "Bar", Vector3(0.95, 0.07, 0.07), center + Vector3(0, -0.05, 0.07), "metal")
	_collider(hinge, "Body", size, center, LAYER_DOORS)
	_box(root, "ReaderBox", Vector3(0.16, 0.24, 0.06), Vector3(0.9, 1.2, 0.13), "reader")
	# The prompt covers door and reader: the player tries the door first.
	_interactable(root, "Reader", Vector3(1.8, 2.0, 0.3), Vector3(0.2, 1.0, 0.12), "Usar leitor")
	_omni(root.get_node("Reader"), "Light", Vector3(0.7, 0.25, 0.22), Color(1.0, 0.12, 0.08), 0.9, 1.6,
			1 | L_CORRIDOR)
	_quad(root, "Sign", Vector2(0.92, 0.46), Vector3(0, 2.45, 0.115), "exit_sign")
	_omni(root, "SignLight", Vector3(0, 2.2, 0.6), Color(0.25, 1.0, 0.5), 0.8, 4.5, 1 | L_CORRIDOR)
	_area(root, "EscapeZone", Vector3(1.6, 2.0, 1.0), Vector3(0, 1.0, -1.1), 0, LAYER_PLAYER)
	_sound(root, "Denied", "reader_denied", -2.0, 5.0, 24.0, Vector3(0.9, 1.2, 0.2))
	_sound(root, "Alarm", "reader_alarm", 0.0, 8.0, 45.0, Vector3(0.9, 1.2, 0.2))
	_sound(root, "Opened", "exit_open", 2.0, 8.0, 45.0, Vector3(0, 1.2, 0.2))
	return root


# --- The floor

func _build_region() -> NavigationRegion3D:
	var region: NavigationRegion3D = NavigationRegion3D.new()
	region.name = "Navigation"
	var navmesh: NavigationMesh = NavigationMesh.new()
	navmesh.cell_size = 0.1
	navmesh.cell_height = 0.1
	navmesh.agent_radius = 0.4
	navmesh.agent_height = 2.0
	navmesh.agent_max_climb = 0.2
	navmesh.region_min_size = 40.0
	navmesh.geometry_parsed_geometry_type = NavigationMesh.PARSED_GEOMETRY_STATIC_COLLIDERS
	navmesh.geometry_collision_mask = LAYER_WORLD
	region.navigation_mesh = navmesh

	_build_rooms(region)
	_furnish_corridor(_pivot(region, "CorridorProps", Vector3.ZERO))
	_furnish_cubicles(_pivot(region, "CubicleProps", Vector3.ZERO))
	_furnish_pantry(_pivot(region, "PantryProps", Vector3.ZERO))
	_furnish_meeting(_pivot(region, "MeetingProps", Vector3.ZERO))
	_furnish_office(_pivot(region, "OfficeProps", Vector3.ZERO))
	return region


func _build_rooms(parent: Node3D) -> void:
	_room(parent, "Corridor", CORRIDOR, L_CORRIDOR, "wall_corridor", "carpet", {
		"W": [Vector2(-4.5, 1.2), Vector2(-12.5, 1.2), Vector2(-21, 1.2)],
		"E": [Vector2(-6, 1.2), Vector2(-17.5, 1.2)],
		"N": [Vector2(0, 1.2)], "S": [Vector2(0, 1.4)]})
	_room(parent, "Cubicles", CUBICLES, L_CUBICLES, "wall_cubicles", "carpet", {
		"E": [Vector2(-4.5, 1.2), Vector2(-12.5, 1.2)]})
	_room(parent, "Pantry", PANTRY, L_PANTRY, "tile_wall", "tile", {
		"W": [Vector2(-6, 1.2)], "N": [Vector2(6.2, 1.2)]})
	_room(parent, "Meeting", MEETING, L_MEETING, "wall_meeting", "carpet", {
		"W": [Vector2(-17.5, 1.2)], "S": [Vector2(6.2, 1.2)]})
	_room(parent, "ManagerOffice", OFFICE, L_OFFICE, "wall_office", "wood_dark", {
		"E": [Vector2(-21, 1.2)]})
	_room(parent, "Stairs", STAIRS, L_STAIRS, "concrete", "concrete", {"S": [Vector2(0, 1.2)]})
	_room(parent, "Cabin", CABIN, L_CABIN, "metal", "metal", {"N": [Vector2(0, 1.4)]})


## Openings per side: x = centre along the wall, y = width. North is -Z.
func _room(parent: Node3D, id: String, rect: Rect2, layers: int, wall: String, floor_: String,
		openings: Dictionary) -> void:
	var room: Node3D = _pivot(parent, id, Vector3.ZERO)
	var mid: Vector2 = rect.get_center()
	# In pieces of up to 10 m: the Compatibility renderer limits the lights per mesh.
	var pieces: int = ceili(rect.size.y / 10.0)
	var depth: float = rect.size.y / pieces
	for i: int in pieces:
		var z: float = rect.position.y + depth * (i + 0.5)
		_box(room, "Floor", Vector3(rect.size.x, 0.1, depth), Vector3(mid.x, -0.05, z), floor_, layers)
		_box(room, "Ceiling", Vector3(rect.size.x, 0.1, depth), Vector3(mid.x, HEIGHT + 0.05, z),
				"ceiling", layers)
	# The collider goes a little beyond, under the doorways.
	_collider(room, "FloorBody", Vector3(rect.size.x + 0.2, 0.1, rect.size.y + 0.2),
			Vector3(mid.x, -0.05, mid.y))
	for side: String in ["W", "E", "N", "S"]:
		var holes: Array = openings.get(side, [])
		var vertical: bool = side == "W" or side == "E"
		var from: float = rect.position.y if vertical else rect.position.x
		var to: float = rect.end.y if vertical else rect.end.x
		var line: float = 0.0
		match side:
			"W":
				line = rect.position.x - WALL * 0.5
			"E":
				line = rect.end.x + WALL * 0.5
			"N":
				line = rect.position.y - WALL * 0.5
			"S":
				line = rect.end.y + WALL * 0.5
		var sorted: Array = holes.duplicate()
		sorted.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		var cursor: float = from
		for hole: Vector2 in sorted:
			_wall(room, side, vertical, line, cursor, hole.x - hole.y * 0.5, 0.0, HEIGHT, wall, layers)
			_wall(room, side + "Lintel", vertical, line, hole.x - hole.y * 0.5, hole.x + hole.y * 0.5,
					DOOR_HEIGHT, HEIGHT, wall, layers)
			var sill: Vector3 = Vector3(WALL, 0.1, hole.y) if vertical else Vector3(hole.y, 0.1, WALL)
			_box(room, side + "Sill", sill, Vector3(line, -0.05, hole.x) if vertical
					else Vector3(hole.x, -0.05, line), "wood_dark", layers)
			cursor = hole.x + hole.y * 0.5
		_wall(room, side, vertical, line, cursor, to, 0.0, HEIGHT, wall, layers)


func _wall(parent: Node3D, id: String, vertical: bool, line: float, from: float, to: float,
		bottom: float, top: float, material: String, layers: int) -> void:
	# Long walls in pieces, for the same light limit as the floors.
	var pieces: int = maxi(1, ceili((to - from) / 8.0))
	var length: float = (to - from) / pieces
	for i: int in pieces:
		var along: float = from + length * (i + 0.5)
		var y: float = (bottom + top) * 0.5
		if vertical:
			_solid(parent, "Wall" + id, Vector3(WALL, top - bottom, length), Vector3(line, y, along),
					material, layers)
		else:
			_solid(parent, "Wall" + id, Vector3(length, top - bottom, WALL), Vector3(along, y, line),
					material, layers)


func _lamp(parent: Node3D, position_: Vector3, condition: int, energy: float, room: int,
		yaw: float = 0.0) -> void:
	var lamp: Node3D = _instance(parent, "res://scenes/level/fluorescent_lamp.tscn", "Lamp",
			position_, yaw)
	lamp.set(&"condition", condition)
	lamp.set(&"energy", energy)
	lamp.set(&"lit_layers", 1 | room)
	lamp.set(&"random_seed", hash(position_))


func _desk(parent: Node3D, position_: Vector3, yaw: float, screen_on: bool, layers: int) -> void:
	var desk: Node3D = _pivot(parent, "Desk", position_, yaw)
	_desk_mesh(desk, 1.5, "wood", layers)
	_collider(desk, "Body", Vector3(1.5, 0.76, 0.72), Vector3(0, 0.38, 0))
	_monitor(desk, screen_on, layers)
	_box(desk, "Keyboard", Vector3(0.42, 0.03, 0.15), Vector3(0, 0.775, 0.2), "plastic_dark", layers)
	_chair(desk, Vector3(0.12, 0, 0.72), layers)


func _monitor(desk: Node3D, screen_on: bool, layers: int) -> void:
	_box(desk, "MonitorStand", Vector3(0.1, 0.14, 0.1), Vector3(0, 0.83, -0.12), "plastic_dark", layers)
	_box(desk, "MonitorCase", Vector3(0.56, 0.38, 0.05), Vector3(0, 1.06, -0.12), "plastic_dark", layers)
	_quad(desk, "Screen", Vector2(0.5, 0.32), Vector3(0, 1.06, -0.09),
			"screen" if screen_on else "screen_off", 0.0, layers)
	if screen_on:
		_omni(desk, "ScreenLight", Vector3(0, 1.06, 0.3), Color(0.45, 0.8, 0.75), 0.9, 2.8, 1 | layers)


## The chair collides only up to the seat's height, enough for the navmesh to go around it.
func _chair(parent: Node3D, position_: Vector3, layers: int, yaw: float = 0.0) -> void:
	var chair: Node3D = _pivot(parent, "Chair", position_, yaw)
	_box(chair, "Seat", Vector3(0.44, 0.08, 0.44), Vector3(0, 0.46, 0), "fabric_dark", layers)
	_box(chair, "Rest", Vector3(0.42, 0.5, 0.06), Vector3(0, 0.78, 0.2), "fabric_dark", layers)
	_box(chair, "Stem", Vector3(0.07, 0.42, 0.07), Vector3(0, 0.22, 0), "plastic_dark", layers)
	_box(chair, "Base", Vector3(0.4, 0.05, 0.4), Vector3(0, 0.03, 0), "plastic_dark", layers)
	_collider(chair, "Body", Vector3(0.4, 0.95, 0.4), Vector3(0, 0.475, 0.02))


func _plant(parent: Node3D, position_: Vector3, layers: int) -> void:
	var plant: Node3D = _pivot(parent, "Plant", position_)
	_box(plant, "Pot", Vector3(0.34, 0.36, 0.34), Vector3(0, 0.18, 0), "pot", layers)
	_box(plant, "LeavesLow", Vector3(0.5, 0.4, 0.5), Vector3(0, 0.62, 0), "plant", layers)
	_box(plant, "LeavesHigh", Vector3(0.32, 0.45, 0.32), Vector3(0.04, 1.0, 0.02), "plant", layers)
	_collider(plant, "Body", Vector3(0.4, 1.2, 0.4), Vector3(0, 0.6, 0))


func _furnish_corridor(p: Node3D) -> void:
	_lamp(p, Vector3(0, HEIGHT, -3), FluorescentLamp.Condition.FAULTY, 1.0, L_CORRIDOR)
	_lamp(p, Vector3(0, HEIGHT, -9.5), FluorescentLamp.Condition.STEADY, 0.8, L_CORRIDOR)
	_lamp(p, Vector3(0, HEIGHT, -15.5), FluorescentLamp.Condition.DEAD, 0.8, L_CORRIDOR)
	_lamp(p, Vector3(0, HEIGHT, -21), FluorescentLamp.Condition.FAULTY, 0.9, L_CORRIDOR)
	_lamp(p, Vector3(0, HEIGHT, -26), FluorescentLamp.Condition.DEAD, 0.8, L_CORRIDOR)
	_instance(p, "res://scenes/level/hiding_locker.tscn", "CorridorLocker", Vector3(1.18, 0, -24.5), -90)
	_plant(p, Vector3(-1.2, 0, -28.9), L_CORRIDOR)
	_plant(p, Vector3(1.22, 0, -0.5), L_CORRIDOR)
	var cooler: Node3D = _pivot(p, "WaterCooler", Vector3(-1.28, 0, -15.6), 90)
	_box(cooler, "Base", Vector3(0.36, 0.95, 0.34), Vector3(0, 0.475, 0), "plastic_light", L_CORRIDOR)
	_box(cooler, "Bottle", Vector3(0.27, 0.38, 0.27), Vector3(0, 1.14, 0), "water", L_CORRIDOR)
	_collider(cooler, "Body", Vector3(0.36, 1.3, 0.34), Vector3(0, 0.65, 0))
	var printer: Node3D = _pivot(p, "Printer", Vector3(1.2, 0, -11.6), -90)
	_box(printer, "Case", Vector3(0.7, 0.85, 0.5), Vector3(0, 0.425, 0), "plastic_light", L_CORRIDOR)
	_box(printer, "Lid", Vector3(0.66, 0.1, 0.46), Vector3(0, 0.92, 0), "plastic_dark", L_CORRIDOR)
	_box(printer, "Paper", Vector3(0.22, 0.02, 0.3), Vector3(0.1, 0.6, 0.32), "paper", L_CORRIDOR)
	_collider(printer, "Body", Vector3(0.7, 1.0, 0.5), Vector3(0, 0.5, 0))
	for z: float in [-8.4, -18.6]:
		_quad(p, "Poster", Vector2(0.7, 0.7), Vector3(-1.49, 1.55, z), "poster", 90, L_CORRIDOR)
	_quad(p, "Poster", Vector2(0.7, 0.7), Vector3(1.49, 1.55, -14.2), "poster", -90, L_CORRIDOR)
	for spot: Vector3 in [Vector3(-0.5, 0.006, -10.4), Vector3(0.4, 0.006, -12.2),
			Vector3(0.1, 0.006, -22.6)]:
		var sheet: MeshInstance3D = _box(p, "Sheet", Vector3(0.21, 0.004, 0.3), spot, "paper", L_CORRIDOR)
		sheet.rotation_degrees.y = spot.z * 40.0


func _furnish_cubicles(p: Node3D) -> void:
	var center_x: float = -6.7
	_solid(p, "Divider", Vector3(0.06, 1.35, 7.2), Vector3(center_x, 0.675, -8.2), "fabric", L_CUBICLES)
	for z: float in [-4.6, -6.4, -8.2, -10.0, -11.8]:
		_solid(p, "SideDivider", Vector3(2.5, 1.35, 0.06), Vector3(center_x, 0.675, z), "fabric",
				L_CUBICLES)
	var rows: Array[float] = [-5.5, -7.3, -9.1, -10.9]
	for i: int in rows.size():
		_desk(p, Vector3(center_x - 0.4, 0, rows[i]), -90, i == 1, L_CUBICLES)
		if i == 1:
			_instance(p, "res://scenes/level/hiding_desk.tscn", "CubicleHidingDesk",
					Vector3(center_x + 0.4, 0, rows[i]), 90)
		else:
			_desk(p, Vector3(center_x + 0.4, 0, rows[i]), 90, i == 3, L_CUBICLES)
	_desk(p, Vector3(-11.32, 0, -5.4), 90, false, L_CUBICLES)
	_desk(p, Vector3(-11.32, 0, -8.6), 90, false, L_CUBICLES)
	_desk(p, Vector3(-11.32, 0, -12.4), 90, true, L_CUBICLES)
	for i: int in 3:
		var cabinet: Vector3 = Vector3(-2.0, 0.65, -7.4 - i * 0.62)
		_solid(p, "Cabinet", Vector3(0.5, 1.3, 0.58), cabinet, "metal", L_CUBICLES)
	_plant(p, Vector3(-11.3, 0, -2.4), L_CUBICLES)
	_quad(p, "Whiteboard", Vector2(2.4, 1.1), Vector3(-6.7, 1.5, -14.98), "whiteboard", 0, L_CUBICLES)
	_quad(p, "Poster", Vector2(0.7, 0.7), Vector3(-9.0, 1.6, -2.01), "poster", 180, L_CUBICLES)
	_lamp(p, Vector3(-9.2, HEIGHT, -11), FluorescentLamp.Condition.FAULTY, 0.9, L_CUBICLES)
	_lamp(p, Vector3(-9.2, HEIGHT, -5), FluorescentLamp.Condition.DEAD, 0.8, L_CUBICLES)
	_lamp(p, Vector3(-3.9, HEIGHT, -5), FluorescentLamp.Condition.DEAD, 0.8, L_CUBICLES)
	_lamp(p, Vector3(-3.9, HEIGHT, -11.5), FluorescentLamp.Condition.STEADY, 0.55, L_CUBICLES)


func _furnish_pantry(p: Node3D) -> void:
	_solid(p, "Counter", Vector3(0.6, 0.92, 4.2), Vector3(7.88, 0.46, -5.4), "wood_dark", L_PANTRY)
	_box(p, "CounterTop", Vector3(0.64, 0.04, 4.24), Vector3(7.87, 0.94, -5.4), "plastic_light", L_PANTRY)
	_box(p, "Microwave", Vector3(0.38, 0.3, 0.5), Vector3(7.92, 1.11, -4.2), "plastic_dark", L_PANTRY)
	_box(p, "CoffeeMaker", Vector3(0.26, 0.38, 0.24), Vector3(7.95, 1.15, -6.4), "plastic_dark", L_PANTRY)
	_solid(p, "Fridge", Vector3(0.68, 1.8, 0.7), Vector3(7.84, 0.9, -8.6), "plastic_light", L_PANTRY)
	_solid(p, "Table", Vector3(1.1, 0.05, 1.1), Vector3(5.0, 0.74, -6.0), "wood", L_PANTRY)
	_solid(p, "TableLeg", Vector3(0.12, 0.72, 0.12), Vector3(5.0, 0.36, -6.0), "metal", L_PANTRY)
	_chair(p, Vector3(4.1, 0, -6.1), L_PANTRY, -95)
	_chair(p, Vector3(5.2, 0, -5.0), L_PANTRY, 10)
	var vending: Node3D = _pivot(p, "Vending", Vector3(3.0, 0, -3.42), 180)
	_box(vending, "Case", Vector3(1.0, 2.0, 0.76), Vector3(0, 1.0, 0), "vending", L_PANTRY)
	_collider(vending, "Body", Vector3(1.0, 2.0, 0.76), Vector3(0, 1.0, 0))
	_omni(vending, "Glow", Vector3(0, 1.2, 0.9), Color(1.0, 0.55, 0.4), 1.0, 4.5, 1 | L_PANTRY)
	_sound(vending, "Hum", "lamp_hum", -13.0, 2.5, 11.0, Vector3(0, 1, 0), true)
	_instance(p, "res://scenes/level/hiding_locker.tscn", "PantryLocker", Vector3(2.03, 0, -8.7), 90)
	_lamp(p, Vector3(5.6, HEIGHT, -7.4), FluorescentLamp.Condition.FAULTY, 0.7, L_PANTRY)
	var batteries: Node3D = _instance(p, "res://scenes/level/pickup.tscn", "PantryBatteries",
			Vector3(7.75, 0.96, -5.3))
	batteries.set(&"kind", Pickup.Kind.BATTERY)


func _furnish_meeting(p: Node3D) -> void:
	_solid(p, "Table", Vector3(1.4, 0.76, 4.2), Vector3(5.7, 0.38, -14.8), "wood_dark", L_MEETING)
	for z: float in [-13.4, -14.8, -16.2]:
		_chair(p, Vector3(4.6, 0, z), L_MEETING, -90 + (z + 14.8) * 12.0)
		_chair(p, Vector3(6.8, 0, z), L_MEETING, 90 - (z + 14.8) * 9.0)
	_box(p, "TvCase", Vector3(0.06, 1.05, 1.75), Vector3(9.66, 1.5, -14.8), "plastic_dark", L_MEETING)
	_quad(p, "TvScreen", Vector2(1.65, 0.95), Vector3(9.62, 1.5, -14.8), "screen", -90, L_MEETING)
	_omni(p, "TvLight", Vector3(8.9, 1.5, -14.8), Color(0.5, 0.75, 0.85), 1.1, 5.0, 1 | L_MEETING)
	_quad(p, "Whiteboard", Vector2(2.4, 1.1), Vector3(5.6, 1.5, -20.18), "whiteboard", 0, L_MEETING)
	_plant(p, Vector3(9.3, 0, -19.8), L_MEETING)
	_plant(p, Vector3(2.1, 0, -10.6), L_MEETING)
	_solid(p, "Sideboard", Vector3(1.6, 0.8, 0.42), Vector3(7.6, 0.4, -19.96), "wood", L_MEETING)
	_lamp(p, Vector3(4.0, HEIGHT, -18.4), FluorescentLamp.Condition.FAULTY, 0.7, L_MEETING)
	_lamp(p, Vector3(4.0, HEIGHT, -12.4), FluorescentLamp.Condition.DEAD, 0.7, L_MEETING)
	var batteries: Node3D = _instance(p, "res://scenes/level/pickup.tscn", "MeetingBatteries",
			Vector3(5.35, 0.77, -16.4))
	batteries.set(&"kind", Pickup.Kind.BATTERY)


func _furnish_office(p: Node3D) -> void:
	_instance(p, "res://scenes/level/hiding_desk.tscn", "ManagerHidingDesk", Vector3(-6.2, 0, -21), -90)
	var top: Node3D = _pivot(p, "DeskTop", Vector3(-6.2, 0, -21), -90)
	_box(top, "LampBase", Vector3(0.14, 0.03, 0.14), Vector3(0.62, 0.775, -0.1), "plastic_dark", L_OFFICE)
	_box(top, "LampStem", Vector3(0.03, 0.34, 0.03), Vector3(0.62, 0.94, -0.1), "plastic_dark", L_OFFICE)
	_box(top, "LampShade", Vector3(0.2, 0.12, 0.2), Vector3(0.62, 1.14, -0.1), "warm_bulb", L_OFFICE)
	_omni(top, "LampLight", Vector3(0.5, 1.2, 0.0), Color(1.0, 0.66, 0.34), 1.0, 4.2, 1 | L_OFFICE)
	_box(top, "Mug", Vector3(0.09, 0.11, 0.09), Vector3(-0.6, 0.815, 0.1), "paper", L_OFFICE)
	_solid(p, "Shelf", Vector3(0.36, 2.0, 2.6), Vector3(-8.5, 1.0, -19.0), "wood", L_OFFICE)
	_solid(p, "Sofa", Vector3(1.7, 0.42, 0.75), Vector3(-4.2, 0.21, -24.55), "fabric_dark", L_OFFICE)
	_box(p, "SofaBack", Vector3(1.7, 0.5, 0.18), Vector3(-4.2, 0.62, -24.88), "fabric_dark", L_OFFICE)
	_plant(p, Vector3(-2.1, 0, -17.4), L_OFFICE)
	_plant(p, Vector3(-8.3, 0, -24.6), L_OFFICE)
	_quad(p, "Poster", Vector2(1.0, 1.0), Vector3(-8.69, 1.6, -21.6), "poster", 90, L_OFFICE)
	_quad(p, "Poster", Vector2(0.8, 0.8), Vector3(-5.0, 1.6, -17.01), "poster", 180, L_OFFICE)
	_lamp(p, Vector3(-4.0, HEIGHT, -21), FluorescentLamp.Condition.DEAD, 0.7, L_OFFICE)
	_instance(p, "res://scenes/level/pickup.tscn", "Badge", Vector3(-6.05, 0.77, -20.95), 90)


func _place_door(parent: Node3D, id: String, position_: Vector3, yaw: float, degrees: float,
		open: bool) -> void:
	var door: Node3D = _instance(parent, "res://scenes/level/door.tscn", id, position_, yaw)
	door.set(&"open_degrees", degrees)
	door.set(&"starts_open", open)


func _place_actors(root: Node3D) -> void:
	var doors: Node3D = _pivot(root, "Doors", Vector3.ZERO)
	_place_door(doors, "CubiclesSouth", Vector3(-1.6, 0, -4.5), 90, 96, false)
	_place_door(doors, "CubiclesNorth", Vector3(-1.6, 0, -12.5), 90, 96, true)
	_place_door(doors, "Pantry", Vector3(1.6, 0, -6), 90, -96, false)
	_place_door(doors, "PantryMeeting", Vector3(6.2, 0, -10.1), 0, 96, true)
	_place_door(doors, "Meeting", Vector3(1.6, 0, -17.5), 90, -96, false)
	_place_door(doors, "ManagerOffice", Vector3(-1.6, 0, -21), 90, 96, false)
	_instance(root, "res://scenes/level/exit_door.tscn", "ExitDoor", Vector3(0, 0, -30.1))
	_instance(root, "res://scenes/level/elevator.tscn", "Elevator", Vector3(0, 0, 0.1))
	_omni(root, "StairsLight", Vector3(0, 2.2, -31.8), Color(0.6, 1.0, 0.75), 1.4, 5.0, 1 | L_STAIRS)

	var points: Node3D = _pivot(root, "PatrolPoints", Vector3.ZERO)
	for point: Vector3 in PATROL_POINTS:
		_marker(points, "Point", point)
	_marker(root, "ManagerEntry", Vector3(0, 0.02, 1.2))
	_marker(root, "TitleView", Vector3(0.35, 1.45, -4.2), 4.0)

	_instance(root, "res://scenes/player/player.tscn", "Player", Vector3(-10.2, 0.02, -12.4), 90)
	_instance(root, "res://scenes/manager/manager.tscn", "Manager", Vector3(0, 0.02, 1.2))

	var world: WorldEnvironment = WorldEnvironment.new()
	world.name = "WorldEnvironment"
	world.environment = load("res://resources/office_environment.tres") as Environment
	root.add_child(world)
	for spec: Array in [["Ambient", "ambient", -13.0], ["Heartbeat", "heartbeat", -40.0],
			["ChaseLoop", "chase_loop", -60.0], ["Phone", "phone_notify", -5.0],
			["Spotted", "sting_spotted", -5.0]]:
		var sound: AudioStreamPlayer = AudioStreamPlayer.new()
		sound.name = spec[0]
		sound.stream = load("res://assets/sounds/%s.wav" % spec[1]) as AudioStream
		sound.volume_db = spec[2]
		sound.autoplay = spec[0] == "Ambient"
		root.add_child(sound)
