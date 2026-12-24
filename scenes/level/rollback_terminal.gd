class_name RollbackTerminal
extends Node3D
## The console in the server room. Rolling back takes time, with the back to the door, and ends
## loudly.

signal completed(position: Vector3)

const TITLE: String = "{deploy_system}\nROLLBACK"

@export var tuning: SliceTuning

@onready var use_point: HoldInteractable = $Use
@onready var _screen: Label3D = $Screen
@onready var _typing: AudioStreamPlayer3D = $Typing
@onready var _done: AudioStreamPlayer3D = $Done


func _ready() -> void:
	use_point.seconds = tuning.rollback_seconds
	use_point.progressed.connect(_on_progressed)
	use_point.completed.connect(_on_completed)
	_show("pronto")


## Already done, when starting over from the checkpoint.
func finish_silently() -> void:
	use_point.progress = 1.0
	use_point.enabled = false
	_show("concluído")


func _show(status: String) -> void:
	_screen.text = GameNames.current().fill("%s\n%s" % [TITLE, status])


func _on_progressed(ratio: float) -> void:
	_show("%d%%" % int(ratio * 100.0))
	if not _typing.playing:
		_typing.play()


func _on_completed() -> void:
	_typing.stop()
	_done.play()
	_show("concluído")
	completed.emit(global_position)
