extends TestCase
## The rescue in the level: badge door, server room, terminal, checkpoint, exit for two, and the
## omens that follow the Manager's footsteps.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var _game: Game
var _level: Office
var _notices: Array[String] = []
var _bot: PlayerBot


func _run() -> void:
	await _test_server_room()
	await _test_servers_without_badge()
	await _test_rollback()
	await _test_rollback_calls_manager()
	await _test_early_rollback_brings_him()
	await _test_masking()
	await _test_exit_wants_both()
	await _test_checkpoint()
	await _test_real_capture()
	await _test_manager_only_knows_the_region()
	await _test_no_checkpoint_before()
	await _test_omens()
	await _test_after_a_hunt_he_leaves()


func _open(manager_enabled: bool, seed_value: int = 6) -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = seed_value
	_game.manager_enabled = manager_enabled
	add_child(_game)
	await frames(5)
	_game.start_attempt()
	await frames(3)
	_level = _game.level
	_notices.clear()
	_level.notice_requested.connect(func(text: String) -> void: _notices.append(text))
	_bot = PlayerBot.new()
	add_child(_bot)
	_bot.setup(_level.player)


func _close() -> void:
	_bot.release()
	_bot.queue_free()
	_game.queue_free()
	await frames(3)


func _place(at: Vector3) -> void:
	_level.player.global_position = at + Vector3.UP * 0.02
	await frames(3)


func _terminal_front() -> Vector3:
	return _level.rescue.terminal.to_global(Vector3(0, 0, 0.85))


func _terminal_screen() -> Vector3:
	return _level.rescue.terminal.to_global(Vector3(0, 1.25, 0.1))


func _is_rolled_back() -> bool:
	return _level.rescue.mission.rolled_back


func _test_server_room() -> void:
	await _open(false)
	var map: RID = _level.get_world_3d().navigation_map
	var entry: Vector3 = (_level.get_node("ManagerEntry") as Marker3D).global_position
	for goal: Vector3 in [_terminal_front(),
			(_level.find_child("ServerLocker") as HidingSpot).entrance_position()]:
		var way: PackedVector3Array = NavigationServer3D.map_get_path(map, entry, goal, true)
		check(not way.is_empty() and way[way.size() - 1].distance_to(goal) < 0.4,
				"servers: there is a way to %s" % goal)
	var door: Door = _level.get_node("Doors/Servers") as Door
	await _place(Vector3(8.0, 0, -3.6))
	await _bot.use(Vector3(9.1, 1.1, -3.6))
	check(not door.is_open and _notices.size() == 1, "servers: without the badge the door stays shut %s"
			% [_notices])
	_level.player.has_badge = true
	await _bot.use(Vector3(9.1, 1.1, -3.6))
	check(door.is_open, "servers: the badge opens it")
	check(await _bot.go_to(_terminal_front(), 0.35, 10.0), "servers: walks up to the terminal")
	await _close()


## Slipping in behind the Manager, before having the badge: refused, but nothing is lost.
func _test_servers_without_badge() -> void:
	await _open(false)
	var door: Door = _level.get_node("Doors/Servers") as Door
	var handle: Vector3 = Vector3(9.1, 1.1, -3.6)
	var use_point: HoldInteractable = _level.rescue.terminal.use_point
	await _place(_terminal_front())
	await _bot.hold(_terminal_screen(), _is_rolled_back, _level.tuning.rollback_seconds + 1.0)
	check(use_point.progress == 0.0 and use_point.enabled and _notices.size() == 1,
			"no badge: the terminal refuses, says why and is not used up %s" % [_notices])
	await _place(Vector3(10.4, 0, -3.6))
	await _bot.use(handle)
	check(door.is_open, "no badge: from the inside the door opens")
	check(await _bot.go_to(Vector3(8.0, 0, -3.6), 0.3, 10.0), "no badge: and the player leaves")
	await _place(_level.badge.global_position + Vector3(0, -_level.badge.global_position.y, 1.0))
	await _bot.use(_level.badge.global_position)
	check(_level.player.has_badge, "no badge: gets the badge afterwards")
	await _place(_terminal_front())
	await _bot.hold(_terminal_screen(), _is_rolled_back, _level.tuning.rollback_seconds + 1.0)
	check(_is_rolled_back(), "no badge: and then the same terminal works")
	await _close()


func _test_rollback() -> void:
	await _open(false)
	_level.rescue.take_badge()
	_level.player.has_badge = true
	await _place(_terminal_front())
	var terminal: RollbackTerminal = _level.rescue.terminal
	var never: Callable = func() -> bool: return false
	await _bot.hold(_terminal_screen(), never, _level.tuning.rollback_seconds * 0.5)
	var half: float = terminal.use_point.progress
	check(half > 0.45 and half < 0.55, "rollback: half the time, half the way (%.0f%%)" % (half * 100.0))
	await frames(120)
	check(terminal.use_point.progress == half, "rollback: letting go keeps the progress")
	var behind: Vector3 = _level.player.global_position + _level.player.basis.z * 3.0
	check(behind.distance_to(Vector3(9.2, 0, -3.6)) < 1.5, "rollback: with the back to the door")
	var companion: Companion = _level.rescue.companion
	check(not companion.active and _level.rescue.coworker.visible, "rollback: meanwhile he is still stuck")
	var noises: Array[float] = []
	_level.rescue.noise_made.connect(
			func(_at: Vector3, radius: float) -> void: noises.append(radius))
	await _bot.hold(_terminal_screen(), _is_rolled_back, _level.tuning.rollback_seconds)
	check(_is_rolled_back() and noises == [_level.tuning.rollback_noise_radius],
			"rollback: ends with one loud noise")
	check(companion.active and not _level.rescue.coworker.visible
			and companion.brain.state == CompanionBrain.State.IDLE, "rollback: the coworker is on his feet")
	var home: Vector3 = companion.global_position
	check(home.distance_to(_level.rescue.coworker.global_position) < 1.6, "rollback: beside his desk")
	await frames(300)
	check(companion.global_position.distance_to(home) < 0.2, "rollback: waits there to be fetched")
	await _place(home + Vector3(2, 0, 0))
	await frames(10)
	check(_level.rescue.mission.joined, "rollback: joins the player when they arrive")
	await _close()


func _test_rollback_calls_manager() -> void:
	await _open(true)
	_level.rescue.take_badge()
	_level.player.has_badge = true
	_level.summon_manager(Vector3(-9.0, 0.02, -30.9), 0.0)
	_level.player.enter_hiding(_level.find_child("ServerLocker") as HidingSpot)
	await frames(3)
	_level.rescue.terminal.use_point.hold(999.0)
	await frames(3)
	check(_level.manager.brain.state == ManagerBrain.State.INVESTIGATE,
			"rollback: from the other side of the floor, he comes")
	var inside: Callable = func() -> bool: return _level.manager.global_position.x > 9.6
	check(await wait_until(inside, 60.0), "rollback: he goes into the server room")
	await frames(20 * 60)
	check(_game.state == Game.State.PLAYING, "rollback: hidden in the room's locker, it can be survived")
	await _close()


func _test_early_rollback_brings_him() -> void:
	await _open(true)
	_level.rescue.take_badge()
	_level.player.has_badge = true
	_level.player.enter_hiding(_level.find_child("ServerLocker") as HidingSpot)
	_level.rescue.terminal.use_point.hold(999.0)
	var came: bool = await wait_until(func() -> bool: return _level.manager.active, 10.0)
	await frames(5)
	check(came and _level.manager.brain.state == ManagerBrain.State.INVESTIGATE,
			"rollback: finished before he arrives, the noise brings him (%.0f s)" % _level.elapsed)
	await _close()


## The racks drown his steps: same distance, less volume and less warning.
func _test_masking() -> void:
	var volumes: Array[float] = []
	var tensions: Array[float] = []
	for inside: bool in [false, true]:
		await _open(true)
		_level.player.controls_enabled = false
		await _place(Vector3(11.0, 0, -4.6) if inside else Vector3(11.0, 0, -12.4))
		_level.summon_manager(_level.player.global_position + Vector3(-3.2, 0, 0.0), PI * 0.5)
		_level.manager.set_physics_process(false)
		_level.manager._update_occlusion(1.0)
		await frames(90)
		_level.manager._update_occlusion(1.0)
		volumes.append((_level.manager.get_node("StepSound") as AudioStreamPlayer3D).volume_db)
		tensions.append(_level.tension)
		await _close()
	check(volumes[1] <= volumes[0] - 8.0, "servers: his steps are drowned (%.0f and %.0f dB)" % volumes)
	check(tensions[1] < tensions[0], "servers: and the heartbeat warns less (%.2f and %.2f)" % tensions)


func _test_exit_wants_both() -> void:
	await _open(false)
	var exit: Vector3 = _level.exit_door.global_position
	_level.player.has_badge = true
	await _place(exit + Vector3(0, 0, 1.0))
	await _bot.use(exit + Vector3(0.6, 1.2, 0.1))
	check(_level.exit_door.state == ExitDoor.State.LOCKED and _notices.size() == 1,
			"exit: alone, the reader refuses %s" % [_notices])
	await free_companion(_level)
	var companion: Companion = _level.rescue.companion
	companion.global_position = Vector3(-6, 0, -30.9)
	await frames(20)
	await _bot.use(exit + Vector3(0.6, 1.2, 0.1))
	check(_level.exit_door.state == ExitDoor.State.LOCKED, "exit: with him far away, too")
	companion.global_position = exit + Vector3(-1.0, 0, 2.0)
	await frames(20)
	await _bot.use(exit + Vector3(0.6, 1.2, 0.1))
	check(_level.exit_door.state == ExitDoor.State.UNLOCKING, "exit: with him there, it validates")
	await wait_until(func() -> bool: return _level.exit_door.state == ExitDoor.State.OPEN, 20.0)
	await frames(40)
	companion.global_position = Vector3(-6, 0, -30.9)
	await _place(exit + Vector3(0, 0, -1.1))
	await frames(30)
	check(_game.state == Game.State.PLAYING, "exit: nobody leaves without him")
	companion.global_position = exit + Vector3(0, 0, 1.5)
	await frames(10)
	check(_game.state == Game.State.ESCAPED, "exit: both leave together")
	var names: GameNames = GameNames.current()
	var line: String = (_game.get_node("Menus/Escaped/Line") as Label).text
	check(line.contains(names.coworkers[0]) and line.contains(names.coworkers[1])
			and line.contains(names.coworkers[2]), "exit: the end remembers the three who stayed")
	check((_game.get_node("Menus/Escaped/Time") as Label).text.begins_with("Tempo: "), "exit: and the time")
	await _close()


func _capture_and_retry() -> void:
	_level.player_caught.emit(ManagerBrain.Reason.SIGHT)
	await frames(int(_game.tuning.capture_look_seconds * 60.0) + 5)
	(_game.get_node("Menus/Caught/Box/Retry") as Button).pressed.emit()
	await frames(5)
	_level = _game.level


func _test_checkpoint() -> void:
	await _open(true)
	_level.rescue.take_badge()
	_level.player.has_badge = true
	_level.elapsed = 200.0
	_level.player.battery.restore(0.05)
	_level.rescue.terminal.use_point.hold(999.0)
	await frames(3)
	for attempt: int in 3:
		await _capture_and_retry()
		var player: Player = _level.player
		var companion: Companion = _level.rescue.companion
		check(_game.state == Game.State.PLAYING and _level.rescue.mission.step() == Mission.Step.EXIT
				and player.has_badge, "checkpoint (%d): starts over with the coworker free" % (attempt + 1))
		check(companion.active and companion.global_position.distance_to(player.global_position) < 3.0,
				"checkpoint (%d): he is beside the player" % (attempt + 1))
		var gap: float = _level.manager.global_position.distance_to(player.global_position)
		check(_level.manager.active and gap >= _level.tuning.checkpoint_min_distance - 0.5,
				"checkpoint (%d): the Manager is far (%.0f m)" % [attempt + 1, gap])
		check(_level.director.phase == TensionDirector.Phase.RELIEF, "checkpoint (%d): with time to breathe"
				% (attempt + 1))
	check(_level.elapsed >= 200.0 and _level.player.battery.ratio >= 0.45,
			"checkpoint: the clock goes on and the flashlight works")
	check(_level.exit_door.reader_online and not _level.rescue.terminal.use_point.enabled,
			"checkpoint: reader on, rollback done")
	_game.show_title()
	_game.start_attempt()
	await frames(3)
	check(_game.level.rescue.mission.step() == Mission.Step.FIND, "checkpoint: a new game forgets it")
	await _close()


## The Manager himself catches the player, the level stops and the attempt starts over.
func _test_real_capture() -> void:
	await _open(true)
	_level.rescue.take_badge()
	_level.player.has_badge = true
	_level.rescue.terminal.use_point.hold(999.0)
	await _place(Vector3(7.4, 0, -29.5))
	# On his way to the noise of the rollback, with the player between.
	_level.summon_manager(Vector3(7.4, 0.02, -31.8), PI)
	var caught: bool = await wait_until(
			func() -> bool: return _game.state == Game.State.CAUGHT, 20.0)
	check(caught and not _level._running and not _level.player.controls_enabled,
			"real capture: he gets there and everything stops")
	var played: float = _game.play_time
	await frames(int(_game.tuning.capture_look_seconds * 60.0) + 5)
	(_game.get_node("Menus/Caught/Box/Retry") as Button).pressed.emit()
	await frames(5)
	_level = _game.level
	check(_game.state == Game.State.PLAYING and _level.rescue.mission.step() == Mission.Step.EXIT
			and _level.rescue.companion.active and _level.player.controls_enabled,
			"real capture: back beside the coworker")
	await frames(60)
	check(_game.play_time > played + 0.9 and _level.elapsed < _game.play_time - 0.5,
			"real capture: the final time keeps what was lost (%.1f s, level clock %.1f s)"
			% [_game.play_time, _level.elapsed])
	_game.level.player_escaped.emit()
	var seconds: int = int(_game.play_time)
	check((_game.get_node("Menus/Escaped/Time") as Label).text
			== "Tempo: %d:%02d" % [seconds / 60, seconds % 60], "real capture: and shows it at the end")
	await _close()


## What the level hands to him, not only what the director computes.
func _test_manager_only_knows_the_region() -> void:
	await _open(true)
	var manager: Manager = _level.manager
	manager.tuning = manager.tuning.duplicate() as ManagerTuning
	manager.tuning.vision_range = 0.0
	manager.tuning.proximity_range = 0.0
	var centers: Array[Vector3] = []
	var on_arrival: Array[Vector3] = []
	for at: Vector3 in [Vector3(1.0, 0, -30.9), Vector3(7.4, 0, -25.5), Vector3(7.4, 0, -34.5)]:
		await _place(at)
		_level.summon_manager(Vector3(-9.0, 0.02, -10.0), 0.0)
		on_arrival.append(manager.region_center)
		await frames(3)
		centers.append(manager.region_center)
	check(on_arrival.count(on_arrival[0]) == 3, "region: on arrival he cannot tell where in it %s"
			% [on_arrival])
	check(centers.count(centers[0]) == 3, "region: nor while he patrols %s" % [centers])
	await _place(Vector3(7.4, 0, -8.0))
	check(manager.region_center != centers[0], "region: another part of the floor is another region")
	await _close()


func _test_no_checkpoint_before() -> void:
	await _open(true)
	_level.rescue.take_badge()
	await _capture_and_retry()
	check(_level.rescue.mission.step() == Mission.Step.FIND and not _level.player.has_badge,
			"checkpoint: before the rollback, from the beginning")
	await _close()


## Everything answers to his footsteps and changes of state.
func _test_omens() -> void:
	await _open(true)
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	var lamp: FluorescentLamp = _level._lamps[0]
	var balloons: Sway = _level._balloons[1]
	check(lamp.interference == 0.0 and balloons.disturbance == 0.0, "omens: quiet without him")
	_level.manager.stepped.emit(Vector3(lamp.global_position.x + 1.0, 0, lamp.global_position.z))
	check(lamp.interference > 0.8, "omens: the panel flickers when he steps under it")
	_level.manager.stepped.emit(Vector3(balloons.global_position.x + 2.0, 0,
			balloons.global_position.z))
	check(balloons.disturbance > 0.5, "omens: the balloons swing when he passes")
	var swing: float = 0.0
	for i: int in 90:
		await get_tree().physics_frame
		swing = maxf(swing, absf(balloons.rotation_degrees.x))
	check(swing > 10.0, "omens: and it is easy to see (%.0f degrees)" % swing)
	check(await wait_until(func() -> bool: return balloons.disturbance == 0.0, 6.0),
			"omens: they settle afterwards")
	var hud: Hud = _game.get_node("Hud") as Hud
	var vibrated: Array[int] = [0]
	_level.phone_vibrated.connect(func() -> void: vibrated[0] += 1)
	_level.manager.state_changed.emit(ManagerBrain.State.PATROL, ManagerBrain.State.INVESTIGATE)
	check(vibrated[0] == 0, "omens: the phone is still while he does not know")
	_level.manager.state_changed.emit(ManagerBrain.State.CHASE, ManagerBrain.State.SEARCH)
	var shaken: float = 0.0
	for i: int in 30:
		await get_tree().process_frame
		shaken = maxf(shaken, hud.offset.length())
	check(vibrated[0] == 1 and shaken > 0.5 and shaken < 4.0,
			"omens: it vibrates when he starts searching (%.1f px)" % shaken)
	await frames(120)
	check(hud.offset == Vector2.ZERO, "omens: and the HUD comes to rest")
	await _close()


## After a chase he leaves the player's region for a while, then comes back.
func _test_after_a_hunt_he_leaves() -> void:
	var rested: int = 0
	var returned: int = 0
	var seeds: Array[int] = [31, 32, 33, 34]
	for value: int in seeds:
		await _open(true, value)
		_level.player.enter_hiding(_level.find_child("DeskMiddle") as HidingSpot)
		_level.summon_manager(Vector3(1.0, 0.02, -30.9), 0.0)
		await frames(2)
		_level.manager.brain._start_chase(ManagerBrain.Reason.SIGHT)
		_level.manager.brain.target = Vector3(7.4, 0, -40.0)
		_level.manager.brain._unseen_time = 2.0
		await wait_until(func() -> bool: return not _level.manager.is_hunting(), 60.0)
		var gap: Callable = func() -> float:
			return _level.manager.global_position.distance_to(_level.player.global_position)
		await frames(int(_level.director_tuning.relief_seconds * 60.0) - 60)
		print("  seed %d: %.0f m away at the end of the rest" % [value, gap.call()])
		if _level.director.phase == TensionDirector.Phase.RELIEF and gap.call() > 11.0:
			rested += 1
		if await wait_until(func() -> bool: return gap.call() < 14.0, 50.0):
			returned += 1
		await _close()
	check(rested == seeds.size(), "rhythm: after a hunt he keeps away (%d of %d)" % [rested, seeds.size()])
	check(returned == seeds.size(), "rhythm: and then he comes back (%d of %d)" % [returned, seeds.size()])
