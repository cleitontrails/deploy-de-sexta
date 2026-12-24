class_name HoldInteractable
extends Interactable
## Something that takes a while with the key held down. Letting go keeps the progress.

signal progressed(ratio: float)
signal completed

@export var label: String = "Usar"

var seconds: float = 1.0
## Holding the key does nothing while locked; the press still emits "interacted".
var locked: bool = false
var progress: float = 0.0

var _label_text: String = ""


func _ready() -> void:
	_label_text = GameNames.current().fill(label)
	_update_prompt()


func hold(delta: float) -> void:
	if not enabled or locked:
		return
	progress = minf(1.0, progress + delta / seconds)
	_update_prompt()
	progressed.emit(progress)
	if progress >= 1.0:
		enabled = false
		completed.emit()


func _update_prompt() -> void:
	prompt = "Segure: %s" % _label_text
	if progress > 0.0:
		prompt += " %d%%" % int(progress * 100.0)
