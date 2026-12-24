class_name TensionDirector
extends RefCounted
## Alternates pressure and rest. It only leans on which region of the floor the Manager patrols:
## it never tells him where the player is, nor interrupts him while he hunts.
##
## BUILD -> PEAK (he hunts, or stays near for too long) -> RELIEF (keeps away) -> BUILD

signal phase_changed(previous: Phase, current: Phase)

enum Phase { BUILD, PEAK, RELIEF }
## What it asks of the patrol.
enum Pull { FREE, CLOSER, AWAY }

var phase: Phase = Phase.BUILD
var stress: float = 0.0 ## 0..1, how much the player has just gone through.
var quiet_time: float = 0.0 ## Seconds since the last sign of the Manager.

var _tuning: DirectorTuning
var _phase_time: float = 0.0


func _init(tuning: DirectorTuning) -> void:
	_tuning = tuning


## [param nearness] is 0..1 as the player feels it; [param hunting] covers chase and search.
func tick(delta: float, nearness: float, hunting: bool) -> void:
	_phase_time += delta
	quiet_time += delta
	if hunting or nearness >= _tuning.sign_nearness:
		notice_sign()
	var gain: float = nearness / _tuning.stress_seconds
	if hunting:
		gain += _tuning.hunt_stress_per_second
	stress = clampf(stress + (gain if gain > 0.0 else -_tuning.stress_decay) * delta, 0.0, 1.0)
	match phase:
		Phase.BUILD:
			if stress >= 1.0:
				_change_phase(Phase.PEAK)
		Phase.PEAK:
			if not hunting:
				begin_relief()
		Phase.RELIEF:
			if hunting and stress >= 1.0:
				_change_phase(Phase.PEAK)
			elif _phase_time >= _tuning.relief_seconds and not hunting:
				_change_phase(Phase.BUILD)


func retune(tuning: DirectorTuning) -> void:
	_tuning = tuning


## The player heard, saw or felt him.
func notice_sign() -> void:
	quiet_time = 0.0


func begin_relief() -> void:
	stress = 0.0
	_change_phase(Phase.RELIEF)


func end_relief() -> void:
	_change_phase(Phase.BUILD)


func pull() -> Pull:
	if phase == Phase.RELIEF:
		return Pull.AWAY
	if phase == Phase.BUILD and quiet_time >= _tuning.quiet_seconds:
		return Pull.CLOSER
	return Pull.FREE


## Middle of the large square of floor that contains the point.
func region_of(point: Vector3) -> Vector3:
	var size: float = _tuning.region_size
	return Vector3((floorf(point.x / size) + 0.5) * size, 0.0, (floorf(point.z / size) + 0.5) * size)


func _change_phase(next: Phase) -> void:
	var previous: Phase = phase
	phase = next
	_phase_time = 0.0
	phase_changed.emit(previous, next)
