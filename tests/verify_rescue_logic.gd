extends TestCase
## Pure logic of phase 3: tension director, patrol regions, inspection of hiding places, the
## companion's decisions and the mission.

const STEP: float = 1.0 / 60.0
const FAR: Vector3 = Vector3(60.0, 0.0, 60.0)

var _manager: ManagerTuning = preload("res://resources/tuning/manager.tres")
var _director: DirectorTuning = preload("res://resources/tuning/director.tres")
var _companion: CompanionTuning = preload("res://resources/tuning/companion.tres")


func _run() -> void:
	_test_director_build()
	_test_director_peak_and_relief()
	_test_director_guarantees()
	_test_regions()
	_test_planner_pull()
	_test_pick_inspection()
	_test_inspection_steps()
	_test_inspection_interrupted()
	_test_companion_follow()
	_test_companion_wait_and_hide()
	_test_companion_gives_away()
	_test_mission()


func _tick(director: TensionDirector, seconds: float, nearness: float, hunting: bool) -> void:
	for i: int in ceili(seconds / STEP):
		director.tick(STEP, nearness, hunting)


func _test_director_build() -> void:
	var director: TensionDirector = TensionDirector.new(_director)
	check(director.phase == TensionDirector.Phase.BUILD
			and director.pull() == TensionDirector.Pull.FREE, "director: starts building, no pull")
	_tick(director, _director.quiet_seconds + 0.1, 0.0, false)
	check(director.pull() == TensionDirector.Pull.CLOSER, "director: too quiet, draws him closer")
	director.notice_sign()
	check(director.pull() == TensionDirector.Pull.FREE, "director: a sign is enough, stops drawing")
	_tick(director, _director.quiet_seconds + 0.1, 0.0, false)
	director.tick(STEP, _director.sign_nearness, false)
	check(director.quiet_time == 0.0, "director: feeling him nearby counts as a sign")


func _test_director_peak_and_relief() -> void:
	var director: TensionDirector = TensionDirector.new(_director)
	var changes: Array[TensionDirector.Phase] = []
	director.phase_changed.connect(
			func(_from: TensionDirector.Phase, to: TensionDirector.Phase) -> void: changes.append(to))
	_tick(director, 1.1 / _director.hunt_stress_per_second, 0.5, true)
	check(director.phase == TensionDirector.Phase.PEAK, "director: BUILD -> PEAK on a chase")
	_tick(director, 30.0, 0.8, true)
	check(director.phase == TensionDirector.Phase.PEAK
			and director.pull() == TensionDirector.Pull.FREE, "director: does not interrupt a hunt")
	director.tick(STEP, 0.4, false)
	check(director.phase == TensionDirector.Phase.RELIEF
			and director.pull() == TensionDirector.Pull.AWAY, "director: PEAK -> RELIEF, sends him away")
	_tick(director, _director.relief_seconds + 0.1, 0.0, false)
	check(director.phase == TensionDirector.Phase.BUILD, "director: RELIEF -> BUILD")
	check(changes == [TensionDirector.Phase.PEAK, TensionDirector.Phase.RELIEF,
			TensionDirector.Phase.BUILD], "director: phases in order")
	director = TensionDirector.new(_director)
	_tick(director, _director.stress_seconds + 0.5, 1.0, false)
	check(director.phase == TensionDirector.Phase.RELIEF,
			"director: staying beside the player for too long also ends in relief")
	director = TensionDirector.new(_director)
	director.begin_relief()
	_tick(director, 1.1 / _director.hunt_stress_per_second, 0.5, true)
	check(director.phase == TensionDirector.Phase.PEAK, "director: RELIEF -> PEAK, if he is found again")


## Whatever happens, after a hunt there is a full rest, and silence always ends in an approach.
func _test_director_guarantees() -> void:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 77
	var director: TensionDirector = TensionDirector.new(_director)
	var shortest: float = INF
	var ignored: bool = false
	var hunting: bool = false
	var since_peak: float = -1.0
	for i: int in 2000:
		hunting = not hunting and rng.randf() < 0.15
		var nearness: float = rng.randf_range(0.5, 1.0) if hunting else rng.randf() * 0.5
		if rng.randf() < 0.4 and not hunting:
			nearness = 0.0
		for j: int in rng.randi_range(30, 400):
			var before: TensionDirector.Phase = director.phase
			director.tick(STEP, nearness, hunting)
			if before == TensionDirector.Phase.PEAK and director.phase == TensionDirector.Phase.RELIEF:
				since_peak = 0.0
			elif since_peak >= 0.0:
				since_peak += STEP
				if director.pull() != TensionDirector.Pull.AWAY:
					# A new hunt may cut it short, never the director by itself.
					if not hunting:
						shortest = minf(shortest, since_peak)
					since_peak = -1.0
			if director.phase == TensionDirector.Phase.BUILD \
					and director.quiet_time > _director.quiet_seconds + STEP \
					and director.pull() != TensionDirector.Pull.CLOSER:
				ignored = true
	check(shortest >= _director.relief_seconds - 0.05 and shortest < INF,
			"director: every rest lasts at least %.0f s (%.1f s)" % [_director.relief_seconds, shortest])
	check(not ignored, "director: silence always brings him closer")


func _test_regions() -> void:
	var director: TensionDirector = TensionDirector.new(_director)
	var a: Vector3 = director.region_of(Vector3(0.5, 0, -14))
	check(a == director.region_of(Vector3(9.0, 0, -22)), "regions: two places 12 m apart look the same")
	check(a != director.region_of(Vector3(-3, 0, -40)), "regions: the other side of the floor does not")
	var exact: bool = false
	for i: int in 40:
		var at: Vector3 = Vector3(-11.0 + i * 0.6, 0, -47.0 + i * 1.1)
		exact = exact or director.region_of(at).distance_to(at) < 0.01
	check(not exact, "regions: never the exact position")


func _points() -> PackedVector3Array:
	var points: PackedVector3Array = PackedVector3Array()
	for i: int in 10:
		points.append(Vector3(0, 0, -5.0 * i))
	return points


func _planner(seed_value: int) -> PatrolPlanner:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = seed_value
	return PatrolPlanner.new(_manager, _points(), rng, _director)


func _test_planner_pull() -> void:
	var planner: PatrolPlanner = _planner(5)
	var center: Vector3 = Vector3(0, 0, -6)
	var near: bool = true
	var far: bool = true
	var places: Dictionary[Vector3, bool] = {}
	for i: int in 60:
		var closer: Vector3 = planner.next_point(center, TensionDirector.Pull.CLOSER)
		places[closer] = true
		near = near and closer.distance_to(center) <= _director.closer_radius
		far = far and planner.next_point(center, TensionDirector.Pull.AWAY).distance_to(center) \
				>= _director.away_radius
	check(near and places.size() >= 3, "patrol: closer means the region, not one place (%d)" % places.size())
	check(far, "patrol: away means far")
	check(planner.next_point(FAR, TensionDirector.Pull.CLOSER) in _points(),
			"patrol: with nothing that near, still a valid point")


func _test_pick_inspection() -> void:
	var entrances: PackedVector3Array = [Vector3(1, 0, 0), Vector3(4, 0, 0), Vector3(30, 0, 0)]
	var counts: Array[int] = [0, 0, 0]
	var none: int = 0
	var planner: PatrolPlanner = _planner(9)
	for i: int in 2000:
		var picked: int = planner.pick_inspection(entrances, Vector3.ZERO)
		if picked < 0:
			none += 1
		else:
			counts[picked] += 1
	check(absf(1.0 - none / 2000.0 - _manager.inspect_chance) < 0.05,
			"inspection: happens sometimes (%.0f%%)" % (100.0 - none / 20.0))
	check(counts[0] > counts[1] * 2 and counts[1] > 0, "inspection: the most plausible place is likelier")
	check(counts[2] == 0, "inspection: never far from where he lost the player")
	var lost_far: bool = false
	for i: int in 500:
		lost_far = lost_far or planner.pick_inspection(entrances, Vector3(15, 0, 0)) >= 0
	check(not lost_far, "inspection: without places around, there is none")


func _senses(arrived: bool = false) -> ManagerSenses:
	var senses: ManagerSenses = ManagerSenses.new()
	senses.player_position = Vector3(3, 0, -3)
	senses.player_distance = 4.0
	senses.sight_range = _manager.vision_range
	senses.arrived = arrived
	return senses


func _advance(brain: ManagerBrain, seconds: float, senses: ManagerSenses) -> void:
	for i: int in ceili(seconds / STEP):
		brain.tick(STEP, senses)


## Lost the player at (3, 0, -3), with one hiding place beside it.
func _inspecting() -> ManagerBrain:
	var tuning: ManagerTuning = _manager.duplicate() as ManagerTuning
	tuning.inspect_chance = 1.0
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 3
	var brain: ManagerBrain = ManagerBrain.new(tuning, PatrolPlanner.new(tuning, _points(), rng),
			Vector3.ZERO)
	brain.set_hiding_places([Vector3(4, 0, -4)])
	var seeing: ManagerSenses = _senses()
	seeing.can_see_player = true
	_advance(brain, tuning.notice_time_far + 0.1, seeing)
	_advance(brain, tuning.chase_grace + 0.1, _senses())
	brain.tick(STEP, _senses(true))
	_advance(brain, tuning.search_wait + 0.05, _senses(true))
	return brain


func _test_inspection_steps() -> void:
	for inside: bool in [true, false]:
		var label: String = "with the player inside" if inside else "empty"
		var brain: ManagerBrain = _inspecting()
		var steps: Array[ManagerBrain.InspectStep] = [brain.inspect_step]
		brain.inspect_step_changed.connect(
				func(step: ManagerBrain.InspectStep) -> void: steps.append(step))
		check(brain.state == ManagerBrain.State.INSPECT and brain.is_standing(),
				"inspection (%s): first he stops" % label)
		_advance(brain, _manager.inspect_warning - 0.2, _senses(true))
		check(brain.inspect_step == ManagerBrain.InspectStep.WARN and not brain.found_in_hiding,
				"inspection (%s): the warning lasts" % label)
		_advance(brain, 0.4, _senses())
		check(brain.inspect_step == ManagerBrain.InspectStep.WALK and brain.target == Vector3(4, 0, -4)
				and not brain.is_standing(), "inspection (%s): then he walks there" % label)
		_advance(brain, 1.0, _senses())
		var there: ManagerSenses = _senses(true)
		there.player_in_inspected_spot = inside
		_advance(brain, _manager.inspect_open_time * 0.5, there)
		check(not brain.found_in_hiding, "inspection (%s): not before opening" % label)
		_advance(brain, _manager.inspect_open_time, there)
		check(brain.found_in_hiding == inside, "inspection (%s): finds only who is there" % label)
		check(steps == [ManagerBrain.InspectStep.WARN, ManagerBrain.InspectStep.WALK,
				ManagerBrain.InspectStep.OPEN, ManagerBrain.InspectStep.LOOK],
				"inspection (%s): always in the same order" % label)
		if inside:
			check(brain.reason == ManagerBrain.Reason.INSPECTION, "inspection: the reason is its own")
		else:
			_advance(brain, _manager.inspect_look_time + 0.1, _senses(true))
			check(brain.state == ManagerBrain.State.SEARCH, "inspection: INSPECT -> SEARCH, nothing there")
			_advance(brain, 60.0, _senses(true))
			check(brain.state == ManagerBrain.State.PATROL, "inspection: only one per search")


func _test_inspection_interrupted() -> void:
	var brain: ManagerBrain = _inspecting()
	var noise: ManagerSenses = _senses()
	noise.heard_noise = true
	noise.noise_position = Vector3(9, 0, 1)
	brain.tick(STEP, noise)
	check(brain.state == ManagerBrain.State.INVESTIGATE, "inspection: a noise draws him off it")
	brain = _inspecting()
	var seeing: ManagerSenses = _senses()
	seeing.can_see_player = true
	_advance(brain, _manager.notice_time_far + 0.1, seeing)
	check(brain.state == ManagerBrain.State.CHASE, "inspection: running in front of him, he chases")
	brain = _inspecting()
	_advance(brain, _manager.inspect_warning + _manager.inspect_timeout + 0.1, _senses())
	check(brain.state != ManagerBrain.State.INSPECT, "inspection: gives up a place he cannot reach")


func _companion_senses(distance: float) -> CompanionSenses:
	var senses: CompanionSenses = CompanionSenses.new()
	senses.player_position = Vector3(distance, 0, 0)
	senses.player_distance = distance
	return senses


func _following() -> CompanionBrain:
	var brain: CompanionBrain = CompanionBrain.new(_companion)
	brain.tick(_companion_senses(1.0))
	return brain


func _test_companion_follow() -> void:
	var brain: CompanionBrain = CompanionBrain.new(_companion)
	brain.tick(_companion_senses(_companion.join_distance + 1.0))
	check(brain.state == CompanionBrain.State.IDLE, "companion: waits to be fetched")
	brain.tick(_companion_senses(1.0))
	check(brain.state == CompanionBrain.State.FOLLOW and brain.gait == CompanionBrain.Gait.STAND,
			"companion: IDLE -> FOLLOW, and stands while close")
	brain.tick(_companion_senses(_companion.follow_start + 0.2))
	check(brain.gait == CompanionBrain.Gait.WALK, "companion: walks when the player walks away")
	brain.tick(_companion_senses(_companion.follow_stop + 0.2))
	check(brain.gait == CompanionBrain.Gait.WALK, "companion: does not stutter at the limit")
	brain.tick(_companion_senses(_companion.follow_stop - 0.1))
	check(brain.gait == CompanionBrain.Gait.STAND, "companion: stops at a short distance")
	var senses: CompanionSenses = _companion_senses(3.0)
	senses.player_running = true
	brain.tick(senses)
	check(brain.gait == CompanionBrain.Gait.RUN and brain.noise_radius() > 0.0,
			"companion: runs when the player runs, and it is heard")
	senses.player_running = false
	senses.player_crouching = true
	brain.tick(senses)
	check(brain.gait == CompanionBrain.Gait.CROUCH and brain.noise_radius() == 0.0
			and brain.is_low(true), "companion: crouches with the player, in silence")
	brain.tick(_companion_senses(_companion.hurry_distance + 0.5))
	check(brain.gait == CompanionBrain.Gait.HURRY, "companion: left a little behind, hurries")
	var player: PlayerTuning = preload("res://resources/tuning/player.tres")
	check(_companion.walk_speed >= player.walk_speed and _companion.run_speed >= player.run_speed
			and _companion.crouch_speed >= player.crouch_speed, "companion: keeps up at every pace")


func _test_companion_wait_and_hide() -> void:
	var brain: CompanionBrain = _following()
	brain.tick(_companion_senses(_companion.lose_distance + 1.0))
	check(brain.state == CompanionBrain.State.WAIT and brain.speed() == 0.0,
			"companion: FOLLOW -> WAIT when left behind")
	brain.tick(_companion_senses(_companion.rejoin_distance + 1.0))
	check(brain.state == CompanionBrain.State.WAIT, "companion: waits until the player comes back")
	brain.tick(_companion_senses(_companion.rejoin_distance - 1.0))
	check(brain.state == CompanionBrain.State.FOLLOW, "companion: WAIT -> FOLLOW")
	var hidden: CompanionSenses = _companion_senses(2.0)
	hidden.player_hidden = true
	hidden.cover_approach = Vector3(5, 0, 5)
	brain.tick(hidden)
	check(brain.state == CompanionBrain.State.HIDE and brain.target == Vector3(5, 0, 5)
			and brain.noise_radius() == 0.0, "companion: FOLLOW -> HIDE, silently to the desk")
	hidden.arrived = true
	brain.tick(hidden)
	hidden.arrived = false
	brain.tick(hidden)
	check(brain.under_cover and brain.speed() == 0.0, "companion: stays under the desk")
	brain.tick(_companion_senses(2.0))
	check(brain.state == CompanionBrain.State.FOLLOW and not brain.under_cover,
			"companion: HIDE -> FOLLOW when the player leaves")


func _test_companion_gives_away() -> void:
	var brain: CompanionBrain = _following()
	check(not brain.is_low(false) and brain.is_low(true), "companion: standing beside, imitates the player")
	brain.tick(_companion_senses(_companion.lose_distance + 1.0))
	check(brain.is_low(false), "companion: waiting, he is bent over")
	var manager: ManagerBrain = ManagerBrain.new(_manager, _planner(2), Vector3.ZERO)
	var senses: ManagerSenses = _senses()
	senses.saw_companion = true
	senses.companion_position = Vector3(7, 0, -7)
	manager.tick(STEP, senses)
	check(manager.state == ManagerBrain.State.INVESTIGATE and manager.target == Vector3(7, 0, -7),
			"companion: seen standing, the Manager goes to that point")
	var seeing: ManagerSenses = _senses()
	seeing.can_see_player = true
	_advance(manager, _manager.notice_time_far + 0.1, seeing)
	check(manager.reason == ManagerBrain.Reason.COMPANION, "companion: and the reason says so")
	manager = ManagerBrain.new(_manager, _planner(2), Vector3.ZERO)
	_advance(manager, _manager.notice_time_far + 0.1, seeing)
	senses.can_see_player = true
	manager.tick(STEP, senses)
	check(manager.state == ManagerBrain.State.CHASE and manager.target == senses.player_position,
			"companion: during a chase he only cares about the player")


func _test_mission() -> void:
	var mission: Mission = Mission.new()
	var steps: Array[Mission.Step] = [mission.step()]
	mission.advanced.connect(func(step: Mission.Step) -> void: steps.append(step))
	check(not mission.roll_back() and not mission.join() and not mission.escape(),
			"mission: nothing out of its time")
	check(mission.find_coworker() and not mission.find_coworker(), "mission: each fact counts once")
	mission.take_badge()
	check(not mission.has_checkpoint(), "mission: before the rollback, starts from the beginning")
	mission.roll_back()
	check(mission.has_checkpoint(), "mission: after it, there is a checkpoint")
	mission.join()
	mission.escape()
	check(steps == [Mission.Step.FIND, Mission.Step.BADGE, Mission.Step.SERVERS, Mission.Step.FETCH,
			Mission.Step.EXIT, Mission.Step.DONE], "mission: the whole sequence")
	mission = Mission.new()
	mission.take_badge()
	check(mission.step() == Mission.Step.FIND and mission.roll_back()
			and mission.step() == Mission.Step.FETCH, "mission: another order loses nothing")
	mission = Mission.new()
	mission.restore_checkpoint()
	check(mission.step() == Mission.Step.EXIT, "mission: the checkpoint is the way out")
	for step: Mission.Step in Mission.Step.values():
		check(not GameNames.current().fill(Mission.OBJECTIVES[step]).contains("{"),
				"mission: objective of %s" % Mission.Step.keys()[step])
