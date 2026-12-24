class_name RescueBot
extends MissionBot
## Goes on after the first coworker: saves the others in the given order and then leaves with everybody
## saved. Knows only what the screen says, plus what MissionBot already hears and sees. Without
## [member use_helps] it wastes every help it earns.

const ROOM: Rect2 = Rect2(9.2, -33.4, 7.0, 9.0) ## The glass room, locked until the renewal.
const CORRIDOR_X: float = 7.6
const EARLY: float = 11.0 ## Coming closer than this, it is time to hide.

var order: Array[Roster.Who] = []
var use_helps: bool = true
## Opens the exit with only the first one saved, and only then goes for the others.
var opens_early: bool = false
var last_saved_at: float = 0.0


## One of the six orders, chosen by the seed.
static func order_for(seed_value: int) -> Array[Roster.Who]:
	var left: Array[Roster.Who] = Roster.OTHERS.duplicate()
	var chosen: Array[Roster.Who] = [left.pop_at(seed_value % 3)]
	chosen.append(left.pop_at(seed_value / 3 % 2))
	chosen.append(left[0])
	return chosen


func start(of_game: Game, kind: StringName) -> void:
	super(of_game, kind)
	if order.is_empty():
		order = Roster.OTHERS.duplicate()
	if not use_helps:
		game.level.colleagues.saved.connect(_waste_help)


func colleagues() -> Colleagues:
	return game.level.colleagues


func _waste_help(who: Roster.Who) -> void:
	colleagues().roster.use_help(who)
	player.spare_light = 0.0
	colleagues()._offer_helps()


func _pursue(step: Mission.Step) -> void:
	if step == Mission.Step.EXIT:
		if opens_early and colleagues().roster.count() == 1 \
				and game.level.exit_door.state != ExitDoor.State.OPEN:
			await super(step)
			return
		for who: Roster.Who in order:
			if not colleagues().roster.is_saved(who):
				await _rescue_colleague(who)
				if colleagues().roster.is_saved(who):
					_log("saved %s" % Roster.Who.keys()[who])
					last_saved_at = game.level.elapsed
					_visited.clear()
					if newcomer:
						await _wait(READ_SECONDS)
				return
		if use_helps and game.level.is_exit_guarded() \
				and colleagues().roster.help(Roster.Who.MEETING) == Roster.Help.READY:
			await _call_for_distraction()
			return
	await super(step)


## Which helps did something: "light", "call", "door".
func helps_used() -> PackedStringArray:
	var used: PackedStringArray = PackedStringArray()
	if use_helps:
		var names: PackedStringArray = ["light", "call", "door"]
		for who: Roster.Who in Roster.OTHERS:
			if colleagues().roster.help(who) in [Roster.Help.ACTIVE, Roster.Help.USED]:
				used.append(names[who])
	return used


## The strong light is worth being seen from afar only while nobody is heard.
func _wants_light() -> bool:
	return use_helps and player.spare_light > 0.0


func _next_colleague() -> int:
	for who: Roster.Who in order:
		if not colleagues().roster.is_saved(who):
			return who
	return -1


## For the newcomer: the object of the next mission has to be found first.
func _goal(step: Mission.Step) -> Vector3:
	if step == Mission.Step.EXIT:
		match _next_colleague():
			Roster.Who.EXPENSES:
				return colleagues().monitor.global_position if colleagues().report.has_receipt \
						else colleagues().receipt.global_position
			Roster.Who.MEETING:
				return colleagues().panel.global_position + Vector3(0, 0, -0.5)
			Roster.Who.CONTRACT:
				return colleagues().totem.to_global(Vector3(0, 0, 0.5))
	return super(step)


## The lit sign over the exit has been in view several times by the end.
func _is_goal_in_sight(step: Mission.Step) -> bool:
	return (step == Mission.Step.EXIT and _next_colleague() < 0) or super(step)


## The locked room is not worth trying.
func _explore(step: Mission.Step) -> void:
	if colleagues().roster.is_online() and not colleagues().roster.is_saved(Roster.Who.CONTRACT):
		var points: PackedVector3Array = game.level.patrol_positions()
		for i: int in points.size():
			if ROOM.has_point(Vector2(points[i].x, points[i].z)) and not _visited.has(i):
				_visited.append(i)
	await super(step)


func _rescue_colleague(who: Roster.Who) -> void:
	match who:
		Roster.Who.EXPENSES:
			await _rescue_expenses()
		Roster.Who.MEETING:
			await _end_meeting()
		Roster.Who.CONTRACT:
			await _renew()


func _rescue_expenses() -> void:
	if not colleagues().report.has_receipt:
		var receipt: Vector3 = colleagues().receipt.global_position
		if await travel(receipt, 1.2):
			await use(receipt + Vector3.UP * 0.05)
		return
	if await travel(colleagues().places[0].global_position, 0.4):
		await _hold_until(colleagues().monitor.global_position,
				func() -> bool: return colleagues().report.attached)


func _end_meeting() -> void:
	var panel: MeetingPanel = colleagues().panel
	if not await travel(panel.global_position + Vector3(0, 0, -1.1), 0.35):
		return
	for i: int in EndlessMeeting.SWITCHES:
		if playing() and not panel.meeting.off[i]:
			await use(panel.switch_position(i))
	if playing() and not careless:
		# That was heard on the whole floor: away from there.
		await _avoid()


func _renew() -> void:
	var totem: RenewalTotem = colleagues().totem
	if await travel(totem.to_global(Vector3(0, 0, 0.95)), 0.35):
		await _hold_until(totem.to_global(Vector3(0, 1.2, 0.1)),
				func() -> bool: return totem.use_point.renewal.is_done())


func _call_for_distraction() -> void:
	var best: ExtensionPhone = null
	for phone: ExtensionPhone in colleagues().phones:
		if best == null or _path_length(phone.global_position) < _path_length(best.global_position):
			best = phone
	if await travel(best.to_global(Vector3(0, 0, 0.9)), 0.35):
		await use(best.to_global(Vector3(0, 1.4, 0.1)))
		_log("called for a distraction: %s" % Roster.Help.keys()[
				colleagues().roster.help(Roster.Who.MEETING)])


## Crouches (and the first coworker with him) when he is heard, lets go when he comes near.
func _hold_until(point: Vector3, done: Callable) -> void:
	_cursor = path.size() # Standing still: any approach is towards here.
	player.look_at_point(point)
	await _step()
	await _step()
	var waited: int = 0
	while playing() and not done.call() and not _in_danger() and not _is_chased() and waited < 1800:
		if not careless and _hears():
			Input.action_press(&"crouch")
		else:
			Input.action_release(&"crouch")
		player.look_at_point(point)
		Input.action_press(&"interact")
		waited += 1
		await _step()
	release()
	await _react()


func _react() -> void:
	if playing() and not careless:
		if _is_chased():
			await _escape_chase()
		elif _in_danger():
			await _avoid()


## Footsteps that fade away are no reason to crawl.
func _should_crouch() -> bool:
	return _hears() and (_gap() < 9.0 or _is_coming())


func _is_coming() -> bool:
	var to_player: Vector3 = player.global_position - _manager().global_position
	return _manager().velocity.dot(to_player.normalized()) > 0.3


## Reacts while there is still time to walk to a hiding place.
func _in_danger() -> bool:
	if careless or not _hears():
		return false
	return _gap() < 5.0 or (_gap() < EARLY and _is_coming())


## To the hiding place that can be reached well before him; without one, behind the furniture.
func _avoid() -> void:
	release()
	await _light(false)
	var spot: HidingSpot = _reachable_spot()
	var goal: Vector3 = spot.entrance_position() if spot != null else _point_away(7.0)
	path = _route(player.global_position, goal)
	_cursor = 0
	for i: int in 900:
		if not playing() or _is_chased() or _flat(player.global_position, goal) < 0.45:
			break
		if i % 30 == 29 and (_gap() < 4.0 or spot == null) \
				and _way_gap(path, _cursor) < minf(_gap(), 4.0) - 0.5:
			break # He changed his way: this one no longer serves.
		if _gap() < 8.0:
			Input.action_press(&"crouch")
		else:
			Input.action_release(&"crouch")
		_steer(goal)
		await _step()
	release()
	if not playing() or _is_chased():
		return
	if spot != null and _flat(player.global_position, goal) < 0.5:
		await _hide_in(spot)
		await _stay_hidden()
		return
	Input.action_press(&"crouch")
	for i: int in 240:
		if not playing() or _is_chased() or not _hears() or (_gap() < 5.0 and _is_coming()):
			break
		await _step()
	release()


func _reachable_spot() -> HidingSpot:
	var best: HidingSpot = null
	var best_length: float = 32.0
	for spot: HidingSpot in game.level.hiding_spots():
		var entrance: Vector3 = spot.entrance_position()
		var way: PackedVector3Array = _route(player.global_position, entrance)
		var length: float = _length(way)
		var his: float = _manager().global_position.distance_to(entrance)
		if length < best_length and length / 1.9 < his / 1.45 - 1.0 \
				and _way_gap(way) > minf(4.0, _gap() - 0.5):
			best_length = length
			best = spot
	return best


func _length(way: PackedVector3Array) -> float:
	var length: float = 0.0
	for i: int in way.size() - 1:
		length += way[i].distance_to(way[i + 1])
	return length


## How near him the way passes.
func _way_gap(way: PackedVector3Array, from: int = 0) -> float:
	var gap: float = INF
	for i: int in range(maxi(1, from), way.size()):
		gap = minf(gap, Geometry3D.get_closest_point_to_segment(_manager().global_position,
				way[i - 1] if i > from else player.global_position, way[i]) \
				.distance_to(_manager().global_position))
	return gap


## Out of his way and behind something, not just farther along the line he is walking.
func _point_away(distance: float) -> Vector3:
	var map: RID = player.get_world_3d().navigation_map
	var him: Vector3 = _manager().global_position
	var heading: Vector3 = _manager().velocity
	var ahead: Vector3 = him + (heading.normalized() * 12.0 if heading.length() > 0.2 \
			else (player.global_position - him).normalized() * 12.0)
	var space: PhysicsDirectSpaceState3D = player.get_world_3d().direct_space_state
	var best: Vector3 = player.global_position
	var best_score: float = -INF
	for ring: float in [0.0, 0.5, 1.0]:
		for i: int in 12:
			var turn: Vector3 = Vector3.FORWARD.rotated(Vector3.UP, i * TAU / 12.0) * distance * ring
			var point: Vector3 = NavigationServer3D.map_get_closest_point(map,
					player.global_position + turn)
			var way: PackedVector3Array = _route(player.global_position, point)
			var nearest: float = INF
			var length: float = 0.0
			for step: int in way.size():
				nearest = minf(nearest, way[step].distance_to(him))
				length += way[step].distance_to(way[step - 1]) if step > 0 else 0.0
			var hidden: bool = not space.intersect_ray(PhysicsRayQueryParameters3D.create(
					him + Vector3.UP * 1.6, point + Vector3.UP * 0.8, 1 | 64)).is_empty()
			var off_way: float = Geometry3D.get_closest_point_to_segment(point, him, ahead) \
					.distance_to(point)
			var score: float = 0.5 * point.distance_to(him) + 1.2 * minf(off_way, 5.0) \
					+ (4.0 if hidden else 0.0) - 0.4 * length \
					- 3.0 * maxf(0.0, minf(_gap(), 5.0) - nearest)
			if score > best_score:
				best_score = score
				best = point
			if ring == 0.0:
				break
	return best


## Around the glass room while it is locked: only the corridor leads to the pantry and to the tree.
func _route(from: Vector3, to: Vector3) -> PackedVector3Array:
	var map: RID = player.get_world_3d().navigation_map
	var way: PackedVector3Array = NavigationServer3D.map_get_path(map, from, to, true)
	if not colleagues().roster.is_online() or colleagues().roster.is_saved(Roster.Who.CONTRACT) \
			or not _crosses_room(way):
		return way
	var end: Vector3 = to if to.x > CORRIDOR_X + 1.0 else from
	var by: Vector3 = Vector3(CORRIDOR_X, 0, -37.3 if end.z < ROOM.get_center().y else -17.8)
	way = NavigationServer3D.map_get_path(map, from, by, true)
	way.append_array(NavigationServer3D.map_get_path(map, by, to, true))
	return way


func _crosses_room(way: PackedVector3Array) -> bool:
	for i: int in way.size() - 1:
		for t: float in [0.0, 0.25, 0.5, 0.75, 1.0]:
			var at: Vector3 = way[i].lerp(way[i + 1], t)
			if ROOM.has_point(Vector2(at.x, at.z)):
				return true
	return false
