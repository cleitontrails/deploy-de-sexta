class_name Door
extends Node3D
## Hinged door. The player uses it with E, some only with the badge; the Manager and the rescued
## coworker open it just by walking and it closes later.
## Only the closed leaf collides, so that nobody gets stuck on a moving one.
## A room may lock itself (never for who is inside, nor for the Manager), and a colleague may hold a
## marked door shut for a moment: then it opens for nobody.

signal noise_made(position: Vector3, radius: float)
signal message_requested(text: String)
signal player_crossed
signal released ## Nobody holds it any more.

@export var starts_open: bool = false
@export var open_degrees: float = 96.0 ## The sign chooses the side it opens to.
@export var swing_seconds: float = 0.45
@export var needs_badge: bool = false ## Only from outside (local -Z): nobody gets locked in.
@export var manager_close_delay: float = 3.0
@export var noise_radius: float = 4.5
@export var slam_seconds: float = 0.12
@export var can_be_held: bool = false ## Leads somewhere else: worth holding against him.

var is_open: bool = false
var is_locked: bool = false

var _close_left: float = 0.0
var _tween: Tween
var _swinging: bool = false
var _held_left: float = 0.0
var _inside: float = 1.0 ## Sign of local Z towards the room that is locked.
var _entered_side: float = 0.0

@onready var _hinge: Node3D = $Hinge
@onready var _shape: CollisionShape3D = $Hinge/Body/Shape
@onready var _handle: Interactable = $Hinge/Handle
@onready var _doorway: Area3D = $Doorway
@onready var _mark: Node3D = $Hinge/Mark
@onready var _open_sound: AudioStreamPlayer3D = $OpenSound
@onready var _close_sound: AudioStreamPlayer3D = $CloseSound
@onready var _locked_sound: AudioStreamPlayer3D = $LockedSound
@onready var _held_sound: AudioStreamPlayer3D = $HeldSound


func _ready() -> void:
	_handle.interacted.connect(_on_handle_interacted)
	_doorway.body_entered.connect(_on_doorway_entered)
	_doorway.body_exited.connect(_on_doorway_exited)
	show_mark(false)
	if starts_open:
		is_open = true
		_hinge.rotation_degrees.y = open_degrees
	_update_prompt()
	_shape.disabled = is_open


func _physics_process(delta: float) -> void:
	if not is_open and not _swinging and _shape.disabled and _is_clear():
		_shape.disabled = false
	if is_held():
		_held_left -= delta
		if not is_held():
			released.emit()
	if is_open and _close_left > 0.0:
		_close_left -= delta
		if _close_left <= 0.0 and not close():
			_close_left = 0.5


func open_by_itself() -> void:
	if is_held():
		return
	_close_left = manager_close_delay
	if not is_open:
		_swing(true)


## Without sound nor movement, when an attempt starts over.
func set_open(open: bool) -> void:
	is_open = open
	_hinge.rotation_degrees.y = open_degrees if open else 0.0
	_shape.set_deferred(&"disabled", open)
	_update_prompt()


## Closes as soon as nobody is in the way. [param inside] is any point of the locked room.
func lock(inside: Vector3) -> void:
	is_locked = true
	_inside = signf(to_local(inside).z)
	if is_open:
		_close_left = 0.1


func unlock() -> void:
	is_locked = false


func show_mark(shown: bool) -> void:
	_mark.visible = shown and can_be_held


func is_held() -> bool:
	return _held_left > 0.0


## Slams it and keeps it shut. Returns false, and changes nothing, with somebody in the doorway.
func hold_shut(seconds: float) -> bool:
	if not _is_clear():
		return false
	_held_left = seconds
	_close_left = 0.0
	is_open = false
	_swinging = false
	# Solid at once: he must not slip through while the leaf still moves.
	_shape.set_deferred(&"disabled", false)
	_update_prompt()
	_held_sound.play()
	if _tween != null:
		_tween.kill()
	_tween = create_tween().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_tween.tween_property(_hinge, ^"rotation_degrees:y", 0.0, slam_seconds)
	return true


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
	if is_held():
		_locked_sound.play()
		message_requested.emit(GameNames.current().fill("{coworker_3} ainda está segurando a porta."))
		return
	if is_locked and not is_open and signf(to_local(player.global_position).z) != _inside:
		_locked_sound.play()
		message_requested.emit(GameNames.current().fill(
				"{access}: sala trancada. Contrato de {coworker_3} vencido."))
		return
	if needs_badge and not is_open and not player.has_badge and _is_outside(player):
		_locked_sound.play()
		message_requested.emit(GameNames.current().fill("{access}: só com crachá."))
		return
	_close_left = manager_close_delay if is_locked and not is_open else 0.0
	if is_open:
		if not close():
			return
	else:
		_swing(true)
	noise_made.emit(global_position, noise_radius)


func _is_outside(player: Player) -> bool:
	return to_local(player.global_position).z < 0.0


func _on_doorway_entered(body: Node3D) -> void:
	if body is Player:
		_entered_side = signf(to_local(body.global_position).z)


func _on_doorway_exited(body: Node3D) -> void:
	if body is Player and signf(to_local(body.global_position).z) != _entered_side:
		player_crossed.emit()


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
