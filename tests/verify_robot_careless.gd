extends TestCase
## The whole rescue by a careless robot, with the Manager active, over several seeds.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SEEDS: Array[int] = [1, 2, 3, 4, 5, 6, 7, 8]


func _run() -> void:
	var caught: int = 0
	for value: int in SEEDS:
		var game: Game = GAME.instantiate() as Game
		game.random_seed = value
		add_child(game)
		await frames(5)
		game.start_attempt()
		await frames(3)
		var bot: MissionBot = MissionBot.new()
		add_child(bot)
		bot.start(game, &"careless")
		await bot.play_mission(300.0)
		caught += 1 if game.state == Game.State.CAUGHT else 0
		print("  seed %d: %s in %.0f s" % [value, Game.State.keys()[game.state], game.level.elapsed])
		bot.queue_free()
		game.queue_free()
		await frames(3)
	check(caught > SEEDS.size() / 2, "careless: caught in %d of %d" % [caught, SEEDS.size()])
