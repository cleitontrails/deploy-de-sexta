class_name Stamina
extends RefCounted
## Running breath: drains while running, recovers after a short delay.
## Once empty the player cannot run again until part of it is back.

var exhausted: bool = false
var ratio: float:
	get:
		return _amount / _tuning.stamina_seconds

var _tuning: PlayerTuning
var _amount: float
var _rest: float = 0.0


func _init(tuning: PlayerTuning) -> void:
	_tuning = tuning
	_amount = tuning.stamina_seconds


func can_run() -> bool:
	return not exhausted and _amount > 0.0


## Advances time and returns whether the player really ran in this step.
func tick(delta: float, wants_to_run: bool) -> bool:
	if wants_to_run and can_run():
		_rest = 0.0
		_amount = maxf(0.0, _amount - delta)
		if _amount <= 0.0:
			exhausted = true
		return true
	_rest += delta
	if _rest >= _tuning.stamina_regen_delay:
		_amount = minf(_tuning.stamina_seconds, _amount + _tuning.stamina_regen_per_second * delta)
	if exhausted and ratio >= _tuning.stamina_recover_ratio:
		exhausted = false
	return false
