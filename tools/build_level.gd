extends "res://tools/people_kit.gd"
## Builds the block geometry of the slice and saves it as scenes, with the navmesh already baked.
## Usage: godot --headless res://tools/build_level.tscn
## Everything here is layout; behaviour lives in the scripts of each scene. Helpers are in
## level_kit.gd and the characters in people_kit.gd.

const WALL: float = 0.1 ## Half wall: each closed room builds its own side.

## Rect2 on the XZ plane; north is -Z. The elevator is at the south end of the corridor and the
## exit at the north end; the badge is in the south-west room and the player starts in the north.
const FLOOR: Rect2 = Rect2(-12.0, -48.0, 21.0, 48.0)
const CORRIDOR_WEST: float = 5.8 ## East of it, the light wood of the main corridor.
const CORRIDOR_X: float = 7.4
const OFFICE: Rect2 = Rect2(-12.0, -8.0, 7.4, 8.0)
const PANTRY: Rect2 = Rect2(9.2, -41.0, 7.0, 7.4)
const MEETING: Rect2 = Rect2(9.2, -33.4, 7.0, 9.0)
const TREE: Rect2 = Rect2(9.2, -24.2, 7.0, 8.0)
const SMALL: Rect2 = Rect2(9.2, -16.0, 7.0, 7.0)
const SERVERS: Rect2 = Rect2(9.2, -8.0, 4.6, 5.4)
const STAIRS: Rect2 = Rect2(5.9, -51.0, 3.0, 2.8)
const CABIN: Rect2 = Rect2(6.4, 0.2, 2.0, 2.0)

## Render layers, so that lamps do not leak through solid walls (omni lights cast no shadows here).
## What is behind glass also receives the light of the open floor.
const L_OPEN: int = 1 << 1
const L_MEETING: int = 1 << 2
const L_TREE: int = 1 << 3
const L_SMALL: int = 1 << 4
const L_OFFICE: int = 1 << 5
const L_PANTRY: int = 1 << 6
const L_STAIRS: int = 1 << 7
const L_CABIN: int = 1 << 8
const L_SERVERS: int = 1 << 9
const L_GLASSED: int = L_OPEN | L_MEETING | L_TREE | L_SMALL

const DESK_WIDTH: float = 1.4
const DESK_DEPTH: float = 0.75
const DESK_HEIGHT: float = 0.76
const CREAM: Color = Color(1.0, 0.95, 0.82)
const DARK_METAL: Color = Color(0.2, 0.2, 0.22)
const CHAIR_BLACK: Color = Color(0.2, 0.2, 0.22)
## Beyond the fog; desks farther than this are not drawn.
const PROP_REACH: float = 21.0
const ROOM_REACH: float = 25.0
const DETAIL_REACH: float = 8.5 ## Farther than this, simpler desks and chairs.

## Double rows of shared desks: z, then the banks as [x of the west end, number of desks, slot of
## the plants]. The gaps alternate, so that crossing the floor means zigzagging.
const ROWS: Array[Array] = [
	[-12.0, [-10.6, 5, 2], [-2.0, 5, -1]],
	[-16.2, [-11.9, 6, 3], [-1.6, 4, -1]],
	[-20.4, [-10.4, 3, -1], [-4.2, 6, 4]],
	[-24.6, [-10.6, 6, 1], [-0.4, 4, 2]],
	[-28.8, [-11.9, 4, -1], [-4.3, 6, 2]],
	[-33.0, [-10.4, 5, 1], [-1.6, 4, -1]],
	[-37.2, [-10.6, 4, -1], [-3.0, 5, 1]],
	[-41.4, [-11.9, 5, 3], [-2.8, 5, 2]]]
## Slots with something of their own: "row bank slot side" (side +1 has the chair to the south).
const HIDING_SLOTS: Dictionary[String, String] = {
	"0 1 1 1": "DeskSouth", "3 0 4 -1": "DeskMiddle", "5 0 3 1": "DeskNorth"}
const SEATED_SLOTS: Dictionary[String, String] = {
	"6 0 3 -1": "hooded", "2 1 2 -1": "curly"}
## How far the seated ones are turned away from the desk, towards the aisle.
const SEATED_TURN: Dictionary[String, float] = {"hooded": 0.0, "curly": 62.0}
const OWN_SLOT: String = "7 0 1 1"
## Lit monitors; the value is the text, or empty for a screen of code.
const LIT_SLOTS: Dictionary[String, String] = {
	"7 0 1 1": "{deploy_system}\nERRO 500", "6 0 3 -1": "{expenses}\nREJEITADO\nsem nota",
	"2 1 2 -1": "{meetings}\n aceitar?\n > SIM\n conflito\n remarcando\n",
	"4 1 4 1": "{expenses}\n1 pendência", "1 0 1 1": "", "5 1 1 -1": "{projects}\natrasado",
	"3 1 1 1": "", "0 0 0 -1": "{meetings}\n9 não lidas"}
const LOOP_SLOT: String = "2 1 2 -1" ## Its text rolls without end.
const EXPENSE_SLOT: String = "6 0 3 -1" ## Where the rejected report waits for its receipt.
const LIGHT_SLOTS: Array[String] = ["7 0 1 1", "6 0 3 -1", "2 1 2 -1", "1 0 1 1"]

const PATROL_POINTS: Array[Vector3] = [
	Vector3(7.4, 0, -3), Vector3(7.4, 0, -13), Vector3(7.4, 0, -22), Vector3(7.4, 0, -31),
	Vector3(7.4, 0, -40), Vector3(7.0, 0, -45.6),
	Vector3(0.5, 0, -5.4), Vector3(-7.5, 0, -9.6), Vector3(1.0, 0, -14.1), Vector3(-9.0, 0, -14.1),
	Vector3(-4.6, 0, -18.3), Vector3(-9.6, 0, -22.5), Vector3(2.0, 0, -22.5), Vector3(-6.0, 0, -26.7),
	Vector3(1.0, 0, -30.9), Vector3(-9.0, 0, -30.9), Vector3(-3.8, 0, -35.1), Vector3(-8.0, 0, -39.3),
	Vector3(2.0, 0, -39.3), Vector3(-6.5, 0, -45.6), Vector3(1.5, 0, -45.6),
	Vector3(-6.4, 0, -5.4), Vector3(10.4, 0, -40), Vector3(13.6, 0, -34.9),
	Vector3(10.6, 0, -25.6), Vector3(14.9, 0, -32), Vector3(11.0, 0, -22.4), Vector3(11.0, 0, -14.6),
	Vector3(11.2, 0, -4.6)]

## Wall phones: position and yaw. Spread out, so that there is one within reach of every route.
const PHONES: Array[Array] = [
	[Vector3(0.1, 0, -48.0), 0.0], [Vector3(8.99, 0, -36.15), -90.0], [Vector3(5.79, 0, -20.4), 90.0],
	[Vector3(-5.61, 0, -20.4), 90.0], [Vector3(8.99, 0, -8.6), -90.0]]
## Loudspeakers from where a colleague may call the Manager.
const SPEAKERS: Array[Vector3] = [
	Vector3(0.6, 0, -4.6), Vector3(-9.0, 0, -14.1), Vector3(-9.0, 0, -30.9), Vector3(11.0, 0, -14.6),
	Vector3(-6.5, 0, -45.6)]
## Where each saved colleague waits, beside the exit and out of the way: position and yaw.
const WAITING: Array[Array] = [
	[Vector3(5.75, 0, -46.9), -80.0], [Vector3(8.55, 0, -44.9), 70.0], [Vector3(8.55, 0, -46.3), 95.0]]
## Where the player starts over after each of the three: position and yaw.
const RESTARTS: Array[Array] = [
	[Vector3(-5.7, 0.02, -39.3), 180.0], [Vector3(-0.6, 0.02, -5.2), 180.0],
	[Vector3(7.7, 0.02, -29.6), -90.0]]

## Under each ordinary desk there is room for the rescued coworker. Filled by _furnish_rows.
var _covers: PackedVector3Array = PackedVector3Array()
var _cover_yaws: PackedFloat32Array = PackedFloat32Array()


func _ready() -> void:
	_make_materials()
	_save(_build_manager_body(), "res://scenes/manager/manager_body.tscn")
	_save_coworkers()
	_save(_build_door(), "res://scenes/level/door.tscn")
	_save(_build_panel_lamp(), "res://scenes/level/fluorescent_lamp.tscn")
	_save(_build_strip_lamp(), "res://scenes/level/strip_lamp.tscn")
	_save(_build_pickup(), "res://scenes/level/pickup.tscn")
	_save(_build_locker(), "res://scenes/level/hiding_locker.tscn")
	_save(_build_hiding_desk(), "res://scenes/level/hiding_desk.tscn")
	_save(_build_elevator(), "res://scenes/level/elevator.tscn")
	_save(_build_exit(), "res://scenes/level/exit_door.tscn")
	_save(_build_christmas_tree(), "res://scenes/level/christmas_tree.tscn")
	_save(_build_terminal(), "res://scenes/level/rollback_terminal.tscn")
	_save(_build_rack(), "res://scenes/level/server_rack.tscn")
	_save(_build_totem(), "res://scenes/level/renewal_totem.tscn")
	_save(_build_panel(), "res://scenes/level/meeting_panel.tscn")
	_save(_build_phone(), "res://scenes/level/extension_phone.tscn")
	# Only the static geometry enters the tree to be baked: the scripts of player, Manager and
	# texts must not run here, or their runtime state would be saved with the scene.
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
	_place_texts(_pivot(level, "Texts", Vector3.ZERO))
	_place_colleagues(level)
	_save(level, "res://scenes/level/office.tscn")
	get_tree().quit(0)


# --- Pieces with behaviour

func _build_door() -> Node3D:
	var root: Node3D = _scripted("Door", "res://scenes/level/door.gd")
	var hinge: Node3D = _pivot(root, "Hinge", Vector3(-DOOR_WIDTH * 0.5, 0, 0))
	var center: Vector3 = Vector3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0)
	var size: Vector3 = Vector3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.05)
	_box(hinge, "Leaf", size, center, "door")
	_collider(hinge, "Body", size, center, LAYER_DOORS)
	_interactable(hinge, "Handle", Vector3(DOOR_WIDTH, DOOR_HEIGHT, 0.22), center, "Abrir porta")
	# Lit on both faces while a colleague can hold this door.
	_shape_mesh(hinge, "Mark", [
		_block(Vector3(0.34, 0.16, 0.075), center + Vector3(0, 0.62, 0), Color(0.3, 1.0, 0.45), "bulb")])
	_area(root, "Doorway", Vector3(DOOR_WIDTH, 2.0, 0.5), Vector3(0, 1.0, 0), 0,
			LAYER_PLAYER | LAYER_MANAGER)
	_sound(root, "OpenSound", "door_open", 0.0, 5.0, 26.0, Vector3(0, 1.1, 0))
	_sound(root, "CloseSound", "door_close", 0.0, 6.0, 28.0, Vector3(0, 1.1, 0))
	_sound(root, "LockedSound", "door_locked", 0.0, 4.0, 14.0, Vector3(0, 1.1, 0))
	_sound(root, "HeldSound", "door_held", 3.0, 7.0, 32.0, Vector3(0, 1.1, 0))
	return root


func _build_panel_lamp() -> Node3D:
	return _lamp_scene("FluorescentLamp", Vector3(1.24, 0.05, 0.64), Vector3(1.12, 0.03, 0.52), 5.5)


## A stretch of the continuous LED line above the corridor.
func _build_strip_lamp() -> Node3D:
	return _lamp_scene("StripLamp", Vector3(0.2, 0.05, 6.0), Vector3(0.12, 0.03, 5.98), 6.0)


func _lamp_scene(id: String, frame: Vector3, tube: Vector3, reach: float) -> Node3D:
	var root: Node3D = _scripted(id, "res://scenes/level/fluorescent_lamp.gd")
	_box(root, "Fixture", frame, Vector3(0, -frame.y * 0.5, 0), "plastic_light")
	_box(root, "Tube", tube, Vector3(0, -frame.y - 0.005, 0), "tube")
	var light: OmniLight3D = _omni(root, "Light", Vector3(0, -0.45, 0), Color(0.78, 0.92, 0.9),
			1.1, reach, 0xFFFFF)
	light.omni_attenuation = 1.1
	_sound(root, "Hum", "lamp_hum", -20.0, 2.2, 9.0, Vector3.ZERO, true)
	_sound(root, "Crackle", "lamp_flicker", -8.0, 3.5, 18.0)
	return root


func _build_pickup() -> Node3D:
	var root: Node3D = _scripted("Pickup", "res://scenes/level/pickup.gd")
	var badge: Node3D = _pivot(root, "Badge", Vector3.ZERO)
	var card: MeshInstance3D = _quad(badge, "Card", Vector2(0.2, 0.26), Vector3(0, 0.015, 0), "badge")
	card.rotation_degrees.x = -90.0
	_shape_mesh(badge, "Strap", [
		_block(Vector3(0.03, 0.01, 0.3), Vector3(0.06, 0.008, -0.24), LANYARD),
		_block(Vector3(0.03, 0.01, 0.3), Vector3(-0.04, 0.008, -0.25), LANYARD, "paint",
				Vector3(0, 24, 0))])
	var batteries: Node3D = _pivot(root, "Batteries", Vector3.ZERO)
	for i: int in 2:
		_box(batteries, "Cell", Vector3(0.06, 0.17, 0.06), Vector3(-0.05 + 0.1 * i, 0.085, 0),
				"battery")
	var ink: Color = Color(0.3, 0.3, 0.34)
	var slip: Array[Dictionary] = [
		_block(Vector3(0.2, 0.012, 0.42), Vector3(0, 0.02, 0), Color.WHITE, "receipt", Vector3(3, 0, 0))]
	for i: int in 5:
		slip.append(_block(Vector3(0.14 if i % 2 == 0 else 0.1, 0.004, 0.02),
				Vector3(0, 0.03 - 0.0037 * (i - 2), -0.14 + 0.07 * i), ink))
	_shape_mesh(root, "Receipt", slip)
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
	# The whole front is one leaf: the Manager opens it when he looks inside.
	var leaf: Node3D = _pivot(root, "Front", Vector3(-w * 0.5 + 0.02, 0, front))
	var middle: float = w * 0.5 - 0.02
	_box(leaf, "FrontLow", Vector3(w - 0.04, 1.3, 0.03), Vector3(middle, 0.65, 0), "locker")
	_box(leaf, "FrontHigh", Vector3(w - 0.04, 0.24, 0.03), Vector3(middle, 1.82, 0), "locker")
	_box(leaf, "Seam", Vector3(0.025, h, 0.035), Vector3(middle, h * 0.5, 0.002), "plastic_dark")
	for i: int in 3:
		_box(leaf, "Slat", Vector3(w - 0.04, 0.035, 0.02), Vector3(middle, 1.385 + 0.095 * i, 0),
				"locker")
	_collider(root, "Body", Vector3(w, h, d), Vector3(0, h * 0.5, 0))
	_interactable(root, "Interactable", Vector3(w, h, d), Vector3(0, h * 0.5, 0.08),
			"Esconder no armário")
	_marker(root, "View", Vector3(0, 1.48, -0.08), 180.0)
	_marker(root, "Entrance", Vector3(0, 0.02, d * 0.5 + 0.55))
	_sound(root, "Sound", "locker", -4.0, 4.0, 16.0, Vector3(0, 1, 0))
	return root


func _build_hiding_desk() -> Node3D:
	var root: Node3D = _scripted("HidingDesk", "res://scenes/level/hiding_spot.gd")
	_shape_mesh(root, "Desk", _desk_parts(false))
	_collider(root, "Body", Vector3(DESK_WIDTH, DESK_HEIGHT, 0.72), Vector3(0, DESK_HEIGHT * 0.5, 0))
	_interactable(root, "Interactable", Vector3(DESK_WIDTH - 0.1, 0.62, 0.8), Vector3(0, 0.34, 0.14),
			"Esconder embaixo da mesa")
	_marker(root, "View", Vector3(0, 0.5, -0.12), 180.0)
	_marker(root, "Entrance", Vector3(0, 0.02, 0.95))
	_sound(root, "Sound", "step_player_1", -2.0, 4.0, 14.0, Vector3(0, 0.4, 0))
	return root


## A console on a narrow table; whoever uses it has the back to the door.
func _build_terminal() -> Node3D:
	var root: Node3D = _scripted("RollbackTerminal", "res://scenes/level/rollback_terminal.gd")
	root.set(&"tuning", load("res://resources/tuning/slice.tres"))
	_shape_mesh(root, "Console", [
		_block(Vector3(1.0, 0.05, 0.5), Vector3(0, 0.92, 0), DARK_METAL),
		_block(Vector3(0.06, 0.9, 0.4), Vector3(-0.45, 0.45, 0), DARK_METAL),
		_block(Vector3(0.06, 0.9, 0.4), Vector3(0.45, 0.45, 0), DARK_METAL),
		_block(Vector3(0.94, 0.62, 0.06), Vector3(0, 1.32, -0.18), CHAIR_BLACK),
		_block(Vector3(0.46, 0.025, 0.16), Vector3(0, 0.957, 0.12), Color(0.5, 0.5, 0.48))])
	_quad(root, "Glass", Vector2(0.86, 0.54), Vector3(0, 1.32, -0.146), "screen_blank")
	_text(root, "Screen", "", Vector3(-0.38, 1.55, -0.138), 0.0, 0.0115, Color(0.55, 1.0, 0.65))
	_collider(root, "Body", Vector3(1.0, 1.6, 0.5), Vector3(0, 0.8, 0))
	var use: Area3D = _area(root, "Use", Vector3(1.0, 1.0, 0.7), Vector3(0, 1.2, 0.05), LAYER_INTERACT, 0)
	use.monitoring = false
	use.set_script(load("res://scenes/level/hold_interactable.gd"))
	use.set(&"label", "rollback do {deploy_system}")
	_omni(root, "Light", Vector3(0, 1.4, 0.5), Color(0.5, 1.0, 0.7), 1.1, 3.2, 1 | L_SERVERS)
	_sound(root, "Typing", "typing", -6.0, 3.0, 9.0, Vector3(0, 1, 0))
	_sound(root, "Done", "rollback_done", 6.0, 12.0, 50.0, Vector3(0, 1, 0))
	_sound(root, "Denied", "reader_denied", -4.0, 4.0, 14.0, Vector3(0, 1, 0))
	return root


## Cabinet full of small lights that take turns.
func _build_rack() -> Node3D:
	var root: Node3D = _scripted("ServerRack", "res://scenes/level/tree_lights.gd")
	root.set(&"swap_seconds", 0.37)
	root.set(&"energy", 0.8)
	var parts: Array[Dictionary] = [
		_block(Vector3(0.7, 2.0, 0.7), Vector3(0, 1.0, 0), Color(0.1, 0.1, 0.12))]
	for i: int in 11:
		parts.append(_block(Vector3(0.6, 0.12, 0.02), Vector3(0, 0.22 + 0.16 * i, 0.355),
				Color(0.24, 0.25, 0.28)))
	_shape_mesh(root, "Case", parts)
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 404
	for id: String in ["StringA", "StringB"]:
		var leds: Array[Dictionary] = []
		for i: int in 26:
			var colors: Array[Color] = [Color(0.3, 1.0, 0.4), Color(0.3, 1.0, 0.4), Color(0.3, 0.6, 1.0),
					Color(1.0, 0.5, 0.1)]
			leds.append(_block(Vector3(0.03, 0.03, 0.02), Vector3(-0.26 + 0.06 * rng.randi_range(0, 9),
					0.22 + 0.16 * rng.randi_range(0, 10), 0.37), colors[rng.randi_range(0, 3)], "bulb"))
		_shape_mesh(root, id, leds)
	_collider(root, "Body", Vector3(0.7, 2.0, 0.7), Vector3(0, 1.0, 0))
	_omni(root, "Light", Vector3(0, 1.2, 0.8), Color(0.35, 0.75, 1.0), 0.8, 3.5, 1 | L_SERVERS)
	return root


## The kiosk of the access system: a post with a tilted screen, used from the open side (+Z).
func _build_totem() -> Node3D:
	var root: Node3D = _scripted("RenewalTotem", "res://scenes/level/renewal_totem.gd")
	root.set(&"tuning", load("res://resources/tuning/colleagues.tres"))
	_shape_mesh(root, "Case", [
		_block(Vector3(0.5, 0.05, 0.36), Vector3(0, 0.025, 0), DARK_METAL),
		_block(Vector3(0.2, 0.95, 0.12), Vector3(0, 0.5, -0.04), Color(0.72, 0.72, 0.7)),
		_block(Vector3(0.66, 0.6, 0.08), Vector3(0, 1.26, -0.04), CHAIR_BLACK),
		_block(Vector3(0.14, 0.03, 0.12), Vector3(0.16, 0.93, 0.05), Color(0.2, 0.45, 0.95))])
	_quad(root, "Glass", Vector2(0.58, 0.52), Vector3(0, 1.26, 0.004), "screen_blank")
	_text(root, "Screen", "", Vector3(-0.26, 1.49, 0.012), 0.0, 0.0085, Color(1.0, 0.85, 0.6))
	_collider(root, "Body", Vector3(0.6, 1.5, 0.3), Vector3(0, 0.75, -0.02))
	var use: Area3D = _area(root, "Use", Vector3(0.8, 1.1, 0.5), Vector3(0, 1.2, 0.05), LAYER_INTERACT, 0)
	use.monitoring = false
	use.set_script(load("res://scenes/level/renewal_hold.gd"))
	use.set(&"label", "renovar {coworker_3}")
	_omni(root, "Light", Vector3(0, 1.4, 0.5), Color(1.0, 0.72, 0.4), 0.9, 2.6, 1 | L_OPEN)
	_sound(root, "Busy", "totem_busy", -8.0, 3.0, 12.0, Vector3(0, 1.2, 0))
	_sound(root, "Signed", "totem_step", 2.0, 6.0, 28.0, Vector3(0, 1.2, 0))
	_sound(root, "Denied", "reader_denied", -4.0, 4.0, 14.0, Vector3(0, 1.2, 0))
	return root


## Three switches in a row on a wall box, each with its lamp. Facing +Z.
func _build_panel() -> Node3D:
	var root: Node3D = _scripted("MeetingPanel", "res://scenes/level/meeting_panel.gd")
	var parts: Array[Dictionary] = [
		_block(Vector3(0.86, 0.5, 0.07), Vector3(0, 1.45, 0.035), Color(0.62, 0.62, 0.6))]
	for i: int in 3:
		var x: float = -0.27 + 0.27 * i
		parts.append(_block(Vector3(0.2, 0.3, 0.02), Vector3(x, 1.4, 0.08), DARK_METAL))
		parts.append(_block(Vector3(0.09, 0.14, 0.04), Vector3(x, 1.42, 0.1), Color(0.85, 0.85, 0.8)))
	_shape_mesh(root, "Box", parts)
	for i: int in 3:
		var x: float = -0.27 + 0.27 * i
		_shape_mesh(root, "Lamp%d" % (i + 1), [
			_block(Vector3(0.09, 0.05, 0.03), Vector3(x, 1.62, 0.085), Color(1.0, 0.25, 0.15), "bulb")])
		_interactable(root, "Switch%d" % (i + 1), Vector3(0.26, 0.6, 0.2), Vector3(x, 1.45, 0.1), "Desligar")
	_text(root, "Label", "{meetings}", Vector3(0, 1.78, 0.03), 0.0, 0.012, Color(0.95, 0.9, 0.7), true)
	_sound(root, "Click", "switch_off", 0.0, 5.0, 24.0, Vector3(0, 1.4, 0))
	_sound(root, "PowerDown", "meeting_off", 6.0, 12.0, 55.0, Vector3(0, 1.4, 0))
	_sound(root, "Denied", "reader_denied", -4.0, 4.0, 14.0, Vector3(0, 1.4, 0))
	return root


## Red wall phone. Facing +Z.
func _build_phone() -> Node3D:
	var root: Node3D = _scripted("ExtensionPhone", "res://scenes/level/extension_phone.gd")
	var red: Color = Color(0.75, 0.13, 0.1)
	_shape_mesh(root, "Case", [
		_block(Vector3(0.24, 0.34, 0.07), Vector3(0, 1.4, 0.035), red),
		_block(Vector3(0.07, 0.3, 0.06), Vector3(-0.07, 1.4, 0.1), red.darkened(0.35)),
		_block(Vector3(0.09, 0.07, 0.08), Vector3(-0.07, 1.52, 0.1), red.darkened(0.35)),
		_block(Vector3(0.09, 0.07, 0.08), Vector3(-0.07, 1.28, 0.1), red.darkened(0.35)),
		_block(Vector3(0.09, 0.14, 0.02), Vector3(0.06, 1.35, 0.075), Color(0.88, 0.86, 0.8))])
	_shape_mesh(root, "Lamp", [
		_block(Vector3(0.09, 0.06, 0.05), Vector3(0.05, 1.52, 0.085), Color(0.35, 1.0, 0.45), "bulb")])
	_interactable(root, "Use", Vector3(0.45, 0.6, 0.3), Vector3(0, 1.4, 0.1), "Ramal mudo")
	_sound(root, "Call", "phone_call", -2.0, 3.0, 12.0, Vector3(0, 1.4, 0))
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
			1 | L_CABIN | L_OPEN)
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
			1 | L_OPEN)
	_quad(root, "Sign", Vector2(1.16, 0.46), Vector3(0, 2.45, 0.115), "exit_sign")
	_omni(root, "SignLight", Vector3(0, 2.2, 0.6), Color(1.0, 0.2, 0.14), 0.9, 4.5, 1 | L_OPEN)
	_text(root, "ReaderName", "{access}", Vector3(0.95, 1.42, 0.13), 0.0, 0.011,
			Color(0.9, 0.9, 0.85), true)
	_area(root, "EscapeZone", Vector3(1.6, 2.0, 1.0), Vector3(0, 1.0, -1.1), 0, LAYER_PLAYER)
	# Where the Manager has to come to let anybody out.
	_area(root, "ApprovalZone", Vector3(2.6, 2.0, 1.8), Vector3(0, 1.0, 1.0), 0, LAYER_MANAGER)
	_sound(root, "Denied", "reader_denied", -2.0, 5.0, 24.0, Vector3(0.9, 1.2, 0.2))
	_sound(root, "Alarm", "reader_alarm", 0.0, 8.0, 45.0, Vector3(0.9, 1.2, 0.2))
	_sound(root, "Opened", "exit_open", 2.0, 8.0, 45.0, Vector3(0, 1.2, 0.2))
	return root


func _build_christmas_tree() -> Node3D:
	var root: Node3D = _scripted("ChristmasTree", "res://scenes/level/tree_lights.gd")
	var green: Color = Color(0.2, 0.5, 0.26)
	var parts: Array[Dictionary] = [
		_block(Vector3(0.16, 0.4, 0.16), Vector3(0, 0.2, 0), Color(0.36, 0.24, 0.15))]
	var tiers: Array[Vector3] = [Vector3(0.85, 0.3, 0.9), Vector3(0.66, 0.85, 0.75),
			Vector3(0.44, 1.35, 0.65)]
	for tier: Vector3 in tiers: # radius, bottom, height
		var cone: CylinderMesh = CylinderMesh.new()
		cone.top_radius = tier.x * 0.12
		cone.bottom_radius = tier.x
		cone.height = tier.z
		cone.radial_segments = 7
		cone.rings = 1
		parts.append(_part(cone, Transform3D(Basis(Vector3.UP, tier.x), Vector3(0, tier.y + tier.z * 0.5,
				0)), "paint", green))
	_shape_mesh(root, "Tree", parts)
	_shape_mesh(root, "Star", [
		_block(Vector3(0.17, 0.17, 0.05), Vector3(0, 2.06, 0), Color(1.0, 0.85, 0.3), "warm_bulb"),
		_block(Vector3(0.17, 0.17, 0.05), Vector3(0, 2.06, 0), Color(1.0, 0.85, 0.3), "warm_bulb",
				Vector3(0, 0, 45))])
	var colors: Array[Color] = [Color(1.0, 0.75, 0.3), Color(1.0, 0.25, 0.15), Color(1.0, 0.8, 0.4),
			Color(0.35, 0.9, 0.4)]
	var strings: Array[Array] = [[], []]
	for i: int in 54:
		var t: float = float(i) / 54.0
		var y: float = 0.42 + 1.5 * t
		var radius: float = 0.0
		for tier: Vector3 in tiers:
			if y >= tier.y and y <= tier.y + tier.z:
				radius = maxf(radius, tier.x * lerpf(1.0, 0.12, (y - tier.y) / tier.z))
		var turn: float = t * TAU * 6.5
		strings[i % 2].append(_block(Vector3(0.075, 0.075, 0.075), Vector3(cos(turn) * radius, y,
				sin(turn) * radius), colors[(i / 2) % colors.size()], "bulb"))
	for i: int in 2:
		var bulbs: Array[Dictionary] = []
		bulbs.assign(strings[i])
		_shape_mesh(root, "StringA" if i == 0 else "StringB", bulbs)
	_collider(root, "Body", Vector3(1.0, 2.0, 1.0), Vector3(0, 1.0, 0))
	_omni(root, "Light", Vector3(-0.9, 1.5, 0.5), Color(1.0, 0.62, 0.28), 1.9, 7.5,
			1 | L_TREE | L_OPEN)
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
	navmesh.geometry_collision_mask = LAYER_WORLD | LAYER_GLASS
	region.navigation_mesh = navmesh

	_build_open_floor(_pivot(region, "OpenFloor", Vector3.ZERO))
	_build_rooms(region)
	_furnish_rows(_pivot(region, "Desks", Vector3.ZERO))
	_furnish_open_floor(_pivot(region, "FloorProps", Vector3.ZERO))
	_furnish_corridor(_pivot(region, "CorridorProps", Vector3.ZERO))
	_furnish_pantry(_pivot(region, "PantryProps", Vector3.ZERO))
	_furnish_meeting(_pivot(region, "MeetingProps", Vector3.ZERO))
	_furnish_tree_room(_pivot(region, "TreeRoomProps", Vector3.ZERO))
	_furnish_small_room(_pivot(region, "SmallRoomProps", Vector3.ZERO))
	_furnish_servers(_pivot(region, "ServerProps", Vector3.ZERO))
	_furnish_office(_pivot(region, "ManagerRoomProps", Vector3.ZERO))
	for room: Array in [["Pantry", L_PANTRY], ["Meeting", L_MEETING], ["TreeRoom", L_TREE],
			["SmallRoom", L_SMALL], ["Servers", L_SERVERS], ["ManagerOffice", L_OFFICE], ["Stairs", L_STAIRS], ["Cabin", L_CABIN],
			["PantryProps", L_PANTRY], ["MeetingProps", L_MEETING], ["TreeRoomProps", L_TREE],
			["SmallRoomProps", L_SMALL], ["ServerProps", L_SERVERS], ["ManagerRoomProps", L_OFFICE]]:
		_fuse(region.get_node(room[0] as String) as Node3D, room[1] as int, ROOM_REACH)
	return region


## The open floor's own shell. In tiles of about 8 m: the renderer limits the lights per mesh.
func _build_open_floor(p: Node3D) -> void:
	for i: int in 6:
		var z: float = -48.0 + 8.0 * i
		_slab(p, "Wood", Rect2(CORRIDOR_WEST, z, FLOOR.end.x - CORRIDOR_WEST, 8), 0.0, "planks", L_OPEN)
		_slab(p, "Ceiling", Rect2(CORRIDOR_WEST, z, FLOOR.end.x - CORRIDOR_WEST, 8), HEIGHT, "ceiling",
				L_OPEN, true)
		var wests: Array[Rect2] = [Rect2(-12, z, 8.9, 8), Rect2(-3.1, z, 8.9, 8)]
		if i == 5:
			wests = [Rect2(OFFICE.end.x, z, CORRIDOR_WEST - OFFICE.end.x, 8)]
		for rect: Rect2 in wests:
			_slab(p, "Carpet", rect, 0.0, "carpet", L_OPEN)
			_slab(p, "Ceiling", rect, HEIGHT, "ceiling", L_OPEN, true)
	_collider(p, "FloorBody", Vector3(21.2, 0.1, 48.2), Vector3(-1.5, -0.05, -24.0))

	_wall(p, "Windows", true, -12.05, -48.0, -8.0, 0.0, HEIGHT, "night_window", L_OPEN)
	# North: the wood with the company's sign, the white wall with the discs, the exit.
	_wall(p, "North", false, -48.05, -12.0, 6.8, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "North", false, -48.05, 8.0, 9.0, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "NorthLintel", false, -48.05, 6.8, 8.0, DOOR_HEIGHT, HEIGHT, "wall_white", L_OPEN)
	_box(p, "Panelling", Vector3(7.6, HEIGHT, 0.06), Vector3(-5.2, HEIGHT * 0.5, -47.97), "panelling",
			L_OPEN)
	# South: the big screen and the elevator.
	_wall(p, "South", false, 0.05, OFFICE.end.x, 6.7, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "South", false, 0.05, 8.1, 9.0, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "SouthLintel", false, 0.05, 6.7, 8.1, DOOR_HEIGHT, HEIGHT, "wall_white", L_OPEN)
	# East: solid where the rooms are closed; the glass belongs to the rooms.
	_wall(p, "East", true, 9.05, -48.0, -37.9, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "EastLintel", true, 9.05, -37.9, -36.7, DOOR_HEIGHT, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "East", true, 9.05, -36.7, -33.4, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "East", true, 9.05, -24.42, -24.18, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "East", true, 9.05, -16.22, -15.98, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "East", true, 9.05, -9.0, -4.2, 0.0, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "EastLintel", true, 9.05, -4.2, -3.0, DOOR_HEIGHT, HEIGHT, "wall_white", L_OPEN)
	_wall(p, "East", true, 9.05, -3.0, 0.0, 0.0, HEIGHT, "wall_white", L_OPEN)


func _build_rooms(parent: Node3D) -> void:
	_room(parent, "Pantry", PANTRY, L_PANTRY, "tile_wall", "tile", "", {
		"W": [Vector2(-37.3, 1.2)], "S": [Vector2(13.5, 1.2)]})
	_room(parent, "Meeting", MEETING, L_MEETING, "wall_meeting", "carpet", "W", {
		"W": [Vector2(-26.2, 1.2)], "N": [Vector2(13.5, 1.2)], "S": [Vector2(14.6, 1.2)]})
	_room(parent, "TreeRoom", TREE, L_TREE, "wall_meeting", "carpet", "W", {
		"W": [Vector2(-17.8, 1.2)], "N": [Vector2(14.6, 1.2)]})
	_room(parent, "SmallRoom", SMALL, L_SMALL, "wall_meeting", "carpet", "W", {
		"W": [Vector2(-14.4, 1.2)]})
	_room(parent, "Servers", SERVERS, L_SERVERS, "concrete", "tile", "", {
		"W": [Vector2(-3.6, 1.2)]})
	_room(parent, "ManagerOffice", OFFICE, L_OFFICE, "wall_office", "wood_dark", "N", {
		"N": [Vector2(-6.0, 1.2)]})
	_room(parent, "Stairs", STAIRS, L_STAIRS, "concrete", "concrete", "", {"S": [Vector2(7.4, 1.2)]})
	_room(parent, "Cabin", CABIN, L_CABIN, "metal", "metal", "", {"N": [Vector2(7.4, 1.4)]})


## Openings per side: x = centre along the wall, y = width. [param glass] lists the glass sides.
func _room(parent: Node3D, id: String, rect: Rect2, layers: int, wall: String, floor_: String,
		glass: String, openings: Dictionary) -> void:
	var room: Node3D = _pivot(parent, id, Vector3.ZERO)
	var mid: Vector2 = rect.get_center()
	_slab(room, "Floor", rect, 0.0, floor_, layers)
	_slab(room, "Ceiling", rect, HEIGHT, "ceiling", layers, true)
	# The collider goes a little beyond, under the doorways.
	_collider(room, "FloorBody", Vector3(rect.size.x + 0.2, 0.1, rect.size.y + 0.2),
			Vector3(mid.x, -0.05, mid.y))
	for side: String in ["W", "E", "N", "S"]:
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
		var material: String = wall
		if glass.contains(side):
			material = "glass"
		elif rect == OFFICE and side == "W":
			material = "night_window"
		var sorted: Array = (openings.get(side, []) as Array).duplicate()
		sorted.sort_custom(func(a: Vector2, b: Vector2) -> bool: return a.x < b.x)
		var cursor: float = from
		for hole: Vector2 in sorted:
			var start: float = hole.x - hole.y * 0.5
			var end: float = hole.x + hole.y * 0.5
			_wall(room, side, vertical, line, cursor, start, 0.0, HEIGHT, material, layers)
			_wall(room, side + "Lintel", vertical, line, start, end, DOOR_HEIGHT, HEIGHT, material, layers)
			# The sill covers the thickness of both half walls.
			var size: Vector2 = Vector2(0.26, hole.y) if vertical else Vector2(hole.y, 0.26)
			var middle: Vector2 = Vector2(line, hole.x) if vertical else Vector2(hole.x, line)
			_slab(room, side + "Sill", Rect2(middle - size * 0.5, size), 0.004, "wood_dark", layers | L_OPEN)
			cursor = end
		_wall(room, side, vertical, line, cursor, to, 0.0, HEIGHT, material, layers)


func _wall(parent: Node3D, id: String, vertical: bool, line: float, from: float, to: float,
		bottom: float, top: float, material: String, layers: int) -> void:
	# Long walls in pieces, for the same light limit as the floors.
	var pieces: int = maxi(1, ceili((to - from) / 8.0))
	var length: float = (to - from) / pieces
	for i: int in pieces:
		var along: float = from + length * (i + 0.5)
		var y: float = (bottom + top) * 0.5
		var size: Vector3 = Vector3(WALL, top - bottom, length) if vertical \
				else Vector3(length, top - bottom, WALL)
		var center: Vector3 = Vector3(line, y, along) if vertical else Vector3(along, y, line)
		if material == "glass":
			_glass(parent, "Glass" + id, vertical, size, center, layers)
		else:
			_solid(parent, "Wall" + id, size, center, material, layers)


## A pane with dark metal profiles.
func _glass(parent: Node3D, id: String, vertical: bool, size: Vector3, center: Vector3,
		layers: int) -> void:
	var length: float = size.z if vertical else size.x
	var turn: float = 90.0 if vertical else 0.0
	var pane: Node3D = _pivot(parent, id, center, turn)
	_box(pane, "Pane", Vector3(length, size.y, 0.02), Vector3.ZERO, "glass", layers | L_OPEN)
	var parts: Array[Dictionary] = []
	for y: float in [-size.y * 0.5 + 0.03, size.y * 0.5 - 0.03]:
		parts.append(_block(Vector3(length, 0.06, 0.07), Vector3(0, y, 0), DARK_METAL))
	var posts: int = maxi(1, roundi(length / 1.7))
	for i: int in posts + 1:
		var x: float = -length * 0.5 + 0.025 + (length - 0.05) * i / posts
		parts.append(_block(Vector3(0.05, size.y, 0.07), Vector3(x, 0, 0), DARK_METAL))
	_shape_mesh(pane, "Frame", parts, Vector3.ZERO, layers | L_OPEN)
	_collider(pane, "Body", Vector3(length, size.y, WALL), Vector3.ZERO, LAYER_GLASS)


func _lamp(parent: Node3D, position_: Vector3, condition: int, energy: float, lit: int,
		kind: String = "fluorescent_lamp") -> void:
	var lamp: Node3D = _instance(parent, "res://scenes/level/%s.tscn" % kind, "Lamp", position_)
	lamp.set(&"condition", condition)
	lamp.set(&"energy", energy)
	lamp.set(&"lit_layers", 1 | lit)
	lamp.set(&"random_seed", hash(position_))


# --- Desks

## A shared desk with its half of the low divider; the chair side is +Z.
func _desk_parts(equipped: bool) -> Array[Dictionary]:
	var back: float = -DESK_DEPTH * 0.5
	var parts: Array[Dictionary] = [
		_block(Vector3(DESK_WIDTH - 0.01, 0.04, DESK_DEPTH), Vector3(0, 0.74, 0), CREAM),
		_block(Vector3(DESK_WIDTH - 0.01, 0.24, 0.02), Vector3(0, 0.88, back + 0.01),
				Color(0.62, 0.62, 0.6))]
	for side: int in [-1, 1]:
		var x: float = side * (DESK_WIDTH * 0.5 - 0.04)
		parts.append(_block(Vector3(0.05, 0.72, 0.05), Vector3(x, 0.36, back + 0.06), DARK_METAL))
		parts.append(_block(Vector3(0.05, 0.72, 0.05), Vector3(x, 0.36, -back - 0.06), DARK_METAL))
	if not equipped:
		parts.append(_block(Vector3(DESK_WIDTH - 0.08, 0.66, 0.03), Vector3(0, 0.39, back + 0.05), CREAM))
		return parts
	parts.append(_block(Vector3(0.38, 0.54, 0.52), Vector3(0.44, 0.3, -0.04), CREAM))
	for y: float in [0.2, 0.38]:
		parts.append(_block(Vector3(0.39, 0.012, 0.53), Vector3(0.44, y, -0.04), Color(0.45, 0.43, 0.38)))
	parts.append(_block(Vector3(0.24, 0.02, 0.16), Vector3(0, 0.77, -0.14), CHAIR_BLACK))
	parts.append(_block(Vector3(0.06, 0.16, 0.05), Vector3(0, 0.85, -0.17), CHAIR_BLACK))
	parts.append(_block(Vector3(0.6, 0.37, 0.04), Vector3(0, 1.07, -0.14), CHAIR_BLACK))
	parts.append(_block(Vector3(0.42, 0.02, 0.14), Vector3(-0.04, 0.77, 0.14), CHAIR_BLACK))
	parts.append(_block(Vector3(0.06, 0.025, 0.1), Vector3(0.28, 0.77, 0.14), CHAIR_BLACK))
	return parts


func _chair_parts() -> Array[Dictionary]:
	var parts: Array[Dictionary] = [
		_block(Vector3(0.46, 0.08, 0.44), Vector3(0, 0.46, 0), CHAIR_BLACK),
		_block(Vector3(0.42, 0.5, 0.06), Vector3(0, 0.8, 0.21), CHAIR_BLACK, "paint", Vector3(-6, 0, 0)),
		_block(Vector3(0.06, 0.34, 0.06), Vector3(0, 0.26, 0), DARK_METAL),
		_block(Vector3(0.5, 0.04, 0.07), Vector3(0, 0.09, 0), DARK_METAL),
		_block(Vector3(0.07, 0.04, 0.5), Vector3(0, 0.09, 0), DARK_METAL)]
	for wheel: Vector3 in [Vector3(0.23, 0.035, 0), Vector3(-0.23, 0.035, 0), Vector3(0, 0.035, 0.23),
			Vector3(0, 0.035, -0.23)]:
		parts.append(_block(Vector3(0.07, 0.07, 0.07), wheel, CHAIR_BLACK))
	return parts


## Desk and chair as seen from afar, also used to cast the shadows of the detailed ones.
func _simple_desk_parts() -> Array[Dictionary]:
	return [
		_block(Vector3(DESK_WIDTH - 0.01, 0.04, DESK_DEPTH), Vector3(0, 0.74, 0), CREAM),
		_block(Vector3(DESK_WIDTH - 0.01, 0.24, 0.02), Vector3(0, 0.88, -DESK_DEPTH * 0.5 + 0.01),
				Color(0.62, 0.62, 0.6)),
		_block(Vector3(0.38, 0.54, 0.52), Vector3(0.44, 0.3, -0.04), CREAM),
		_block(Vector3(0.05, 0.72, 0.6), Vector3(-DESK_WIDTH * 0.5 + 0.04, 0.36, 0), DARK_METAL),
		_block(Vector3(0.6, 0.37, 0.04), Vector3(0, 1.07, -0.14), CHAIR_BLACK)]


func _simple_chair_parts() -> Array[Dictionary]:
	return [
		_block(Vector3(0.46, 0.08, 0.44), Vector3(0, 0.46, 0), CHAIR_BLACK),
		_block(Vector3(0.42, 0.5, 0.06), Vector3(0, 0.8, 0.21), CHAIR_BLACK, "paint", Vector3(-6, 0, 0)),
		_block(Vector3(0.12, 0.42, 0.12), Vector3(0, 0.22, 0), DARK_METAL)]


## Broad green leaves around a pot.
func _plant_parts(pot: float, tall: float, seed_value: int) -> Array[Dictionary]:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = seed_value
	var parts: Array[Dictionary] = []
	if pot > 0.0:
		parts.append(_block(Vector3(0.34, pot, 0.34), Vector3(0, pot * 0.5, 0), Color(0.86, 0.85, 0.82)))
		parts.append(_block(Vector3(0.29, 0.02, 0.29), Vector3(0, pot + 0.005, 0), Color(0.2, 0.15, 0.12)))
	for i: int in 11:
		var level: float = float(i) / 10.0
		var pitch: float = lerpf(25.0, 72.0, level) + rng.randf_range(-6, 6)
		var turn: Basis = Basis.from_euler(Vector3(deg_to_rad(pitch), i * 2.4 + rng.randf_range(-0.2, 0.2),
				0))
		var at: Transform3D = Transform3D(turn, Vector3(0, pot + tall * 0.42 * level, 0))
		parts.append(_leaf(rng.randf_range(0.42, 0.56), rng.randf_range(0.2, 0.27), 0.16, at,
				GREEN * rng.randf_range(0.75, 1.2)))
	parts.append(_block(Vector3(0.05, tall * 0.5, 0.05), Vector3(0, pot + tall * 0.25, 0),
			Color(0.24, 0.32, 0.18)))
	return parts


## Poinsettia: green leaves below, a red star above.
func _poinsettia_parts() -> Array[Dictionary]:
	var parts: Array[Dictionary] = [
		_block(Vector3(0.17, 0.14, 0.17), Vector3(0, 0.07, 0), Color(0.75, 0.62, 0.3))]
	for i: int in 6:
		parts.append(_leaf(0.2, 0.11, 0.05, Transform3D(Basis.from_euler(Vector3(0.3, i * TAU / 6, 0)),
				Vector3(0, 0.15, 0)), GREEN))
	for i: int in 8:
		var high: float = 0.05 * (i % 2)
		parts.append(_leaf(0.17, 0.09, 0.03, Transform3D(Basis.from_euler(Vector3(0.35 + high * 6.0,
				i * TAU / 8 + 0.2, 0)), Vector3(0, 0.23 + high, 0)), RED_LEAF))
	parts.append(_block(Vector3(0.035, 0.03, 0.035), Vector3(0, 0.29, 0), Color(1.0, 0.85, 0.3)))
	return parts


func _furnish_rows(p: Node3D) -> void:
	var desk_mesh: ArrayMesh = _merged(_desk_parts(true))
	var chair_mesh: ArrayMesh = _merged(_chair_parts())
	var far_desk_mesh: ArrayMesh = _merged(_simple_desk_parts())
	var far_chair_mesh: ArrayMesh = _merged(_simple_chair_parts())
	var flower_mesh: ArrayMesh = _merged(_poinsettia_parts())
	var box_parts: Array[Dictionary] = [
		_block(Vector3(DESK_WIDTH - 0.1, 0.5, 0.7), Vector3(0, 0.25, 0), Color(0.86, 0.85, 0.82))]
	for x: float in [-0.42, 0.02, 0.45]:
		for part: Dictionary in _plant_parts(0.0, 1.0, roundi(x * 100.0)):
			var at: Transform3D = part["at"]
			part["at"] = at.translated(Vector3(x, 0.5, 0))
			box_parts.append(part)
	var planter_mesh: ArrayMesh = _merged(box_parts)
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 1312
	for row: int in ROWS.size():
		var z: float = ROWS[row][0]
		for bank: int in 2:
			var spec: Array = ROWS[row][bank + 1]
			var west: float = spec[0]
			var count: int = spec[1]
			var planter: int = spec[2]
			var length: float = count * DESK_WIDTH
			# Origin at the middle, so that the distance limit counts from there.
			var node: Node3D = _pivot(p, "Row%dBank%d" % [row + 1, bank + 1],
					Vector3(west + length * 0.5, 0, z))
			var desks: Array[Transform3D] = []
			var chairs: Array[Transform3D] = []
			var flowers: Array[Transform3D] = []
			var body: StaticBody3D = _collider(node, "Body",
					Vector3(length, DESK_HEIGHT, DESK_DEPTH * 2.0), Vector3(0, DESK_HEIGHT * 0.5, 0))
			_collider(node, "Cover", Vector3(length, 1.25, 0.12), Vector3(0, 0.625, 0), LAYER_COVER)
			for slot: int in count:
				var x: float = -length * 0.5 + DESK_WIDTH * (slot + 0.5)
				if slot == planter:
					_mesh(node, "Planter", planter_mesh, Vector3(x, 0, 0), L_OPEN).visibility_range_end = PROP_REACH
					_collider(node, "Leaves", Vector3(DESK_WIDTH, 1.35, 0.5), Vector3(x, 0.675, 0), LAYER_COVER)
					continue
				for side: int in [1, -1]:
					var key: String = "%d %d %d %d" % [row, bank, slot, side]
					var at: Transform3D = Transform3D(Basis(Vector3.UP, 0.0 if side > 0 else PI),
							Vector3(x, 0, side * DESK_DEPTH * 0.5))
					if HIDING_SLOTS.has(key):
						_instance(node, "res://scenes/level/hiding_desk.tscn", HIDING_SLOTS[key], at.origin,
								0.0 if side > 0 else 180.0)
						continue
					desks.append(at)
					if key != OWN_SLOT and not SEATED_SLOTS.has(key):
						# Lying along it, hips against the drawers.
						_covers.append(node.position + at * Vector3(0.16, 0.0, -0.05))
						_cover_yaws.append(at.basis.get_euler().y + PI * 0.5)
					if rng.randf() < 0.16:
						flowers.append(at * Transform3D(Basis(Vector3.UP, rng.randf() * TAU),
								Vector3(-0.5, 0.76, -0.05)))
					if key == OWN_SLOT:
						continue
					var seated: bool = SEATED_SLOTS.has(key)
					var turn: float = rng.randf_range(-0.5, 0.5)
					if seated:
						turn = deg_to_rad(SEATED_TURN[SEATED_SLOTS[key]])
					var pushed: Transform3D = Transform3D(Basis(Vector3.UP, turn),
							Vector3(-0.06, 0, 0.72 if seated else rng.randf_range(0.6, 0.76)))
					chairs.append(at * pushed)
					_shape(body, Vector3(0.4, 0.95, 0.4), (at * pushed).origin
							+ Vector3(0, 0.475 - DESK_HEIGHT * 0.5, 0))
					if seated:
						var look: String = SEATED_SLOTS[key]
						_instance(node, "res://scenes/coworkers/%s.tscn" % look, "Coworker" + look.capitalize(),
								(at * pushed).origin, rad_to_deg((at * pushed).basis.get_euler().y))
			var no_shadow: int = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			var only_shadow: int = GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY
			for kit: Array in [["Desk", desk_mesh, far_desk_mesh, desks],
					["Chair", chair_mesh, far_chair_mesh, chairs]]:
				var places: Array[Transform3D] = kit[3]
				_multi(node, kit[0] + "sNear", kit[1], places, L_OPEN, 0.0, DETAIL_REACH, no_shadow)
				_multi(node, kit[0] + "sShadow", kit[2], places, L_OPEN, 0.0, DETAIL_REACH, only_shadow)
				_multi(node, kit[0] + "sFar", kit[2], places, L_OPEN, DETAIL_REACH, PROP_REACH, no_shadow)
			_multi(node, "Flowers", flower_mesh, flowers, L_OPEN, 0.0, 12.0, no_shadow)
	for key: String in LIT_SLOTS:
		var at: Transform3D = _slot_transform(key)
		var blank: bool = LIT_SLOTS[key].is_empty()
		var screen: MeshInstance3D = _quad(p, "Screen", Vector2(0.55, 0.32),
				at * Vector3(0, 1.07, -0.112), "screen" if blank else "screen_blank", 0.0, L_OPEN)
		screen.basis = at.basis
		if LIGHT_SLOTS.has(key):
			_omni(p, "ScreenLight", at * Vector3(0, 1.1, 0.3), Color(0.45, 0.8, 0.75), 0.9, 2.8, 1 | L_OPEN)
	var desk: Transform3D = _slot_transform(EXPENSE_SLOT)
	var use: Area3D = _area(p, "ExpenseMonitor", Vector3(1.2, 1.4, 1.7), desk * Vector3(0, 0.9, 0.45),
			LAYER_INTERACT, 0)
	use.monitoring = false
	use.set_script(load("res://scenes/level/hold_interactable.gd"))
	use.rotation.y = desk.basis.get_euler().y
	use.set(&"label", "anexar nota fiscal")


func _slot_transform(key: String) -> Transform3D:
	var part: PackedStringArray = key.split(" ")
	var row: Array = ROWS[part[0].to_int()]
	var spec: Array = row[part[1].to_int() + 1]
	var side: int = part[3].to_int()
	var west: float = spec[0]
	var z: float = row[0]
	return Transform3D(Basis(Vector3.UP, 0.0 if side > 0 else PI), Vector3(
			west + DESK_WIDTH * (part[2].to_int() + 0.5), 0, z + side * DESK_DEPTH * 0.5))


# --- Furniture

func _chair(parent: Node3D, position_: Vector3, layers: int, yaw: float = 0.0) -> void:
	if not _meshes.has("chair"):
		_meshes["chair"] = _merged(_chair_parts())
	var chair: MeshInstance3D = _mesh(parent, "Chair", _meshes["chair"], position_, layers)
	chair.rotation_degrees.y = yaw
	_collider(chair, "Body", Vector3(0.4, 0.95, 0.4), Vector3(0, 0.475, 0.02))


func _plant(parent: Node3D, position_: Vector3, layers: int, tall: float = 1.0) -> void:
	var key: String = "plant%.1f" % tall
	if not _meshes.has(key):
		_meshes[key] = _merged(_plant_parts(0.42, tall, roundi(tall * 10.0)))
	var plant: MeshInstance3D = _mesh(parent, "Plant", _meshes[key], position_, layers)
	plant.rotation_degrees.y = fmod(position_.x * 77.0 + position_.z * 31.0, 360.0)
	plant.visibility_range_end = PROP_REACH
	var body: StaticBody3D = _collider(parent, "PlantBody", Vector3(0.42, 0.42 + tall * 0.8, 0.42),
			position_ + Vector3(0, 0.21 + tall * 0.4, 0))
	body.set_meta(&"obstacle", "plant")


func _pillar(parent: Node3D, x: float, z: float) -> void:
	_solid(parent, "Pillar", Vector3(0.56, HEIGHT, 0.56), Vector3(x, HEIGHT * 0.5, z), "wall_white", L_OPEN)


## Black balloons left over from the party, tied under the ceiling.
func _balloons(parent: Node3D, position_: Vector3, seed_value: int, swinging: bool) -> void:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = seed_value
	var ball: SphereMesh = SphereMesh.new()
	ball.radius = 0.17
	ball.height = 0.4
	ball.radial_segments = 8
	ball.rings = 4
	var parts: Array[Dictionary] = []
	for i: int in 7:
		var turn: float = i * 2.4
		var spread: float = 0.0 if i == 0 else 0.2 + 0.03 * i
		var at: Vector3 = Vector3(cos(turn) * spread, -0.3 - rng.randf_range(0.0, 0.3), sin(turn) * spread)
		parts.append(_part(ball, Transform3D(Basis.from_euler(Vector3(rng.randf_range(-0.4, 0.4),
				rng.randf() * TAU, rng.randf_range(-0.4, 0.4))), at), "balloon"))
		if i % 2 == 0:
			var ribbon: float = rng.randf_range(0.35, 0.75)
			parts.append(_block(Vector3(0.012, ribbon, 0.012), at - Vector3(0, 0.2 + ribbon * 0.5, 0),
					Color(0.3, 0.3, 0.34)))
	parts.append(_block(Vector3(0.012, 0.3, 0.012), Vector3(0, -0.15, 0), Color(0.3, 0.3, 0.34)))
	var cluster: Node3D = _pivot(parent, "Balloons", position_)
	cluster.set_script(load("res://scenes/level/sway.gd"))
	cluster.set(&"phase", rng.randf() * TAU)
	cluster.set(&"degrees", 6.0 if swinging else 0.0)
	_shape_mesh(cluster, "Mesh", parts, Vector3.ZERO, L_OPEN).visibility_range_end = 17.0


func _furnish_open_floor(p: Node3D) -> void:
	# LED panels in regular rows. The dead ones share a mesh; the others are lamps.
	var lamps: Dictionary[Vector2i, Vector2] = { # column, row: condition, energy
		Vector2i(1, 0): Vector2(FluorescentLamp.Condition.STEADY, 0.55),
		Vector2i(2, 2): Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2i(0, 3): Vector2(FluorescentLamp.Condition.FAULTY, 0.8),
		Vector2i(3, 4): Vector2(FluorescentLamp.Condition.STEADY, 0.5),
		Vector2i(1, 5): Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2i(2, 6): Vector2(FluorescentLamp.Condition.FAULTY, 0.9),
		Vector2i(0, 7): Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2i(1, 8): Vector2(FluorescentLamp.Condition.STEADY, 0.45),
		Vector2i(3, 9): Vector2(FluorescentLamp.Condition.FAULTY, 0.8)}
	var panel_mesh: ArrayMesh = _merged([
		_block(Vector3(1.24, 0.05, 0.64), Vector3(0, -0.025, 0), Color(0.8, 0.8, 0.78)),
		_block(Vector3(1.12, 0.03, 0.52), Vector3(0, -0.055, 0), Color(0.5, 0.54, 0.54))])
	var off: Array[Transform3D] = []
	for row: int in 11:
		var z: float = -45.6 + 4.2 * row
		for column: int in 4:
			var at: Vector3 = Vector3(-9.6 + 4.2 * column, HEIGHT, z)
			if OFFICE.grow(0.7).has_point(Vector2(at.x, at.z)):
				continue
			if lamps.has(Vector2i(column, row)):
				var lamp: Vector2 = lamps[Vector2i(column, row)]
				_lamp(p, at, int(lamp.x), lamp.y, L_OPEN)
			else:
				off.append(Transform3D(Basis.IDENTITY, at))
		if row % 3 == 2 or row == 10:
			_multi(p, "Panels", panel_mesh, off, L_OPEN)
			off = []

	for z: float in [-12.0, -20.4, -28.8, -37.2, -45.0]:
		_pillar(p, 5.5, z)
	for at: Vector2 in [Vector2(-5.9, -20.4), Vector2(-6.0, -28.8), Vector2(-4.7, -37.2)]:
		_pillar(p, at.x, at.y)
	for at: Vector3 in [Vector3(5.45, 0, -16.2), Vector3(5.45, 0, -33.0), Vector3(-11.6, 0, -20.4),
			Vector3(-11.6, 0, -33.0), Vector3(-1.1, 0, -47.5), Vector3(-9.4, 0, -47.5),
			Vector3(4.9, 0, -47.5), Vector3(-4.1, 0, -0.5), Vector3(4.6, 0, -0.5),
			Vector3(-3.95, 0, -8.4), Vector3(-11.6, 0, -9.0)]:
		_plant(p, at, L_OPEN, 1.0 if int(at.z) % 2 == 0 else 1.3)
	var swinging: int = 0
	for at: Vector3 in [Vector3(-6.9, 0, -35.3), Vector3(1.6, 0, -30.6), Vector3(-1.4, 0, -22.7),
			Vector3(-9.2, 0, -18.6), Vector3(3.0, 0, -13.9), Vector3(-2.6, 0, -9.4),
			Vector3(-8.0, 0, -43.9), Vector3(3.6, 0, -43.6), Vector3(5.2, 0, -24.6),
			Vector3(-6.3, 0, -26.9)]:
		_balloons(p, at + Vector3(0, HEIGHT, 0), int(at.z * 10.0), swinging % 3 == 0)
		swinging += 1

	# Reception: sofa and table in front of the sign, and the light that shows it.
	_shape_mesh(p, "Sofa", [
		_block(Vector3(2.0, 0.42, 0.75), Vector3(0, 0.21, 0), NAVY),
		_block(Vector3(2.0, 0.42, 0.18), Vector3(0, 0.6, 0.3), NAVY)], Vector3(-5.2, 0, -45.0), L_OPEN)
	_collider(p, "SofaBody", Vector3(2.0, 0.8, 0.78), Vector3(-5.2, 0.4, -45.0))
	_solid(p, "Table", Vector3(0.9, 0.4, 0.5), Vector3(-5.2, 0.2, -46.3), "wood", L_OPEN)
	_mesh(p, "Flower", _merged(_poinsettia_parts()), Vector3(-5.2, 0.4, -46.3), L_OPEN)
	_omni(p, "SignLight", Vector3(-5.2, 2.2, -46.2), Color(1.0, 0.92, 0.8), 1.1, 4.6, 1 | L_OPEN)
	for disc: Array in [[1.3, Color(0.9, 0.1, 0.1)], [3.3, Color(0.1, 0.25, 0.85)]]:
		var plate: CylinderMesh = CylinderMesh.new()
		plate.top_radius = 0.75
		plate.bottom_radius = 0.75
		plate.height = 0.06
		plate.radial_segments = 16
		plate.rings = 0
		var center: Vector3 = Vector3(disc[0], 1.5, -47.96)
		_shape_mesh(p, "Disc", [_part(plate, Transform3D(Basis(Vector3.RIGHT, PI * 0.5), Vector3.ZERO),
				"paint", disc[1])], center, L_OPEN)

	# The big screen, its two projectors and the chairs somebody left facing it.
	_shape_mesh(p, "BigScreenFrame", [
		_block(Vector3(5.8, 2.2, 0.05), Vector3.ZERO, CHAIR_BLACK)], Vector3(0.6, 1.45, -0.03), L_OPEN)
	_quad(p, "BigScreen", Vector2(5.6, 2.0), Vector3(0.6, 1.45, -0.065), "telao", 180.0, L_OPEN)
	_omni(p, "BigScreenLight", Vector3(0.6, 1.5, -1.8), Color(0.4, 0.62, 1.0), 1.5, 7.5, 1 | L_OPEN)
	for x: float in [-0.9, 2.1]:
		_shape_mesh(p, "Projector", [
			_block(Vector3(0.05, 0.3, 0.05), Vector3(0, -0.15, 0), DARK_METAL),
			_block(Vector3(0.42, 0.15, 0.32), Vector3(0, -0.36, 0), Color(0.9, 0.9, 0.88))],
			Vector3(x, HEIGHT, -4.2), L_OPEN)
		# Apart, so that the panel can turn it off.
		_shape_mesh(p, "Lens1" if x < 0.0 else "Lens2", [
			_block(Vector3(0.12, 0.09, 0.03), Vector3(0.08, -0.36, 0.17), Color(0.5, 0.7, 1.0), "tube")],
			Vector3(x, HEIGHT, -4.2), L_OPEN)
	for x: float in [-3.0, -2.3, 0.9, 1.6, 2.3, 3.0]:
		_chair(p, Vector3(x, 0, -3.4), L_OPEN, 180.0 + x * 9.0)
	# Stopped in front of the screen, black against its light.
	_instance(p, "res://scenes/coworkers/raglan.tscn", "CoworkerRaglan", Vector3(-1.0, 0, -2.4), 190.0)


func _furnish_corridor(p: Node3D) -> void:
	var stretches: Array[Vector2] = [
		Vector2(FluorescentLamp.Condition.STEADY, 0.6), Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2(FluorescentLamp.Condition.FAULTY, 0.9), Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2(FluorescentLamp.Condition.STEADY, 0.5), Vector2(FluorescentLamp.Condition.DEAD, 0.8),
		Vector2(FluorescentLamp.Condition.FAULTY, 0.8), Vector2(FluorescentLamp.Condition.DEAD, 0.8)]
	for i: int in stretches.size():
		_lamp(p, Vector3(CORRIDOR_X, HEIGHT, -45.0 + 6.0 * i), int(stretches[i].x), stretches[i].y,
				L_GLASSED, "strip_lamp")
	_instance(p, "res://scenes/level/hiding_locker.tscn", "CorridorLocker", Vector3(8.67, 0, -43.6), -90)
	for z: float in [-34.4, -10.0]:
		_shape_mesh(p, "HangingSign", [
			_block(Vector3(0.03, 0.2, 0.03), Vector3(-0.3, 0.32, 0), DARK_METAL),
			_block(Vector3(0.03, 0.2, 0.03), Vector3(0.3, 0.32, 0), DARK_METAL),
			_block(Vector3(1.24, 0.5, 0.05), Vector3.ZERO, DARK_METAL),
			_panel(Vector2(1.18, 0.46), Vector3(0, 0, 0.03), "exit_sign", 0.0),
			_panel(Vector2(1.18, 0.46), Vector3(0, 0, -0.03), "exit_sign", 180.0)],
			Vector3(CORRIDOR_X, 2.28, z), L_OPEN)
	var cooler: Node3D = _pivot(p, "WaterCooler", Vector3(8.8, 0, -5.4), -90)
	_box(cooler, "Base", Vector3(0.36, 0.95, 0.34), Vector3(0, 0.475, 0), "plastic_light", L_OPEN)
	_box(cooler, "Bottle", Vector3(0.27, 0.38, 0.27), Vector3(0, 1.14, 0), "water", L_OPEN)
	_collider(cooler, "Body", Vector3(0.36, 1.3, 0.34), Vector3(0, 0.65, 0))
	var printer: Node3D = _pivot(p, "Printer", Vector3(8.72, 0, -40.4), -90)
	_box(printer, "Case", Vector3(0.7, 0.85, 0.5), Vector3(0, 0.425, 0), "plastic_light", L_OPEN)
	_box(printer, "Lid", Vector3(0.66, 0.1, 0.46), Vector3(0, 0.92, 0), "plastic_dark", L_OPEN)
	_box(printer, "Paper", Vector3(0.22, 0.02, 0.3), Vector3(0.1, 0.6, 0.32), "paper", L_OPEN)
	_collider(printer, "Body", Vector3(0.7, 1.0, 0.5), Vector3(0, 0.5, 0))
	# Back to the glass, with the one it is about on the other side.
	_instance(p, "res://scenes/level/renewal_totem.tscn", "RenewalTotem", Vector3(8.72, 0, -29.6), -90)
	for z: float in [-35.0, -7.6]:
		_quad(p, "Poster", Vector2(1.1, 1.1), Vector3(8.98, 1.55, z), "poster", -90, L_OPEN)


func _furnish_pantry(p: Node3D) -> void:
	_solid(p, "Counter", Vector3(0.6, 0.92, 4.2), Vector3(15.88, 0.46, -38.7), "wood_dark", L_PANTRY)
	_box(p, "CounterTop", Vector3(0.64, 0.04, 4.24), Vector3(15.87, 0.94, -38.7), "plastic_light", L_PANTRY)
	_box(p, "Microwave", Vector3(0.38, 0.3, 0.5), Vector3(15.92, 1.11, -37.5), "plastic_dark", L_PANTRY)
	_box(p, "CoffeeMaker", Vector3(0.26, 0.38, 0.24), Vector3(15.95, 1.15, -39.8), "plastic_dark", L_PANTRY)
	_solid(p, "Fridge", Vector3(0.68, 1.8, 0.7), Vector3(15.84, 0.9, -34.3), "plastic_light", L_PANTRY)
	_solid(p, "Table", Vector3(1.1, 0.05, 1.1), Vector3(12.8, 0.74, -37.6), "wood", L_PANTRY)
	_solid(p, "TableLeg", Vector3(0.12, 0.72, 0.12), Vector3(12.8, 0.36, -37.6), "metal", L_PANTRY)
	_chair(p, Vector3(11.9, 0, -37.7), L_PANTRY, -95)
	_chair(p, Vector3(13.0, 0, -36.6), L_PANTRY, 10)
	var vending: Node3D = _pivot(p, "Vending", Vector3(12.0, 0, -40.58), 0)
	_box(vending, "Case", Vector3(1.0, 2.0, 0.76), Vector3(0, 1.0, 0), "vending", L_PANTRY)
	_collider(vending, "Body", Vector3(1.0, 2.0, 0.76), Vector3(0, 1.0, 0))
	_omni(vending, "Glow", Vector3(0, 1.2, 0.9), Color(1.0, 0.55, 0.4), 1.0, 4.5, 1 | L_PANTRY)
	_sound(vending, "Hum", "lamp_hum", -13.0, 2.5, 11.0, Vector3(0, 1, 0), true)
	_instance(p, "res://scenes/level/hiding_locker.tscn", "PantryLocker", Vector3(9.53, 0, -34.7), 90)
	_lamp(p, Vector3(13.4, HEIGHT, -36.4), FluorescentLamp.Condition.FAULTY, 0.7, L_PANTRY)
	var batteries: Node3D = _instance(p, "res://scenes/level/pickup.tscn", "PantryBatteries",
			Vector3(15.72, 0.96, -38.6))
	batteries.set(&"kind", Pickup.Kind.BATTERY)
	# Dropped in front of the machine, in its light.
	var receipt: Node3D = _instance(p, "res://scenes/level/pickup.tscn", "ExpenseReceipt",
			Vector3(12.45, 0.0, -39.75), 25)
	receipt.set(&"kind", Pickup.Kind.RECEIPT)


func _furnish_meeting(p: Node3D) -> void:
	_solid(p, "Table", Vector3(1.4, 0.76, 4.2), Vector3(13.2, 0.38, -28.9), "wood_dark", L_MEETING)
	for z: float in [-27.5, -28.9, -30.3]:
		_chair(p, Vector3(12.1, 0, z), L_MEETING, -90 + (z + 28.9) * 12.0)
		_chair(p, Vector3(14.3, 0, z), L_MEETING, 90 - (z + 28.9) * 9.0)
	_box(p, "TvCase", Vector3(0.06, 1.65, 3.0), Vector3(16.16, 1.5, -28.9), "plastic_dark", L_MEETING)
	_quad(p, "TvScreen", Vector2(2.9, 1.55), Vector3(16.12, 1.5, -28.9), "screen_blank", -90, L_MEETING)
	_omni(p, "TvLight", Vector3(15.2, 1.5, -28.9), Color(0.5, 0.75, 0.85), 1.2, 6.0,
			1 | L_MEETING | L_OPEN)
	_quad(p, "Whiteboard", Vector2(2.4, 1.1), Vector3(11.0, 1.5, -33.38), "whiteboard", 0, L_MEETING)
	_plant(p, Vector3(15.8, 0, -24.9), L_MEETING)
	_plant(p, Vector3(9.65, 0, -33.0), L_MEETING, 1.3)
	_lamp(p, Vector3(11.4, HEIGHT, -31.4), FluorescentLamp.Condition.DEAD, 0.7, L_MEETING | L_OPEN)
	_lamp(p, Vector3(11.4, HEIGHT, -26.4), FluorescentLamp.Condition.FAULTY, 0.7, L_MEETING | L_OPEN)
	var batteries: Node3D = _instance(p, "res://scenes/level/pickup.tscn", "MeetingBatteries",
			Vector3(12.85, 0.77, -27.3))
	batteries.set(&"kind", Pickup.Kind.BATTERY)
	# Seen from the corridor through the glass, against the TV.
	_instance(p, "res://scenes/coworkers/vest.tscn", "CoworkerVest", Vector3(10.5, 0, -29.6), -70.0)


func _furnish_tree_room(p: Node3D) -> void:
	_instance(p, "res://scenes/level/christmas_tree.tscn", "ChristmasTree", Vector3(12.6, 0, -20.4))
	var wreath: Array[Dictionary] = []
	for i: int in 14:
		var turn: float = TAU * i / 14.0
		wreath.append(_block(Vector3(0.17, 0.13, 0.1), Vector3(cos(turn), sin(turn), 0) * 0.32,
				Color(0.3, 0.7, 0.36) * (0.85 + 0.3 * (i % 2)), "paint", Vector3(0, 0, rad_to_deg(turn) + 90)))
		if i % 3 == 0:
			wreath.append(_block(Vector3(0.05, 0.05, 0.05), Vector3(cos(turn) * 0.3, sin(turn) * 0.3, 0.07),
					Color(1.0, 0.7, 0.3), "warm_bulb"))
	for side: int in [-1, 1]:
		wreath.append(_block(Vector3(0.16, 0.1, 0.05), Vector3(0.09 * side, -0.32, 0.08), RED_LEAF, "paint",
				Vector3(0, 0, 25 * side)))
	_shape_mesh(p, "Wreath", wreath, Vector3(16.12, 1.65, -22.2), L_TREE).rotation_degrees.y = -90
	_shape_mesh(p, "Gifts", [
		_block(Vector3(0.4, 0.3, 0.35), Vector3(-0.9, 0.15, 0.5), Color(0.8, 0.12, 0.12)),
		_block(Vector3(0.06, 0.31, 0.36), Vector3(-0.9, 0.156, 0.5), Color(0.95, 0.85, 0.5)),
		_block(Vector3(0.3, 0.22, 0.3), Vector3(-0.55, 0.11, 0.95), Color(0.12, 0.25, 0.7)),
		_block(Vector3(0.31, 0.225, 0.05), Vector3(-0.55, 0.115, 0.95), Color(0.95, 0.95, 0.95))],
		Vector3(12.6, 0, -20.4), L_TREE)
	_collider(p, "GiftsBody", Vector3(0.9, 0.4, 0.9), Vector3(11.9, 0.2, -19.7))
	_shape_mesh(p, "Sofa", [
		_block(Vector3(0.75, 0.42, 1.8), Vector3(0, 0.21, 0), CHAIR_BLACK),
		_block(Vector3(0.18, 0.42, 1.8), Vector3(0.3, 0.6, 0), CHAIR_BLACK)], Vector3(15.75, 0, -17.6), L_TREE)
	_collider(p, "SofaBody", Vector3(0.78, 0.8, 1.8), Vector3(15.75, 0.4, -17.6))
	_plant(p, Vector3(9.65, 0, -23.8), L_TREE)
	for at: Vector3 in [Vector3(15.8, 0, -23.7), Vector3(15.8, 0, -16.6)]:
		_mesh(p, "Flower", _merged(_poinsettia_parts()), at, L_TREE).scale = Vector3.ONE * 1.8


func _furnish_small_room(p: Node3D) -> void:
	_solid(p, "Table", Vector3(1.8, 0.76, 1.1), Vector3(13.2, 0.38, -13.0), "wood", L_SMALL)
	_chair(p, Vector3(12.6, 0, -11.9), L_SMALL, 5)
	_chair(p, Vector3(13.8, 0, -11.9), L_SMALL, -20)
	_chair(p, Vector3(13.0, 0, -14.1), L_SMALL, 175)
	_box(p, "TvCase", Vector3(0.06, 1.0, 1.7), Vector3(16.16, 1.5, -13.0), "plastic_dark", L_SMALL)
	_quad(p, "TvScreen", Vector2(1.6, 0.9), Vector3(16.12, 1.5, -13.0), "screen_blank", -90, L_SMALL)
	_omni(p, "TvLight", Vector3(15.2, 1.5, -13.0), Color(0.5, 0.75, 0.85), 0.9, 4.5, 1 | L_SMALL)
	_instance(p, "res://scenes/level/hiding_locker.tscn", "MeetingLocker", Vector3(11.0, 0, -9.36), 180)
	_plant(p, Vector3(15.8, 0, -9.5), L_SMALL, 1.3)


## Small and loud: racks on two sides, the terminal in front of the door and one place to hide.
func _furnish_servers(p: Node3D) -> void:
	for x: float in [10.6, 11.35, 12.1, 12.85]:
		_instance(p, "res://scenes/level/server_rack.tscn", "Rack", Vector3(x, 0, -7.6))
	_instance(p, "res://scenes/level/server_rack.tscn", "Rack", Vector3(13.4, 0, -6.1), -90)
	_instance(p, "res://scenes/level/rollback_terminal.tscn", "Terminal", Vector3(13.5, 0, -3.8), -90)
	_instance(p, "res://scenes/level/hiding_locker.tscn", "ServerLocker", Vector3(11.4, 0, -2.95), 180)
	_box(p, "CableTray", Vector3(4.4, 0.06, 0.3), Vector3(11.5, 2.45, -6.9), "metal", L_SERVERS)
	_lamp(p, Vector3(11.3, HEIGHT, -4.9), FluorescentLamp.Condition.DEAD, 0.7, L_SERVERS)
	_sound(p, "Hum", "server_hum", 2.0, 5.0, 13.0, Vector3(12.0, 1.4, -7.0), true)
	_sound(p, "HumEast", "server_hum", -2.0, 4.0, 10.0, Vector3(13.3, 1.4, -5.6), true)


func _furnish_office(p: Node3D) -> void:
	var desk: Vector3 = Vector3(-9.4, 0, -4.2)
	_instance(p, "res://scenes/level/hiding_desk.tscn", "ManagerHidingDesk", desk, 90)
	var top: Node3D = _pivot(p, "DeskTop", desk, 90)
	_shape_mesh(top, "Lamp", [
		_block(Vector3(0.14, 0.03, 0.14), Vector3(0.52, 0.775, -0.1), CHAIR_BLACK),
		_block(Vector3(0.03, 0.34, 0.03), Vector3(0.52, 0.94, -0.1), CHAIR_BLACK),
		_block(Vector3(0.2, 0.12, 0.2), Vector3(0.52, 1.14, -0.1), Color.WHITE, "warm_bulb"),
		_block(Vector3(0.09, 0.11, 0.09), Vector3(-0.5, 0.815, 0.1), WHITE_CLOTH)],
		Vector3.ZERO, L_OFFICE)
	_omni(top, "LampLight", Vector3(0.4, 1.2, 0.0), Color(1.0, 0.66, 0.34), 1.1, 5.0, 1 | L_OFFICE)
	_chair(p, desk + Vector3(-0.75, 0, 0.1), L_OFFICE, -95)
	_box(p, "Rug", Vector3(2.6, 0.012, 2.0), Vector3(-6.7, 0.006, -3.4), "fabric_dark", L_OFFICE)
	_solid(p, "LowTable", Vector3(0.9, 0.36, 0.6), Vector3(-6.4, 0.18, -2.4), "wood", L_OFFICE)
	_mesh(p, "Flower", _merged(_poinsettia_parts()), Vector3(-6.4, 0.36, -2.4), L_OFFICE)
	_solid(p, "Shelf", Vector3(2.6, 2.0, 0.36), Vector3(-8.6, 1.0, -0.2), "wood", L_OFFICE)
	_solid(p, "Sofa", Vector3(0.75, 0.42, 1.7), Vector3(-5.0, 0.21, -2.4), "fabric_dark", L_OFFICE)
	_box(p, "SofaBack", Vector3(0.18, 0.5, 1.7), Vector3(-4.72, 0.62, -2.4), "fabric_dark", L_OFFICE)
	_plant(p, Vector3(-5.0, 0, -0.5), L_OFFICE)
	_plant(p, Vector3(-11.6, 0, -7.6), L_OFFICE, 1.3)
	_quad(p, "Poster", Vector2(1.1, 1.1), Vector3(-4.62, 1.6, -4.6), "poster", -90, L_OFFICE)
	_lamp(p, Vector3(-7.4, HEIGHT, -4.2), FluorescentLamp.Condition.DEAD, 0.7, L_OFFICE)
	_instance(p, "res://scenes/level/pickup.tscn", "Badge", desk + Vector3(0.12, 0.77, 0.05), 90)


## [param held]: it leads somewhere else, so it is worth holding against whoever comes behind.
func _place_door(parent: Node3D, id: String, position_: Vector3, yaw: float, degrees: float,
		open: bool, held: bool = false) -> void:
	var door: Node3D = _instance(parent, "res://scenes/level/door.tscn", id, position_, yaw)
	door.set(&"open_degrees", degrees)
	door.set(&"starts_open", open)
	door.set(&"can_be_held", held)


func _place_actors(root: Node3D) -> void:
	var doors: Node3D = _pivot(root, "Doors", Vector3.ZERO)
	_place_door(doors, "Pantry", Vector3(9.1, 0, -37.3), 90, -96, false, true)
	_place_door(doors, "PantryMeeting", Vector3(13.5, 0, -33.5), 0, 96, true, true)
	_place_door(doors, "Meeting", Vector3(9.15, 0, -26.2), 90, -96, false, true)
	_place_door(doors, "MeetingTree", Vector3(14.6, 0, -24.3), 0, 96, true, true)
	_place_door(doors, "TreeRoom", Vector3(9.15, 0, -17.8), 90, -96, false, true)
	_place_door(doors, "SmallRoom", Vector3(9.15, 0, -14.4), 90, -96, false)
	_place_door(doors, "ManagerOffice", Vector3(-6.0, 0, -8.05), 0, -96, false)
	_place_door(doors, "Servers", Vector3(9.15, 0, -3.6), 90, -96, false)
	doors.get_node("Servers").set(&"needs_badge", true)
	_area(root, "ServerRoom", Vector3(SERVERS.size.x, 2.4, SERVERS.size.y),
			Vector3(SERVERS.get_center().x, 1.2, SERVERS.get_center().y), 0, LAYER_PLAYER)
	_area(root, "BrightRoom", Vector3(PANTRY.size.x, 2.4, PANTRY.size.y),
			Vector3(PANTRY.get_center().x, 1.2, PANTRY.get_center().y), 0, LAYER_PLAYER)
	_place_rescue(root)
	# On the wall between the big screen and the elevator.
	_instance(root, "res://scenes/level/meeting_panel.tscn", "MeetingPanel", Vector3(5.75, 0, 0.0), 180.0)
	var phones: Node3D = _pivot(root, "Phones", Vector3.ZERO)
	for spec: Array in PHONES:
		_instance(phones, "res://scenes/level/extension_phone.tscn", "Phone", spec[0], spec[1])
	_instance(root, "res://scenes/level/exit_door.tscn", "ExitDoor", Vector3(CORRIDOR_X, 0, -48.1))
	_instance(root, "res://scenes/level/elevator.tscn", "Elevator", Vector3(CORRIDOR_X, 0, 0.1))
	_omni(root, "StairsLight", Vector3(CORRIDOR_X, 2.2, -49.8), Color(0.6, 1.0, 0.75), 1.4, 5.0,
			1 | L_STAIRS)

	var points: Node3D = _pivot(root, "PatrolPoints", Vector3.ZERO)
	for point: Vector3 in PATROL_POINTS:
		_marker(points, "Point", point)
	_marker(root, "ManagerEntry", Vector3(CORRIDOR_X, 0.02, 1.2))
	_marker(root, "TitleView", Vector3(5.0, 1.5, -9.2), 60.0)

	var start: Vector3 = _slot_transform(OWN_SLOT) * Vector3(0, 0.02, 1.3)
	_instance(root, "res://scenes/player/player.tscn", "Player", start, 0)
	_instance(root, "res://scenes/manager/manager.tscn", "Manager", Vector3(CORRIDOR_X, 0.02, 1.2))

	var sign: MultiMeshInstance3D = MultiMeshInstance3D.new()
	sign.name = "CompanySign"
	sign.set_script(load("res://scenes/level/pixel_sign.gd"))
	sign.set(&"font", load("res://assets/fonts/deploy_pixel.fnt"))
	sign.material_override = _materials["paint"]
	sign.position = Vector3(-5.2, 1.65, -47.9)
	sign.layers = L_OPEN
	root.add_child(sign)

	var world: WorldEnvironment = WorldEnvironment.new()
	world.name = "WorldEnvironment"
	world.environment = load("res://resources/office_environment.tres") as Environment
	root.add_child(world)
	for spec: Array in [["Ambient", "ambient", -13.0], ["Heartbeat", "heartbeat", -40.0],
			["ChaseLoop", "chase_loop", -60.0], ["Phone", "phone_notify", -5.0],
			["Vibration", "phone_vibrate", -4.0],
			["Spotted", "sting_spotted", -5.0]]:
		var sound: AudioStreamPlayer = AudioStreamPlayer.new()
		sound.name = spec[0]
		sound.stream = load("res://assets/sounds/%s.wav" % spec[1]) as AudioStream
		sound.volume_db = spec[2]
		sound.autoplay = spec[0] == "Ambient"
		root.add_child(sound)


func _place_rescue(root: Node3D) -> void:
	var rescue: Node = Node.new()
	rescue.name = "Rescue"
	rescue.set_script(load("res://scenes/level/rescue.gd"))
	root.add_child(rescue)
	rescue.set(&"tuning", load("res://resources/tuning/slice.tres"))
	rescue.set(&"covers", _covers)
	rescue.set(&"cover_yaws", _cover_yaws)
	rescue.set(&"coworker_path", rescue.get_path_to(root.find_child("CoworkerCurly", true, false)))
	rescue.set(&"terminal_path", rescue.get_path_to(root.find_child("Terminal", true, false)))
	_instance(rescue, "res://scenes/coworkers/companion.tscn", "Companion", Vector3.ZERO)
	# In the aisle behind his chair.
	var chair: Vector3 = _slot_transform(LOOP_SLOT) * Vector3(0, 0.02, 1.75)
	_marker(rescue, "Checkpoint", chair, 180.0)


## After doors, phones and texts: it holds the paths to all of them.
func _place_colleagues(root: Node3D) -> void:
	var node: Node = Node.new()
	node.name = "Colleagues"
	node.set_script(load("res://scenes/level/colleagues.gd"))
	root.add_child(node)
	node.set(&"tuning", load("res://resources/tuning/colleagues.tres"))
	var path: Callable = func(id: String) -> NodePath:
		return node.get_path_to(root.find_child(id, true, false))
	node.set(&"coworker_paths", [path.call("CoworkerHooded"), path.call("CoworkerRaglan"),
			path.call("CoworkerVest")] as Array[NodePath])
	node.set(&"receipt_path", path.call("ExpenseReceipt"))
	node.set(&"monitor_path", path.call("ExpenseMonitor"))
	node.set(&"panel_path", path.call("MeetingPanel"))
	node.set(&"totem_path", path.call("RenewalTotem"))
	node.set(&"pantry_lamp_path", node.get_path_to(root.get_node("Navigation/PantryProps/Lamp")))
	node.set(&"glass_door_paths", [node.get_path_to(root.get_node("Doors/Meeting")),
			node.get_path_to(root.get_node("Doors/PantryMeeting")),
			node.get_path_to(root.get_node("Doors/MeetingTree"))] as Array[NodePath])
	var panel: Node3D = root.find_child("MeetingPanel", true, false) as Node3D
	var from_panel: Callable = func(id: String) -> NodePath:
		return panel.get_path_to(root.find_child(id, true, false))
	panel.set(&"lens_paths", [from_panel.call("Lens1"), from_panel.call("Lens2")] as Array[NodePath])
	panel.set(&"screen_path", from_panel.call("BigScreen"))
	panel.set(&"light_path", from_panel.call("BigScreenLight"))
	panel.set(&"text_paths", [from_panel.call("BigScreenTitle"), from_panel.call("BigScreenLog")]
			as Array[NodePath])
	var speakers: Node3D = _pivot(node, "Speakers", Vector3.ZERO)
	for at: Vector3 in SPEAKERS:
		_marker(speakers, "Speaker", at)
	_marker(node, "Stairs", Vector3(CORRIDOR_X, 0, -50.2))
	var voices: Array[String] = ["expenses", "meeting", "contract"]
	var looks: Array[String] = ["hooded", "raglan", "vest"]
	for i: int in 3:
		_marker(node, "Place%d" % (i + 1), RESTARTS[i][0], RESTARTS[i][1])
		_marker(node, "Waiting%d" % (i + 1), WAITING[i][0], WAITING[i][1])
		var evacuee: Node3D = _instance(node, "res://scenes/coworkers/evacuee.tscn", "Evacuee%d" % (i + 1),
				Vector3.ZERO)
		evacuee.set(&"index", i)
		evacuee.set(&"body_scene", load("res://scenes/coworkers/%s_body.tscn" % looks[i]))
		evacuee.set(&"thanks", load("res://resources/voices/%s_thanks.tres" % voices[i]))
		evacuee.set(&"greeting", load("res://resources/voices/%s_greeting.tres" % voices[i]))
		evacuee.set(&"place_path", NodePath("../Waiting%d" % (i + 1)))
		evacuee.set(&"stairs_path", NodePath("../Stairs"))
	_sound(node, "Shout", "voice_m_grito", 6.0, 14.0, 70.0)


## Few and short: they have to be read at 320x240.
func _place_texts(p: Node3D) -> void:
	var green: Color = Color(0.55, 1.0, 0.65)
	var red: Color = Color(1.0, 0.42, 0.36)
	var pale: Color = Color(0.75, 0.92, 1.0)
	# The big screen: a red title that reads from across the room and the log rolling below it.
	_text(p, "BigScreenTitle", "{deploy_system} CAIU", Vector3(3.25, 2.5, -0.09), 180, 0.085,
			red).visibility_range_end = 20.0
	_log(_text(p, "BigScreenLog", "> build ok\n> tabela travada\n> rollback: segunda\n"
			+ "> tentando de novo\n> avisando {manager}",
			Vector3(3.25, 1.5, -0.09), 180, 0.042, green), 2, 1.7)
	_text(p, "MeetingTvTitle", "{deploy_system} 500", Vector3(16.09, 2.24, -30.25), -90, 0.024, red)
	_log(_text(p, "MeetingTvLog", "{access}\n  sem rede\n{expenses}\n  212 na fila\n{projects}\n  0%\n"
			+ "{meetings}\n  47 novas", Vector3(16.09, 1.93, -30.25), -90, 0.024, pale), 4, 1.4)
	_text(p, "SmallRoomTv", "{projects}\nMarco 1: atrasado\nMarco 2: atrasado\nMarco 3: sexta",
			Vector3(16.09, 1.9, -13.72), -90, 0.0142, pale)
	for key: String in LIT_SLOTS:
		if LIT_SLOTS[key].is_empty():
			continue
		var at: Transform3D = _slot_transform(key)
		var label: Label3D = _text(p, "MonitorText", LIT_SLOTS[key], at * Vector3(0, 1.07, -0.105),
				0.0 if key.ends_with(" 1") else 180.0, 0.009 if key == OWN_SLOT else 0.0066,
				red if key == OWN_SLOT else pale, true)
		label.autowrap_mode = TextServer.AUTOWRAP_WORD
		label.width = 0.52 / label.pixel_size
		if key == LOOP_SLOT:
			label.autowrap_mode = TextServer.AUTOWRAP_OFF
			_log(label, 3, 0.45)
	var ink: Color = Color(0.1, 0.12, 0.2)
	_text(p, "PosterProjects", "{projects}:\ntudo no prazo", Vector3(8.96, 1.28, -35.0), -90, 0.0095, ink,
			true)
	_text(p, "PosterExpenses", "{expenses}:\nvocê já lançou?", Vector3(8.96, 1.28, -7.6), -90, 0.0095, ink,
			true)
	_text(p, "PosterMeetings", "{meetings}:\ndizer não é opção", Vector3(-4.64, 1.33, -4.6), -90, 0.0095, ink,
			true)
	_text(p, "ServersDoorName", "SERVIDORES", Vector3(8.98, 2.46, -3.6), -90, 0.022,
			Color(0.2, 0.25, 0.4), true)
	_text(p, "ManagerDoorName", "{manager}", Vector3(-7.4, 1.72, -8.1), 180, 0.02, Color(0.95, 0.95, 0.9),
			true)


func _log(label: Label3D, lines: int, seconds: float) -> void:
	label.set(&"rolling_lines", lines)
	label.set(&"line_seconds", seconds)
