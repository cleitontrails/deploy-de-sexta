class_name MissionBot
extends PlayerBot
## Plays the whole rescue through the real input. The cautious one only uses what a player hears or
## sees: footsteps within earshot, the chase music, the way ahead. The careless one runs with the
## flashlight on and never hides. The newcomer is a cautious one who does not know the map: wanders
## from point to point until the goal is in sight, stops to look around and to read.

const HEARING: float = 15.0
const MUFFLED: float = 0.7
const NEAR: float = 9.0 ## Nearer than this, hides if there is where.
const SIGHT: float = 7.0 ## In the dark, how far a goal is recognised.
const LOOK_SECONDS: float = 1.2
const READ_SECONDS: float = 5.0

var game: Game
var careless: bool = false
var newcomer: bool = false
var hides: int = 0
var chases: int = 0
var log_lines: PackedStringArray = PackedStringArray()

var _was_chased: bool = false
var _unseen: float = 0.0
var _visited: Array[int] = []
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()


func start(of_game: Game, kind: StringName) -> void:
	game = of_game
	careless = kind == &"careless"
	newcomer = kind == &"newcomer"
	_rng.seed = game.random_seed
	setup(game.level.player)


## Finds the coworker, takes the badge, rolls back, fetches him and leaves. Stops when caught.
func play_mission(seconds: float = 900.0) -> void:
	var limit: float = game.level.elapsed + seconds
	while playing() and game.level.elapsed < limit:
		var before: Mission.Step = mission().step()
		if newcomer and not _is_goal_in_sight(before):
			await _explore(before)
			continue
		await _pursue(before)
		if newcomer and mission().step() != before:
			_visited.clear()
			await _wait(READ_SECONDS)
		_log("%s -> %s" % [Mission.Step.keys()[before], Mission.Step.keys()[mission().step()]])
	release()


func playing() -> bool:
	return is_instance_valid(game) and game.state == Game.State.PLAYING


func mission() -> Mission:
	return game.level.rescue.mission


func _goal(step: Mission.Step) -> Vector3:
	var level: Office = game.level
	match step:
		Mission.Step.FIND, Mission.Step.FETCH:
			return level.rescue.checkpoint.global_position
		Mission.Step.BADGE:
			return level.badge.global_position
		Mission.Step.SERVERS:
			return Vector3(8.6, 0, -3.6) # The sign above the door.
	return level.exit_door.global_position + Vector3(0, 0, 1.0)


func _is_goal_in_sight(step: Mission.Step) -> bool:
	if step == Mission.Step.FETCH:
		return true # Has already been there.
	var goal: Vector3 = _goal(step)
	if step == Mission.Step.SERVERS and player.global_position.x > 9.1 \
			and player.global_position.z > -8.0:
		return true
	if _flat(goal, player.global_position) > SIGHT:
		return false
	var query: PhysicsRayQueryParameters3D = PhysicsRayQueryParameters3D.create(
			player.eye_position(), Vector3(goal.x, 1.5, goal.z), 1)
	return player.get_world_3d().direct_space_state.intersect_ray(query).is_empty()


## The next place not seen yet, among the three nearest, and a look around there.
func _explore(step: Mission.Step) -> void:
	var points: PackedVector3Array = game.level.patrol_positions()
	var near: Array[int] = []
	for i: int in points.size():
		if not _visited.has(i):
			near.append(i)
	if near.is_empty():
		_visited.clear()
		return
	near.sort_custom(func(a: int, b: int) -> bool:
			return _flat(points[a], player.global_position) < _flat(points[b], player.global_position))
	var next: int = near[_rng.randi_range(0, mini(2, near.size() - 1))]
	if await travel(points[next], 0.8, func() -> bool: return _is_goal_in_sight(step)):
		_visited.append(next)
		await _wait(LOOK_SECONDS)


func _pursue(step: Mission.Step) -> void:
	var level: Office = game.level
	match step:
		Mission.Step.FIND:
			var desk: Vector3 = level.rescue.checkpoint.global_position
			if await travel(desk, 0.5):
				await use(level.rescue.coworker.global_position + Vector3.UP * 0.9)
		Mission.Step.BADGE:
			var badge: Vector3 = level.badge.global_position
			if await travel(badge, 1.35):
				await use(badge)
		Mission.Step.SERVERS:
			await _roll_back()
		Mission.Step.FETCH:
			await travel(level.rescue.companion.global_position, 2.0)
		Mission.Step.EXIT:
			await _leave()


func _roll_back() -> void:
	var level: Office = game.level
	var terminal: RollbackTerminal = level.rescue.terminal
	if not await travel(terminal.to_global(Vector3(0, 0, 0.85)), 0.35):
		return
	player.look_at_point(terminal.to_global(Vector3(0, 1.25, 0.1)))
	await _step()
	Input.action_press(&"interact")
	while playing() and not mission().rolled_back and not _in_danger():
		await _step()
	Input.action_release(&"interact")
	if playing() and not careless and (mission().rolled_back or _in_danger()):
		await _hide_in(level.find_child("ServerLocker") as HidingSpot)
		if mission().rolled_back:
			# The noise brings him: waits for the visit before leaving.
			await _wait(4.0)
		await _stay_hidden()


func _leave() -> void:
	var level: Office = game.level
	var exit: Vector3 = level.exit_door.global_position
	if level.exit_door.state == ExitDoor.State.OPEN:
		await travel(exit + Vector3(0, 0, -1.6), 0.4)
		await _wait(1.0)
		return
	if not await travel(exit + Vector3(0, 0, 1.0), 0.4):
		return
	var waited: int = 0
	while playing() and waited < 600 and level.exit_door.state == ExitDoor.State.LOCKED:
		if level.rescue.companion.is_near(exit, level.tuning.exit_companion_distance):
			await use(exit + Vector3(0.6, 1.2, 0.1))
		waited += 1
		await _step()
	if level.exit_door.state != ExitDoor.State.UNLOCKING:
		return
	if careless:
		while playing() and level.exit_door.state != ExitDoor.State.OPEN:
			await _step()
		return
	await _hide_in(level.find_child("CorridorLocker") as HidingSpot)
	while playing() and player.is_hidden() and level.exit_door.state != ExitDoor.State.OPEN:
		await _step()
	await _stay_hidden()


## Walks to the point, reacting to what is heard on the way. False if interrupted.
func travel(target: Vector3, tolerance: float, arrived: Callable = Callable()) -> bool:
	path = _route(player.global_position, target)
	_cursor = 0
	var stalled: int = 0
	var last: Vector3 = player.global_position
	while playing():
		if _flat(player.global_position, target) <= tolerance \
				or (arrived.is_valid() and arrived.call()):
			release()
			return true
		if careless:
			await _light(true)
			Input.action_press(&"run")
		elif _is_chased():
			await _escape_chase()
			return false
		elif _in_danger():
			await _avoid()
			return false
		elif _should_crouch():
			await _light(false)
			Input.action_press(&"crouch")
		else:
			Input.action_release(&"crouch")
			if _wants_light():
				await _light(true)
		_steer(target)
		await _step()
		stalled = stalled + 1 if _flat(last, player.global_position) < 0.005 else 0
		last = player.global_position
		if stalled > 120:
			release()
			return false
	return false


func _route(from: Vector3, to: Vector3) -> PackedVector3Array:
	return NavigationServer3D.map_get_path(player.get_world_3d().navigation_map, from, to, true)


func _should_crouch() -> bool:
	return _hears()


func _hiding_reach() -> float:
	return 7.0


func _manager() -> Manager:
	return game.level.manager


func _gap() -> float:
	return _manager().global_position.distance_to(player.global_position)


func _hears() -> bool:
	if not _manager().active:
		return false
	var reach: float = HEARING * (MUFFLED if _manager().is_occluded else 1.0)
	return _gap() <= reach * (0.6 if game.level._in_server_room else 1.0)


## Heard nearby and between here and there, or simply too close.
func _in_danger() -> bool:
	if careless or not _hears():
		return false
	if _gap() < 5.0:
		return true
	if _gap() > NEAR:
		return false
	if _cursor >= path.size():
		return true
	var ahead: Vector3 = player.global_position.move_toward(path[_cursor], 2.0)
	return _manager().global_position.distance_to(ahead) < _gap() - 0.2


func _is_chased() -> bool:
	var chased: bool = _manager().active and _manager().brain.state == ManagerBrain.State.CHASE
	if chased and not _was_chased:
		chases += 1
		_log("chased (%s)" % ManagerBrain.Reason.keys()[_manager().brain.reason])
	_was_chased = chased
	return chased


## Gets into the nearest hiding place that is not on his side; without one, backs off crouching.
func _avoid() -> void:
	release()
	await _light(false)
	var spot: HidingSpot = _best_spot(_hiding_reach())
	if spot != null and not _manager()._senses.can_see_player:
		Input.action_press(&"crouch")
		await _hide_in(spot)
		await _stay_hidden()
		return
	Input.action_press(&"crouch")
	var away: Vector3 = _point_away(6.0)
	path = _route(player.global_position, away)
	_cursor = 0
	for i: int in 150:
		if not playing() or _is_chased() or (i > 30 and not _in_danger()):
			break
		if _flat(player.global_position, away) > 0.5 and _gap() < 8.0:
			_steer(away)
		else:
			Input.action_release(&"move_forward")
		await _step()
	release()


func _escape_chase() -> void:
	release()
	await _light(false)
	_unseen = 0.0
	while playing() and _is_chased():
		var spot: HidingSpot = _best_spot(60.0)
		var goal: Vector3 = spot.entrance_position() if spot != null else _point_away(15.0)
		path = _route(player.global_position, goal)
		_cursor = 0
		for i: int in 30:
			if not playing() or _flat(player.global_position, goal) < 0.4:
				break
			Input.action_press(&"run")
			_steer(goal)
			await _step()
			_unseen = 0.0 if _manager()._senses.can_see_player else _unseen + 1.0 / 60.0
		if playing() and _flat(player.global_position, goal) < 0.5:
			if _unseen > 1.0 and spot != null:
				await _hide_in(spot)
			else:
				# In sight there is no hiding: keeps moving.
				path = PackedVector3Array()
				goal = _point_away(18.0)
				path = _route(player.global_position, goal)
				_cursor = 0
				for i: int in 90:
					if not playing():
						break
					_steer(goal)
					await _step()
			break
	release()
	if playing() and player.is_hidden():
		await _stay_hidden()


## Nearest by path, discarding those closer to him than to the player.
func _best_spot(reach: float) -> HidingSpot:
	var best: HidingSpot = null
	var best_cost: float = reach
	for spot: HidingSpot in game.level.hiding_spots():
		var mine: float = _path_length(spot.entrance_position())
		var his: float = _manager().global_position.distance_to(spot.entrance_position())
		if his < 3.0 or his < mine * 0.6:
			continue
		if mine < best_cost:
			best_cost = mine
			best = spot
	return best


func _path_length(to: Vector3) -> float:
	var way: PackedVector3Array = _route(player.global_position, to)
	var length: float = 0.0
	for i: int in way.size() - 1:
		length += way[i].distance_to(way[i + 1])
	return length


func _point_away(distance: float) -> Vector3:
	var map: RID = player.get_world_3d().navigation_map
	var best: Vector3 = player.global_position
	var best_score: float = -INF
	for i: int in 12:
		var turn: Vector3 = Vector3.FORWARD.rotated(Vector3.UP, i * TAU / 12.0) * distance
		var point: Vector3 = NavigationServer3D.map_get_closest_point(map,
				player.global_position + turn)
		var score: float = _manager().global_position.distance_to(point) \
				- 0.4 * _path_length(point)
		if score > best_score:
			best_score = score
			best = point
	return best


func _hide_in(spot: HidingSpot) -> void:
	if player.is_hidden():
		return
	var goal: Vector3 = spot.entrance_position()
	path = _route(player.global_position, goal)
	_cursor = 0
	for i: int in 900:
		if not playing() or _flat(player.global_position, goal) < 0.45:
			break
		if not _was_chased and _is_chased():
			return
		_steer(goal)
		await _step()
	release()
	if not playing():
		return
	await use((spot.get_node("Interactable") as Node3D).global_position)
	if player.is_hidden():
		hides += 1
		_log("hid in %s, he is %.0f m away" % [spot.name, _gap()])


## Until his steps have been far for a while.
func _stay_hidden() -> void:
	var calm: float = 0.0
	while playing() and player.is_hidden() and calm < 1.5:
		await _step()
		calm = 0.0 if _hears() and _gap() < 10.0 else calm + 1.0 / 60.0
	if not playing() or not player.is_hidden():
		return
	Input.action_press(&"crouch")
	await use(player.global_position + Vector3.FORWARD)
	release()


func _wait(seconds: float) -> void:
	for i: int in int(seconds * 60.0):
		if not playing():
			return
		await _step()


func _step() -> void:
	await get_tree().physics_frame


## With the key, like a player: that is also what lights the stronger one.
func _light(on: bool) -> void:
	for i: int in 2: # From his own to the stronger one, and only then off.
		if not playing() or player.is_hidden() or player.battery.is_on == on \
				or (on and player.battery.ratio <= 0.0 and player.spare_light <= 0.0):
			return
		Input.action_press(&"flashlight")
		await _step()
		await _step()
		Input.action_release(&"flashlight")
		await _step()


func _wants_light() -> bool:
	return false


func _log(text: String) -> void:
	log_lines.append("%4.0f s  %s" % [game.level.elapsed, text])
