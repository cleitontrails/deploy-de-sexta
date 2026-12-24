extends RobotCase
## The complete ending without any of the three helps: they make it easier, never possible.

const SEEDS: Array[int] = [1, 2, 3, 4, 5, 6]
const MIN_WINS: int = 4


func _run() -> void:
	var wins: int = await play_seeds("without helps", &"cautious", SEEDS, false, 1200.0)
	check(wins >= MIN_WINS, "without helps: the four leave in %d of %d" % [wins, SEEDS.size()])
