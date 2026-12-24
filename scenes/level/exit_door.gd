class_name ExitDoor
extends Node3D
## The way out. After hours the badge is not enough: the reader calls the Manager, loudly, and
## only opens after he has been there. Whoever waits beside it is found, however far he was. One
## approval is good for the people of that moment: each rescue locks it again.

signal message_requested(text: String)
signal noise_made(position: Vector3, radius: float)
signal player_escaped
signal opened
signal relocked

enum State { LOCKED, UNLOCKING, OPEN }

@export var tuning: SliceTuning

var state: State = State.LOCKED
## The failed deploy took the reader down; it comes back when the Manager arrives.
var reader_online: bool = true
## False only when nobody is coming (levels without the Manager): then the time is enough.
var needs_approval: bool = true
var approved: bool = false
## Who has to leave together with the player.
var companion: Companion

var _unlock_left: float = 0.0
var _noise_left: float = 0.0
var _swing: Tween

@onready var _names: GameNames = GameNames.current()
@onready var _hinge: Node3D = $Hinge
@onready var _shape: CollisionShape3D = $Hinge/Body/Shape
@onready var _reader: Interactable = $Reader
@onready var _reader_light: OmniLight3D = $Reader/Light
@onready var _locked_color: Color = _reader_light.light_color
@onready var _escape_zone: Area3D = $EscapeZone
@onready var _approval_zone: Area3D = $ApprovalZone
@onready var _denied: AudioStreamPlayer3D = $Denied
@onready var _alarm: AudioStreamPlayer3D = $Alarm
@onready var _opened: AudioStreamPlayer3D = $Opened


func _ready() -> void:
	_reader.interacted.connect(_on_reader_interacted)


func _physics_process(delta: float) -> void:
	if state == State.OPEN and _escape_zone.has_overlapping_bodies() and _is_companion_near():
		player_escaped.emit()
	if state != State.UNLOCKING:
		return
	if needs_approval and not approved:
		_call_manager(delta)
	_unlock_left -= delta
	_reader_light.visible = fmod(_unlock_left, 0.4) > 0.2
	if _unlock_left <= 0.0 and (approved or not needs_approval):
		_open()


## The alarm sounds from the front of the door, so that the door itself does not muffle it.
func _call_manager(delta: float) -> void:
	if _approval_zone.has_overlapping_bodies():
		approved = true
		_unlock_left = maxf(_unlock_left, tuning.exit_open_delay)
		_alarm.stop()
		message_requested.emit(_names.fill("{access}: {manager} aprovou. Abrindo..."))
		return
	_noise_left -= delta
	if _noise_left <= 0.0:
		_noise_left = tuning.exit_noise_interval
		noise_made.emit(_approval_zone.global_position, tuning.exit_noise_radius)


func _on_reader_interacted(player: Player) -> void:
	if not player.has_badge:
		_denied.play()
		message_requested.emit(_names.fill("{access}: crachá não reconhecido."))
	elif not reader_online:
		_denied.play()
		message_requested.emit(_names.fill("{access} fora do ar. Reiniciando após o deploy do {deploy_system}..."))
	elif not _is_companion_near():
		_denied.play()
		message_requested.emit(_names.fill(
				"{access}: {coworker_4} ainda consta no prédio. Só libera com os dois aqui."))
	else:
		state = State.UNLOCKING
		_unlock_left = tuning.exit_unlock_seconds
		_reader.enabled = false
		_reader_light.light_color = Color(1.0, 0.7, 0.2)
		_alarm.play()
		message_requested.emit(_names.fill("{access}: fora do horário. {manager} foi chamado para aprovar."))


func _open() -> void:
	state = State.OPEN
	opened.emit()
	_alarm.stop()
	_opened.play()
	_reader_light.visible = true
	_reader_light.light_color = Color(0.2, 1.0, 0.4)
	_shape.set_deferred(&"disabled", true)
	_turn_leaf(100.0)
	message_requested.emit(_names.fill("{access}: acesso liberado. Corre."))


## Somebody else is back in the system: whatever was approved, or on the way to be, no longer counts.
## The reader works from the first moment, so there is always a way out. False if it was locked.
func relock() -> bool:
	if state == State.LOCKED:
		return false
	state = State.LOCKED
	approved = false
	_unlock_left = 0.0
	_noise_left = 0.0
	_reader.enabled = true
	_reader_light.visible = true
	_reader_light.light_color = _locked_color
	_alarm.stop()
	_shape.set_deferred(&"disabled", false)
	_turn_leaf(0.0)
	relocked.emit()
	return true


func _turn_leaf(degrees: float) -> void:
	if _swing != null:
		_swing.kill()
	_swing = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_swing.tween_property(_hinge, ^"rotation_degrees:y", degrees, 0.6)


func _is_companion_near() -> bool:
	return companion != null \
			and companion.is_near(global_position, tuning.exit_companion_distance)
