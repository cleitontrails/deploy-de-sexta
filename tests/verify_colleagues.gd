extends TestCase
## The three optional rescues in the level: each mission with its real objects, what a checkpoint
## brings back after each of them, the way out of the saved ones, the escalation and the endings.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var _game: Game
var _level: Office
var _crew: Colleagues
var _notices: Array[String] = []
var _bot: PlayerBot


func _run() -> void:
	await _test_nothing_before_the_rollback()
	await _test_expenses()
	await _test_meeting()
	await _test_contract()
	await _test_bright_pantry()
	await _test_glass_room()
	await _test_checkpoints()
	await _test_evacuees()
	await _test_escalation()
	await _test_last_stretch()
	await _test_endings()


func _open(manager_enabled: bool = false, online: bool = true) -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 6
	_game.manager_enabled = manager_enabled
	add_child(_game)
	await frames(5)
	_game.start_attempt()
	await frames(3)
	_bot = PlayerBot.new()
	add_child(_bot)
	_take_level()
	if online:
		_level.rescue.take_badge()
		_level.player.has_badge = true
		_level.rescue.terminal.use_point.hold(999.0)
		await frames(40)


func _take_level() -> void:
	_level = _game.level
	_crew = _level.colleagues
	_notices.clear()
	_level.notice_requested.connect(func(text: String) -> void: _notices.append(text))
	_bot.setup(_level.player)


func _close() -> void:
	_bot.release()
	_bot.queue_free()
	_game.queue_free()
	await frames(3)


func _stand(at: Vector3) -> void:
	_level.player.global_position = Vector3(at.x, 0.02, at.z)
	_level.player.velocity = Vector3.ZERO
	await frames(3)


func _help(who: Roster.Who) -> Roster.Help:
	return _crew.roster.help(who)


## Straight to the end of a mission, without walking.
func _finish_mission(who: Roster.Who) -> void:
	match who:
		Roster.Who.EXPENSES:
			if not _crew.report.has_receipt:
				(_crew.receipt.get_node("Interactable") as Interactable).interact(_level.player)
			_crew.monitor.hold(99.0)
		Roster.Who.MEETING:
			for i: int in EndlessMeeting.SWITCHES:
				_crew.panel._switches[i].interact(_level.player)
		Roster.Who.CONTRACT:
			for i: int in ContractRenewal.STEPS:
				_crew.totem.use_point.hold(99.0)
	await frames(3)


func _test_nothing_before_the_rollback() -> void:
	await _open(false, false)
	var hooded: Coworker = _crew.coworkers[0]
	await _stand(_crew.places[0].global_position)
	_level.player.look_at_point(hooded.to_global(Vector3(0, 0.9, 0)))
	await frames(3)
	check(_level.player.interaction_prompt() != "" and not _level.player.interaction_prompt().contains("anexar"),
			"before: the colleague still tells his own story")
	(_crew.receipt.get_node("Interactable") as Interactable).interact(_level.player)
	await _stand(_crew.panel.to_global(Vector3(0, 0, 1.1)))
	await _bot.use(_crew.panel.switch_position(1))
	check(not _crew.panel.meeting.off[1] and _notices[-1].contains("Só depois do rollback"),
			"before: the panel refuses and says why")
	await _stand(_crew.totem.to_global(Vector3(0, 0, 0.95)))
	await _bot.hold(_crew.totem.to_global(Vector3(0, 1.2, 0.1)), func() -> bool: return false, 1.0)
	check(_crew.totem.use_point.renewal.progress == 0.0 and _notices[-1].contains("fora do ar"),
			"before: the totem too")
	check(_crew.report.has_receipt and _crew.roster.count() == 0, "before: the receipt can already be taken")
	check(_door("Meeting").is_locked == false and _door("MeetingTree").is_open,
			"before: the glass room is still open")
	await _close()


func _test_expenses() -> void:
	await _open()
	await _stand(_crew.places[0].global_position)
	var screen: Vector3 = _crew.monitor.global_position
	await _bot.hold(screen, func() -> bool: return _crew.report.attached, 4.0)
	check(not _crew.report.attached and _notices[-1].contains("falta a nota"),
			"expenses: rejected without the receipt (%s)" % _notices[-1])
	var receipt: Vector3 = _crew.receipt.global_position
	await _stand(receipt + Vector3(0.3, 0, 1.2))
	await _bot.use(receipt)
	await frames(2)
	check(_crew.report.has_receipt and not is_instance_valid(_crew.receipt),
			"expenses: the receipt is picked up in the pantry")
	_level.player.battery.restore(0.1)
	await _stand(_crew.places[0].global_position)
	await _bot.hold(screen, func() -> bool: return _crew.report.attached, 5.0)
	check(_crew.roster.is_saved(Roster.Who.EXPENSES) and _crew.report.attached,
			"expenses: attached from behind his chair")
	check(_level.player.battery.ratio > 0.95 and _level.player.spare_light > 0.0
			and _help(Roster.Who.EXPENSES) == Roster.Help.READY, "expenses: leaves batteries and the light")
	check(not _crew.coworkers[0].visible and _crew.evacuees[0].visible, "expenses: gets up")
	await _close()


func _test_meeting() -> void:
	await _open()
	var noises: Array[float] = []
	_crew.noise_made.connect(func(_at: Vector3, radius: float) -> void: noises.append(radius))
	await _stand(_crew.panel.to_global(Vector3(0, 0, 1.1)))
	for i: int in [2, 0]:
		await _bot.use(_crew.panel.switch_position(i))
	check(_crew.panel.meeting.remaining() == 1 and not _crew.roster.is_saved(Roster.Who.MEETING),
			"meeting: two switches are not enough")
	var light: OmniLight3D = _level.find_child("BigScreenLight") as OmniLight3D
	var screen: Node3D = _level.find_child("BigScreen") as Node3D
	check(not screen.visible and light.visible and light.light_energy < _crew.panel._full_energy,
			"meeting: the light fades with each one")
	await _bot.use(_crew.panel.switch_position(1))
	check(_crew.roster.is_saved(Roster.Who.MEETING) and not light.visible,
			"meeting: the last one frees him and darkens the south")
	check(noises.size() == 3 and noises[2] == _crew.tuning.meeting_end_noise and noises[2] > noises[0],
			"meeting: each click is heard, the last from afar %s" % [noises])
	check(_crew.phones.all(func(phone: ExtensionPhone) -> bool: return phone.available),
			"meeting: the phones light up")
	await _close()


func _test_contract() -> void:
	await _open()
	var noises: Array[float] = []
	_crew.noise_made.connect(func(_at: Vector3, radius: float) -> void: noises.append(radius))
	var totem: RenewalTotem = _crew.totem
	var renewal: ContractRenewal = totem.use_point.renewal
	await _stand(totem.to_global(Vector3(0, 0, 0.95)))
	var point: Vector3 = totem.to_global(Vector3(0, 1.2, 0.1))
	await _bot.hold(point, func() -> bool: return renewal.progress > 0.5, 20.0)
	await frames(400)
	check(renewal.signed_steps() == 1 and absf(renewal.progress - 1.0 / 3.0) < 0.001,
			"contract: letting go loses only the step (%.2f)" % renewal.progress)
	var from: float = _level.elapsed
	await _bot.hold(point, renewal.is_done, 20.0)
	check(_crew.roster.is_saved(Roster.Who.CONTRACT) and _level.elapsed - from > 10.0,
			"contract: renewed after %.0f s more with the key held" % (_level.elapsed - from))
	check(noises.size() == 3, "contract: each step is read aloud %s" % [noises])
	check(not _door("Meeting").is_locked and _door("Meeting")._mark.visible
			and not _door("Servers")._mark.visible, "contract: the room unlocks and the doors light up")
	await _close()


func _test_bright_pantry() -> void:
	await _open(true)
	_level.summon_manager()
	await frames(3)
	check(not _level.manager.player_is_lit, "pantry: elsewhere the player is not lit")
	await _stand(Vector3(12.5, 0, -38.5))
	check(_level.manager.player_is_lit and _notices[-1].contains("Claro demais"),
			"pantry: lit inside, with a warning")
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	_level._update_bright_room()
	check(not _level.manager.player_is_lit, "pantry: not inside the locker")
	_level.player.leave_hiding()
	await _stand(Vector3(7.4, 0, -38.5))
	await frames(3)
	check(not _level.manager.player_is_lit, "pantry: nor back in the corridor")
	await _close()


func _door(id: String) -> Door:
	return _level.get_node("Doors/" + id) as Door


func _test_glass_room() -> void:
	await _open()
	await frames(60)
	var glass: Array[Door] = [_door("Meeting"), _door("PantryMeeting"), _door("MeetingTree")]
	check(glass.all(func(door: Door) -> bool: return door.is_locked and not door.is_open),
			"glass room: locks itself after the rollback")
	var center: Vector3 = _crew.coworkers[2].global_position
	var opened: Array[bool] = []
	for door: Door in glass:
		var side: float = signf(door.to_local(center).z)
		await _stand(door.to_global(Vector3(0, 0, -side)))
		(door.get_node("Hinge/Handle") as Interactable).interact(_level.player)
		await frames(2)
		opened.append(door.is_open)
		await _stand(door.to_global(Vector3(0, 0, side)))
		(door.get_node("Hinge/Handle") as Interactable).interact(_level.player)
		await frames(2)
		opened.append(door.is_open)
	check(opened == [false, true, false, true, false, true],
			"glass room: closed from outside, always open from inside %s" % [opened])
	await _finish_mission(Roster.Who.CONTRACT)
	check(glass.all(func(door: Door) -> bool: return not door.is_locked), "glass room: free after the renewal")
	await _close()


func _recapture() -> void:
	_level.player_caught.emit(ManagerBrain.Reason.SIGHT)
	await frames(int(_game.tuning.capture_look_seconds * 60.0) + 5)
	(_game.get_node("Menus/Caught/Box/Retry") as Button).pressed.emit()
	await frames(4)
	_take_level()


## One after the other: each checkpoint brings back everything done until then.
func _test_checkpoints() -> void:
	await _open(true)
	var order: Array[Roster.Who] = [Roster.Who.CONTRACT, Roster.Who.EXPENSES, Roster.Who.MEETING]
	for i: int in order.size():
		var who: Roster.Who = order[i]
		var id: String = Roster.Who.keys()[who]
		if who == Roster.Who.EXPENSES:
			# Halfway through another mission, and a help spent before the rescue.
			_crew.panel._switches[0].interact(_level.player)
			_crew.roster.use_help(Roster.Who.CONTRACT)
		await _finish_mission(who)
		await frames(5)
		# After the checkpoint: none of this may survive.
		for other: Roster.Who in Roster.OTHERS:
			_crew.roster.use_help(other)
		_level.player.spare_light = 0.0
		await _recapture()
		check(_game.state == Game.State.PLAYING and _crew.roster.count() == i + 2
				and _crew.roster.is_saved(who), "checkpoint %s: starts over with %d saved" % [id, i + 2])
		check(_level.player.global_position.distance_to(_crew.places[who].global_position) < 0.6
				and _level.rescue.companion.global_position.distance_to(_level.player.global_position) < 3.0,
				"checkpoint %s: where he was saved, with the first one beside" % id)
		var gap: float = _level.manager.global_position.distance_to(_level.player.global_position)
		check(_level.manager.active and gap >= _level.tuning.checkpoint_min_distance - 0.5,
				"checkpoint %s: the Manager is far (%.0f m)" % [id, gap])
		check(_help(who) == Roster.Help.READY, "checkpoint %s: his help is back" % id)
		check(_crew.evacuees[who].is_waiting() and not _crew.coworkers[who].visible,
				"checkpoint %s: he is already by the exit" % id)
		if who == Roster.Who.EXPENSES:
			check(_help(Roster.Who.CONTRACT) == Roster.Help.USED, "checkpoint %s: a help spent before stays spent" % id)
			check(_crew.panel.meeting.remaining() == 2, "checkpoint %s: a switch turned off stays off" % id)
			check(_level.player.spare_light > 0.0 and _level.player.battery.ratio > 0.95
					and not is_instance_valid(_crew.receipt),
					"checkpoint %s: light in hand, receipt gone" % id)
		check(_door("Meeting").is_locked == not _crew.roster.is_saved(Roster.Who.CONTRACT),
				"checkpoint %s: doors as they should be" % id)
	check(_level.last_stretch, "checkpoint: with the four, the last stretch")
	await _close()


## They walk out by themselves, from the three places at once, while the player stands in the way.
func _test_evacuees() -> void:
	await _open(true)
	_level.summon_manager()
	_level.player.controls_enabled = false
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	for who: Roster.Who in Roster.OTHERS:
		await _finish_mission(who)
	var chased: Array[bool] = [false]
	var arrived: Callable = func() -> bool:
		chased[0] = chased[0] or _level.manager.brain.state == ManagerBrain.State.CHASE
		return _crew.evacuees.all(func(one: Evacuee) -> bool: return one.is_waiting())
	var from: float = _level.elapsed
	check(await wait_until(arrived, 60.0), "evacuees: the three get to the exit (%.0f s)"
			% (_level.elapsed - from))
	check(not chased[0], "evacuees: the Manager pays no attention to them")
	await frames(90)
	var right: bool = true
	for one: Evacuee in _crew.evacuees:
		right = right and one._body.global_position.distance_to(one.place.global_position) < 0.6
		check(one.collision_layer == 0, "evacuees: %d never blocks anybody" % one.index)
	check(right, "evacuees: each one in his place")
	_level.exit_door.opened.emit()
	await frames(300)
	check(_crew.evacuees.all(func(one: Evacuee) -> bool: return one.global_position.z < -48.3),
			"evacuees: they leave when the door opens")
	await _close()


func _test_escalation() -> void:
	await _open(true)
	_level.summon_manager()
	_level.player.controls_enabled = false
	_level.player.enter_hiding(_level.find_child("PantryLocker") as HidingSpot)
	var subtitles: Array[String] = []
	_level.manager.spoke.connect(func(text: String) -> void: subtitles.append(text))
	var chances: Array[float] = [_level.manager.tuning.inspect_chance]
	var reliefs: Array[float] = [_level.director_tuning.relief_seconds]
	for i: int in Roster.OTHERS.size():
		await _finish_mission(Roster.OTHERS[i])
		chances.append(_level.manager.tuning.inspect_chance)
		reliefs.append(_level.director_tuning.relief_seconds)
		var line: String = _level.manager.angry_lines[i].text
		var said: Callable = func() -> bool:
			return subtitles.any(func(text: String) -> bool: return text.contains(line))
		check(await wait_until(said, 8.0), "escalation: complains about it (%s)" % line)
	check(chances[0] < chances[1] and chances[1] < chances[2] and chances[2] < chances[3],
			"escalation: inspections likelier %s" % [chances])
	check(reliefs[0] > reliefs[1] and reliefs[1] > reliefs[2] and reliefs[2] > reliefs[3],
			"escalation: rests shorter %s" % [reliefs])
	await _close()


func _test_last_stretch() -> void:
	await _open(true)
	_level.summon_manager()
	_level.player.controls_enabled = false
	_level.player.enter_hiding(_level.find_child("DeskSouth") as HidingSpot)
	for who: Roster.Who in Roster.OTHERS:
		await _finish_mission(who)
	var exit: Vector3 = _level.exit_door.global_position
	check(_level.last_stretch and _level.guard_points().size() >= 4,
			"last stretch: %d points around the exit" % _level.guard_points().size())
	_level.manager.brain._change_state(ManagerBrain.State.PATROL)
	_level.director._change_phase(TensionDirector.Phase.BUILD)
	_level._opening_left = 0.0
	var away: Callable = func() -> float: return _level.manager.global_position.distance_to(exit)
	check(await wait_until(func() -> bool: return away.call() < 9.0, 60.0), "last stretch: he goes to the exit")
	var farthest: float = 0.0
	for i: int in 1800:
		await get_tree().physics_frame
		if _level.is_exit_guarded():
			farthest = maxf(farthest, away.call())
	check(farthest < _level.colleagues.tuning.guard_radius + 6.0,
			"last stretch: and stays around it (%.0f m at most)" % farthest)
	_level.manager.hear(Vector3(0, 0, -5), 99.0)
	check(await wait_until(func() -> bool: return away.call() > 20.0, 40.0),
			"last stretch: a noise far away opens a gap")
	check(not _level.is_exit_guarded(), "last stretch: which lasts a while")
	check(await wait_until(func() -> bool: return _level.is_exit_guarded() and away.call() < 12.0, 120.0),
			"last stretch: and then he comes back")
	await _close()


func _test_endings() -> void:
	var headings: Dictionary[String, bool] = {}
	for count: int in 4:
		await _open()
		await _stand(_level.rescue.companion.global_position + Vector3(0.8, 0, 0))
		await frames(3)
		for i: int in count:
			await _finish_mission(Roster.OTHERS[i])
		var exit: Vector3 = _level.exit_door.global_position
		await _stand(exit + Vector3(0, 0, 1.0))
		_level.rescue.companion.global_position = exit + Vector3(-1.0, 0, 2.0)
		await frames(3)
		_game.play_time = 754.0
		await _bot.use(exit + Vector3(0.6, 1.2, 0.1))
		_level.exit_door._unlock_left = 0.05
		await frames(50)
		await _bot.go_to(exit + Vector3(0, 0, -1.6), 0.3, 10.0)
		var line: String = (_game.get_node("Menus/Escaped/Line") as Label).text
		var heading: String = (_game.get_node("Menus/Escaped/Heading") as Label).text
		var time: String = (_game.get_node("Menus/Escaped/Time") as Label).text
		headings[heading] = true
		check(_game.state == Game.State.ESCAPED and line.split("\n").size() == 4
				and not line.contains("{") and time.contains("12:3"),
				"ending %d: %s, four lines and the time (%s)" % [count + 1, heading, time])
		check(line.contains("despesa aprovada") == (count >= 1)
				and line.contains("saiu da reunião") == (count >= 2)
				and line.contains("contrato renovado") == (count >= 3),
				"ending %d: tells who left and who stayed" % (count + 1))
		await _close()
	check(headings.size() == 4, "endings: four different ones")
