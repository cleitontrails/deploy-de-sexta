class_name ExtensionPhone
extends Node3D
## Office extension on the wall. Mute until there is somebody to call; then its lamp blinks.

signal used

@export var blink_seconds: float = 0.6

var available: bool = false:
	set(value):
		available = value
		_use.needs_key = value
		_use.prompt = GameNames.current().fill("Chamar {coworker_2} pelo ramal") if value else "Ramal mudo"
		_lamp.visible = value

var _clock: float = 0.0

@onready var _use: Interactable = $Use
@onready var _lamp: Node3D = $Lamp
@onready var _call: AudioStreamPlayer3D = $Call


func _ready() -> void:
	available = false
	_use.interacted.connect(_on_used)


func _process(delta: float) -> void:
	if not available:
		return
	_clock = fmod(_clock + delta, blink_seconds * 2.0)
	_lamp.visible = _clock < blink_seconds


func ring() -> void:
	_call.play()


func _on_used(_player: Player) -> void:
	if available:
		used.emit()
