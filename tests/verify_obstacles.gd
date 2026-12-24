extends TestCase
## The Manager never jams around desks, plants, pillars and coworkers: noises beside each of them
## call him there, one after the other.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const MAX_STILL_SECONDS: float = 6.0
const SECONDS_PER_TARGET: float = 30.0
const KINDS: Dictionary[String, String] = {
	"desks": "Row*Bank*", "plants": "PlantBody*", "pillars": "PillarBody*", "coworkers": "Coworker?*"}

var _level: Office
var _longest: int = 0
var _still: int = 0
var _origin: Vector3 = Vector3.ZERO


func _run() -> void:
	var game: Game = GAME.instantiate() as Game
	game.random_seed = 8
	add_child(game)
	await frames(5)
	game.start_attempt()
	await frames(3)
	_level = game.level
	_level.player.controls_enabled = false
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	_level.summon_manager()
	for kind: String in KINDS:
		await _test_kind(kind, KINDS[kind])
	await _test_pressed_on_corners()
	check(game.state == Game.State.PLAYING, "obstacles: the hidden player was not found")
	game.queue_free()
	await frames(3)


func _test_kind(kind: String, pattern: String) -> void:
	var nodes: Array[Node] = _level.find_children(pattern, "Node3D", true, false)
	var missed: Array[String] = []
	_longest = 0
	_still = 0
	for i: int in nodes.size():
		var obstacle: Node3D = nodes[i] as Node3D
		# Alternating sides, so that he has to go around.
		var side: Vector3 = Vector3(0.3, 0, 0.9 if i % 2 == 0 else -0.9)
		var at: Vector3 = obstacle.global_position + side
		at.y = 0.0
		if at.distance_to(_nearest(at)) > 0.8: # Behind a wall: the other side.
			at -= side * 2.0
		if not await _visit(at):
			missed.append("%s %s" % [obstacle.name, at])
	check(nodes.size() >= 4 and missed.is_empty(), "%s: he reaches all %d %s"
			% [kind, nodes.size(), missed])
	var seconds: float = float(_longest) / Engine.physics_ticks_per_second
	check(seconds <= MAX_STILL_SECONDS, "%s: longest stop %.1f s" % [kind, seconds])


func _nearest(at: Vector3) -> Vector3:
	return NavigationServer3D.map_get_closest_point(_level.get_world_3d().navigation_map, at)


## Pressed against the corner of a desk, exactly one body radius away, he slides around it. He used
## to stop there for good: every new path started from the same place.
func _test_pressed_on_corners() -> void:
	var manager: Manager = _level.manager
	var jammed: Array[String] = []
	var corners: int = 0
	for node: Node in _level.find_children("Row*Bank*", "Node3D", true, false):
		var body: Node3D = node.get_node_or_null("Body") as Node3D
		if body == null:
			continue
		var box: BoxShape3D = (body.get_child(0) as CollisionShape3D).shape as BoxShape3D
		for side: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(-1, 1), Vector2(1, 1)]:
			var corner: Vector3 = body.global_position + Vector3(
					side.x * box.size.x * 0.5, 0, side.y * box.size.z * 0.5)
			var from: Vector3 = corner + Vector3(side.x * 0.235, 0, side.y * 0.153)
			from.y = 0.001
			if from.distance_to(_nearest(from)) > 0.4: # Another piece of furniture is there.
				continue
			corners += 1
			manager.global_position = from
			manager.velocity = Vector3.ZERO
			manager.hear(corner + Vector3(-side.x * 1.2, 0, side.y * 1.9), 100.0)
			await frames(240)
			if manager.global_position.distance_to(from) < 0.5:
				jammed.append("%s %s" % [node.name, side])
	check(corners >= 20 and jammed.is_empty(), "corners: he slides around all %d %s"
			% [corners, jammed])


## Calls him with a noise and follows him until he is as near as the navmesh allows.
func _visit(at: Vector3) -> bool:
	var manager: Manager = _level.manager
	var near: Vector3 = _nearest(at)
	manager.hear(at, 100.0)
	for i: int in int(SECONDS_PER_TARGET * Engine.physics_ticks_per_second):
		await get_tree().physics_frame
		var here: Vector3 = manager.global_position
		if here.distance_to(_origin) > 0.3:
			_origin = here
			_still = 0
		else:
			_still += 1
			_longest = maxi(_longest, _still)
		if Vector2(here.x - near.x, here.z - near.z).length() < 0.8:
			return true
	return false
