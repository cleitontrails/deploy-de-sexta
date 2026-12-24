extends TestCase
## Automatic play: a bot finishes the slice, and then the Manager patrols without jamming.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const PATROL_SECONDS: float = 240.0
const MAX_STILL_SECONDS: float = 6.0
const SEEDS: Array[int] = [11, 2026]


func _run() -> void:
	await _test_bot_finishes()
	for value: int in SEEDS:
		await _test_manager_keeps_moving(value)
	await _test_bot_with_manager()
	await _test_bot_wins_with_manager()


func _start(manager_enabled: bool, seed_value: int) -> Game:
	var game: Game = GAME.instantiate() as Game
	game.random_seed = seed_value
	game.manager_enabled = manager_enabled
	add_child(game)
	await frames(5)
	game.start_attempt()
	await frames(3)
	return game


func _finish(game: Game) -> void:
	game.queue_free()
	await frames(3)


## Badge, terminal and the freed coworker.
func _rescue(game: Game, bot: PlayerBot) -> bool:
	var level: Office = game.level
	var badge: Vector3 = level.badge.global_position
	if not await bot.go_to(badge, 1.35, 60.0):
		return false
	await bot.use(badge)
	var terminal: RollbackTerminal = level.rescue.terminal
	if not await bot.go_to(terminal.to_global(Vector3(0, 0, 0.85)), 0.35, 60.0):
		return false
	var done: Callable = func() -> bool: return level.rescue.mission.rolled_back
	if not await bot.hold(terminal.to_global(Vector3(0, 1.25, 0.1)), done, 30.0):
		return false
	return await bot.go_to(level.rescue.companion.global_position, 1.8, 60.0)


## The rescue, reader, exit. Stops early if the Manager interrupts.
func _play(game: Game, bot: PlayerBot) -> void:
	var level: Office = game.level
	var exit: Vector3 = level.exit_door.global_position
	if not await _rescue(game, bot):
		return
	if not await bot.go_to(exit + Vector3(0, 0, 1.0), 0.4, 60.0):
		return
	await wait_until(func() -> bool: return level.rescue.companion.is_near(exit, 3.0), 10.0)
	await bot.use(exit + Vector3(0.6, 1.2, 0.1))
	var settled: Callable = func() -> bool:
		return level.exit_door.state == ExitDoor.State.OPEN or game.state != Game.State.PLAYING
	await wait_until(settled, 30.0)
	await frames(45)
	await bot.go_to(exit + Vector3(0, 0, -1.6), 0.3, 10.0)


func _test_bot_finishes() -> void:
	var game: Game = await _start(false, 1)
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(game.level.player)
	await bot.use(game.level.exit_door.global_position)
	check(game.level.exit_door.state == ExitDoor.State.LOCKED, "bot: the exit starts locked")
	await _play(game, bot)
	check(game.level.player.has_badge, "bot: picked up the badge")
	check(game.level.exit_door.state == ExitDoor.State.OPEN, "bot: opened the exit with the badge")
	check(game.state == Game.State.ESCAPED, "bot: reached the end screen (%.0f s)"
			% game.level.elapsed)
	bot.release()
	bot.queue_free()
	await _finish(game)


func _test_manager_keeps_moving(seed_value: int) -> void:
	var game: Game = await _start(true, seed_value)
	var level: Office = game.level
	level.player.controls_enabled = false
	level.player.enter_hiding(level.find_child("PantryLocker") as HidingSpot)
	level.summon_manager()
	var manager: Manager = level.manager
	var origin: Vector3 = manager.global_position
	var still: int = 0
	var longest: int = 0
	var travelled: float = 0.0
	var last: Vector3 = origin
	var rooms: Dictionary[String, bool] = {}
	for i: int in int(PATROL_SECONDS * Engine.physics_ticks_per_second):
		# From time to time, a noise somewhere on the floor.
		if i % 1500 == 1499:
			manager.hear(level.patrol_positions()[(i / 1500 * 5) % level.patrol_positions().size()], 60.0)
		await get_tree().physics_frame
		travelled += manager.global_position.distance_to(last)
		last = manager.global_position
		rooms[_room_of(last)] = true
		if last.distance_to(origin) > 0.3:
			origin = last
			still = 0
		else:
			still += 1
			longest = maxi(longest, still)
	var seconds: float = float(longest) / Engine.physics_ticks_per_second
	check(game.state == Game.State.PLAYING, "patrol (seed %d): did not find the hidden player"
			% seed_value)
	check(seconds <= MAX_STILL_SECONDS, "patrol (seed %d): longest stop %.1f s" % [seed_value, seconds])
	check(travelled > PATROL_SECONDS * 0.6, "patrol (seed %d): walked %.0f m" % [seed_value, travelled])
	check(rooms.size() >= 4, "patrol (seed %d): went through %s" % [seed_value, rooms.keys()])
	await _finish(game)


func _test_bot_with_manager() -> void:
	# The careless bot may win or be caught; what matters is that the game reaches a valid end.
	var game: Game = await _start(true, 5)
	game.level.summon_manager()
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(game.level.player)
	await _play(game, bot)
	check(game.state == Game.State.CAUGHT or game.state == Game.State.ESCAPED,
			"bot with the Manager: ends in %s after %.0f s"
			% [Game.State.keys()[game.state], game.level.elapsed])
	bot.release()
	bot.queue_free()
	await _finish(game)


## The whole slice with the Manager arriving on his own: badge, reader, the locker beside the exit
## while the noise draws him, and out when he leaves.
func _test_bot_wins_with_manager() -> void:
	var game: Game = await _start(true, 5)
	var level: Office = game.level
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(level.player)
	# As if the rescue had gone well, up to the last leg.
	await free_companion(level)
	var exit: Vector3 = level.exit_door.global_position
	await bot.go_to(exit + Vector3(0, 0, 1.0), 0.4, 60.0)
	await wait_until(func() -> bool: return level.manager.active, 90.0)
	await bot.use(exit + Vector3(0.6, 1.2, 0.1))
	check(level.manager.active and level.exit_door.state == ExitDoor.State.UNLOCKING,
			"bot wins: the reader accepts the badge with the Manager on the floor")
	var locker: HidingSpot = level.find_child("CorridorLocker") as HidingSpot
	await bot.go_to(locker.entrance_position(), 0.5, 10.0)
	await bot.use((locker.get_node("Interactable") as Node3D).global_position)
	check(level.player.is_hidden(), "bot wins: hides beside the exit")
	var clear: Callable = func() -> bool:
		return level.exit_door.state == ExitDoor.State.OPEN \
				and level.manager.global_position.distance_to(level.player.global_position) > 6.0
	await wait_until(clear, 60.0)
	await bot.use(level.player.global_position + Vector3.FORWARD)
	await bot.go_to(exit + Vector3(0, 0, -1.6), 0.3, 10.0)
	check(game.state == Game.State.ESCAPED, "bot wins: escapes with the Manager active (%s, %.0f s)"
			% [Game.State.keys()[game.state], level.elapsed])
	bot.release()
	bot.queue_free()
	await _finish(game)


func _room_of(at: Vector3) -> String:
	if at.x > 9.1:
		if at.z < -33.5:
			return "copa"
		if at.z < -24.3:
			return "reunião"
		return "sala da árvore" if at.z < -16.1 else "sala pequena"
	if at.x > 5.8:
		return "corredor"
	if at.z > -8.0 and at.x < -4.6:
		return "sala do Gerente"
	return "mesas ao norte" if at.z < -26.7 else "mesas ao sul"
