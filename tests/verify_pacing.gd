extends TestCase
## Pacing: quiet at first, the phone announces the Manager, and retries wait less.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var _game: Game
var _senders: Array[String] = []
var _announcer: String = GameNames.current().meetings


func _run() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 9
	add_child(_game)
	await frames(5)
	await _test_first_attempt()
	await _test_retry()
	_game.queue_free()
	await frames(3)


## Plays with the player hidden, so that nothing interrupts the clock.
func _start() -> void:
	_senders.clear()
	_game.start_attempt()
	_game.level.message_received.connect(
			func(sender: String, _text: String) -> void: _senders.append(sender))
	await frames(2)
	_game.level.player.enter_hiding(_game.level.find_child("PantryLocker") as HidingSpot)


func _test_first_attempt() -> void:
	await _start()
	var level: Office = _game.level
	await wait_until(func() -> bool: return level.elapsed >= 60.0, 65.0)
	check(not level.manager.active and not _senders.has(_announcer),
			"pacing: the first 60 s have no Manager")
	check(_senders.size() == 2, "pacing: two messages explain the goal")
	check(not level.exit_door.reader_online, "pacing: the reader is down until he arrives")
	await wait_until(func() -> bool: return _senders.has(_announcer), 30.0)
	var announced: float = level.elapsed
	check(_senders.has(_announcer) and not level.manager.active,
			"pacing: the phone announces him before he shows up (%.0f s)" % announced)
	await wait_until(func() -> bool: return level.manager.active, 15.0)
	check(level.manager.active and level.elapsed <= 90.0,
			"pacing: he arrives by 90 s (%.0f s)" % level.elapsed)
	check(level.exit_door.reader_online, "pacing: the reader comes back with him")
	var subtitles: Array[String] = []
	level.subtitle_requested.connect(func(text: String) -> void: subtitles.append(text))
	var spoke: bool = await wait_until(func() -> bool: return not subtitles.is_empty(), 90.0)
	check(spoke, "pacing: his lines show up as subtitles when he is near")


func _test_retry() -> void:
	_game.level.player_caught.emit(ManagerBrain.Reason.SIGHT)
	await _start()
	await wait_until(func() -> bool: return _game.level.manager.active, 40.0)
	check(_game.level.manager.active and _game.level.elapsed < 40.0,
			"pacing: on a retry he arrives sooner (%.0f s)" % _game.level.elapsed)
