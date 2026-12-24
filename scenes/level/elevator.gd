class_name Elevator
extends Node3D
## Where the Manager comes from. The bell is heard across the whole floor.

@export var open_offset: float = 0.62
@export var slide_seconds: float = 1.1
@export var hold_seconds: float = 6.0

var _hold_left: float = 0.0
var _open_ratio: float = 0.0

@onready var _left: Node3D = $Left
@onready var _right: Node3D = $Right
@onready var _closed_x: float = _right.position.x
@onready var _cabin: Area3D = $Cabin
@onready var _light: OmniLight3D = $CabinLight
@onready var _sound: AudioStreamPlayer3D = $Sound


func _ready() -> void:
	_light.visible = false
	set_physics_process(false)


## Stays open while the player is in the cabin or in the doorway: there is no button inside.
func _physics_process(delta: float) -> void:
	_hold_left -= delta
	var wanted: float = 1.0 if _hold_left > 0.0 or _cabin.has_overlapping_bodies() else 0.0
	_open_ratio = move_toward(_open_ratio, wanted, delta / slide_seconds)
	_right.position.x = _closed_x + open_offset * _open_ratio
	_left.position.x = -_right.position.x
	if wanted == 0.0 and _open_ratio == 0.0:
		_light.visible = false
		set_physics_process(false)


## The sound includes the machinery and the bell; the doors open afterwards.
func announce() -> void:
	_sound.play()


func open() -> void:
	_light.visible = true
	_hold_left = slide_seconds + hold_seconds
	set_physics_process(true)
