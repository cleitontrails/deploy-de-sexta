class_name TreeLights
extends Node3D
## Christmas lights: two strings that take turns, and the warm light they cast.

@export var swap_seconds: float = 0.9
@export var energy: float = 1.3

var _left: float = 0.0
var _first_on: bool = false

@onready var _strings: Array[Node3D] = [$StringA, $StringB]
@onready var _light: OmniLight3D = $Light


func _process(delta: float) -> void:
	_left -= delta
	if _left > 0.0:
		return
	_left = swap_seconds
	_first_on = not _first_on
	_strings[0].visible = _first_on
	_strings[1].visible = not _first_on
	_light.light_energy = energy * (1.0 if _first_on else 0.82)
