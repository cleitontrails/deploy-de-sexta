class_name PatrolPlanner
extends RefCounted
## Chooses where the Manager goes next. The order is random but reproducible (seeded RNG),
## never repeats recent points and leans towards the player's region of the office, as much as the
## tension director asks.

var points: PackedVector3Array
## Indices of the points he keeps to while guarding a place; empty for the whole floor.
var guarded: PackedInt32Array = PackedInt32Array()

var _tuning: ManagerTuning
var _director: DirectorTuning
var _rng: RandomNumberGenerator
var _recent: Array[int] = []


func _init(tuning: ManagerTuning, patrol_points: PackedVector3Array,
		rng: RandomNumberGenerator, director: DirectorTuning = null) -> void:
	_tuning = tuning
	_director = director if director != null else DirectorTuning.new()
	points = patrol_points
	_rng = rng


## [param region] is the middle of the player's region, never their position; [param from] is where
## the Manager is.
func next_point(region: Vector3, pull: TensionDirector.Pull = TensionDirector.Pull.FREE,
		from: Vector3 = Vector3.INF) -> Vector3:
	assert(not points.is_empty(), "patrol needs at least one point")
	var options: Array[int] = []
	for i: int in points.size():
		if not _recent.has(i) and (guarded.is_empty() or guarded.has(i)):
			options.append(i)
	if options.is_empty():
		options.append(guarded[_rng.randi_range(0, guarded.size() - 1)] if not guarded.is_empty()
				else _rng.randi_range(0, points.size() - 1))
	# On guard, where the player is does not matter.
	if guarded.is_empty():
		options = _pulled(options, region, pull)
	if pull == TensionDirector.Pull.AWAY and from != Vector3.INF:
		options = _without_crossing(options, region, from)
	var chosen: int = options[_rng.randi_range(0, options.size() - 1)]
	if pull == TensionDirector.Pull.FREE and _rng.randf() < _tuning.player_bias:
		var rival: int = options[_rng.randi_range(0, options.size() - 1)]
		if points[rival].distance_to(region) < points[chosen].distance_to(region):
			chosen = rival
	_recent.append(chosen)
	while _recent.size() > mini(_tuning.patrol_memory, points.size() - 1):
		_recent.pop_front()
	return points[chosen]


func retune(tuning: ManagerTuning, director: DirectorTuning) -> void:
	_tuning = tuning
	_director = director


func _pulled(options: Array[int], region: Vector3, pull: TensionDirector.Pull) -> Array[int]:
	if pull == TensionDirector.Pull.FREE:
		return options
	var closer: bool = pull == TensionDirector.Pull.CLOSER
	var kept: Array[int] = []
	for i: int in options:
		var distance: float = points[i].distance_to(region)
		if (closer and distance <= _director.closer_radius) \
				or (not closer and distance >= _director.away_radius):
			kept.append(i)
	if not kept.is_empty():
		return kept
	# Nothing that near or that far: the best there is.
	var best: int = options[0]
	for i: int in options:
		var gain: float = points[i].distance_to(region) - points[best].distance_to(region)
		if (closer and gain < 0.0) or (not closer and gain > 0.0):
			best = i
	return [best]


## Going away does not mean walking past the player: keeps the points whose straight way stays off
## the region, or the one that stays farthest from it.
func _without_crossing(options: Array[int], region: Vector3, from: Vector3) -> Array[int]:
	var kept: Array[int] = []
	var best: int = options[0]
	var best_gap: float = -1.0
	var limit: float = minf(from.distance_to(region), _director.closer_radius) - 0.5
	for i: int in options:
		var gap: float = Geometry3D.get_closest_point_to_segment(region, from, points[i]) \
				.distance_to(region)
		if gap >= limit:
			kept.append(i)
		if gap > best_gap:
			best_gap = gap
			best = i
	if kept.is_empty():
		kept.append(best)
	return kept


## The hiding place he looks into after losing the player at [param last_known], or -1. The nearest
## ones are likelier; those out of the radius are never chosen.
func pick_inspection(entrances: PackedVector3Array, last_known: Vector3) -> int:
	if _rng.randf() >= _tuning.inspect_chance:
		return -1
	var weights: PackedFloat32Array = PackedFloat32Array()
	var total: float = 0.0
	for entrance: Vector3 in entrances:
		var distance: float = entrance.distance_to(last_known)
		var weight: float = 1.0 / (1.0 + distance * distance) if distance <= _tuning.inspect_radius \
				else 0.0
		weights.append(weight)
		total += weight
	if total == 0.0:
		return -1
	var draw: float = _rng.randf() * total
	for i: int in weights.size():
		draw -= weights[i]
		if weights[i] > 0.0 and draw <= 0.0:
			return i
	return -1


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
