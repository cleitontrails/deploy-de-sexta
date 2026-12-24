class_name RobotCase
extends TestCase
## Plays whole attempts, one for each seed, saving the four. Returns how many ended with everybody out.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")

var caught: int = 0


func play_seeds(label: String, kind: StringName, seeds: Array[int], use_helps: bool,
		seconds: float) -> int:
	var wins: int = 0
	var times: Array[int] = []
	caught = 0
	for value: int in seeds:
		var game: Game = GAME.instantiate() as Game
		game.random_seed = value
		add_child(game)
		await frames(5)
		game.start_attempt()
		await frames(3)
		var bot: RescueBot = RescueBot.new()
		add_child(bot)
		bot.order = RescueBot.order_for(value)
		bot.use_helps = use_helps
		bot.start(game, kind)
		await bot.play_mission(seconds)
		var saved: int = game.level.colleagues.roster.count()
		if game.state == Game.State.ESCAPED and saved == 4:
			wins += 1
			times.append(int(game.level.elapsed))
		elif kind != &"careless":
			print("\n".join(bot.log_lines.slice(-12)))
		caught += 1 if game.state == Game.State.CAUGHT else 0
		print("  %s, seed %d: %s with %d saved in %.0f s, helps %s" % [label, value,
				Game.State.keys()[game.state], saved, game.level.elapsed,
				bot.helps_used()])
		bot.queue_free()
		game.queue_free()
		await frames(3)
	print("  %s: times %s" % [label, times])
	return wins
