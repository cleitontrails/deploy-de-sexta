extends TestCase
## The rescued coworker on the real floor: follows everywhere without jamming, imitates the pace,
## hides under desks and is never in anybody's way.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")
const OPEN_FLOOR: Vector3 = Vector3(1.0, 0.02, -30.9)

var _level: Office
var _bot: PlayerBot


func _run() -> void:
	await _test_tour()
	await _test_paces()
	await _test_left_behind()
	await _test_covers()
	await _test_hides_under_desk()
	await _test_hides_without_desk()
	await _test_not_in_the_way()
	await _test_manager_walks_through()
	await _test_gives_away()


func _open(at: Vector3) -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	_level.begin(true, 12, false)
	_level.player.global_position = at
	_bot = PlayerBot.new()
	add_child(_bot)
	_bot.setup(_level.player)
	await frames(5)
	await free_companion(_level)
	await wait_until(func() -> bool: return _brain().state == CompanionBrain.State.FOLLOW, 2.0)


func _close() -> void:
	_bot.release()
	_bot.queue_free()
	_level.queue_free()
	await frames(3)


func _companion() -> Companion:
	return _level.rescue.companion


func _brain() -> CompanionBrain:
	return _companion().brain


func _gap() -> float:
	return _companion().global_position.distance_to(_level.player.global_position)


## Through every patrol point: all rooms, doors, desks and corners of the floor.
func _test_tour() -> void:
	await _open(Vector3(7.4, 0.02, -40))
	var behind: Array[int] = [0, 0] # current and longest, in frames
	var widest: Array[float] = [0.0]
	var jumps: Array[int] = [0]
	var last: Array[Vector3] = [_companion().global_position]
	var watch: Callable = func() -> void:
		var here: Vector3 = _companion().global_position
		widest[0] = maxf(widest[0], _gap())
		behind[0] = behind[0] + 1 if _gap() > 5.0 else 0
		behind[1] = maxi(behind[1], behind[0])
		if here.distance_to(last[0]) > 0.2:
			jumps[0] += 1
		last[0] = here
	get_tree().physics_frame.connect(watch)
	var missed: int = 0
	var points: PackedVector3Array = _level.patrol_positions()
	for point: Vector3 in points:
		if not await _bot.go_to(point, 0.6, 60.0):
			missed += 1
	await frames(120)
	get_tree().physics_frame.disconnect(watch)
	check(missed == 0, "tour: the player goes through all %d points" % points.size())
	check(_brain().state == CompanionBrain.State.FOLLOW and _gap() < 3.0,
			"tour: he is still beside the player at the end (%.1f m)" % _gap())
	check(widest[0] < _level.rescue.companion.tuning.lose_distance,
			"tour: never left behind (%.1f m at most)" % widest[0])
	check(behind[1] < 4 * 60, "tour: longest time more than 5 m behind: %.1f s" % (behind[1] / 60.0))
	check(jumps[0] == 0, "tour: walks, never jumps")
	await _close()


func _test_paces() -> void:
	await _open(Vector3(7.4, 0.02, -8))
	Input.action_press(&"run")
	_bot.go_to(Vector3(7.4, 0, -30), 0.5, 20.0)
	await frames(120)
	check(_brain().gait == CompanionBrain.Gait.RUN and _gap() < 5.0,
			"pace: runs with the player (%.1f m)" % _gap())
	Input.action_release(&"run")
	Input.action_press(&"crouch")
	await frames(150)
	check(_companion().is_low() and _gap() < 4.0, "pace: crouches with the player (%.1f m)" % _gap())
	var noises: Array[int] = [0]
	_companion().noise_made.connect(func(_at: Vector3, _radius: float) -> void: noises[0] += 1)
	await frames(120)
	check(noises[0] == 0, "pace: crouched he makes no noise")
	Input.action_release(&"crouch")
	await frames(120)
	check(noises[0] > 0 and not _companion().is_low(), "pace: on his feet he does")
	await wait_until(func() -> bool: return _level.player.velocity.length() < 0.1, 20.0)
	await _close()


func _test_left_behind() -> void:
	await _open(OPEN_FLOOR)
	var said: Array[String] = []
	_companion().spoke.connect(func(text: String) -> void: said.append(text))
	_level.player.global_position = Vector3(7.4, 0.02, -6)
	await frames(60)
	var stopped: Vector3 = _companion().global_position
	check(_brain().state == CompanionBrain.State.WAIT and _companion().is_low(),
			"left behind: stops and waits bent over")
	check(said.size() == 1, "left behind: the player reads that he stopped, however far %s" % [said])
	await frames(120)
	check(_companion().global_position.distance_to(stopped) < 0.3, "left behind: stays there")
	_level.player.global_position = stopped + Vector3(5, 0, 0)
	await frames(30)
	check(_brain().state == CompanionBrain.State.FOLLOW, "left behind: follows again on return")
	await _close()


func _test_covers() -> void:
	await _open(OPEN_FLOOR)
	var map: RID = _level.get_world_3d().navigation_map
	var covers: PackedVector3Array = _companion().covers
	var bad: Array[Vector3] = []
	for i: int in covers.size():
		var approach: Vector3 = _companion().cover_approach(i)
		var way: PackedVector3Array = NavigationServer3D.map_get_path(map, OPEN_FLOOR, approach, true)
		if way.is_empty() or way[way.size() - 1].distance_to(approach) > 0.4 \
				or Vector2(approach.x - covers[i].x, approach.z - covers[i].z).length() > 2.0:
			bad.append(covers[i])
	check(covers.size() >= 60 and bad.is_empty(), "covers: he can get under all %d desks %s"
			% [covers.size(), bad])
	await _close()


func _test_hides_under_desk() -> void:
	for id: String in ["DeskMiddle", "DeskNorth", "CorridorLocker"]:
		var spot: HidingSpot = null
		await _open(OPEN_FLOOR)
		spot = _level.find_child(id) as HidingSpot
		_level.player.global_position = spot.entrance_position()
		_companion().global_position = NavigationServer3D.map_get_closest_point(
				_level.get_world_3d().navigation_map, spot.entrance_position() + Vector3(-1.2, 0, 0.3))
		await frames(20)
		_level.player.enter_hiding(spot)
		var under: bool = await wait_until(
				func() -> bool: return _companion().is_under_desk(), 10.0)
		var at: Vector3 = _companion().global_position
		check(under and _companion().is_low() and at in _companion().covers,
				"hiding (%s): gets under a desk %.1f m away" % [id, at.distance_to(spot.global_position)])
		await frames(120)
		check(_companion().global_position == at, "hiding (%s): stays there" % id)
		_level.player.leave_hiding()
		var back: Callable = func() -> bool:
			return _brain().state == CompanionBrain.State.FOLLOW and _gap() < 3.0 \
					and not _companion().is_under_desk()
		var out: bool = await wait_until(back, 10.0)
		check(out, "hiding (%s): comes out and joins the player" % id)
		await _close()


func _test_hides_without_desk() -> void:
	await _open(Vector3(12.6, 0.02, -23.0))
	_companion().covers = PackedVector3Array()
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	await frames(60)
	check(_companion().is_low() and not _companion().is_under_desk(),
			"hiding: without a desk nearby, he crouches where he is")
	await _close()


## Him standing in the doorway, the player goes through in the same time.
func _test_not_in_the_way() -> void:
	var times: Array[int] = []
	for blocked: bool in [false, true]:
		await _open(Vector3(11.5, 0.02, -26.2))
		_companion().set_physics_process(false)
		_companion().global_position = Vector3(9.2, 0, -26.2) if blocked else Vector3(12, 0, -31.8)
		_level.player.look_at_point(Vector3(9.1, 1.1, -26.2))
		(_level.get_node("Doors/Meeting/Hinge/Handle") as Interactable).interact(_level.player)
		await frames(40)
		var start: int = Engine.get_physics_frames()
		var through: bool = await _bot.go_to(Vector3(7.4, 0, -26.2), 0.4, 12.0)
		times.append(Engine.get_physics_frames() - start if through else 9999)
		await _close()
	check(times[1] < 9999 and absi(times[1] - times[0]) <= 6,
			"passage: he does not hold the player in a doorway (%d and %d frames)" % times)


func _test_manager_walks_through() -> void:
	var times: Array[int] = []
	for blocked: bool in [false, true]:
		await _open(OPEN_FLOOR)
		_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
		_companion().set_physics_process(false)
		_companion().active = false # Only his body matters here.
		_companion().global_position = Vector3(9.2, 0, -14.4) if blocked else OPEN_FLOOR
		_level.summon_manager(Vector3(7.4, 0.02, -14.4), -PI * 0.5)
		await frames(2)
		_level.manager.hear(Vector3(11.0, 0, -14.6), 60.0)
		var start: int = Engine.get_physics_frames()
		var through: bool = await wait_until(
				func() -> bool: return _level.manager.global_position.x > 10.2, 15.0)
		times.append(Engine.get_physics_frames() - start if through else 9999)
		await _close()
	check(times[1] < 9999 and absi(times[1] - times[0]) <= 6,
			"passage: he does not hold the Manager in a doorway (%d and %d frames)" % times)


## Same place and time: standing, the Manager comes; bent over, he does not.
func _test_gives_away() -> void:
	for crouched: bool in [false, true]:
		await _open(Vector3(7.4, 0.02, -30))
		_level.player.global_position = Vector3(12.0, 0.02, -39.0)
		_companion().set_physics_process(false)
		_companion().global_position = Vector3(7.4, 0, -28.0)
		_brain().state = CompanionBrain.State.WAIT if crouched else CompanionBrain.State.FOLLOW
		_brain().gait = CompanionBrain.Gait.STAND
		_level.summon_manager(Vector3(7.4, 0.02, -23.0), 0.0)
		var came: bool = await wait_until(
				func() -> bool: return _level.manager.brain.state == ManagerBrain.State.INVESTIGATE, 4.0)
		check(came != crouched, "sight: %s" % ["bent over, he gives nothing away" if crouched
				else "standing in his sight, the Manager comes to look"])
		if came:
			check(_level.manager.brain.target.distance_to(_companion().global_position) < 0.5,
					"sight: he goes to the coworker's place, not to the player's")
		await _close()
