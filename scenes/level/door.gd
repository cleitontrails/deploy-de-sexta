class_name Door
extends Node3D
## Hinged door. The player uses it with E, some only with the badge; the Manager and the rescued
## coworker open it just by walking and it closes later.
## Only the closed leaf collides, so that nobody gets stuck on a moving one.

signal noise_made(position: Vector3, radius: float)
signal message_requested(text: String)

@export var starts_open: bool = false
@export var open_degrees: float = 96.0 ## The sign chooses the side it opens to.
@export var swing_seconds: float = 0.45
@export var needs_badge: bool = false ## Only from outside (local -Z): nobody gets locked in.
@export var manager_close_delay: float = 3.0
@export var noise_radius: float = 4.5

var is_open: bool = false

var _close_left: float = 0.0
var _tween: Tween
var _swinging: bool = false

@onready var _hinge: Node3D = $Hinge
@onready var _shape: CollisionShape3D = $Hinge/Body/Shape
@onready var _handle: Interactable = $Hinge/Handle
@onready var _doorway: Area3D = $Doorway
@onready var _open_sound: AudioStreamPlayer3D = $OpenSound
@onready var _close_sound: AudioStreamPlayer3D = $CloseSound
@onready var _locked_sound: AudioStreamPlayer3D = $LockedSound


func _ready() -> void:
	_handle.interacted.connect(_on_handle_interacted)
	if starts_open:
		is_open = true
		_hinge.rotation_degrees.y = open_degrees
	_update_prompt()
	_shape.disabled = is_open


func _physics_process(delta: float) -> void:
	if not is_open and not _swinging and _shape.disabled and _is_clear():
		_shape.disabled = false
	if is_open and _close_left > 0.0:
		_close_left -= delta
		if _close_left <= 0.0 and not close():
			_close_left = 0.5


func open_by_itself() -> void:
	_close_left = manager_close_delay
	if not is_open:
		_swing(true)


## Returns false when somebody is in the doorway.
func close() -> bool:
	if not is_open:
		return true
	if not _is_clear():
		return false
	_swing(false)
	return true


## Seconds the Manager waits for the door to get out of the way.
func is_blocking() -> bool:
	return not is_open or _swinging


func _on_handle_interacted(player: Player) -> void:
	if needs_badge and not is_open and not player.has_badge and _is_outside(player):
		_locked_sound.play()
		message_requested.emit(GameNames.current().fill("{access}: só com crachá."))
		return
	_close_left = 0.0
	if is_open:
		if not close():
			return
	else:
		_swing(true)
	noise_made.emit(global_position, noise_radius)


func _is_outside(player: Player) -> bool:
	return to_local(player.global_position).z < 0.0


func _is_clear() -> bool:
	return not _doorway.has_overlapping_bodies()


func _swing(to_open: bool) -> void:
	is_open = to_open
	_swinging = true
	_shape.set_deferred(&"disabled", true)
	_update_prompt()
	(_open_sound if to_open else _close_sound).play()
	if _tween != null:
		_tween.kill()
	_tween = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_tween.tween_property(_hinge, ^"rotation_degrees:y", open_degrees if to_open else 0.0,
			swing_seconds)
	_tween.tween_callback(func() -> void: _swinging = false)


func _update_prompt() -> void:
	_handle.prompt = "Fechar porta" if is_open else "Abrir porta"
