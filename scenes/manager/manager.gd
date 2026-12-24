class_name Manager
extends CharacterBody3D
## The Manager's body: collects senses, asks the brain and walks. The decisions are in ManagerBrain.

signal caught_player
signal spoke(text: String)
signal state_changed(previous: ManagerBrain.State, current: ManagerBrain.State)

const DOORS: int = 8
## Sight goes through glass, but not through monitors and leaves above the desks.
const BLOCKS_SIGHT: int = 1 | DOORS | 64
## Sound and hands stop at the glass; low cover does not matter to them.
const BLOCKS_BODY: int = 1 | DOORS | 32
const OCCLUSION_INTERVAL: float = 0.15

@export var tuning: ManagerTuning
@export var footsteps: Array[AudioStream] = []
@export var patrol_lines: Array[VoiceLine] = []
@export var noise_lines: Array[VoiceLine] = []
@export var search_lines: Array[VoiceLine] = []
@export var chase_lines: Array[VoiceLine] = []

var brain: ManagerBrain
var active: bool = false
var is_occluded: bool = true

var _player: Player
var _rng: RandomNumberGenerator
var _senses: ManagerSenses = ManagerSenses.new()
var _noise_pending: bool = false
var _noise_position: Vector3 = Vector3.ZERO
var _path_target: Vector3 = Vector3.INF
var _stuck_origin: Vector3 = Vector3.ZERO
var _stuck_time: float = 0.0
var _step_left: float = 0.0
var _stride: float = 0.0
var _voice_left: float = 0.0
var _occlusion_left: float = 0.0
var _look_time: float = 0.0
var _look_yaw: float = 0.0
var _waiting_door: Door

@onready var _agent: NavigationAgent3D = $Agent
@onready var _collision: CollisionShape3D = $Collision
@onready var _eyes: Marker3D = $Eyes
@onready var _body: ManagerBody = $Body
@onready var _step_sound: AudioStreamPlayer3D = $StepSound
@onready var _voice: AudioStreamPlayer3D = $Voice


func _ready() -> void:
	_set_present(false)


## Puts the Manager in the level. [param points] are the patrol points.
func activate(player: Player, points: PackedVector3Array, rng: RandomNumberGenerator) -> void:
	_player = player
	_rng = rng
	brain = ManagerBrain.new(tuning, PatrolPlanner.new(tuning, points, rng), global_position)
	brain.state_changed.connect(_on_brain_state_changed)
	_voice_left = 1.5
	_stuck_origin = global_position
	_look_yaw = rotation.y
	_set_present(true)
	_body.snap_to(global_transform)
	# A full second skips the pose clock: he appears already holding the phone.
	_body.advance(1.0, global_transform, 0.0, false, false, tuning.pose_fps)


func freeze() -> void:
	active = false
	velocity = Vector3.ZERO


## For the capture: turns to the player at once.
func face_player() -> void:
	var direction: Vector3 = _player.global_position - global_position
	rotation.y = atan2(-direction.x, -direction.z)
	_body.snap_to(global_transform)


func eye_position() -> Vector3:
	return _eyes.global_position


func hear(noise_position: Vector3, radius: float) -> void:
	if not active:
		return
	var occluded: bool = not _line_clear(eye_position(), noise_position + Vector3.UP, BLOCKS_BODY)
	if DetectionRules.can_hear(tuning, global_position, noise_position, radius, occluded):
		_noise_pending = true
		_noise_position = noise_position


func notice_hiding(entrance: Vector3) -> void:
	if active:
		brain.player_hid(entrance)


func notice_leaving() -> void:
	if active:
		brain.player_left_hiding()


func _physics_process(delta: float) -> void:
	if not active:
		return
	if NavigationServer3D.map_get_iteration_id(_agent.get_navigation_map()) == 0:
		return
	_update_senses()
	brain.tick(delta, _senses)
	_walk(delta)
	_update_occlusion(delta)
	_update_voice(delta)
	_body.advance(delta, global_transform, _stride, _speed() > 0.2,
			brain.state == ManagerBrain.State.CHASE, tuning.pose_fps)
	if _can_catch():
		freeze()
		caught_player.emit()


func _update_senses() -> void:
	var chasing: bool = brain.state == ManagerBrain.State.CHASE
	var eye: Vector3 = eye_position()
	_senses.player_position = _player.global_position
	_senses.player_distance = eye.distance_to(_player.eye_position())
	_senses.sight_range = DetectionRules.sight_range(tuning, chasing, _player.battery.is_on,
			_player.is_crouching)
	# Noticing somebody by proximity is a matter of touch and breath: glass stops it.
	var reachable: bool = _line_clear(eye, _player.eye_position(), BLOCKS_BODY)
	_senses.too_close = reachable \
			and DetectionRules.is_too_close(tuning, eye, _player.global_position)
	_senses.can_see_player = false
	_senses.flashlight_gave_away = false
	if not _player.is_hidden():
		for point: Vector3 in _player.sight_points():
			if DetectionRules.can_see(tuning, eye, -global_basis.z, point,
					_line_clear(eye, point, BLOCKS_SIGHT),
					chasing, _player.battery.is_on, _player.is_crouching, reachable):
				_senses.can_see_player = true
				_senses.flashlight_gave_away = _senses.player_distance > DetectionRules.sight_range(
						tuning, chasing, false, _player.is_crouching)
				break
	_senses.heard_noise = _noise_pending
	_senses.noise_position = _noise_position
	_noise_pending = false
	var at_target: bool = _flat_distance(brain.target) <= tuning.arrive_distance
	var path_done: bool = _path_target.is_equal_approx(brain.target) \
			and _agent.is_navigation_finished()
	_senses.arrived = at_target or path_done
	_senses.blocked = _stuck_time >= tuning.stuck_seconds
	if _senses.blocked:
		_stuck_time = 0.0
		_path_target = Vector3.INF


func _walk(delta: float) -> void:
	if not _path_target.is_equal_approx(brain.target):
		_path_target = brain.target
		_agent.target_position = brain.target
	var direction: Vector3 = Vector3.ZERO
	if not brain.is_suspicious() and _flat_distance(brain.target) > tuning.arrive_distance \
			and not _agent.is_navigation_finished():
		direction = _agent.get_next_path_position() - global_position
		direction.y = 0.0
		direction = direction.normalized()
	if direction != Vector3.ZERO and _wait_for_door(direction):
		direction = Vector3.ZERO
	var flat: Vector3 = Vector3(velocity.x, 0.0, velocity.z).move_toward(
			direction * _target_speed(), tuning.acceleration * delta)
	velocity = Vector3(flat.x, -2.0, flat.z)
	var before: Vector3 = global_position
	move_and_slide()
	_turn(delta, direction)
	_advance_steps(Vector2(global_position.x - before.x, global_position.z - before.z).length())
	_update_stuck(delta, direction != Vector3.ZERO)


func _target_speed() -> float:
	match brain.state:
		ManagerBrain.State.INVESTIGATE:
			return tuning.investigate_speed
		ManagerBrain.State.CHASE:
			return tuning.chase_speed
		ManagerBrain.State.SEARCH:
			return tuning.search_speed
	return tuning.patrol_speed


func _turn(delta: float, direction: Vector3) -> void:
	var wanted: float = rotation.y
	if _senses.can_see_player and (brain.state == ManagerBrain.State.CHASE or brain.is_suspicious()):
		var to_player: Vector3 = _player.global_position - global_position
		wanted = atan2(-to_player.x, -to_player.z)
		_look_yaw = wanted
	elif direction != Vector3.ZERO:
		wanted = atan2(-direction.x, -direction.z)
		_look_yaw = wanted
		_look_time = 0.0
	else:
		# Standing still, he looks around.
		_look_time += delta
		wanted = _look_yaw + sin(_look_time * 1.6) * 1.1
	rotation.y = lerp_angle(rotation.y, wanted, 1.0 - exp(-tuning.turn_speed * delta))


## Opens the door ahead and waits for it. He does not collide with doors, so he never jams.
func _wait_for_door(direction: Vector3) -> bool:
	if _waiting_door != null:
		if _waiting_door.is_blocking():
			# Somebody closed it meanwhile: he opens it again, or he would wait forever.
			if not _waiting_door.is_open:
				_waiting_door.open_for_manager()
			return true
		_waiting_door = null
	var origin: Vector3 = global_position + Vector3.UP
	var hit: Dictionary = _raycast(origin, origin + direction * tuning.door_reach, DOORS)
	if hit.is_empty():
		return false
	var leaf: Node = hit["collider"] as Node
	var door: Door = leaf.owner as Door
	if door == null:
		return false
	door.open_for_manager()
	_waiting_door = door
	return true


func _update_stuck(delta: float, wants_to_move: bool) -> void:
	if not wants_to_move or global_position.distance_to(_stuck_origin) > tuning.stuck_distance:
		_stuck_origin = global_position
		_stuck_time = 0.0
	else:
		_stuck_time += delta


func _advance_steps(distance: float) -> void:
	var chasing: bool = brain.state == ManagerBrain.State.CHASE
	var length: float = tuning.chase_step_distance if chasing else tuning.step_distance
	_stride += distance / length
	_step_left -= distance
	if _step_left > 0.0 or footsteps.is_empty():
		return
	_step_left = length
	_step_sound.stream = footsteps[_rng.randi_range(0, footsteps.size() - 1)]
	_step_sound.pitch_scale = _rng.randf_range(0.94, 1.04)
	_step_sound.play()


## Walls and glass muffle his steps and voice.
func _update_occlusion(delta: float) -> void:
	_occlusion_left -= delta
	if _occlusion_left > 0.0:
		return
	_occlusion_left = OCCLUSION_INTERVAL
	is_occluded = not _line_clear(eye_position(), _player.eye_position(), BLOCKS_BODY)
	for source: AudioStreamPlayer3D in [_step_sound, _voice]:
		source.volume_db = tuning.occluded_volume_db if is_occluded else 0.0
		source.attenuation_filter_cutoff_hz = tuning.occluded_cutoff_hz if is_occluded else 5000.0


func _update_voice(delta: float) -> void:
	_voice_left -= delta
	if _voice_left > 0.0:
		return
	match brain.state:
		ManagerBrain.State.CHASE:
			_say(chase_lines)
		ManagerBrain.State.SEARCH:
			_say(search_lines)
		ManagerBrain.State.INVESTIGATE:
			_say(noise_lines)
		_:
			_say(patrol_lines)


func _say(lines: Array[VoiceLine]) -> void:
	_voice_left = _rng.randf_range(tuning.voice_interval_min, tuning.voice_interval_max)
	if lines.is_empty():
		return
	var line: VoiceLine = lines[_rng.randi_range(0, lines.size() - 1)]
	_voice.stream = line.stream
	_voice.play()
	if _senses.player_distance <= tuning.subtitle_distance:
		spoke.emit(GameNames.current().fill(line.text))


func _can_catch() -> bool:
	if brain.state != ManagerBrain.State.CHASE:
		return false
	if _player.is_hidden():
		return brain.hiding_place_known and _senses.arrived \
				and _flat_distance(brain.target) <= tuning.catch_distance
	return _flat_distance(_player.global_position) <= tuning.catch_distance \
			and _line_clear(eye_position(), _player.eye_position(), BLOCKS_BODY)


func _speed() -> float:
	return Vector2(velocity.x, velocity.z).length()


func _flat_distance(point: Vector3) -> float:
	return Vector2(point.x - global_position.x, point.z - global_position.z).length()


func _line_clear(from: Vector3, to: Vector3, mask: int) -> bool:
	return _raycast(from, to, mask).is_empty()


func _raycast(from: Vector3, to: Vector3, mask: int) -> Dictionary:
	var query: PhysicsRayQueryParameters3D = PhysicsRayQueryParameters3D.create(from, to, mask)
	return get_world_3d().direct_space_state.intersect_ray(query)


func _set_present(present: bool) -> void:
	active = present
	visible = present
	_body.visible = present
	_collision.set_deferred(&"disabled", not present)


func _on_brain_state_changed(previous: ManagerBrain.State, current: ManagerBrain.State) -> void:
	match current:
		ManagerBrain.State.CHASE:
			_say(chase_lines)
		ManagerBrain.State.SEARCH:
			_say(search_lines)
		ManagerBrain.State.INVESTIGATE:
			_say(noise_lines)
	state_changed.emit(previous, current)
