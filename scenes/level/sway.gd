class_name Sway
extends Node3D
## Hanging balloons that swing slowly, in few poses per second like everything that moves here.

@export var degrees: float = 6.0
@export var period: float = 5.0
@export var phase: float = 0.0
@export var pose_fps: float = 9.0

var _time: float = 0.0
var _clock: float = 0.0


func _process(delta: float) -> void:
	_time += delta
	_clock += delta
	if _clock < 1.0 / pose_fps:
		return
	_clock = 0.0
	var turn: float = _time * TAU / period + phase
	rotation_degrees = Vector3(sin(turn) * degrees, 0.0, cos(turn * 0.7) * degrees * 0.6)
