extends TestCase
## The three helps in the level: each one works, says so on the screen and is good for one use.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")

var _level: Office
var _crew: Colleagues
var _notices: Array[String] = []


func _run() -> void:
	await _test_light()
	await _test_light_already_on()
	await _test_light_without_battery()
	await _test_phone()
	await _test_phone_last_stretch()
	await _test_phone_in_a_chase()
	await _test_door()
	await _test_door_is_not_wasted()
	await _test_door_lets_go()


func _open(saved: Array[Roster.Who]) -> void:
	_level = LEVEL.instantiate() as Office
	add_child(_level)
	_crew = _level.colleagues
	_notices.clear()
	_level.notice_requested.connect(func(text: String) -> void: _notices.append(text))
	var checkpoint: Checkpoint = Checkpoint.new()
	for who: Roster.Who in [Roster.Who.DEPLOY] + saved:
		checkpoint.roster.save(who)
	checkpoint.last_saved = checkpoint.roster.order[-1]
	checkpoint.spare_light = _crew.tuning.spare_light_seconds if saved.has(Roster.Who.EXPENSES) else 0.0
	checkpoint.renewal = 1.0 if saved.has(Roster.Who.CONTRACT) else 0.0
	_level.begin_at_checkpoint(checkpoint, 3)
	await frames(5)


func _close() -> void:
	_level.queue_free()
	await frames(3)


func _put(who: Node3D, at: Vector3) -> void:
	who.global_position = Vector3(at.x, 0.02, at.z)


func _press_light() -> void:
	Input.action_press(&"flashlight")
	await frames(2)
	Input.action_release(&"flashlight")
	await frames(2)


func _test_light() -> void:
	await _open([Roster.Who.EXPENSES])
	_level.manager.freeze()
	var player: Player = _level.player
	if player.battery.is_on:
		await _press_light()
	var own: float = player._flashlight.spot_range
	await _press_light()
	check(player.is_spare_light_on() and player._flashlight.spot_range > own
			and _notices[-1].contains("luz forte"), "light: the next F turns on the strong one, and says so")
	var battery: float = player.battery.ratio
	await frames(300)
	check(is_equal_approx(player.battery.ratio, battery), "light: spends none of the player's battery")
	await _press_light()
	var left: float = player.spare_light
	await frames(120)
	check(is_equal_approx(player.spare_light, left), "light: off, it does not run out")
	await _press_light()
	player.spare_light = 0.05
	await frames(10)
	check(not player.is_spare_light_on() and player.battery.is_on
			and is_equal_approx(player._flashlight.spot_range, own)
			and _crew.roster.help(Roster.Who.EXPENSES) == Roster.Help.USED,
			"light: when it ends, the player's own goes on (%s)" % _notices[-1])
	await _press_light()
	await _press_light()
	check(not player.is_spare_light_on(), "light: only once")
	await _close()


## With his own flashlight on at the rescue, F changes to the strong one instead of turning it off.
func _test_light_already_on() -> void:
	await _open([])
	_level.manager.freeze()
	var player: Player = _level.player
	await _press_light()
	check(player.battery.is_on, "light on: the player's own is on")
	player.give_spare_light(60.0, _crew.tuning)
	await frames(30)
	check(not player.is_spare_light_on() and player.spare_light == 60.0, "light on: nothing is spent before F")
	await _press_light()
	check(player.is_spare_light_on(), "light on: the next F changes to the strong one")
	await _press_light()
	check(not player.battery.is_on, "light on: and the one after turns it off")
	await _close()


func _test_light_without_battery() -> void:
	await _open([Roster.Who.EXPENSES])
	_level.manager.freeze()
	var player: Player = _level.player
	player.battery.restore(0.0)
	await _press_light()
	check(player.is_spare_light_on(), "no battery: the strong one still turns on")
	player.spare_light = 0.05
	await frames(10)
	check(not player.battery.is_on, "no battery: when it ends, there is nothing left")
	await _press_light()
	check(not player.battery.is_on, "no battery: nor with F")
	await _close()


func _call(phone: ExtensionPhone) -> void:
	_put(_level.player, phone.to_global(Vector3(0, 0, 0.9)))
	_level.player.velocity = Vector3.ZERO
	await frames(2)
	_level.player.look_at_point(phone.to_global(Vector3(0, 1.4, 0.1)))
	await frames(3)
	Input.action_press(&"interact")
	await frames(2)
	Input.action_release(&"interact")
	await frames(1)


func _test_phone() -> void:
	await _open([Roster.Who.MEETING])
	var subtitles: Array[String] = []
	_level.subtitle_requested.connect(func(text: String) -> void: subtitles.append(text))
	_put(_level.manager, Vector3(7.4, 0, -20))
	var phone: ExtensionPhone = _crew.phones[1]
	await _call(phone)
	var brain: ManagerBrain = _level.manager.brain
	check(brain.state == ManagerBrain.State.INVESTIGATE
			and brain.target.distance_to(_level.player.global_position) > 15.0
			and subtitles.any(func(text: String) -> bool: return text.contains("tem um minutinho?")),
			"phone: he goes %.0f m away to see who called" % brain.target.distance_to(_level.player.global_position))
	check(_crew.roster.help(Roster.Who.MEETING) == Roster.Help.USED
			and not _crew.phones.any(func(one: ExtensionPhone) -> bool: return one.available),
			"phone: used once, all of them go mute")
	var arrived: Callable = func() -> bool:
		return _level.manager.global_position.distance_to(brain.target) < 1.5
	check(await wait_until(arrived, 60.0), "phone: and he gets there")
	brain._change_state(ManagerBrain.State.PATROL)
	await _call(phone)
	check(brain.state == ManagerBrain.State.PATROL, "phone: a second call does nothing")
	await _close()


func _test_phone_last_stretch() -> void:
	await _open([Roster.Who.EXPENSES, Roster.Who.MEETING, Roster.Who.CONTRACT])
	var worst: float = INF
	for phone: ExtensionPhone in _crew.phones:
		_put(_level.player, phone.to_global(Vector3(0, 0, 0.9)))
		worst = minf(worst, _crew.distraction_point().distance_to(_level.exit_door.global_position))
	check(worst > 20.0, "phone: with the four saved, always calls him away from the exit (%.0f m)" % worst)
	_level.director._change_phase(TensionDirector.Phase.BUILD)
	await frames(2)
	check(_level.is_exit_guarded(), "phone: the exit is guarded")
	await _call(_crew.phones[1])
	await frames(3)
	check(not _level.is_exit_guarded(), "phone: and the call opens the gap")
	await _close()


func _test_phone_in_a_chase() -> void:
	await _open([Roster.Who.MEETING])
	_put(_level.manager, Vector3(0, 0, -12))
	_level.manager.brain._start_chase(ManagerBrain.Reason.SIGHT)
	_crew.phones[1].used.emit()
	check(_crew.roster.help(Roster.Who.MEETING) == Roster.Help.READY
			and _level.manager.brain.state == ManagerBrain.State.CHASE and _notices[-1].contains("não adianta"),
			"phone: useless in a chase, and not spent")
	await _close()


## The player runs through the door with him behind.
func _cross(id: String, chasing: bool) -> Door:
	var door: Door = _level.get_node("Doors/" + id) as Door
	door.set_open(true)
	_level.player.controls_enabled = true
	_put(_level.player, door.to_global(Vector3(0, 0, 1.0)))
	_put(_level.manager, door.to_global(Vector3(0, 0, 4.0)))
	await frames(3)
	if chasing:
		_level.manager.brain._start_chase(ManagerBrain.Reason.SIGHT)
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(_level.player)
	Input.action_press(&"run")
	await bot.go_to(door.to_global(Vector3(0, 0, -2.2)), 0.3, 4.0)
	Input.action_release(&"run")
	bot.queue_free()
	return door


func _test_door() -> void:
	for id: String in ["Pantry", "Meeting", "TreeRoom", "PantryMeeting", "MeetingTree"]:
		await _open([Roster.Who.CONTRACT])
		var door: Door = await _cross(id, true)
		var shut: bool = door.is_held() and not door.is_open
		var side: float = signf(door.to_local(_level.player.global_position).z)
		await frames(180)
		check(shut and door.is_held() and signf(door.to_local(_level.manager.global_position).z) != side,
				"door %s: held shut between him and the player" % id)
		await _close()
	await _open([Roster.Who.CONTRACT])
	var held: Door = await _cross("TreeRoom", true)
	check(_crew.roster.help(Roster.Who.CONTRACT) == Roster.Help.USED
			and _notices.any(func(text: String) -> bool: return text.contains("segurou a porta")),
			"door: says so, and is spent")
	(held.get_node("Hinge/Handle") as Interactable).interact(_level.player)
	check(not held.is_open and _notices[-1].contains("segurando"), "door: does not open for the player either")
	var second: Door = await _cross("Pantry", true)
	check(not second.is_held(), "door: only once")
	await _close()


func _test_door_is_not_wasted() -> void:
	await _open([Roster.Who.CONTRACT])
	var door: Door = await _cross("TreeRoom", false)
	check(not door.is_held() and _crew.roster.help(Roster.Who.CONTRACT) == Roster.Help.READY,
			"door: nothing happens without a chase")
	await _close()


func _test_door_lets_go() -> void:
	await _open([Roster.Who.CONTRACT])
	var door: Door = await _cross("TreeRoom", true)
	var from: float = _level.elapsed
	check(await wait_until(func() -> bool: return not door.is_held(), 12.0)
			and _level.elapsed - from > _crew.tuning.door_hold_seconds - 2.0,
			"door: let go after %.0f s" % (_level.elapsed - from))
	door.open_by_itself()
	check(door.is_open, "door: and then opens for him again")
	await _close()
