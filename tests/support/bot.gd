class_name PlayerBot
extends Node
## Plays through the real input actions: follows the navmesh, opens doors and uses items.

const ACTIONS: Array[StringName] = [&"move_forward", &"run", &"interact", &"crouch"]

var player: Player
var path: PackedVector3Array = PackedVector3Array()

var _cursor: int = 0


func setup(target: Player) -> void:
	player = target


func release() -> void:
	for action: StringName in ACTIONS:
		Input.action_release(action)


## Walks to the point. Returns false if the time runs out.
func go_to(target: Vector3, tolerance: float, seconds: float) -> bool:
	var map: RID = player.get_world_3d().navigation_map
	path = NavigationServer3D.map_get_path(map, player.global_position, target, true)
	_cursor = 0
	for i: int in int(seconds * Engine.physics_ticks_per_second):
		if not is_instance_valid(player):
			break
		if _flat(player.global_position, target) <= tolerance:
			release()
			return true
		if not player.controls_enabled:
			break
		_steer(target)
		await get_tree().physics_frame
	release()
	return false


## Looks at the point and presses E for one step.
func use(point: Vector3) -> void:
	player.look_at_point(point)
	await get_tree().physics_frame
	await get_tree().physics_frame
	Input.action_press(&"interact")
	await get_tree().physics_frame
	await get_tree().physics_frame
	Input.action_release(&"interact")
	await get_tree().physics_frame


## Keeps E pressed on the point until the condition holds.
func hold(point: Vector3, done: Callable, seconds: float) -> bool:
	player.look_at_point(point)
	await get_tree().physics_frame
	await get_tree().physics_frame
	Input.action_press(&"interact")
	for i: int in int(seconds * Engine.physics_ticks_per_second):
		await get_tree().physics_frame
		if done.call() or not player.controls_enabled:
			break
	Input.action_release(&"interact")
	return done.call()


func _steer(target: Vector3) -> void:
	while _cursor < path.size() and _flat(player.global_position, path[_cursor]) < 0.25:
		_cursor += 1
	var next: Vector3 = path[_cursor] if _cursor < path.size() else target
	player.look_at_point(Vector3(next.x, player.eye_position().y, next.z))
	Input.action_press(&"move_forward")
	# A closed door ahead: opens it, one press at a time.
	Input.action_release(&"interact")
	if player.interaction_prompt() == "Abrir porta" and Engine.get_physics_frames() % 10 == 0:
		Input.action_press(&"interact")


func _flat(a: Vector3, b: Vector3) -> float:
	return Vector2(a.x - b.x, a.z - b.z).length()
