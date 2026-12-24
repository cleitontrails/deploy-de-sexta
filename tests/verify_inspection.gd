extends TestCase
## He looks inside hiding places: always warns before, catches only who is there, and hiding far
## from the last place he saw stays safe.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")
const LOST_AT: Vector3 = Vector3(7.4, 0.02, -41.0) ## Beside CorridorLocker.

var _level: Office
var _caught: Array[ManagerBrain.Reason] = []
var _said: Array[String] = []


func _run() -> void:
	await _test_player_inside("CorridorLocker", LOST_AT)
	await _test_player_inside("DeskSouth", Vector3(4.6, 0.02, -9.8))
	await _test_player_elsewhere()
	await _test_leaving_in_time(false)
	await _test_leaving_in_time(true)
	await _test_safe_strategies()


func _open(chance: float, seed_value: int) -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	var tuning: ManagerTuning = _level.manager.tuning.duplicate() as ManagerTuning
	tuning.inspect_chance = chance
	_level.manager.tuning = tuning
	_caught.clear()
	_said.clear()
	_level.player_caught.connect(func(why: ManagerBrain.Reason) -> void: _caught.append(why))
	_level.subtitle_requested.connect(func(text: String) -> void: _said.append(text))
	_level.begin(true, seed_value)
	_level.player.controls_enabled = false
	await frames(5)


func _close() -> void:
	_level.queue_free()
	await frames(3)


func _state() -> ManagerBrain.State:
	return _level.manager.brain.state


func _spot(id: String) -> HidingSpot:
	return _level.find_child(id) as HidingSpot


## The chase ends at [param last_known]: he knows that place and nothing else.
func _lose_player(last_known: Vector3, spot: HidingSpot) -> void:
	_level.player.enter_hiding(spot)
	await frames(3)
	_level.summon_manager(last_known, 0.0)
	await frames(2)
	var brain: ManagerBrain = _level.manager.brain
	brain._start_chase(ManagerBrain.Reason.SIGHT)
	brain.target = last_known
	brain._unseen_time = _level.manager.tuning.chase_grace + 0.1


func _test_player_inside(id: String, lost_at: Vector3) -> void:
	await _open(1.0, 4)
	var spot: HidingSpot = _spot(id)
	await _lose_player(lost_at, spot)
	# The likeliest place, not always the nearest: here only this one is near enough.
	var warned: bool = await wait_until(
			func() -> bool: return _state() == ManagerBrain.State.INSPECT, 10.0)
	var gap: float = _level.manager.global_position.distance_to(spot.entrance_position())
	check(warned and gap > 1.2, "inspection (%s): stops and speaks %.1f m away" % [id, gap])
	check(not _said.is_empty(), "inspection (%s): says \"%s\"" % [id, "" if _said.is_empty()
			else _said[_said.size() - 1]])
	var started: float = _level.elapsed
	var got: bool = await wait_until(func() -> bool: return not _caught.is_empty(), 20.0)
	check(got and _caught[0] == ManagerBrain.Reason.INSPECTION,
			"inspection (%s): catches who is inside" % id)
	check(_level.elapsed - started >= 4.0, "inspection (%s): %.1f s to react after the warning"
			% [id, _level.elapsed - started])
	check(Game.REASONS.has(ManagerBrain.Reason.INSPECTION), "inspection: the capture screen explains it")
	await _close()


func _test_player_elsewhere() -> void:
	await _open(1.0, 4)
	var steps: Array[ManagerBrain.InspectStep] = []
	await _lose_player(LOST_AT, _spot("MeetingLocker"))
	_level.manager.brain.inspect_step_changed.connect(
			func(step: ManagerBrain.InspectStep) -> void: steps.append(step))
	var front: Node3D = _spot("CorridorLocker").get_node("Front") as Node3D
	var widest: Array[float] = [0.0]
	var done: Callable = func() -> bool:
		widest[0] = maxf(widest[0], absf(front.rotation_degrees.y))
		return _state() == ManagerBrain.State.PATROL
	var over: bool = await wait_until(done, 60.0)
	check(steps.has(ManagerBrain.InspectStep.LOOK) and widest[0] > 90.0,
			"inspection: opens the empty locker (%.0f degrees)" % widest[0])
	check(over and _caught.is_empty(), "inspection: nobody there, goes back to PATROL")
	await wait_until(func() -> bool: return absf(front.rotation_degrees.y) < 0.1, 8.0)
	check(absf(front.rotation_degrees.y) < 0.1, "inspection: the locker closes again")
	await _close()


## Getting out during the warning: in a hurry he hears it, crouched he does not.
func _test_leaving_in_time(crouched: bool) -> void:
	await _open(1.0, 4)
	await _lose_player(Vector3(7.4, 0.02, -38.6), _spot("CorridorLocker"))
	await wait_until(func() -> bool: return _state() == ManagerBrain.State.INSPECT, 10.0)
	# Looking the other way, so that only the noise counts.
	_level.manager.rotation.y = PI
	_level.manager.set_physics_process(false)
	_level.manager._noise_pending = false
	if crouched:
		Input.action_press(&"crouch")
	_level.player.leave_hiding()
	Input.action_release(&"crouch")
	check(_level.manager._noise_pending != crouched, "inspection: leaving %s"
			% ["crouched is silent" if crouched else "in a hurry is heard"])
	await _close()


## With the real chance: hidden far from the last place he saw, or never seen at all.
func _test_safe_strategies() -> void:
	var real: float = preload("res://resources/tuning/manager.tres").inspect_chance
	var caught_far: int = 0
	for i: int in 6:
		await _open(real, 100 + i)
		await _lose_player(Vector3(7.4, 0.02, -22.0), _spot("CorridorLocker"))
		await frames(45 * 60)
		caught_far += _caught.size()
		await _close()
	check(caught_far == 0, "safe: hidden far from the last place he saw, caught %d of 6" % caught_far)
	var caught_unseen: int = 0
	for i: int in 4:
		await _open(real, 200 + i)
		_level.player.enter_hiding(_spot("DeskMiddle"))
		_level.summon_manager()
		await frames(90 * 60)
		caught_unseen += _caught.size()
		await _close()
	check(caught_unseen == 0, "safe: hidden without having been seen, caught %d of 4" % caught_unseen)
