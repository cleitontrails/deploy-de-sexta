extends TestCase
## The level: navigation, senses, hiding and capture with the real scenes and physics.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")
const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SEED: int = 20261218
const IN_MEETING: Vector3 = Vector3(10.9, 0, -25.4)

var _level: Office


func _run() -> void:
	await _test_navigation()
	await _test_sees_and_chases()
	await _test_walls_block_sight()
	await _test_glass()
	await _test_glass_from_behind()
	await _test_desks_are_cover()
	await _test_hears_running()
	await _test_hidden_unseen()
	await _test_hidden_seen()
	await _test_door_closed_on_manager()
	await _test_door_closes_while_he_waits()
	await _test_elevator_never_traps()
	await _test_capture_and_restart()


func _open_level() -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	_level.begin(true, SEED)
	_level.player.controls_enabled = false
	# The navigation map synchronises after the first steps.
	await frames(5)


func _close_level() -> void:
	_level.queue_free()
	await frames(3)


func _place_player(at: Vector3) -> void:
	_level.player.global_position = at + Vector3.UP * 0.02


func _state() -> ManagerBrain.State:
	return _level.manager.brain.state


func _door(id: String) -> Door:
	return _level.get_node("Doors/" + id) as Door


## What the player's E does.
func _use_door(door: Door) -> void:
	(door.get_node("Hinge/Handle") as Interactable).interact(_level.player)


## Manager in the corridor with a reason to go into the meeting room, and the player out of the way.
func _send_manager_to_meeting() -> void:
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	_level.summon_manager(Vector3(7.2, 0.02, -26.2), -PI * 0.5)
	await frames(2)
	_level.manager.hear(IN_MEETING, 60.0)


func _manager_gets_in() -> bool:
	return await wait_until(
			func() -> bool: return _level.manager.global_position.x > 9.95, 15.0)


func _reachable(from: Vector3, to: Vector3, tolerance: float) -> bool:
	var map: RID = _level.get_world_3d().navigation_map
	var path: PackedVector3Array = NavigationServer3D.map_get_path(map, from, to, true)
	if path.is_empty():
		return false
	var end: Vector3 = path[path.size() - 1]
	return Vector2(end.x - to.x, end.z - to.z).length() <= tolerance


func _test_navigation() -> void:
	await _open_level()
	check(_level.player != null and _level.manager != null and _level.exit_door != null,
			"level: loads with player, Manager and exit")
	check(not _level.manager.active, "level: starts without the Manager")
	var entry: Vector3 = (_level.get_node("ManagerEntry") as Marker3D).global_position
	var points: PackedVector3Array = _level.patrol_positions()
	check(points.size() >= 8, "level: has patrol points")
	for i: int in points.size():
		check(_reachable(entry, points[i], 0.3), "navigation: entry -> patrol point %d %s"
				% [i + 1, points[i]])
	check(_reachable(entry, _level.badge.global_position, 1.2), "navigation: entry -> badge")
	check(_reachable(entry, _level.exit_door.global_position + Vector3(0, 0, 0.7), 0.3),
			"navigation: entry -> exit")
	check(_reachable(entry, _level.player.global_position, 0.5), "navigation: entry -> player start")
	var spots: Array[Node] = _level.find_children("*", "HidingSpot")
	check(spots.size() >= 4, "level: has at least 4 hiding spots (%d)" % spots.size())
	for node: Node in spots:
		var spot: HidingSpot = node as HidingSpot
		check(_reachable(entry, spot.entrance_position(), 0.4), "navigation: entry -> " + spot.name)
	await _close_level()


func _test_sees_and_chases() -> void:
	await _open_level()
	_place_player(Vector3(7.4, 0, -20))
	_level.summon_manager(Vector3(7.4, 0.02, -15), 0.0)
	var chased: bool = await wait_until(
			func() -> bool: return _state() == ManagerBrain.State.CHASE, 3.0)
	check(chased, "senses: facing the player, enters CHASE in up to 3 s")
	await _close_level()


func _test_walls_block_sight() -> void:
	# Same positions and same time in both cases: only the door changes.
	var closed: ManagerBrain = await _stare_at_pantry_door(false)
	check(closed.state != ManagerBrain.State.CHASE and closed.awareness == 0.0,
			"senses: a closed door blocks sight")
	var open: ManagerBrain = await _stare_at_pantry_door(true)
	check(open.state == ManagerBrain.State.CHASE, "senses: through the open door he sees the player")


## Player in the pantry, Manager in the corridor facing the door, before he starts to walk.
func _stare_at_pantry_door(open: bool) -> ManagerBrain:
	await _open_level()
	if open:
		_use_door(_door("Pantry"))
		await frames(40)
	_place_player(Vector3(11.0, 0, -37.3))
	_level.summon_manager(Vector3(8.0, 0.02, -37.3), -PI * 0.5)
	await frames(90)
	var brain: ManagerBrain = _level.manager.brain
	await _close_level()
	return brain


## He sees through the glass walls, but has to walk around to reach the player.
func _test_glass() -> void:
	await _open_level()
	var caught: Array[bool] = []
	_level.player_caught.connect(func(_why: ManagerBrain.Reason) -> void: caught.append(true))
	_place_player(Vector3(9.6, 0, -21.4))
	_level.summon_manager(Vector3(8.62, 0.02, -21.4), -PI * 0.5)
	var gap: float = _level.manager.global_position.distance_to(_level.player.global_position)
	check(gap < _level.manager.tuning.catch_distance, "glass: he is within reach, on the other side")
	var chased: bool = await wait_until(
			func() -> bool: return _state() == ManagerBrain.State.CHASE, 3.0)
	check(chased, "glass: he sees the player through it")
	await frames(40)
	check(caught.is_empty(), "glass: he does not catch through it")
	var got: bool = await wait_until(func() -> bool: return not caught.is_empty(), 12.0)
	check(got and _level.manager.global_position.x > 9.2, "glass: he walks around through the door")
	await _close_level()


## Back turned to the glass, he does not notice who is right behind it. Without the glass he does.
func _test_glass_from_behind() -> void:
	for behind_glass: bool in [true, false]:
		await _open_level()
		_place_player(Vector3(9.6 if behind_glass else 7.65, 0, -21.4))
		_level.summon_manager(Vector3(8.6, 0.02, -21.4), PI * 0.5 if behind_glass else -PI * 0.5)
		_level.manager.set_physics_process(false)
		_level.manager.rotation.y = PI * 0.5 if behind_glass else -PI * 0.5
		await frames(2)
		_level.manager._update_senses()
		check(_level.manager._senses.can_see_player != behind_glass
				and _level.manager._senses.too_close != behind_glass,
				"glass: with his back turned, %s" % ["the glass protects" if behind_glass
				else "without glass he notices"])
		await _close_level()


## Same place and time: only crouching changes.
func _test_desks_are_cover() -> void:
	var low: ManagerBrain = await _stare_over_desks(true)
	check(low.state == ManagerBrain.State.PATROL and low.awareness == 0.0,
			"cover: crouched against the desks, he does not see the player")
	var tall: ManagerBrain = await _stare_over_desks(false)
	check(tall.state == ManagerBrain.State.CHASE, "cover: standing at the same place, he does")


func _stare_over_desks(crouched: bool) -> ManagerBrain:
	await _open_level()
	_level.player.controls_enabled = true
	if crouched:
		Input.action_press(&"crouch")
	_place_player(Vector3(0, 0, -19.3))
	await frames(40)
	_level.summon_manager(Vector3(0, 0.02, -22.6), PI)
	await frames(90)
	Input.action_release(&"crouch")
	var brain: ManagerBrain = _level.manager.brain
	await _close_level()
	return brain


func _test_hears_running() -> void:
	await _open_level()
	_level.summon_manager(Vector3(7.4, 0.02, -3), PI)
	await frames(2)
	_level.player.noise_made.emit(Vector3(7.4, 0, -9), _level.player.tuning.run_noise)
	await frames(3)
	check(_state() == ManagerBrain.State.INVESTIGATE, "senses: running draws him to investigate")
	await _close_level()


func _test_hidden_unseen() -> void:
	await _open_level()
	var player: Player = _level.player
	# Far from where he loses the player: near it, he might look inside (verify_inspection).
	var spot: HidingSpot = _level.find_child("MeetingLocker") as HidingSpot
	_place_player(Vector3(7.4, 0, -16.8))
	_level.summon_manager(Vector3(7.4, 0.02, -12.0), 0.0)
	await wait_until(func() -> bool: return _state() == ManagerBrain.State.CHASE, 3.0)
	# The player vanishes into the pantry (closed door); only after losing him do they get into the locker.
	_place_player(Vector3(10.6, 0, -39.6))
	await frames(ceili(_level.manager.tuning.chase_grace * Engine.physics_ticks_per_second) + 10)
	player.enter_hiding(spot)
	check(player.is_hidden() and not _level.manager.brain.hiding_place_known,
			"hiding: he did not see the player go in")
	var visited: Array[ManagerBrain.State] = []
	_level.manager.state_changed.connect(
			func(_from: ManagerBrain.State, to: ManagerBrain.State) -> void: visited.append(to))
	if _state() == ManagerBrain.State.SEARCH:
		visited.append(ManagerBrain.State.SEARCH)
	var back: bool = await wait_until(
			func() -> bool: return _state() == ManagerBrain.State.PATROL, 40.0)
	check(visited.has(ManagerBrain.State.SEARCH), "hiding: goes through SEARCH")
	check(back and _level.manager.active, "hiding: goes back to PATROL without catching the player")
	await _close_level()


func _test_hidden_seen() -> void:
	await _open_level()
	var caught: Array[ManagerBrain.Reason] = []
	_level.player_caught.connect(func(why: ManagerBrain.Reason) -> void: caught.append(why))
	var spot: HidingSpot = _level.find_child("CorridorLocker") as HidingSpot
	_place_player(Vector3(7.4, 0, -43.6))
	_level.summon_manager(Vector3(7.4, 0.02, -37.6), 0.0)
	await wait_until(func() -> bool: return _state() == ManagerBrain.State.CHASE, 3.0)
	_level.player.enter_hiding(spot)
	await wait_until(func() -> bool: return not caught.is_empty(), 10.0)
	check(caught == [ManagerBrain.Reason.HIDING], "hiding: if he saw it, he pulls the player out")
	await _close_level()


func _test_door_closed_on_manager() -> void:
	await _open_level()
	var door: Door = _door("Meeting")
	await _send_manager_to_meeting()
	await wait_until(func() -> bool: return door.is_open, 5.0)
	_use_door(door)
	check(not door.is_open, "door: the player can close it while he opens it")
	# Closing makes a noise at the door itself; give him back the reason to go in.
	await frames(2)
	_level.manager.hear(IN_MEETING, 60.0)
	check(await _manager_gets_in(), "door: closed in his face, he opens it again and goes in")
	await _close_level()


func _test_door_closes_while_he_waits() -> void:
	await _open_level()
	var door: Door = _door("Meeting")
	await _send_manager_to_meeting()
	await wait_until(func() -> bool: return door.is_open, 5.0)
	# Noises beside him hold him there until the door closes by itself.
	var here: Vector3 = _level.manager.global_position
	for i: int in 5:
		_level.manager.hear(here, 60.0)
		await frames(60)
	check(not door.is_open, "door: closes by itself while a noise holds him")
	_level.manager.hear(IN_MEETING, 60.0)
	check(await _manager_gets_in(), "door: he opens it again after it closed by itself")
	await _close_level()


func _test_elevator_never_traps() -> void:
	await _open_level()
	var elevator: Elevator = _level.get_node("Elevator") as Elevator
	var panel: Node3D = elevator.get_node("Left") as Node3D
	var closed_x: float = panel.position.x
	var player: Player = _level.player
	var closed: Callable = func() -> bool: return is_equal_approx(panel.position.x, closed_x)
	elevator.open()
	await frames(90)
	check(not closed.call(), "elevator: opens")
	check(await wait_until(closed, elevator.hold_seconds + 3.0), "elevator: empty, it closes")

	elevator.open()
	await frames(90)
	_place_player(Vector3(7.4, 0, 1.2))
	await frames(ceili((elevator.hold_seconds + 4.0) * Engine.physics_ticks_per_second))
	check(await _walk_out_of_cabin(), "elevator: the player can always leave the cabin")
	_place_player(Vector3(7.4, 0, -8))
	check(await wait_until(closed, 4.0), "elevator: closes after the player leaves")

	elevator.open()
	await frames(ceili((elevator.hold_seconds + elevator.slide_seconds * 1.4)
			* Engine.physics_ticks_per_second))
	check(not closed.call(), "elevator: caught halfway through closing")
	_place_player(Vector3(7.4, 0, 1.2))
	await frames(180)
	check(await _walk_out_of_cabin(), "elevator: getting in while it closes opens it again")
	player.controls_enabled = false
	await _close_level()


func _walk_out_of_cabin() -> bool:
	var player: Player = _level.player
	player.rotation.y = 0.0
	player.controls_enabled = true
	Input.action_press(&"move_forward")
	var out: bool = await wait_until(
			func() -> bool: return player.global_position.z < -0.8, 4.0)
	Input.action_release(&"move_forward")
	player.controls_enabled = false
	return out


func _test_capture_and_restart() -> void:
	var game: Game = GAME.instantiate() as Game
	game.random_seed = SEED
	add_child(game)
	await frames(5)
	check(game.state == Game.State.TITLE, "flow: opens on the title")
	game.start_attempt()
	await frames(2)
	check(game.state == Game.State.PLAYING, "flow: starts playing")
	game.pause()
	var before: float = game.level.elapsed
	await frames(30)
	check(game.state == Game.State.PAUSED and game.level.elapsed == before, "flow: pause stops time")
	game.resume()
	game.level.player.controls_enabled = false
	game.level.player.global_position = Vector3(7.4, 0.02, -20)
	game.level.summon_manager(Vector3(7.4, 0.02, -16), 0.0)
	var caught: bool = await wait_until(
			func() -> bool: return game.state == Game.State.CAUGHT, 10.0)
	check(caught, "capture: reaching the player leads to the capture state")
	var label: Label = game.get_node("Menus/Caught/Reason") as Label
	var reason: ManagerBrain.Reason = game.level.manager.brain.reason
	check(reason != ManagerBrain.Reason.NONE and label.text == GameNames.current().fill(Game.REASONS[reason])
			and label.is_visible_in_tree(), "capture: shows why")
	var retry: Button = game.get_node("Menus/Caught/Box/Retry") as Button
	await frames(int(game.tuning.capture_look_seconds * Engine.physics_ticks_per_second) + 5)
	retry.pressed.emit()
	var restarted: bool = await wait_until(
			func() -> bool: return game.state == Game.State.PLAYING, 1.5)
	check(restarted and not game.level.manager.active, "capture: restarts in under 3 s")
	game.queue_free()
	await frames(3)
