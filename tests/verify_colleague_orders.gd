extends TestCase
## Whatever the order of the three optional rescues, and of the steps inside them, before or after the
## rollback, everybody can still be saved and leave. What a step refuses now, it accepts later.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")

enum Try { RECEIPT, ATTACH, MEETING, RENEW, ROLLBACK }

var _level: Office
var _crew: Colleagues
var _escaped: bool = false


func _run() -> void:
	var orders: Array[Array] = []
	_permute([], Try.values(), orders)
	var stuck: Array[String] = []
	var rescues: Dictionary[String, bool] = {}
	for order: Array in orders:
		await _open()
		for step: Try in order:
			await _attempt(step)
		# What was refused is tried again, in the same order.
		for step: Try in order:
			await _attempt(step)
		for step: Try in order:
			await _attempt(step)
		rescues[str(_crew.roster.order)] = true
		await _leave()
		if not _escaped or not _crew.roster.is_complete():
			stuck.append(str(order))
		_level.queue_free()
		await frames(2)
	check(orders.size() == 120 and stuck.is_empty(),
			"orders: everybody leaves in all %d (%d stuck) %s" % [orders.size(), stuck.size(), stuck.slice(0, 3)])
	check(rescues.size() == 6, "orders: the three are saved in the %d possible orders" % rescues.size())
	await _test_switches()
	await _test_leaving_at_any_time()


func _permute(chosen: Array, left: Array, into: Array[Array]) -> void:
	if left.is_empty():
		into.append(chosen)
	for item: Variant in left:
		var rest: Array = left.duplicate()
		rest.erase(item)
		_permute(chosen + [item], rest, into)


func _open() -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	_crew = _level.colleagues
	_escaped = false
	_level.player_escaped.connect(func() -> void: _escaped = true)
	_level.begin(false, 9, false)
	await frames(2)


func _place(at: Vector3) -> void:
	_level.player.global_position = Vector3(at.x, 0.02, at.z)
	await frames(2)


func _attempt(step: Try) -> void:
	match step:
		Try.RECEIPT:
			if is_instance_valid(_crew.receipt):
				(_crew.receipt.get_node("Interactable") as Interactable).interact(_level.player)
		Try.ATTACH:
			_crew.monitor.interact(_level.player)
			_crew.monitor.hold(99.0)
		Try.MEETING:
			for i: int in EndlessMeeting.SWITCHES:
				_crew.panel._switches[i].interact(_level.player)
		Try.RENEW:
			for i: int in ContractRenewal.STEPS:
				_crew.totem.use_point.interact(_level.player)
				_crew.totem.use_point.hold(99.0)
		Try.ROLLBACK:
			if not _level.rescue.mission.rolled_back:
				if is_instance_valid(_level.badge):
					(_level.badge.get_node("Interactable") as Interactable).interact(_level.player)
				await _place(_level.rescue.terminal.to_global(Vector3(0, 0, 0.85)))
				_level.rescue.terminal.use_point.hold(999.0)
	await frames(1)


func _leave() -> void:
	var exit: Vector3 = _level.exit_door.global_position
	await _place(_level.rescue.companion.global_position + Vector3(0.6, 0, 0))
	await frames(3)
	await _place(exit + Vector3(0, 0, 1.0))
	_level.rescue.companion.global_position = exit + Vector3(-1.0, 0, 2.0)
	await frames(2)
	(_level.exit_door.get_node("Reader") as Interactable).interact(_level.player)
	await frames(1)
	if _level.exit_door.state == ExitDoor.State.UNLOCKING:
		_level.exit_door._unlock_left = 0.02
		await _place(exit + Vector3(0, 0, -1.1))
		await frames(10)


func _test_switches() -> void:
	var orders: Array[Array] = []
	_permute([], [0, 1, 2], orders)
	var ended: int = 0
	for order: Array in orders:
		await _open()
		await _attempt(Try.ROLLBACK)
		for i: int in order:
			_crew.panel._switches[i].interact(_level.player)
		ended += 1 if _crew.roster.is_saved(Roster.Who.MEETING) else 0
		_level.queue_free()
		await frames(2)
	check(ended == 6, "orders: the switches in any order (%d of 6)" % ended)


## With any of the eight combinations saved, and even with a mission halfway, the exit works.
func _test_leaving_at_any_time() -> void:
	var left: int = 0
	var combinations: Dictionary[int, bool] = {}
	var locked: int = 0
	for mask: int in 8:
		await _open()
		await _attempt(Try.ROLLBACK)
		await _attempt(Try.RECEIPT)
		if mask & 1:
			await _attempt(Try.ATTACH)
		if mask & 2:
			await _attempt(Try.MEETING)
		else:
			_crew.panel._switches[1].interact(_level.player)
		if mask & 4:
			await _attempt(Try.RENEW)
		else:
			_crew.totem.use_point.hold(2.0) # A third of the first step: a single long hold signs it.
		var saved: int = 0
		for i: int in Roster.OTHERS.size():
			saved |= int(_crew.roster.is_saved(Roster.OTHERS[i])) << i
		combinations[saved] = true
		check(saved == mask, "orders: saved exactly the combination %d (%d)" % [mask, saved])
		locked += 1 if (_level.get_node("Doors/Meeting") as Door).is_locked else 0
		await _leave()
		left += 1 if _escaped else 0
		_level.queue_free()
		await frames(2)
	check(combinations.size() == 8 and locked == 4,
			"orders: %d different combinations, %d with the glass room locked" % [combinations.size(), locked])
	check(left == 8, "orders: the player may leave with any of them saved (%d of 8)" % left)
