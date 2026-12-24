extends TestCase
## The whole rescue by a cautious robot, with the Manager active, over several seeds.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SEEDS: Array[int] = [1, 2, 3, 4, 5, 6, 7, 8]
const MIN_WINS: int = 7


func _run() -> void:
	var wins: int = 0
	var worst_quiet: Array[float] = [0.0]
	var times: Array[int] = []
	for value: int in SEEDS:
		var game: Game = GAME.instantiate() as Game
		game.random_seed = value
		add_child(game)
		await frames(5)
		game.start_attempt()
		await frames(3)
		var bot: MissionBot = MissionBot.new()
		add_child(bot)
		bot.start(game, &"cautious")
		var watch: Callable = func() -> void:
			if game.level.manager.active:
				worst_quiet[0] = maxf(worst_quiet[0], game.level.director.quiet_time)
		get_tree().physics_frame.connect(watch)
		await bot.play_mission(600.0)
		get_tree().physics_frame.disconnect(watch)
		if game.state == Game.State.ESCAPED:
			wins += 1
			times.append(int(game.level.elapsed))
		else:
			print("\n".join(bot.log_lines))
		check(game.level.manager_arrived, "cautious (seed %d): %s in %.0f s, with the Manager on the floor"
				% [value, Game.State.keys()[game.state], game.level.elapsed])
		bot.queue_free()
		game.queue_free()
		await frames(3)
	check(wins >= MIN_WINS, "cautious: completes the mission in %d of %d %s" % [wins, SEEDS.size(), times])
	check(worst_quiet[0] <= 45.0, "cautious: at most %.0f s without a sign of him" % worst_quiet[0])
