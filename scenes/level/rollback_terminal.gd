class_name RollbackTerminal
extends Node3D
## The console in the server room. Rolling back takes time, with the back to the door, and ends
## loudly. Without the badge it refuses and loses nothing: whoever got in behind the Manager can come
## back later.

signal completed(position: Vector3)
signal message_requested(text: String)

const TITLE: String = "{deploy_system}\nROLLBACK"

@export var tuning: SliceTuning

@onready var use_point: HoldInteractable = $Use
@onready var _screen: Label3D = $Screen
@onready var _typing: AudioStreamPlayer3D = $Typing
@onready var _done: AudioStreamPlayer3D = $Done
@onready var _denied: AudioStreamPlayer3D = $Denied


func _ready() -> void:
	use_point.seconds = tuning.rollback_seconds
	use_point.locked = true
	use_point.interacted.connect(_on_interacted)
	use_point.progressed.connect(_on_progressed)
	use_point.completed.connect(_on_completed)
	_show("pronto")


## The badge is in the player's hands.
func unlock() -> void:
	use_point.locked = false


## Already done, when starting over from the checkpoint.
func finish_silently() -> void:
	use_point.progress = 1.0
	use_point.enabled = false
	_show("concluído")


func _show(status: String) -> void:
	_screen.text = GameNames.current().fill("%s\n%s" % [TITLE, status])


func _on_interacted(_player: Player) -> void:
	if use_point.locked:
		_denied.play()
		message_requested.emit("{access}: rollback só com crachá.")


func _on_progressed(ratio: float) -> void:
	_show("%d%%" % int(ratio * 100.0))
	if not _typing.playing:
		_typing.play()


func _on_completed() -> void:
	_typing.stop()
	_done.play()
	_show("concluído")
	completed.emit(global_position)
