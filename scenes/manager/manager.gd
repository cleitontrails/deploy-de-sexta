class_name Manager
extends CharacterBody3D
## The Manager's body: collects senses, asks the brain and walks. The decisions are in ManagerBrain.

signal caught_player
signal spoke(text: String)
signal state_changed(previous: ManagerBrain.State, current: ManagerBrain.State)
## At each footstep, and when he appears. What reacts to his presence listens to this.
signal stepped(position: Vector3)
signal voiced(position: Vector3)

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
@export var inspect_lines: Array[VoiceLine] = []
## One for each colleague he loses after the first; from then on, he also says it on patrol.
@export var angry_lines: Array[VoiceLine] = []

var brain: ManagerBrain
var active: bool = false
var is_occluded: bool = true
## Set by the level: noise around the player that drowns his steps and voice.
var masking_db: float = 0.0
## The director's request, updated by the level.
var pull: TensionDirector.Pull = TensionDirector.Pull.FREE
var region_center: Vector3 = Vector3.ZERO
var companion: Companion
## Set by the level: the player stands in the one bright room.
var player_is_lit: bool = false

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
var _venting_left: float = 0.0 ## While the complaint about a rescue is still being heard.
var _occlusion_left: float = 0.0
var _look_time: float = 0.0
var _look_yaw: float = 0.0
var _doors: DoorOpener = DoorOpener.new()
var _spots: Array[HidingSpot] = []
var _companion_seen: float = 0.0
var _companion_rest: float = 0.0
var _calm: ManagerTuning ## Before any escalation.
var _furious: ManagerTuning
var _anger: int = 0

@onready var _agent: NavigationAgent3D = $Agent
@onready var _collision: CollisionShape3D = $Collision
@onready var _eyes: Marker3D = $Eyes
@onready var _body: ManagerBody = $Body
@onready var _step_sound: AudioStreamPlayer3D = $StepSound
@onready var _voice: AudioStreamPlayer3D = $Voice


func _ready() -> void:
	_set_present(false)


## Puts the Manager in the level. [param points] are the patrol points.
func activate(player: Player, points: PackedVector3Array, rng: RandomNumberGenerator,
		spots: Array[HidingSpot] = [], director: DirectorTuning = null) -> void:
	_player = player
	_rng = rng
	_spots = spots
	brain = ManagerBrain.new(tuning, PatrolPlanner.new(tuning, points, rng, director),
			global_position)
	var entrances: PackedVector3Array = PackedVector3Array()
	for spot: HidingSpot in spots:
		entrances.append(spot.entrance_position())
	brain.set_hiding_places(entrances)
	brain.state_changed.connect(_on_brain_state_changed)
	brain.inspect_step_changed.connect(_on_inspect_step_changed)
	_voice_left = 1.5
	_stuck_origin = global_position
	_look_yaw = rotation.y
	_set_present(true)
	_body.snap_to(global_transform)
	# A full second skips the pose clock: he appears already holding the phone.
	_body.advance(1.0, global_transform, 0.0, false, ManagerBody.Pose.WALK, tuning.pose_fps)
	stepped.emit(global_position)


## Worse for each colleague saved after the first. May be called before he arrives.
func escalate(level: int, escalation: EscalationTuning, director: DirectorTuning) -> void:
	if tuning != _furious:
		_calm = tuning
	_furious = escalation.manager(_calm, level)
	tuning = _furious
	_anger = level
	if brain != null:
		brain.retune(tuning, director)


## Complains about the last colleague he lost, loud enough for the whole floor.
func vent() -> void:
	if active and _anger > 0 and brain.state != ManagerBrain.State.CHASE:
		var line: VoiceLine = angry_lines[mini(_anger, angry_lines.size()) - 1]
		_say([line] as Array[VoiceLine], true)
		_venting_left = line.stream.get_length()


func guard(points: PackedInt32Array) -> void:
	if brain != null:
		brain.guard(points)


## Somebody calls him from far away. False when he is busy with the player.
func distract(point: Vector3, seconds: float) -> bool:
	return active and brain.distract(point, seconds)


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


## The director changed its mind: the patrol takes another direction now, not at the next stop.
func replan() -> void:
	if active:
		_senses.own_position = global_position
		_senses.region_center = region_center
		_senses.pull = pull
		brain.replan(_senses)


## Chasing, searching or looking inside a hiding place.
func is_hunting() -> bool:
	return active and brain.state in [ManagerBrain.State.CHASE, ManagerBrain.State.SEARCH,
			ManagerBrain.State.INSPECT]


func _physics_process(delta: float) -> void:
	if not active:
		return
	if NavigationServer3D.map_get_iteration_id(_agent.get_navigation_map()) == 0:
		return
	_update_senses()
	_update_companion_sense(delta)
	brain.tick(delta, _senses)
	_walk(delta)
	_update_occlusion(delta)
	_update_voice(delta)
	_body.advance(delta, global_transform, _stride, _speed() > 0.2, _pose(), tuning.pose_fps)
	if _can_catch():
		freeze()
		caught_player.emit()


func _update_senses() -> void:
	var chasing: bool = brain.state == ManagerBrain.State.CHASE
	var eye: Vector3 = eye_position()
	_senses.player_position = _player.global_position
	_senses.player_distance = eye.distance_to(_player.eye_position())
	_senses.sight_range = DetectionRules.sight_range(tuning, chasing, _player.battery.is_on,
			_player.is_crouching, player_is_lit)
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
					chasing, _player.battery.is_on, _player.is_crouching, reachable,
					player_is_lit):
				_senses.can_see_player = true
				_senses.flashlight_gave_away = _senses.player_distance > DetectionRules.sight_range(
						tuning, chasing, false, _player.is_crouching, player_is_lit)
				break
	_senses.own_position = global_position
	_senses.region_center = region_center
	_senses.pull = pull
	_senses.player_in_inspected_spot = brain.state == ManagerBrain.State.INSPECT \
			and brain.inspect_step == ManagerBrain.InspectStep.OPEN and _player.is_hidden() \
			and _player.hiding_spot() == _spots[brain.inspected_spot]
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


## Somebody standing in sight is worth a visit, but he is only after the player.
func _update_companion_sense(delta: float) -> void:
	_senses.saw_companion = false
	_companion_rest -= delta
	if companion == null or not companion.active or companion.is_low():
		_companion_seen = 0.0
		return
	if _companion_rest > 0.0:
		return
	var eye: Vector3 = eye_position()
	var point: Vector3 = companion.eye_position()
	if not DetectionRules.can_see(tuning, eye, -global_basis.z, point,
			_line_clear(eye, point, BLOCKS_SIGHT), false, false, false):
		_companion_seen = 0.0
		return
	_companion_seen += delta
	if _companion_seen >= tuning.companion_notice_time:
		_companion_seen = 0.0
		_companion_rest = tuning.companion_interval
		_senses.saw_companion = true
		_senses.companion_position = companion.global_position


func _walk(delta: float) -> void:
	if not _path_target.is_equal_approx(brain.target):
		_path_target = brain.target
		_agent.target_position = brain.target
	var direction: Vector3 = Vector3.ZERO
	if not brain.is_standing() and _flat_distance(brain.target) > tuning.arrive_distance \
			and not _agent.is_navigation_finished():
		direction = _agent.get_next_path_position() - global_position
		direction.y = 0.0
		direction = direction.normalized()
	# He does not collide with doors, so he never jams in one.
	if direction != Vector3.ZERO and _doors.is_blocked(self, direction, tuning.door_reach):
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
		ManagerBrain.State.INSPECT:
			return tuning.inspect_speed
	return tuning.patrol_speed


func _turn(delta: float, direction: Vector3) -> void:
	var wanted: float = rotation.y
	if _senses.can_see_player and (brain.state == ManagerBrain.State.CHASE or brain.is_suspicious()):
		var to_player: Vector3 = _player.global_position - global_position
		wanted = atan2(-to_player.x, -to_player.z)
		_look_yaw = wanted
	elif brain.state == ManagerBrain.State.INSPECT \
			and brain.inspect_step != ManagerBrain.InspectStep.WARN \
			and _flat_distance(_spots[brain.inspected_spot].entrance_position()) < 0.8:
		var to_spot: Vector3 = _spots[brain.inspected_spot].global_position - global_position
		wanted = atan2(-to_spot.x, -to_spot.z)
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
	stepped.emit(global_position)


## Walls and glass muffle his steps and voice.
func _update_occlusion(delta: float) -> void:
	_occlusion_left -= delta
	if _occlusion_left > 0.0:
		return
	_occlusion_left = OCCLUSION_INTERVAL
	is_occluded = not _line_clear(eye_position(), _player.eye_position(), BLOCKS_BODY)
	for source: AudioStreamPlayer3D in [_step_sound, _voice]:
		source.volume_db = masking_db + (tuning.occluded_volume_db if is_occluded else 0.0)
		source.attenuation_filter_cutoff_hz = tuning.occluded_cutoff_hz if is_occluded else 5000.0


func _update_voice(delta: float) -> void:
	_voice_left -= delta
	_venting_left -= delta
	if _voice_left > 0.0:
		return
	match brain.state:
		ManagerBrain.State.CHASE:
			_say(chase_lines)
		ManagerBrain.State.SEARCH:
			_say(search_lines)
		ManagerBrain.State.INVESTIGATE:
			_say(noise_lines)
		ManagerBrain.State.INSPECT:
			pass # Spoke when he stopped; now he listens.
		_:
			_say(patrol_lines + angry_lines.slice(0, _anger))


func _say(lines: Array[VoiceLine], from_afar: bool = false) -> void:
	_voice_left = _rng.randf_range(tuning.voice_interval_min, tuning.voice_interval_max)
	if lines.is_empty():
		return
	var line: VoiceLine = lines[_rng.randi_range(0, lines.size() - 1)]
	_voice.stream = line.stream
	_voice.play()
	voiced.emit(global_position)
	if from_afar or _senses.player_distance <= tuning.subtitle_distance:
		spoke.emit(GameNames.current().fill(line.text))


func _pose() -> ManagerBody.Pose:
	if brain.state == ManagerBrain.State.CHASE:
		return ManagerBody.Pose.CHASE
	if brain.state == ManagerBrain.State.INSPECT \
			and brain.inspect_step >= ManagerBrain.InspectStep.OPEN:
		return ManagerBody.Pose.STOOP if _spots[brain.inspected_spot].is_low() \
				else ManagerBody.Pose.REACH
	return ManagerBody.Pose.WALK


func _can_catch() -> bool:
	if brain.found_in_hiding:
		return true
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
			if _venting_left <= 0.0: # The chase and the warnings do cut it: they matter more.
				_say(noise_lines)
		ManagerBrain.State.INSPECT:
			_say(inspect_lines)
	state_changed.emit(previous, current)


func _on_inspect_step_changed(step: ManagerBrain.InspectStep) -> void:
	if step == ManagerBrain.InspectStep.OPEN:
		_spots[brain.inspected_spot].open_for_inspection()
