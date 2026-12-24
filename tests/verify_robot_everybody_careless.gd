extends RobotCase
## Running with the flashlight on after all of them.

const SEEDS: Array[int] = [1, 2, 3, 4, 5, 6, 7, 8]


func _run() -> void:
	await play_seeds("careless", &"careless", SEEDS, true, 400.0)
	check(caught > SEEDS.size() / 2, "careless: caught in %d of %d" % [caught, SEEDS.size()])
