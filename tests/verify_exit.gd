extends TestCase
## The reader: standing still beside it never wins, whatever the moment; hiding does.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
## Seconds between the Manager's arrival and pressing E. The first ones used to win.
const DELAYS: Array[float] = [0.0, 1.0, 2.0, 5.0, 12.0]
const WAIT_SECONDS: float = 75.0


func _run() -> void:
	for i: int in DELAYS.size():
		await _test_standing_still(DELAYS[i], 21 + i, i % 2 == 1)


## Player already at the reader when the Manager steps out of the elevator, on the other side of the
## floor. Uses it after [param delay] and stays there; when the door opens, walks out.
func _test_standing_still(delay: float, seed_value: int, light: bool) -> void:
	var game: Game = GAME.instantiate() as Game
	game.random_seed = seed_value
	add_child(game)
	await frames(5)
	game.start_attempt()
	await frames(3)
	var level: Office = game.level
	var exit: Vector3 = level.exit_door.global_position
	level.player.has_badge = true
	level.player.global_position = exit + Vector3(0, 0.02, 1.0)
	if light:
		level.player.battery.toggle()
	level.summon_manager()
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(level.player)
	await frames(ceili(delay * Engine.physics_ticks_per_second))
	await bot.use(exit + Vector3(0.6, 1.2, 0.1))
	var started: bool = level.exit_door.state == ExitDoor.State.UNLOCKING
	var settled: Callable = func() -> bool:
		return level.exit_door.state == ExitDoor.State.OPEN or game.state != Game.State.PLAYING
	await wait_until(settled, WAIT_SECONDS)
	if game.state == Game.State.PLAYING:
		await bot.go_to(exit + Vector3(0, 0, -1.6), 0.3, 10.0)
	check(started and game.state == Game.State.CAUGHT,
			"exit: using the reader %.0f s after he arrives and standing there ends in %s (%.0f s)"
			% [delay, Game.State.keys()[game.state], level.elapsed])
	bot.release()
	bot.queue_free()
	game.queue_free()
	await frames(3)
