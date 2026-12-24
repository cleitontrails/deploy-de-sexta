class_name HidingSpot
extends Node3D
## A place to hide in: the camera goes to View and leaves through Entrance.

@export var look_limit_degrees: float = 38.0

@onready var _view: Marker3D = $View
@onready var _entrance: Marker3D = $Entrance
@onready var _interactable: Interactable = $Interactable
@onready var _sound: AudioStreamPlayer3D = $Sound


func _ready() -> void:
	_interactable.interacted.connect(_on_interacted)


func view_transform() -> Transform3D:
	return _view.global_transform


func entrance_position() -> Vector3:
	return _entrance.global_position


func play_sound() -> void:
	_sound.play()


func _on_interacted(player: Player) -> void:
	player.enter_hiding(self)
