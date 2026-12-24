extends TestCase
## Flow of a match: pausing, losing the window focus and how an attempt ends.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var _game: Game


func _run() -> void:
	await _test_pause_holds_the_phone()
	await _test_focus_loss_pauses()
	await _test_caught_on_the_threshold()


func _open_game() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 3
	add_child(_game)
	await frames(5)


func _close_game() -> void:
	_game.queue_free()
	await frames(3)


func _test_pause_holds_the_phone() -> void:
	await _open_game()
	_game.start_attempt()
	await frames(2)
	# Without the level's own messages, which would replace this one.
	_game.level.stop()
	var hud: Hud = _game.get_node("Hud") as Hud
	var phone: Control = hud.get_node("Phone") as Control
	var notice: Label = hud.get_node("Notice") as Label
	var subtitle: Label = hud.get_node("Subtitle") as Label
	var hidden_y: float = phone.position.y
	hud.show_message("Portaria", "Teste", 3.0)
	hud.show_notice("Teste")
	hud.show_subtitle("Teste")
	await frames(60)
	var shown_y: float = phone.position.y
	check(shown_y < hidden_y, "pause: the phone is up")
	_game.pause()
	await frames(600)
	check(phone.position.y == shown_y, "pause: the phone message waits")
	check(notice.visible and subtitle.visible, "pause: notices and subtitles wait")
	_game.resume()
	await frames(60)
	check(phone.position.y == shown_y and notice.visible, "pause: there is time left to read")
	var gone: bool = await wait_until(
			func() -> bool: return is_equal_approx(phone.position.y, hidden_y), 4.0)
	check(gone and not notice.visible, "pause: afterwards the messages go away")
	await _close_game()


func _lose_focus() -> void:
	get_tree().root.propagate_notification(NOTIFICATION_APPLICATION_FOCUS_OUT)


func _test_focus_loss_pauses() -> void:
	await _open_game()
	_lose_focus()
	check(_game.state == Game.State.TITLE, "focus: losing it on the title changes nothing")
	_game.start_attempt()
	await frames(2)
	_lose_focus()
	check(_game.state == Game.State.PAUSED, "focus: losing it while playing pauses")
	_lose_focus()
	check(_game.state == Game.State.PAUSED, "focus: losing it while paused keeps the pause")
	await _close_game()


func _test_caught_on_the_threshold() -> void:
	await _open_game()
	_game.start_attempt()
	await frames(2)
	var level: Office = _game.level
	level.summon_manager(Vector3(7.4, 0.02, -45), 0.0)
	level.player.global_position = Vector3(7.4, 0.02, -47.5)
	await free_companion(level)
	level.manager.freeze()
	level.exit_door.state = ExitDoor.State.OPEN
	level.manager.caught_player.emit()
	check(_game.state == Game.State.CAUGHT, "threshold: caught beside the open exit")
	# The body still slides into the escape zone.
	level.player.global_position = Vector3(7.4, 0.02, -49.2)
	await frames(20)
	check(_game.state == Game.State.CAUGHT, "threshold: after the capture nobody escapes")
	await _close_game()
