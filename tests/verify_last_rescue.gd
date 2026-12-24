extends "res://tests/verify_colleagues.gd"
## What the Manager does when the fourth is saved, with each of the three as the last one.


func _run() -> void:
	await _test_last_rescue()


## Whoever is saved last, his complaint is heard to the end and he goes straight to the door. Nothing
## in his head is touched: only what the game itself does counts.
func _test_last_rescue() -> void:
	for last: Roster.Who in Roster.OTHERS:
		var id: String = Roster.Who.keys()[last]
		await _open(true)
		_level.summon_manager()
		_level.player.controls_enabled = false
		_level.player.enter_hiding(_level.find_child("DeskSouth") as HidingSpot)
		for who: Roster.Who in Roster.OTHERS:
			if who != last:
				await _finish_mission(who)
		var brain: ManagerBrain = _level.manager.brain
		await frames(int(_level.escalation.vent_delay * 60.0) + 5)
		check(await wait_until(func() -> bool: return brain.state == ManagerBrain.State.PATROL, 90.0),
				"last rescue %s: he is on patrol before it" % id)
		var said: Array[String] = []
		_level.manager.spoke.connect(func(text: String) -> void: said.append(text))
		await _finish_mission(last)
		await frames(int(_level.escalation.vent_delay * 60.0) + 5)
		check(brain.state == ManagerBrain.State.INVESTIGATE
				and brain.target.distance_to(_level.exit_door.global_position) < 0.5,
				"last rescue %s: he goes to the door at once" % id)
		var anger: VoiceLine = _level.manager.angry_lines[-1]
		await frames(int(anger.stream.get_length() * 60.0) - 15)
		check(not said.is_empty() and said[-1] == GameNames.current().fill(anger.text)
				and _level.manager._voice.stream == anger.stream,
				"last rescue %s: and nothing cuts what he shouts %s" % [id, said])
		await _close()
