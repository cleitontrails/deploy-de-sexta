extends TestCase
## Flow of a match: pausing, losing the window focus and how an attempt ends.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var _game: Game


func _run() -> void:
	await _test_caught_on_the_threshold()


func _open_game() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 3
	add_child(_game)
	await frames(5)


func _close_game() -> void:
	_game.queue_free()
	await frames(3)


func _test_caught_on_the_threshold() -> void:
	await _open_game()
	_game.start_attempt()
	await frames(2)
	var level: Office = _game.level
	level.summon_manager(Vector3(0, 0.02, -27), 0.0)
	level.exit_door.state = ExitDoor.State.OPEN
	level.player.global_position = Vector3(0, 0.02, -29.5)
	level.manager.caught_player.emit()
	check(_game.state == Game.State.CAUGHT, "threshold: caught beside the open exit")
	# The body still slides into the escape zone.
	level.player.global_position = Vector3(0, 0.02, -31.2)
	await frames(20)
	check(_game.state == Game.State.CAUGHT, "threshold: after the capture nobody escapes")
	await _close_game()
