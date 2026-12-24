class_name HidingSpot
extends Node3D
## A place to hide in: the camera goes to View and leaves through Entrance.
## The Manager may look inside: some have a front that opens, for others he bends down.

@export var look_limit_degrees: float = 38.0
@export var front_degrees: float = -112.0
@export var front_seconds: float = 0.5
@export var front_open_time: float = 3.2

var _tween: Tween

@onready var _view: Marker3D = $View
@onready var _entrance: Marker3D = $Entrance
@onready var _interactable: Interactable = $Interactable
@onready var _sound: AudioStreamPlayer3D = $Sound
@onready var _front: Node3D = get_node_or_null(^"Front")


func _ready() -> void:
	_interactable.interacted.connect(_on_interacted)


func view_transform() -> Transform3D:
	return _view.global_transform


func entrance_position() -> Vector3:
	return _entrance.global_position


func play_sound() -> void:
	_sound.play()


## Low ones have nothing to open.
func is_low() -> bool:
	return _front == null


func open_for_inspection() -> void:
	play_sound()
	if is_low():
		return
	if _tween != null:
		_tween.kill()
	_tween = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_tween.tween_property(_front, ^"rotation_degrees:y", front_degrees, front_seconds)
	_tween.tween_interval(front_open_time)
	_tween.tween_property(_front, ^"rotation_degrees:y", 0.0, front_seconds)


func _on_interacted(player: Player) -> void:
	player.enter_hiding(self)
