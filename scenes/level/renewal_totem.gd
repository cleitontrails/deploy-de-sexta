class_name RenewalTotem
extends Node3D
## The access system's kiosk, in front of the glass room. Renewing takes a while with the back to the
## open floor, and each signed step is read aloud.

signal step_signed(position: Vector3)
signal completed(position: Vector3)
signal message_requested(text: String)

const TITLE: String = "{access}\n{coworker_3}"
const STEPS: Array[String] = ["1/3 cadastro", "2/3 termo", "3/3 assinatura"]

@export var tuning: ColleagueTuning

var online: bool = false:
	set(value):
		online = value
		use_point.locked = not value
		_refresh()

@onready var use_point: RenewalHold = $Use
@onready var _screen: Label3D = $Screen
@onready var _light: OmniLight3D = $Light
@onready var _busy: AudioStreamPlayer3D = $Busy
@onready var _signed: AudioStreamPlayer3D = $Signed
@onready var _denied: AudioStreamPlayer3D = $Denied


func _ready() -> void:
	use_point.renewal = ContractRenewal.new(tuning.renewal_seconds, tuning.renewal_expiry)
	use_point.locked = true
	use_point.interacted.connect(_on_interacted)
	use_point.progressed.connect(_on_progressed)
	use_point.step_signed.connect(_on_step_signed)
	use_point.completed.connect(_on_completed)
	_refresh()


## Starting over with some steps signed, or with everything done.
func restore(progress: float) -> void:
	use_point.renewal.progress = progress
	use_point.progress = progress
	use_point.enabled = progress < 1.0
	_refresh()


func _refresh() -> void:
	var status: String = "fora do ar"
	if use_point.progress >= 1.0:
		status = "renovado"
	elif online:
		var step: int = mini(use_point.renewal.signed_steps(), STEPS.size() - 1)
		status = "VENCIDO" if use_point.progress <= 0.0 else STEPS[step]
	_screen.text = GameNames.current().fill("%s\n%s" % [TITLE, status])
	_light.light_color = Color(0.5, 1.0, 0.6) if use_point.progress >= 1.0 else Color(1.0, 0.72, 0.4)


func _on_interacted(_player: Player) -> void:
	if use_point.locked:
		_denied.play()
		message_requested.emit("{access} fora do ar. Só depois do rollback do {deploy_system}.")


func _on_progressed(_ratio: float) -> void:
	_refresh()
	if use_point.is_held() and not _busy.playing:
		_busy.play()


func _on_step_signed() -> void:
	_signed.play()
	step_signed.emit(global_position)


func _on_completed() -> void:
	_signed.play()
	_refresh()
	completed.emit(global_position)
