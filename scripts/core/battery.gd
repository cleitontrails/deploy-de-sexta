class_name Battery
extends RefCounted
## Flashlight battery. Turns itself off when it runs out.

signal depleted

var is_on: bool = false
var ratio: float:
	get:
		return _charge / _tuning.battery_seconds

var _tuning: PlayerTuning
var _charge: float


func _init(tuning: PlayerTuning) -> void:
	_tuning = tuning
	_charge = tuning.battery_seconds


func restore(ratio_: float) -> void:
	_charge = clampf(ratio_, 0.0, 1.0) * _tuning.battery_seconds


## [param has_other_light]: there is a light that does not need the charge.
func toggle(has_other_light: bool = false) -> void:
	is_on = not is_on and (_charge > 0.0 or has_other_light)


func turn_off() -> void:
	is_on = false


func tick(delta: float) -> void:
	if not is_on:
		return
	_charge = maxf(0.0, _charge - delta)
	if _charge <= 0.0:
		is_on = false
		depleted.emit()


func recharge(amount_ratio: float) -> void:
	_charge = clampf(_charge + amount_ratio * _tuning.battery_seconds, 0.0, _tuning.battery_seconds)


func is_low() -> bool:
	return ratio <= _tuning.battery_low_ratio


## 1 with a healthy battery, fading as it dies.
func brightness() -> float:
	if not is_on:
		return 0.0
	return lerpf(0.35, 1.0, clampf(ratio / _tuning.battery_low_ratio, 0.0, 1.0))
