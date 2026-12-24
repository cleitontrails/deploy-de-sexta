class_name Player
extends CharacterBody3D
## First-person player: walks, runs, crouches, hides and carries a weak flashlight.

signal noise_made(position: Vector3, radius: float)
signal hid(spot: HidingSpot)
signal left_hiding
signal spare_light_started
signal spare_light_ended

@export var tuning: PlayerTuning
@export var footsteps: Array[AudioStream] = []

var controls_enabled: bool = false
var mouse_sensitivity: float = 1.0
var has_badge: bool = false
var is_crouching: bool = false
var is_running: bool = false
var stamina: Stamina
var battery: Battery
## 0..1, set by the level: the flashlight fails when the Manager is near.
var interference: float = 0.0
## Seconds left of the stronger flashlight a colleague gave. Spends no battery and never fails.
var spare_light: float = 0.0

var _colleagues: ColleagueTuning
var _spare_on: bool = false
var _spare_announced: bool = false
var _spot: HidingSpot
var _spot_yaw: float = 0.0
var _height: float = 0.0
var _pitch: float = 0.0
var _step_left: float = 0.0
var _step_index: int = 0
var _bob: float = 0.0
var _flicker: float = 1.0
var _flicker_left: float = 0.0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()

@onready var _collision: CollisionShape3D = $Collision
@onready var _capsule: CapsuleShape3D = _collision.shape as CapsuleShape3D
@onready var _head: Node3D = $Head
@onready var _camera: Camera3D = $Head/Camera
@onready var _flashlight: SpotLight3D = $Head/Camera/Flashlight
@onready var _own_range: float = _flashlight.spot_range
@onready var _own_angle: float = _flashlight.spot_angle
@onready var _ray: RayCast3D = $Head/Camera/InteractRay
@onready var _step_sound: AudioStreamPlayer3D = $StepSound
@onready var _breath: AudioStreamPlayer = $Breath
@onready var _click: AudioStreamPlayer = $Click
@onready var _pickup_sound: AudioStreamPlayer = $PickupSound


func _ready() -> void:
	stamina = Stamina.new(tuning)
	battery = Battery.new(tuning)
	_height = tuning.stand_height
	_step_left = tuning.step_distance
	_apply_height()


func _unhandled_input(event: InputEvent) -> void:
	var motion: InputEventMouseMotion = event as InputEventMouseMotion
	if motion == null or not controls_enabled:
		return
	if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
		return
	var scale_factor: float = tuning.radians_per_pixel * mouse_sensitivity
	look(-motion.screen_relative.x * scale_factor, -motion.screen_relative.y * scale_factor)


func _process(delta: float) -> void:
	_update_flashlight(delta)


func _physics_process(delta: float) -> void:
	if _spare_on and battery.is_on:
		_tick_spare_light(delta)
	else:
		battery.tick(delta)
	if controls_enabled and Input.is_action_just_pressed(&"interact"):
		_interact()
	elif controls_enabled and Input.is_action_pressed(&"interact") and not is_hidden():
		var held: HoldInteractable = _ray.get_collider() as HoldInteractable
		if held != null:
			held.hold(delta)
	if is_hidden():
		stamina.tick(delta, false)
		_update_breath()
		return
	if controls_enabled and Input.is_action_just_pressed(&"flashlight"):
		_press_flashlight()
	_move(delta)
	_update_breath()


## Rotates the view. While hidden, it only turns within the limits of the hiding place.
func look(yaw: float, pitch: float) -> void:
	rotation.y += yaw
	_pitch = clampf(_pitch + pitch, -deg_to_rad(tuning.pitch_limit_degrees),
			deg_to_rad(tuning.pitch_limit_degrees))
	if is_hidden():
		var limit: float = deg_to_rad(_spot.look_limit_degrees)
		rotation.y = _spot_yaw + clampf(angle_difference(_spot_yaw, rotation.y), -limit, limit)
		_pitch = clampf(_pitch, -limit * 0.5, limit * 0.5)
	_head.rotation.x = _pitch


func look_at_point(point: Vector3) -> void:
	var direction: Vector3 = point - _camera.global_position
	rotation.y = atan2(-direction.x, -direction.z)
	_pitch = atan2(direction.y, Vector2(direction.x, direction.z).length())
	_head.rotation.x = _pitch


func is_hidden() -> bool:
	return _spot != null


func hiding_spot() -> HidingSpot:
	return _spot


func enter_hiding(spot: HidingSpot) -> void:
	if is_hidden():
		return
	_spot = spot
	velocity = Vector3.ZERO
	is_running = false
	is_crouching = false
	battery.turn_off()
	_collision.set_deferred(&"disabled", true)
	var view: Transform3D = spot.view_transform()
	global_position = view.origin
	_head.position = Vector3.ZERO
	_camera.position = Vector3.ZERO
	_pitch = 0.0
	_head.rotation.x = 0.0
	_spot_yaw = view.basis.get_euler().y
	rotation.y = _spot_yaw
	reset_physics_interpolation()
	spot.play_sound()
	noise_made.emit(spot.entrance_position(), tuning.hide_noise)
	hid.emit(spot)


func leave_hiding() -> void:
	if not is_hidden():
		return
	var spot: HidingSpot = _spot
	_spot = null
	global_position = spot.entrance_position()
	_apply_height()
	_collision.set_deferred(&"disabled", false)
	spot.play_sound()
	# In a hurry it makes noise; holding the crouch key, it does not.
	if not Input.is_action_pressed(&"crouch"):
		noise_made.emit(global_position, tuning.leave_noise)
	left_hiding.emit()


func collect(kind: Pickup.Kind) -> void:
	_pickup_sound.play()
	match kind:
		Pickup.Kind.BADGE:
			has_badge = true
		Pickup.Kind.BATTERY:
			battery.recharge(tuning.battery_pickup_ratio)


## The next F turns this one on, even with his own already lit or out of battery.
func give_spare_light(seconds: float, colleague_tuning: ColleagueTuning,
		already_announced: bool = false) -> void:
	spare_light = seconds
	_colleagues = colleague_tuning
	_spare_announced = already_announced


func is_spare_light_on() -> bool:
	return _spare_on and battery.is_on


## Text of what E does right now, or empty.
func interaction_prompt() -> String:
	if is_hidden():
		return "Sair (agachado, sem barulho)"
	var target: Interactable = _ray.get_collider() as Interactable
	return target.prompt if target != null and target.enabled else ""


## False when the prompt is only something to read.
func prompt_needs_key() -> bool:
	var target: Interactable = _ray.get_collider() as Interactable
	return is_hidden() or target == null or target.needs_key


func eye_position() -> Vector3:
	return _head.global_position


## Points the Manager tries to see: head and waist.
func sight_points() -> PackedVector3Array:
	return PackedVector3Array([
		_head.global_position, global_position + Vector3.UP * _height * 0.55])


func make_camera_current() -> void:
	_camera.make_current()


func _interact() -> void:
	if is_hidden():
		leave_hiding()
		return
	_ray.force_raycast_update()
	var target: Interactable = _ray.get_collider() as Interactable
	if target != null:
		target.interact(self)


func _move(delta: float) -> void:
	var input: Vector2 = Vector2.ZERO
	var wants_run: bool = false
	is_crouching = false
	if controls_enabled:
		input = Input.get_vector(&"move_left", &"move_right", &"move_forward", &"move_back")
		is_crouching = Input.is_action_pressed(&"crouch")
		wants_run = Input.is_action_pressed(&"run") and not is_crouching and input.y < 0.0
	is_running = stamina.tick(delta, wants_run)
	var speed: float = tuning.walk_speed
	if is_crouching:
		speed = tuning.crouch_speed
	elif is_running:
		speed = tuning.run_speed

	var direction: Vector3 = basis * Vector3(input.x, 0.0, input.y)
	var flat: Vector3 = Vector3(velocity.x, 0.0, velocity.z)
	flat = flat.move_toward(direction * speed, tuning.acceleration * delta)
	var fall: float = 0.0 if is_on_floor() else velocity.y - tuning.gravity * delta
	velocity = Vector3(flat.x, fall, flat.z)
	var before: Vector3 = global_position
	move_and_slide()

	var height: float = tuning.crouch_height if is_crouching else tuning.stand_height
	_height = lerpf(_height, height, 1.0 - exp(-tuning.crouch_blend_speed * delta))
	_apply_height()
	_advance_steps(Vector2(global_position.x - before.x, global_position.z - before.z).length())


func _apply_height() -> void:
	_capsule.height = _height
	_collision.position.y = _height * 0.5
	_head.position = Vector3(0.0, _height - tuning.eye_offset, 0.0)
	_camera.position.y = -absf(sin(_bob)) * tuning.head_bob


func _advance_steps(distance: float) -> void:
	var stride: float = tuning.run_step_distance if is_running else tuning.step_distance
	_bob += distance / stride * PI
	_step_left -= distance
	if _step_left > 0.0:
		return
	_step_left = stride
	_step_index = (_step_index + 1) % maxi(1, footsteps.size())
	var radius: float = tuning.walk_noise
	_step_sound.volume_db = -14.0
	if is_crouching:
		radius = tuning.crouch_noise
		_step_sound.volume_db = -28.0
	elif is_running:
		radius = tuning.run_noise
		_step_sound.volume_db = -4.0
	if not footsteps.is_empty():
		_step_sound.stream = footsteps[_step_index]
		_step_sound.pitch_scale = _rng.randf_range(0.92, 1.08)
		_step_sound.play()
	if radius > 0.0:
		noise_made.emit(global_position, radius)


func _update_breath() -> void:
	var tired: bool = stamina.exhausted or stamina.ratio < 0.3
	if tired and not _breath.playing:
		_breath.play()


## With the stronger one in hand and his own turned on, F changes from one to the other.
func _press_flashlight() -> void:
	if not battery.is_on or _spare_on or spare_light <= 0.0:
		battery.toggle(spare_light > 0.0)
	_choose_light()
	_click.play()


func _choose_light() -> void:
	_spare_on = battery.is_on and spare_light > 0.0
	_flashlight.spot_range = _colleagues.spare_light_range if _spare_on else _own_range
	_flashlight.spot_angle = _colleagues.spare_light_angle if _spare_on else _own_angle
	if _spare_on and not _spare_announced:
		_spare_announced = true
		spare_light_started.emit()


func _tick_spare_light(delta: float) -> void:
	spare_light = maxf(0.0, spare_light - delta)
	if spare_light == 0.0:
		_choose_light()
		_click.play()
		spare_light_ended.emit()


func _update_flashlight(delta: float) -> void:
	if is_spare_light_on():
		_flashlight.visible = true
		_flashlight.light_energy = tuning.flashlight_energy * _colleagues.spare_light_energy
		return
	_flicker_left -= delta
	if _flicker_left <= 0.0:
		_flicker_left = _rng.randf_range(0.04, 0.14)
		var instability: float = maxf(interference * 0.5, 0.25 if battery.is_low() else 0.0)
		_flicker = _rng.randf_range(0.1, 0.7) if _rng.randf() < instability else 1.0
	var level: float = battery.brightness() * _flicker
	_flashlight.visible = level > 0.0
	_flashlight.light_energy = tuning.flashlight_energy * level
