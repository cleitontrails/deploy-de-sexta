class_name ContractRenewal
extends RefCounted
## The expired contract, renewed in steps with the key held down. Letting go in the middle of a step
## loses that step little by little, but never the ones already signed.

const STEPS: int = 3

var progress: float = 0.0

var _seconds: float
var _expiry: float


## [param seconds] for the whole renewal; [param expiry] is how many times faster a step is lost.
func _init(seconds: float, expiry: float) -> void:
	_seconds = seconds
	_expiry = expiry


func signed_steps() -> int:
	return floori(progress * STEPS + 0.0001)


## Returns true when this moment signs a step.
func hold(delta: float) -> bool:
	var before: int = signed_steps()
	progress = minf(1.0, progress + delta / _seconds)
	if signed_steps() == before:
		return false
	progress = float(signed_steps()) / STEPS # A long frame does not carry over.
	return true


## Returns true if something was lost.
func rest(delta: float) -> bool:
	var kept: float = float(signed_steps()) / STEPS
	if progress <= kept:
		return false
	progress = maxf(kept, progress - delta * _expiry / _seconds)
	return true


func is_done() -> bool:
	return progress >= 1.0
