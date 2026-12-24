class_name RenewalHold
extends HoldInteractable
## Key held down in steps: what was signed stays, a step left halfway expires.

signal step_signed

var renewal: ContractRenewal

var _held: bool = false


func hold(delta: float) -> void:
	if not enabled or locked:
		return
	_held = true
	var signed: bool = renewal.hold(delta)
	_show_progress()
	if renewal.is_done():
		enabled = false
		completed.emit()
	elif signed:
		step_signed.emit()


func _physics_process(delta: float) -> void:
	if not _held and renewal != null and renewal.rest(delta):
		_show_progress()
	_held = false


func is_held() -> bool:
	return _held


func _show_progress() -> void:
	progress = renewal.progress
	_update_prompt()
	progressed.emit(progress)
