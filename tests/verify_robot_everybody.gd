extends RobotCase
## The complete ending by a cautious robot, with the Manager active, in the six orders of rescue.

const SEEDS: Array[int] = [1, 2, 3, 4, 5, 6]
const MIN_WINS: int = 5


func _run() -> void:
	var wins: int = await play_seeds("everybody", &"cautious", SEEDS, true, 1200.0)
	check(wins >= MIN_WINS, "everybody: the four leave in %d of %d" % [wins, SEEDS.size()])
