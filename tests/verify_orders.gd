extends TestCase
## Whatever the order of the steps, the attempt can still be finished. Goes through every order, with
## the real objects of the level: what a step refuses now, it has to accept later.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")

enum Try { COWORKER, BADGE, ROLLBACK, FETCH, READER }

var _level: Office
var _escaped: bool = false


func _run() -> void:
	var orders: Array[Array] = []
	_permute([], Try.values(), orders)
	var stuck: Array[String] = []
	var trapped: Array[String] = []
	for order: Array in orders:
		await _open()
		for step: Try in order:
			await _attempt(step)
			if step == Try.ROLLBACK and not await _can_leave_servers():
				trapped.append(_describe(order))
		# From here on, only what the pause menu tells the player to do.
		for i: int in Mission.Step.DONE:
			await _follow_objective()
		if not _escaped:
			stuck.append("%s stops at %s" % [_describe(order),
					Mission.Step.keys()[_level.rescue.mission.step()]])
		_level.queue_free()
		await frames(2)
	check(orders.size() == 120, "orders: all %d of them" % orders.size())
	check(trapped.is_empty(), "orders: the server room can always be left %s" % [trapped])
	check(stuck.is_empty(), "orders: the mission can always be finished (%d stuck) %s"
			% [stuck.size(), stuck.slice(0, 3)])


func _permute(chosen: Array, left: Array, into: Array[Array]) -> void:
	if left.is_empty():
		into.append(chosen)
	for item: Variant in left:
		var rest: Array = left.duplicate()
		rest.erase(item)
		_permute(chosen + [item], rest, into)


func _describe(order: Array) -> String:
	return " > ".join(order.map(func(step: Try) -> String: return Try.keys()[step]))


func _open() -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	_escaped = false
	_level.player_escaped.connect(func() -> void: _escaped = true)
	_level.begin(false, 9, false)
	await frames(2)


func _place(at: Vector3) -> void:
	_level.player.global_position = Vector3(at.x, 0.02, at.z)
	await frames(2)


func _press(path: Node) -> void:
	(path as Interactable).interact(_level.player)
	await frames(1)


func _attempt(step: Try) -> void:
	var exit: Vector3 = _level.exit_door.global_position
	match step:
		Try.COWORKER:
			await _press(_level.rescue.coworker.get_node("Interactable"))
		Try.BADGE:
			if is_instance_valid(_level.badge):
				await _press(_level.badge.get_node("Interactable"))
		Try.ROLLBACK:
			# Inside even without the badge, as whoever slips in behind the Manager.
			await _place(_level.rescue.terminal.to_global(Vector3(0, 0, 0.85)))
			await _press(_level.rescue.terminal.use_point)
			_level.rescue.terminal.use_point.hold(999.0)
			await frames(1)
		Try.FETCH:
			await _place(_level.rescue.checkpoint.global_position)
			await frames(3)
		Try.READER:
			await _place(exit + Vector3(0, 0, 1.0))
			if _level.rescue.mission.joined:
				_level.rescue.companion.global_position = exit + Vector3(-1.0, 0, 2.0)
				await frames(2)
			await _press(_level.exit_door.get_node("Reader"))
			if _level.exit_door.state == ExitDoor.State.UNLOCKING:
				_level.exit_door._unlock_left = 0.02
				await _place(exit + Vector3(0, 0, -1.1))
				await frames(10)


## The door, closed, from the inside.
func _can_leave_servers() -> bool:
	var door: Door = _level.get_node("Doors/Servers") as Door
	await _place(door.to_global(Vector3(0, 0, 1.2)))
	await _press(door.get_node("Hinge/Handle"))
	var opened: bool = door.is_open
	if opened:
		await _press(door.get_node("Hinge/Handle"))
	return opened


func _follow_objective() -> void:
	match _level.rescue.mission.step():
		Mission.Step.FIND:
			await _attempt(Try.COWORKER)
		Mission.Step.BADGE:
			await _attempt(Try.BADGE)
		Mission.Step.SERVERS:
			await _attempt(Try.ROLLBACK)
		Mission.Step.FETCH:
			await _attempt(Try.FETCH)
		Mission.Step.EXIT:
			await _attempt(Try.READER)
