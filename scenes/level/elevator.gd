class_name Elevator
extends Node3D
## Where the Manager comes from. The bell is heard across the whole floor.

@export var open_offset: float = 0.62
@export var slide_seconds: float = 1.1
@export var hold_seconds: float = 6.0

@onready var _left: Node3D = $Left
@onready var _right: Node3D = $Right
@onready var _light: OmniLight3D = $CabinLight
@onready var _sound: AudioStreamPlayer3D = $Sound


func _ready() -> void:
	_light.visible = false


## The sound includes the machinery and the bell; the doors open afterwards.
func announce() -> void:
	_sound.play()


func open() -> void:
	_light.visible = true
	var tween: Tween = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_slide(tween, open_offset)
	tween.tween_interval(hold_seconds)
	_slide(tween, 0.0)
	tween.tween_callback(func() -> void: _light.visible = false)


func _slide(tween: Tween, offset: float) -> void:
	var left_x: float = -0.35 - offset
	tween.tween_property(_left, ^"position:x", left_x, slide_seconds)
	tween.parallel().tween_property(_right, ^"position:x", -left_x, slide_seconds)
