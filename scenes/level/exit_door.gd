class_name ExitDoor
extends Node3D
## The way out. With the badge, the reader takes a few loud seconds to open the door.

signal message_requested(text: String)
signal noise_made(position: Vector3, radius: float)
signal player_escaped

enum State { LOCKED, UNLOCKING, OPEN }

@export var tuning: SliceTuning

var state: State = State.LOCKED
## The failed deploy took the reader down; it comes back when the Manager arrives.
var reader_online: bool = true

var _unlock_left: float = 0.0
var _noise_left: float = 0.0

@onready var _names: GameNames = GameNames.current()
@onready var _hinge: Node3D = $Hinge
@onready var _shape: CollisionShape3D = $Hinge/Body/Shape
@onready var _reader: Interactable = $Reader
@onready var _reader_light: OmniLight3D = $Reader/Light
@onready var _escape_zone: Area3D = $EscapeZone
@onready var _denied: AudioStreamPlayer3D = $Denied
@onready var _alarm: AudioStreamPlayer3D = $Alarm
@onready var _opened: AudioStreamPlayer3D = $Opened


func _ready() -> void:
	_reader.interacted.connect(_on_reader_interacted)
	_escape_zone.body_entered.connect(_on_escape_zone_body_entered)


func _physics_process(delta: float) -> void:
	if state != State.UNLOCKING:
		return
	_noise_left -= delta
	if _noise_left <= 0.0:
		_noise_left = tuning.exit_noise_interval
		noise_made.emit(global_position, tuning.exit_noise_radius)
	_unlock_left -= delta
	_reader_light.visible = fmod(_unlock_left, 0.4) > 0.2
	if _unlock_left <= 0.0:
		_open()


func _on_reader_interacted(player: Player) -> void:
	if not player.has_badge:
		_denied.play()
		message_requested.emit(_names.fill("{access}: crachá não reconhecido."))
	elif not reader_online:
		_denied.play()
		message_requested.emit(_names.fill("{access} fora do ar. Reiniciando após o deploy do {deploy_system}..."))
	else:
		state = State.UNLOCKING
		_unlock_left = tuning.exit_unlock_seconds
		_reader.enabled = false
		_reader_light.light_color = Color(1.0, 0.7, 0.2)
		_alarm.play()
		message_requested.emit(_names.fill("{access}: validando o crachá. Demora, e apita."))


func _open() -> void:
	state = State.OPEN
	_alarm.stop()
	_opened.play()
	_reader_light.visible = true
	_reader_light.light_color = Color(0.2, 1.0, 0.4)
	_shape.set_deferred(&"disabled", true)
	var tween: Tween = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	tween.tween_property(_hinge, ^"rotation_degrees:y", 100.0, 0.6)
	message_requested.emit(_names.fill("{access}: acesso liberado. Corre."))


func _on_escape_zone_body_entered(body: Node3D) -> void:
	if state == State.OPEN and body is Player:
		player_escaped.emit()
