class_name Sway
extends Node3D
## Hanging balloons, in few poses per second like everything that moves here. Some swing slowly by
## themselves; all of them swing hard when the Manager steps nearby.

@export var degrees: float = 6.0
@export var period: float = 5.0
@export var phase: float = 0.0
@export var pose_fps: float = 9.0
@export var disturbed_degrees: float = 26.0
@export var disturbed_period: float = 1.1
@export var settle_per_second: float = 0.3

## 0..1: how much of the shove is left.
var disturbance: float = 0.0

var _turn: float = 0.0
var _clock: float = 0.0


func _ready() -> void:
	_turn = phase
	set_process(degrees > 0.0)


func disturb(strength: float) -> void:
	disturbance = maxf(disturbance, clampf(strength, 0.0, 1.0))
	set_process(true)


func _process(delta: float) -> void:
	_turn += delta * TAU / lerpf(period, disturbed_period, disturbance)
	disturbance = maxf(0.0, disturbance - settle_per_second * delta)
	_clock += delta
	if _clock < 1.0 / pose_fps:
		return
	_clock = 0.0
	var reach: float = maxf(degrees, disturbed_degrees * disturbance)
	rotation_degrees = Vector3(sin(_turn) * reach, 0.0, cos(_turn * 0.7) * reach * 0.6)
	if degrees <= 0.0 and disturbance <= 0.0:
		set_process(false)
