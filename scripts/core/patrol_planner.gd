class_name PatrolPlanner
extends RefCounted
## Chooses where the Manager goes next. The order is random but reproducible (seeded RNG),
## never repeats recent points and leans towards the player's side of the office.

var points: PackedVector3Array

var _tuning: ManagerTuning
var _rng: RandomNumberGenerator
var _recent: Array[int] = []


func _init(tuning: ManagerTuning, patrol_points: PackedVector3Array,
		rng: RandomNumberGenerator) -> void:
	_tuning = tuning
	points = patrol_points
	_rng = rng


func next_point(player_position: Vector3) -> Vector3:
	assert(not points.is_empty(), "patrol needs at least one point")
	var options: Array[int] = []
	for i: int in points.size():
		if not _recent.has(i):
			options.append(i)
	if options.is_empty():
		options.append(_rng.randi_range(0, points.size() - 1))
	var chosen: int = options[_rng.randi_range(0, options.size() - 1)]
	if _rng.randf() < _tuning.player_bias:
		var rival: int = options[_rng.randi_range(0, options.size() - 1)]
		if points[rival].distance_to(player_position) < points[chosen].distance_to(player_position):
			chosen = rival
	_recent.append(chosen)
	while _recent.size() > mini(_tuning.patrol_memory, points.size() - 1):
		_recent.pop_front()
	return points[chosen]


## Points around the place where the player vanished, in random order.
func search_points(center: Vector3) -> PackedVector3Array:
	var near: Array[Vector3] = []
	for point: Vector3 in points:
		if point.distance_to(center) <= _tuning.search_radius:
			near.append(point)
	for i: int in range(near.size() - 1, 0, -1):
		var j: int = _rng.randi_range(0, i)
		var swap: Vector3 = near[i]
		near[i] = near[j]
		near[j] = swap
	return PackedVector3Array(near)


func patrol_wait() -> float:
	return _rng.randf_range(_tuning.patrol_wait_min, _tuning.patrol_wait_max)
