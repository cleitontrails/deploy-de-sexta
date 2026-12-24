class_name CompanionBrain
extends RefCounted
## Decides what the rescued coworker does. Pure logic: imitates the player's pace, stops when left
## behind and gets under a desk when the player hides.
##
## IDLE (just freed) -> FOLLOW <-> WAIT (too far) ; FOLLOW / WAIT -> HIDE -> FOLLOW

signal state_changed(previous: State, current: State)

enum State { IDLE, FOLLOW, WAIT, HIDE }
enum Gait { STAND, WALK, HURRY, RUN, CROUCH, SNEAK }

var state: State = State.IDLE
var gait: Gait = Gait.STAND
var target: Vector3 = Vector3.ZERO
var under_cover: bool = false

var _tuning: CompanionTuning


func _init(tuning: CompanionTuning) -> void:
	_tuning = tuning


func tick(senses: CompanionSenses) -> void:
	match state:
		State.IDLE:
			if senses.player_distance <= _tuning.join_distance and not senses.player_hidden:
				_change_state(State.FOLLOW)
		State.FOLLOW:
			if senses.player_hidden:
				_change_state(State.HIDE)
			elif senses.player_distance > _tuning.lose_distance:
				_change_state(State.WAIT)
		State.WAIT:
			if senses.player_distance <= _tuning.rejoin_distance:
				_change_state(State.HIDE if senses.player_hidden else State.FOLLOW)
		State.HIDE:
			if not senses.player_hidden:
				_change_state(State.FOLLOW)
	match state:
		State.FOLLOW:
			_follow(senses)
		State.HIDE:
			target = senses.cover_approach
			under_cover = under_cover or senses.arrived
			gait = Gait.STAND if under_cover else Gait.SNEAK
		_:
			gait = Gait.STAND


## Bent over or under a desk: the Manager does not make him out.
func is_low(player_crouching: bool) -> bool:
	return state == State.WAIT or state == State.HIDE or gait == Gait.CROUCH \
			or (state == State.FOLLOW and gait == Gait.STAND and player_crouching)


func speed() -> float:
	match gait:
		Gait.WALK:
			return _tuning.walk_speed
		Gait.HURRY:
			return _tuning.hurry_speed
		Gait.RUN:
			return _tuning.run_speed
		Gait.CROUCH:
			return _tuning.crouch_speed
		Gait.SNEAK:
			return _tuning.cover_speed
	return 0.0


func noise_radius() -> float:
	match gait:
		Gait.WALK, Gait.HURRY:
			return _tuning.walk_noise
		Gait.RUN:
			return _tuning.run_noise
	return 0.0


func _follow(senses: CompanionSenses) -> void:
	target = senses.player_position
	var moving: bool = gait != Gait.STAND
	if senses.player_distance <= _tuning.follow_stop \
			or (not moving and senses.player_distance <= _tuning.follow_start):
		gait = Gait.STAND
	elif senses.player_crouching:
		gait = Gait.CROUCH
	elif senses.player_running:
		gait = Gait.RUN
	else:
		gait = Gait.HURRY if senses.player_distance > _tuning.hurry_distance else Gait.WALK


func _change_state(next: State) -> void:
	var previous: State = state
	state = next
	under_cover = false
	state_changed.emit(previous, next)
