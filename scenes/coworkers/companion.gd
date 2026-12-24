class_name Companion
extends CharacterBody3D
## The rescued coworker's body: walks where CompanionBrain says. He has no collision layer, so he
## can never block the player nor the Manager; they still do not walk through walls or desks.

signal noise_made(position: Vector3, radius: float)
signal spoke(text: String)
signal joined
signal hidden_under_desk

@export var tuning: CompanionTuning
@export var footsteps: Array[AudioStream] = []
@export var join_lines: Array[VoiceLine] = []
@export var warn_lines: Array[VoiceLine] = []
@export var wait_lines: Array[VoiceLine] = []
@export var hide_lines: Array[VoiceLine] = []
@export var chat_lines: Array[VoiceLine] = []

var brain: CompanionBrain
var active: bool = false
## Places under the desks and which way he lies there (radians): along the desk, with the opening to
## his left.
var covers: PackedVector3Array = PackedVector3Array()
var cover_yaws: PackedFloat32Array = PackedFloat32Array()

var _player: Player
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _senses: CompanionSenses = CompanionSenses.new()
var _doors: DoorOpener = DoorOpener.new()
var _cover: int = -1
var _tuck: float = 0.0
var _tuck_from: Vector3 = Vector3.ZERO
var _path_target: Vector3 = Vector3.INF
var _stuck_origin: Vector3 = Vector3.ZERO
var _stuck_time: float = 0.0
var _stride: float = 0.0
var _step_left: float = 0.0
var _warn_left: float = 0.0
var _chat_left: float = 0.0

@onready var _agent: NavigationAgent3D = $Agent
@onready var _collision: CollisionShape3D = $Collision
@onready var _body: CompanionBody = $Body
@onready var _step_sound: AudioStreamPlayer3D = $StepSound
@onready var _voice: AudioStreamPlayer3D = $Voice


func _ready() -> void:
	visible = false
	_body.visible = false
	_collision.set_deferred(&"disabled", true)


## Stands up at the point and waits there for the player to come.
func release(player: Player, at: Vector3, random_seed: int) -> void:
	_player = player
	_rng.seed = random_seed
	brain = CompanionBrain.new(tuning)
	brain.state_changed.connect(_on_brain_state_changed)
	player.hid.connect(_on_player_hid)
	global_position = at
	_stuck_origin = at
	_chat_left = tuning.chat_interval
	active = true
	visible = true
	_body.visible = true
	_body.snap_to(global_transform)
	_collision.set_deferred(&"disabled", false)


func freeze() -> void:
	active = false
	velocity = Vector3.ZERO


func is_low() -> bool:
	return brain != null and brain.is_low(_player.is_crouching)


func is_under_desk() -> bool:
	return _tuck >= 1.0


func is_near(point: Vector3, distance: float) -> bool:
	return active and brain.state != CompanionBrain.State.IDLE \
			and _flat_distance(point) <= distance


func eye_position() -> Vector3:
	return global_position + Vector3.UP * (tuning.low_eyes if is_low() else tuning.stand_eyes)


## Called at the Manager's footsteps.
func manager_stepped(at: Vector3) -> void:
	if not active or brain.state == CompanionBrain.State.IDLE or _warn_left > 0.0:
		return
	if at.distance_to(global_position) <= tuning.warn_distance:
		_warn_left = tuning.warn_interval
		say(warn_lines)


## The subtitle normally needs the player nearby; [param from_afar] shows it anyway.
func say(lines: Array[VoiceLine], from_afar: bool = false) -> void:
	if lines.is_empty():
		return
	var line: VoiceLine = lines[_rng.randi_range(0, lines.size() - 1)]
	_voice.stream = line.stream
	_voice.play()
	_chat_left = maxf(_chat_left, tuning.chat_interval * 0.5)
	if from_afar or _flat_distance(_player.global_position) <= tuning.subtitle_distance:
		spoke.emit(GameNames.current().fill("{coworker_4}: " + line.text))


func _physics_process(delta: float) -> void:
	if not active:
		return
	if NavigationServer3D.map_get_iteration_id(_agent.get_navigation_map()) == 0:
		return
	_update_senses()
	brain.tick(_senses)
	var before: Vector3 = global_position
	if brain.state == CompanionBrain.State.HIDE and brain.under_cover:
		_slide(delta, 1.0)
	elif _tuck > 0.0:
		_slide(delta, 0.0)
	else:
		_walk(delta)
	var walked: float = Vector2(global_position.x - before.x, global_position.z - before.z).length()
	_advance_steps(walked)
	_body.advance(delta, global_transform, _stride, walked > 0.2 * delta, is_low(), _tuck,
			tuning.pose_fps)
	_warn_left -= delta
	_chat_left -= delta
	if _chat_left <= 0.0 and brain.state == CompanionBrain.State.FOLLOW and not is_low():
		_chat_left = tuning.chat_interval
		say(chat_lines)


func _update_senses() -> void:
	_senses.player_position = _player.global_position
	_senses.player_distance = _flat_distance(_player.global_position)
	_senses.player_running = _player.is_running
	_senses.player_crouching = _player.is_crouching
	_senses.player_hidden = _player.is_hidden()
	_senses.arrived = _path_target.is_equal_approx(brain.target) and _agent.is_navigation_finished()


func _walk(delta: float) -> void:
	if not _path_target.is_equal_approx(brain.target):
		# While following, the target moves every frame: a new path only when it matters.
		var following: bool = brain.state == CompanionBrain.State.FOLLOW
		if not following or _path_target.distance_to(brain.target) > 0.4:
			_path_target = brain.target
			_agent.target_position = brain.target
	var speed: float = brain.speed()
	var direction: Vector3 = Vector3.ZERO
	if speed > 0.0 and not _agent.is_navigation_finished():
		direction = _flat(_agent.get_next_path_position() - global_position).normalized()
	elif brain.state == CompanionBrain.State.FOLLOW \
			and _senses.player_distance < tuning.personal_space:
		direction = _flat(global_position - _player.global_position).normalized()
		speed = tuning.crouch_speed
	if direction != Vector3.ZERO and _doors.is_blocked(self, direction, tuning.door_reach):
		direction = Vector3.ZERO
	var flat: Vector3 = _flat(velocity).move_toward(direction * speed, tuning.acceleration * delta)
	velocity = Vector3(flat.x, -2.0, flat.z)
	move_and_slide()
	_turn(delta, direction)
	_update_stuck(delta, direction != Vector3.ZERO)


func _turn(delta: float, direction: Vector3) -> void:
	var facing: Vector3 = direction
	if facing == Vector3.ZERO:
		facing = _flat(_player.global_position - global_position)
	if facing.length() > 0.05:
		rotation.y = lerp_angle(rotation.y, atan2(-facing.x, -facing.z),
				1.0 - exp(-tuning.turn_speed * delta))


## In and out from under the desk, which is solid: the only moment he ignores collisions.
func _slide(delta: float, wanted: float) -> void:
	velocity = Vector3.ZERO
	if _cover < 0:
		return # No desk nearby: crouches right there.
	if _tuck == 0.0:
		_tuck_from = global_position
	_tuck = move_toward(_tuck, wanted, delta / tuning.tuck_seconds)
	global_position = _tuck_from.lerp(covers[_cover], _tuck)
	rotation.y = lerp_angle(rotation.y, cover_yaws[_cover], 1.0 - exp(-tuning.turn_speed * delta))
	if _tuck >= 1.0 and wanted >= 1.0 and not _collision.disabled:
		hidden_under_desk.emit()
	_collision.disabled = _tuck > 0.0


## The nearest desk, but not the one the player is using.
func _pick_cover() -> void:
	_cover = -1
	var best: float = tuning.cover_reach
	for i: int in covers.size():
		var distance: float = _flat_distance(covers[i])
		if distance < best and covers[i].distance_to(_player.global_position) > 1.3:
			best = distance
			_cover = i
	_senses.cover_approach = global_position
	if _cover >= 0:
		_senses.cover_approach = cover_approach(_cover)


## Where to stand before getting under a desk.
func cover_approach(cover: int) -> Vector3:
	var out: Vector3 = Basis(Vector3.UP, cover_yaws[cover]) * Vector3.LEFT
	return NavigationServer3D.map_get_closest_point(_agent.get_navigation_map(),
			covers[cover] + out * 1.0)


func _update_stuck(delta: float, wants_to_move: bool) -> void:
	if not wants_to_move or global_position.distance_to(_stuck_origin) > tuning.stuck_distance:
		_stuck_origin = global_position
		_stuck_time = 0.0
		return
	_stuck_time += delta
	if _stuck_time >= tuning.stuck_seconds:
		_stuck_time = 0.0
		_path_target = Vector3.INF


func _advance_steps(distance: float) -> void:
	var running: bool = brain.gait == CompanionBrain.Gait.RUN
	var length: float = tuning.run_step_distance if running else tuning.step_distance
	_stride += distance / length
	_step_left -= distance
	if _step_left > 0.0:
		return
	_step_left = length
	var radius: float = brain.noise_radius()
	if not footsteps.is_empty():
		_step_sound.stream = footsteps[_rng.randi_range(0, footsteps.size() - 1)]
		_step_sound.pitch_scale = _rng.randf_range(1.08, 1.22)
		_step_sound.volume_db = -24.0 if radius <= 0.0 else (-8.0 if running else -14.0)
		_step_sound.play()
	if radius > 0.0:
		noise_made.emit(global_position, radius)


func _flat(vector: Vector3) -> Vector3:
	return Vector3(vector.x, 0.0, vector.z)


func _flat_distance(point: Vector3) -> float:
	return _flat(point - global_position).length()


func _on_player_hid(_spot: HidingSpot) -> void:
	_pick_cover()


func _on_brain_state_changed(previous: CompanionBrain.State, current: CompanionBrain.State) -> void:
	match current:
		CompanionBrain.State.FOLLOW:
			if previous == CompanionBrain.State.IDLE:
				joined.emit()
				say(join_lines)
		CompanionBrain.State.WAIT:
			# He only stops when farther than the subtitles reach.
			say(wait_lines, true)
		CompanionBrain.State.HIDE:
			say(hide_lines)
