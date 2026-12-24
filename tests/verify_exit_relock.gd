extends "res://tests/verify_colleagues.gd"
## The exit opened before the rescues are over: every rescue locks it again.


func _run() -> void:
	await _test_exit_opened_early()
	await _test_rescue_during_the_alarm()


func _use_reader() -> void:
	var exit: Vector3 = _level.exit_door.global_position
	await _stand(exit + Vector3(0, 0, 1.0))
	_level.rescue.companion.global_position = exit + Vector3(-1.0, 0, 2.0)
	await frames(3)
	await _bot.use(exit + Vector3(0.6, 1.2, 0.1))


## The Manager comes to the door, for real as far as the door knows, and goes away again.
func _approve() -> bool:
	var exit: Vector3 = _level.exit_door.global_position
	_level.manager.global_position = exit + Vector3(0.6, 0.02, 1.2)
	await frames(5)
	_level.manager.global_position = Vector3(0, 0.02, -12)
	return await wait_until(
			func() -> bool: return _level.exit_door.state == ExitDoor.State.OPEN, 20.0)


## An exit opened early does not stay open: after each rescue, whatever the number, leaving takes the
## reader, the alarm and his visit again.
func _test_exit_opened_early() -> void:
	await _open(true)
	_level.summon_manager()
	_level.manager.freeze()
	var messages: Array[String] = []
	_level.message_received.connect(func(_from: String, text: String) -> void: messages.append(text))
	var door: ExitDoor = _level.exit_door
	var exit: Vector3 = door.global_position
	await _stand(_level.rescue.companion.global_position + Vector3(0.8, 0, 0))
	await _use_reader()
	check(await _approve(), "early exit: open with only the first one")
	for i: int in Roster.OTHERS.size():
		await _finish_mission(Roster.OTHERS[i])
		check(door.state == ExitDoor.State.LOCKED and not door.approved and not door._shape.disabled
				and door._reader.enabled, "early exit: with %d saved it is locked again" % (i + 2))
		await _stand(exit + Vector3(0, 0, -1.1))
		_level.rescue.companion.global_position = exit + Vector3(-0.4, 0, -1.0)
		await frames(10)
		check(_game.state == Game.State.PLAYING, "early exit: with %d, nobody just walks out" % (i + 2))
		await _stand(exit + Vector3(0, 0, 1.0))
		# Even with the first one on the other side, the reader answers: nobody gets stuck.
		await _bot.use(exit + Vector3(0.6, 1.2, 0.1))
		check(door.state == ExitDoor.State.UNLOCKING, "early exit: with %d, the reader works again" % (i + 2))
		await frames(int(door.tuning.exit_unlock_seconds * 60.0) + 60)
		check(door.state == ExitDoor.State.UNLOCKING, "early exit: with %d, it waits for him" % (i + 2))
		check(await _approve(), "early exit: with %d, his visit opens it" % (i + 2))
	check(messages.filter(func(text: String) -> bool: return text.contains("trancou de novo")).size() > 0,
			"early exit: the phone tells that it locked")
	var all_out: Callable = func() -> bool:
		return _crew.evacuees.all(func(one: Evacuee) -> bool: return one.global_position.z < exit.z)
	check(await wait_until(all_out, 40.0), "early exit: the three leave when it opens for the last time")
	_level.rescue.companion.global_position = exit + Vector3(-1.0, 0, 2.0)
	await _bot.go_to(exit + Vector3(0, 0, -1.6), 0.3, 10.0)
	check(_game.state == Game.State.ESCAPED, "early exit: and so does the player")
	await _close()


## A rescue finished between the reader and the opening does not carry the approval over, and whoever
## was already leaving comes back to wait.
func _test_rescue_during_the_alarm() -> void:
	await _open(true)
	_level.summon_manager()
	_level.manager.freeze()
	var door: ExitDoor = _level.exit_door
	await _stand(_level.rescue.companion.global_position + Vector3(0.8, 0, 0))
	await _use_reader()
	_level.manager.global_position = door.global_position + Vector3(0.6, 0.02, 1.2)
	await frames(5)
	_level.manager.global_position = Vector3(0, 0.02, -12)
	await _finish_mission(Roster.Who.EXPENSES)
	await frames(600)
	check(door.state == ExitDoor.State.LOCKED and not door._alarm.playing,
			"alarm: a rescue in the middle of it locks the exit")
	await _use_reader()
	await _approve()
	check(_crew.evacuees[0].state == Evacuee.State.LEAVING, "alarm: open, the saved one goes")
	await _finish_mission(Roster.Who.MEETING)
	var settled: Callable = func() -> bool:
		return _crew.evacuees[1].is_waiting() and (_crew.evacuees[0].is_waiting()
				or _crew.evacuees[0].global_position.z < door.global_position.z)
	check(await wait_until(settled, 40.0), "alarm: locked again, those inside wait by the door")
	await _use_reader()
	check(await _approve(), "alarm: and it opens once more")
	await _close()
