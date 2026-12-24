extends TestCase
## Pure logic: stamina, battery, detection rules, patrol and the Manager's state machine.

const STEP: float = 1.0 / 60.0
const FAR: Vector3 = Vector3(50.0, 0.0, 50.0)

# The values the game uses, not the defaults of the scripts.
var _tuning: ManagerTuning = preload("res://resources/tuning/manager.tres")
var _player_tuning: PlayerTuning = preload("res://resources/tuning/player.tres")


func _run() -> void:
	_test_stamina()
	_test_battery()
	_test_detection()
	_test_planner()
	_test_brain_noise()
	_test_brain_sight()
	_test_brain_chase()
	_test_brain_search()
	_test_brain_hiding()


func _test_stamina() -> void:
	var tuning: PlayerTuning = _player_tuning
	var stamina: Stamina = Stamina.new(tuning)
	check(stamina.ratio == 1.0 and stamina.can_run(), "stamina: starts full")
	check(not stamina.tick(1.0, false) and stamina.ratio == 1.0, "stamina: does not drain at rest")
	check(stamina.tick(1.0, true) and stamina.ratio < 1.0, "stamina: drains while running")
	stamina.tick(tuning.stamina_seconds, true)
	check(stamina.ratio == 0.0 and stamina.exhausted, "stamina: running to the end exhausts")
	check(not stamina.tick(STEP, true), "stamina: cannot run while exhausted")
	var before: float = stamina.ratio
	stamina.tick(tuning.stamina_regen_delay * 0.5, false)
	check(stamina.ratio == before, "stamina: waits before recovering")
	stamina.tick(tuning.stamina_regen_delay, false)
	check(stamina.ratio > before and stamina.exhausted, "stamina: recovers but is still exhausted")
	for i: int in 600:
		stamina.tick(STEP, false)
	check(not stamina.exhausted and stamina.can_run(), "stamina: can run again after recovering")
	for i: int in 6000:
		stamina.tick(STEP, false)
	check(stamina.ratio <= 1.0, "stamina: never exceeds the maximum")


func _test_battery() -> void:
	var tuning: PlayerTuning = _player_tuning
	var battery: Battery = Battery.new(tuning)
	battery.tick(10.0)
	check(battery.ratio == 1.0 and battery.brightness() == 0.0, "battery: off does not drain")
	battery.toggle()
	battery.tick(tuning.battery_seconds * 0.5)
	check(battery.is_on and is_equal_approx(battery.ratio, 0.5), "battery: drains while on")
	check(battery.brightness() == 1.0, "battery: full brightness above the low mark")
	battery.tick(tuning.battery_seconds * 0.4)
	check(battery.is_low() and battery.brightness() < 1.0, "battery: dims when low")
	var depleted: Array[bool] = [false]
	battery.depleted.connect(func() -> void: depleted[0] = true)
	battery.tick(tuning.battery_seconds)
	check(not battery.is_on and depleted[0], "battery: turns off and warns when empty")
	battery.toggle()
	check(not battery.is_on, "battery: does not turn on when empty")
	battery.recharge(tuning.battery_pickup_ratio)
	battery.toggle()
	check(battery.is_on and is_equal_approx(battery.ratio, 0.5), "battery: spare batteries recharge")
	battery.recharge(5.0)
	check(battery.ratio == 1.0, "battery: recharge has a ceiling")


func _sees(distance: float, line_clear: bool = true, chasing: bool = false, light: bool = false,
		crouching: bool = false, forward: Vector3 = Vector3.FORWARD) -> bool:
	return DetectionRules.can_see(_tuning, Vector3.ZERO, forward, Vector3.FORWARD * distance,
			line_clear, chasing, light, crouching)


func _test_detection() -> void:
	var reach: float = _tuning.vision_range
	check(_sees(reach * 0.9), "vision: sees ahead within range")
	check(not _sees(reach * 1.1), "vision: does not see beyond range")
	check(not _sees(reach * 0.5, false), "vision: a wall blocks it")
	check(_sees(reach * 1.3, true, false, true), "vision: the flashlight gives away from afar")
	check(not _sees(reach * 0.7, true, false, false, true), "vision: crouching shortens the range")
	check(_sees(reach * 1.5, true, true), "vision: sees farther during a chase")
	check(not _sees(reach * 0.5, true, false, false, false, Vector3.BACK),
			"vision: does not see behind")
	check(_sees(_tuning.proximity_range * 0.9, true, false, false, true, Vector3.BACK),
			"vision: notices someone right behind him")
	check(not _sees(_tuning.proximity_range * 0.9, false), "vision: proximity respects walls")
	var near: Vector3 = Vector3.FORWARD * _tuning.proximity_range * 0.9
	check(not DetectionRules.can_see(_tuning, Vector3.ZERO, Vector3.BACK, near, true, false, false,
			false, false), "vision: proximity does not go through glass")
	check(DetectionRules.can_see(_tuning, Vector3.ZERO, Vector3.FORWARD, near, true, false, false,
			false, false), "vision: through glass he still sees what is in front of him")
	check(DetectionRules.notice_time(_tuning, 0.0, 10.0) < DetectionRules.notice_time(
			_tuning, 10.0, 10.0), "vision: takes longer to notice at a distance")
	var ear: Vector3 = Vector3.ZERO
	check(DetectionRules.can_hear(_tuning, ear, Vector3(5, 0, 0), 6.0, false), "hearing: inside")
	check(not DetectionRules.can_hear(_tuning, ear, Vector3(7, 0, 0), 6.0, false),
			"hearing: outside the radius")
	check(not DetectionRules.can_hear(_tuning, ear, Vector3(5, 0, 0), 6.0, true),
			"hearing: a wall muffles")
	check(not DetectionRules.can_hear(_tuning, ear, ear, 0.0, false), "hearing: silence is silence")
	var player: PlayerTuning = _player_tuning
	check(player.run_noise > player.walk_noise and player.walk_noise > player.crouch_noise,
			"hearing: running > walking > crouching")
	check(player.run_speed > _tuning.chase_speed and _tuning.chase_speed > player.walk_speed,
			"balance: running escapes, walking does not")


func _points() -> PackedVector3Array:
	return PackedVector3Array([Vector3(0, 0, 0), Vector3(6, 0, 0), Vector3(12, 0, 0),
			Vector3(18, 0, 0), Vector3(24, 0, 0)])


func _planner(seed_value: int) -> PatrolPlanner:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = seed_value
	return PatrolPlanner.new(_tuning, _points(), rng)


func _route(seed_value: int, length: int, player: Vector3) -> PackedVector3Array:
	var planner: PatrolPlanner = _planner(seed_value)
	var route: PackedVector3Array = PackedVector3Array()
	for i: int in length:
		route.append(planner.next_point(player))
	return route


func _test_planner() -> void:
	check(_route(7, 20, FAR) == _route(7, 20, FAR), "patrol: same seed, same route")
	check(_route(7, 20, FAR) != _route(8, 20, FAR), "patrol: another seed, another route")
	var route: PackedVector3Array = _route(3, 200, Vector3.ZERO)
	var repeated: bool = false
	var visited: Dictionary[Vector3, int] = {}
	for i: int in route.size():
		visited[route[i]] = visited.get(route[i], 0) + 1
		for back: int in range(1, _tuning.patrol_memory + 1):
			repeated = repeated or (i >= back and route[i] == route[i - back])
	check(not repeated, "patrol: recent points are not repeated")
	check(visited.size() == 5, "patrol: visits every point")
	check(visited[Vector3.ZERO] > visited[Vector3(24, 0, 0)], "patrol: leans towards the player")
	var near: PackedVector3Array = _planner(1).search_points(Vector3(6, 0, 0))
	check(near.size() == 3 and not near.has(Vector3(18, 0, 0)), "search: only nearby points")


func _new_brain() -> ManagerBrain:
	return ManagerBrain.new(_tuning, _planner(11), Vector3.ZERO)


func _senses(sees: bool = false, arrived: bool = false) -> ManagerSenses:
	var senses: ManagerSenses = ManagerSenses.new()
	senses.can_see_player = sees
	senses.player_position = Vector3(3, 0, 3)
	senses.player_distance = 4.0
	senses.sight_range = _tuning.vision_range
	senses.arrived = arrived
	return senses


func _advance(brain: ManagerBrain, seconds: float, senses: ManagerSenses) -> void:
	for i: int in ceili(seconds / STEP):
		brain.tick(STEP, senses)


func _hear(brain: ManagerBrain, position: Vector3) -> void:
	var senses: ManagerSenses = _senses()
	senses.heard_noise = true
	senses.noise_position = position
	brain.tick(STEP, senses)


func _chasing() -> ManagerBrain:
	var brain: ManagerBrain = _new_brain()
	_advance(brain, _tuning.notice_time_far + 0.1, _senses(true))
	return brain


func _searching() -> ManagerBrain:
	var brain: ManagerBrain = _chasing()
	_advance(brain, _tuning.chase_grace + 0.1, _senses(false))
	brain.tick(STEP, _senses(false, true))
	return brain


func _test_brain_noise() -> void:
	var brain: ManagerBrain = _new_brain()
	check(brain.state == ManagerBrain.State.PATROL, "brain: starts on patrol")
	_advance(brain, _tuning.arrival_wait + 0.1, _senses(false, true))
	check(_points().has(brain.target), "brain: patrol picks a point")
	_hear(brain, Vector3(9, 0, 1))
	check(brain.state == ManagerBrain.State.INVESTIGATE and brain.target == Vector3(9, 0, 1),
			"brain: PATROL -> INVESTIGATE on noise")
	_hear(brain, Vector3(2, 0, 1))
	check(brain.target == Vector3(2, 0, 1), "brain: a new noise updates the target")
	_advance(brain, _tuning.investigate_wait * 2.0, _senses())
	check(brain.state == ManagerBrain.State.INVESTIGATE, "brain: does not give up on the way")
	_advance(brain, _tuning.investigate_wait + 0.1, _senses(false, true))
	check(brain.state == ManagerBrain.State.PATROL, "brain: INVESTIGATE -> PATROL, found nothing")
	_hear(brain, Vector3(9, 0, 1))
	_advance(brain, _tuning.notice_time_far + 0.1, _senses(true))
	check(brain.state == ManagerBrain.State.CHASE and brain.reason == ManagerBrain.Reason.NOISE,
			"brain: INVESTIGATE -> CHASE, reason noise")


func _test_brain_sight() -> void:
	var brain: ManagerBrain = _new_brain()
	brain.tick(STEP, _senses(true))
	check(brain.state == ManagerBrain.State.PATROL and brain.awareness > 0.0,
			"brain: a glimpse is not enough")
	check(not brain.is_suspicious(), "brain: a glimpse does not make him stop")
	_advance(brain, _tuning.notice_time_far * 0.5, _senses(true))
	check(brain.is_suspicious() and brain.state == ManagerBrain.State.PATROL,
			"brain: in doubt he stops and stares before chasing")
	_advance(brain, 5.0, _senses())
	check(brain.awareness == 0.0, "brain: doubt fades")
	_advance(brain, _tuning.notice_time_far + 0.1, _senses(true))
	check(brain.state == ManagerBrain.State.CHASE and brain.reason == ManagerBrain.Reason.SIGHT,
			"brain: PATROL -> CHASE, reason sight")
	brain = _new_brain()
	var lit: ManagerSenses = _senses(true)
	lit.flashlight_gave_away = true
	_advance(brain, _tuning.notice_time_far + 0.1, lit)
	check(brain.reason == ManagerBrain.Reason.FLASHLIGHT, "brain: reason flashlight")
	brain = _new_brain()
	var close: ManagerSenses = _senses(true)
	close.too_close = true
	brain.tick(STEP, close)
	check(brain.state == ManagerBrain.State.CHASE and brain.reason == ManagerBrain.Reason.PROXIMITY,
			"brain: touching him starts the chase at once")


func _test_brain_chase() -> void:
	var brain: ManagerBrain = _chasing()
	check(brain.target == Vector3(3, 0, 3), "brain: chase follows the player")
	_advance(brain, _tuning.chase_grace * 0.5, _senses())
	brain.tick(STEP, _senses(true))
	check(brain.state == ManagerBrain.State.CHASE, "brain: a corner does not end the chase")
	_advance(brain, _tuning.chase_grace + 0.1, _senses())
	check(brain.state == ManagerBrain.State.CHASE, "brain: goes to the last known position")
	brain.tick(STEP, _senses(false, true))
	check(brain.state == ManagerBrain.State.SEARCH, "brain: CHASE -> SEARCH on arriving")
	brain = _chasing()
	_advance(brain, _tuning.chase_timeout + 0.1, _senses())
	check(brain.state == ManagerBrain.State.SEARCH, "brain: CHASE -> SEARCH on timeout")


func _test_brain_search() -> void:
	var brain: ManagerBrain = _searching()
	_advance(brain, _tuning.search_duration + 0.1, _senses())
	check(brain.state == ManagerBrain.State.PATROL, "brain: SEARCH -> PATROL on timeout")
	brain = _searching()
	_advance(brain, _tuning.search_wait * 4.0 + 0.2, _senses(false, true))
	check(brain.state == ManagerBrain.State.PATROL, "brain: SEARCH -> PATROL with nowhere left")
	brain = _searching()
	_hear(brain, Vector3(1, 0, 1))
	check(brain.state == ManagerBrain.State.INVESTIGATE, "brain: SEARCH -> INVESTIGATE on noise")
	brain = _searching()
	_advance(brain, _tuning.notice_time_far + 0.1, _senses(true))
	check(brain.state == ManagerBrain.State.CHASE, "brain: SEARCH -> CHASE on sight")


func _test_brain_hiding() -> void:
	var entrance: Vector3 = Vector3(4, 0, 4)
	var brain: ManagerBrain = _new_brain()
	brain.tick(STEP, _senses())
	brain.player_hid(entrance)
	check(not brain.hiding_place_known and brain.state == ManagerBrain.State.PATROL,
			"hiding: unseen, he does not know")
	brain = _chasing()
	brain.player_hid(entrance)
	_advance(brain, _tuning.chase_timeout * 2.0, _senses())
	check(brain.state == ManagerBrain.State.CHASE and brain.target == entrance
			and brain.reason == ManagerBrain.Reason.HIDING, "hiding: seen, he goes to the entrance")
	brain.player_left_hiding()
	_advance(brain, _tuning.chase_timeout + 0.1, _senses())
	check(brain.state == ManagerBrain.State.SEARCH, "hiding: leaving restarts the pursuit")
	brain = _chasing()
	_advance(brain, _tuning.chase_grace + 0.1, _senses())
	brain.player_hid(entrance)
	check(not brain.hiding_place_known, "hiding: works after breaking the line of sight")
	var last_known: Vector3 = brain.target
	var elsewhere: ManagerSenses = _senses()
	elsewhere.player_position = Vector3(20, 0, 20)
	brain.player_left_hiding()
	brain.tick(STEP, elsewhere)
	check(brain.state == ManagerBrain.State.CHASE and brain.target == last_known,
			"hiding: leaving unseen does not reveal where the player is")
	brain = _chasing()
	brain.player_hid(entrance)
	brain.player_left_hiding()
	brain.tick(STEP, _senses(true))
	check(brain.reason == ManagerBrain.Reason.SIGHT,
			"hiding: caught after leaving, the reason is no longer the hiding place")
