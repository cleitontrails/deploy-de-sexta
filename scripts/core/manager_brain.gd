class_name ManagerBrain
extends RefCounted
## The Manager's state machine. Pure logic: receives senses, exposes a state and a target.
##
## PATROL -> INVESTIGATE (noise) -> PATROL
## PATROL / INVESTIGATE / SEARCH -> CHASE (sure of having seen the player)
## CHASE -> SEARCH (lost the player) -> PATROL (gave up)
## SEARCH -> INSPECT (warns, walks to a hiding place, looks inside) -> SEARCH

signal state_changed(previous: State, current: State)
signal inspect_step_changed(step: InspectStep)

enum State { PATROL, INVESTIGATE, CHASE, SEARCH, INSPECT }
enum InspectStep { WARN, WALK, OPEN, LOOK }
## Why the chase began. Shown on the capture screen so that death feels fair.
enum Reason { NONE, SIGHT, FLASHLIGHT, NOISE, PROXIMITY, HIDING, COMPANION, INSPECTION }

var state: State = State.PATROL
var target: Vector3 = Vector3.ZERO
var reason: Reason = Reason.NONE
var awareness: float = 0.0 ## 0..1; at 1 he is sure it is the player.
## He saw the player get into the hiding place and is going to pull them out.
var hiding_place_known: bool = false
var inspect_step: InspectStep = InspectStep.WARN
var inspected_spot: int = -1 ## Index in the entrances given by [method set_hiding_places].
var found_in_hiding: bool = false

var _tuning: ManagerTuning
var _planner: PatrolPlanner
var _wait: float = 0.0
var _state_time: float = 0.0
var _unseen_time: float = 0.0
var _sees_player: bool = false
var _search_queue: PackedVector3Array = PackedVector3Array()
var _entrances: PackedVector3Array = PackedVector3Array()
var _spot_to_inspect: int = -1
var _inspect_time: float = 0.0
## What he is investigating. NONE when he was called away: then only what he senses counts.
var _lead: Reason = Reason.NOISE


func _init(tuning: ManagerTuning, planner: PatrolPlanner, start: Vector3) -> void:
	_tuning = tuning
	_planner = planner
	target = start
	_wait = tuning.arrival_wait


func tick(delta: float, senses: ManagerSenses) -> void:
	_state_time += delta
	_sees_player = senses.can_see_player
	_update_awareness(delta, senses)
	if state != State.CHASE and awareness >= 1.0:
		_start_chase(_reason_from(senses))
	match state:
		State.PATROL:
			_tick_patrol(delta, senses)
		State.INVESTIGATE:
			_tick_investigate(delta, senses)
		State.CHASE:
			_tick_chase(delta, senses)
		State.SEARCH:
			_tick_search(delta, senses)
		State.INSPECT:
			_tick_inspect(delta, senses)


func set_hiding_places(entrances: PackedVector3Array) -> void:
	_entrances = entrances


## The escalation changes the numbers in the middle of the game.
func retune(tuning: ManagerTuning, director: DirectorTuning) -> void:
	_tuning = tuning
	_planner.retune(tuning, director)


## Keeps the patrol to these points; empty, back to the whole floor.
func guard(points: PackedInt32Array) -> void:
	_planner.guarded = points


## Somebody he wants to talk to calls him from [param point]. Only a chase matters more.
func distract(point: Vector3, seconds: float) -> bool:
	if state == State.CHASE:
		return false
	_lead = Reason.NONE
	target = point
	if state != State.INVESTIGATE:
		_change_state(State.INVESTIGATE)
	_wait = seconds
	return true


## Drops the current leg of the patrol, so that a new pull from the director counts at once.
func replan(senses: ManagerSenses) -> void:
	if state == State.PATROL and not is_suspicious():
		target = _planner.next_point(senses.region_center, senses.pull, senses.own_position)
		_wait = _planner.patrol_wait()


## Standing on purpose: warning, or with a hand on the hiding place.
func is_standing() -> bool:
	return is_suspicious() or (state == State.INSPECT and inspect_step != InspectStep.WALK)


## He glimpsed something: stands still and stares until he is sure or lets it go.
func is_suspicious() -> bool:
	return state != State.CHASE and awareness >= _tuning.suspicion_level


## The player got into a hiding place whose entrance is at [param entrance].
func player_hid(entrance: Vector3) -> void:
	var tracking: bool = state == State.CHASE and _unseen_time < _tuning.chase_grace
	var watching: bool = _sees_player and awareness >= _tuning.hiding_notice_level
	if not tracking and not watching:
		return
	hiding_place_known = true
	reason = Reason.HIDING
	target = entrance
	if state != State.CHASE:
		_change_state(State.CHASE)


func player_left_hiding() -> void:
	# If he did not know the hiding place, he does not learn that the player left it either.
	if not hiding_place_known:
		return
	hiding_place_known = false
	reason = Reason.SIGHT
	_unseen_time = 0.0


func _update_awareness(delta: float, senses: ManagerSenses) -> void:
	if senses.can_see_player:
		if senses.too_close:
			awareness = 1.0
			return
		awareness = minf(1.0, awareness + delta / DetectionRules.notice_time(
				_tuning, senses.player_distance, senses.sight_range))
	else:
		awareness = maxf(0.0, awareness - _tuning.awareness_decay * delta)


func _tick_patrol(delta: float, senses: ManagerSenses) -> void:
	if _try_investigate(senses):
		return
	if senses.blocked:
		_wait = 0.0
	elif not senses.arrived:
		return
	_wait -= delta
	if _wait <= 0.0:
		target = _planner.next_point(senses.region_center, senses.pull, senses.own_position)
		_wait = _planner.patrol_wait()


func _tick_investigate(delta: float, senses: ManagerSenses) -> void:
	if _try_investigate(senses):
		return
	if senses.arrived or senses.blocked:
		_wait -= delta
		if _wait <= 0.0:
			_change_state(State.PATROL)


func _tick_chase(delta: float, senses: ManagerSenses) -> void:
	if hiding_place_known:
		return
	if senses.can_see_player:
		_unseen_time = 0.0
		target = senses.player_position
		return
	_unseen_time += delta
	if _unseen_time < _tuning.chase_grace:
		target = senses.player_position
	elif senses.heard_noise:
		target = senses.noise_position
		_unseen_time = _tuning.chase_grace
	elif senses.arrived or senses.blocked or _unseen_time >= _tuning.chase_timeout:
		_search_queue = _planner.search_points(target)
		_spot_to_inspect = _planner.pick_inspection(_entrances, target)
		_change_state(State.SEARCH)


func _tick_search(delta: float, senses: ManagerSenses) -> void:
	if _try_investigate(senses):
		return
	if _state_time >= _tuning.search_duration:
		_change_state(State.PATROL)
		return
	if not senses.arrived and not senses.blocked:
		return
	_wait -= delta
	if _wait > 0.0 and not senses.blocked:
		return
	if _spot_to_inspect >= 0:
		inspected_spot = _spot_to_inspect
		_spot_to_inspect = -1
		_change_state(State.INSPECT)
		return
	if _search_queue.is_empty():
		_change_state(State.PATROL)
		return
	target = _search_queue[0]
	_search_queue.remove_at(0)
	_wait = _tuning.search_wait


## Every step takes its time, so that whoever is inside can react.
func _tick_inspect(delta: float, senses: ManagerSenses) -> void:
	if _try_investigate(senses):
		return
	_inspect_time += delta
	match inspect_step:
		InspectStep.WARN:
			if _inspect_time >= _tuning.inspect_warning:
				target = _entrances[inspected_spot]
				_change_inspect_step(InspectStep.WALK)
		InspectStep.WALK:
			if _state_time >= _tuning.inspect_timeout:
				_change_state(State.SEARCH)
			elif senses.arrived and _inspect_time > 0.1:
				_change_inspect_step(InspectStep.OPEN)
		InspectStep.OPEN:
			if _inspect_time >= _tuning.inspect_open_time:
				if senses.player_in_inspected_spot:
					found_in_hiding = true
					reason = Reason.INSPECTION
				_change_inspect_step(InspectStep.LOOK)
		InspectStep.LOOK:
			if _inspect_time >= _tuning.inspect_look_time:
				_change_state(State.SEARCH)


func _change_inspect_step(next: InspectStep) -> void:
	inspect_step = next
	_inspect_time = 0.0
	inspect_step_changed.emit(next)


## A noise, or the companion standing in sight: both only give away a place.
func _try_investigate(senses: ManagerSenses) -> bool:
	if not senses.heard_noise and not senses.saw_companion:
		return false
	_lead = Reason.NOISE if senses.heard_noise else Reason.COMPANION
	target = senses.noise_position if senses.heard_noise else senses.companion_position
	_wait = _tuning.investigate_wait
	if state != State.INVESTIGATE:
		_change_state(State.INVESTIGATE)
	return true


func _start_chase(why: Reason) -> void:
	reason = why
	_unseen_time = 0.0
	_change_state(State.CHASE)


func _reason_from(senses: ManagerSenses) -> Reason:
	if state == State.INVESTIGATE and _lead != Reason.NONE:
		return _lead
	if senses.too_close:
		return Reason.PROXIMITY
	if senses.flashlight_gave_away:
		return Reason.FLASHLIGHT
	return Reason.SIGHT


func _change_state(next: State) -> void:
	var previous: State = state
	state = next
	_state_time = 0.0
	match next:
		State.PATROL:
			_wait = 0.0
			awareness = 0.0
		State.INVESTIGATE:
			_wait = _tuning.investigate_wait
		State.CHASE:
			awareness = 1.0
		State.SEARCH:
			_wait = _tuning.search_wait
			awareness = 0.0
		State.INSPECT:
			inspect_step = InspectStep.WARN
			_inspect_time = 0.0
	state_changed.emit(previous, next)
