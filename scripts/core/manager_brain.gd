class_name ManagerBrain
extends RefCounted
## The Manager's state machine. Pure logic: receives senses, exposes a state and a target.
##
## PATROL -> INVESTIGATE (noise) -> PATROL
## PATROL / INVESTIGATE / SEARCH -> CHASE (sure of having seen the player)
## CHASE -> SEARCH (lost the player) -> PATROL (gave up)

signal state_changed(previous: State, current: State)

enum State { PATROL, INVESTIGATE, CHASE, SEARCH }
## Why the chase began. Shown on the capture screen so that death feels fair.
enum Reason { NONE, SIGHT, FLASHLIGHT, NOISE, PROXIMITY, HIDING }

var state: State = State.PATROL
var target: Vector3 = Vector3.ZERO
var reason: Reason = Reason.NONE
var awareness: float = 0.0 ## 0..1; at 1 he is sure it is the player.
## He saw the player get into the hiding place and is going to pull them out.
var hiding_place_known: bool = false

var _tuning: ManagerTuning
var _planner: PatrolPlanner
var _wait: float = 0.0
var _state_time: float = 0.0
var _unseen_time: float = 0.0
var _sees_player: bool = false
var _search_queue: PackedVector3Array = PackedVector3Array()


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
		target = _planner.next_point(senses.player_position)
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
	if _search_queue.is_empty():
		_change_state(State.PATROL)
		return
	target = _search_queue[0]
	_search_queue.remove_at(0)
	_wait = _tuning.search_wait


func _try_investigate(senses: ManagerSenses) -> bool:
	if not senses.heard_noise:
		return false
	target = senses.noise_position
	_wait = _tuning.investigate_wait
	if state != State.INVESTIGATE:
		_change_state(State.INVESTIGATE)
	return true


func _start_chase(why: Reason) -> void:
	reason = why
	_unseen_time = 0.0
	_change_state(State.CHASE)


func _reason_from(senses: ManagerSenses) -> Reason:
	if state == State.INVESTIGATE:
		return Reason.NOISE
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
	state_changed.emit(previous, next)
