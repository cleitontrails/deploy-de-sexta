class_name Office
extends Node3D
## The slice's floor. Connects the pieces: noises reach the Manager, his footsteps drive lamps,
## balloons and the tension director, and the clock decides when he arrives.

signal message_received(sender: String, text: String)
signal notice_requested(text: String)
signal subtitle_requested(text: String)
signal phone_vibrated
signal checkpoint_reached
signal player_caught(reason: ManagerBrain.Reason)
signal player_escaped

const SILENT_DB: float = -60.0

@export var tuning: SliceTuning = preload("res://resources/tuning/slice.tres")
@export var director_tuning: DirectorTuning = preload("res://resources/tuning/director.tres")

var elapsed: float = 0.0
## 0..1: how close and how dangerous the Manager is. Drives the HUD's danger effect.
var tension: float = 0.0
var manager_arrived: bool = false
var director: TensionDirector

var _running: bool = false
var _manager_enabled: bool = true
var _arrival_time: float = 0.0
var _announced: bool = false
var _intro_sent: int = 0
var _heartbeat_left: float = 0.0
var _in_server_room: bool = false
var _pending_noise: Vector3 = Vector3.INF
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _lamps: Array[FluorescentLamp] = []
var _balloons: Array[Sway] = []

@onready var _names: GameNames = GameNames.current()
@onready var player: Player = $Player
@onready var manager: Manager = $Manager
@onready var exit_door: ExitDoor = $ExitDoor
@onready var badge: Pickup = $Navigation/ManagerRoomProps/Badge
@onready var rescue: Rescue = $Rescue
@onready var _elevator: Elevator = $Elevator
@onready var _entry: Marker3D = $ManagerEntry
@onready var _title_view: Marker3D = $TitleView
@onready var _server_room: Area3D = $ServerRoom
@onready var _heartbeat: AudioStreamPlayer = $Heartbeat
@onready var _chase_loop: AudioStreamPlayer = $ChaseLoop
@onready var _phone: AudioStreamPlayer = $Phone
@onready var _vibration: AudioStreamPlayer = $Vibration
@onready var _spotted: AudioStreamPlayer = $Spotted


func _ready() -> void:
	director = TensionDirector.new(director_tuning)
	director.phase_changed.connect(_on_director_phase_changed)
	for node: Node in find_children("*", "FluorescentLamp"):
		_lamps.append(node as FluorescentLamp)
	for node: Node in find_children("*", "Sway"):
		_balloons.append(node as Sway)
	for node: Node in $Doors.get_children():
		(node as Door).noise_made.connect(manager.hear)
		(node as Door).message_requested.connect(notice_requested.emit)
	player.noise_made.connect(manager.hear)
	player.hid.connect(_on_player_hid)
	player.left_hiding.connect(manager.notice_leaving)
	exit_door.companion = rescue.companion
	exit_door.noise_made.connect(manager.hear)
	exit_door.message_requested.connect(notice_requested.emit)
	exit_door.player_escaped.connect(_on_player_escaped)
	badge.collected.connect(_on_badge_collected)
	manager.companion = rescue.companion
	manager.spoke.connect(subtitle_requested.emit)
	manager.stepped.connect(_on_manager_stepped)
	manager.stepped.connect(rescue.companion.manager_stepped)
	manager.voiced.connect(_on_manager_voiced)
	manager.state_changed.connect(_on_manager_state_changed)
	manager.caught_player.connect(_on_manager_caught_player)
	rescue.companion.noise_made.connect(manager.hear)
	rescue.companion.spoke.connect(subtitle_requested.emit)
	rescue.message_requested.connect(_send)
	rescue.notice_requested.connect(
			func(text: String) -> void: notice_requested.emit(_names.fill(text)))
	rescue.noise_made.connect(_on_rollback_noise)
	rescue.checkpoint_reached.connect(checkpoint_reached.emit)
	_server_room.body_entered.connect(func(_body: Node3D) -> void: _set_in_server_room(true))
	_server_room.body_exited.connect(func(_body: Node3D) -> void: _set_in_server_room(false))


## Starts an attempt. After the first one the wait for the Manager is shorter.
func begin(first_attempt: bool, random_seed: int, manager_enabled: bool = true) -> void:
	_rng.seed = random_seed
	_manager_enabled = manager_enabled
	_arrival_time = tuning.arrival_delay if first_attempt else tuning.retry_arrival_delay
	_intro_sent = 0 if first_attempt else 1
	exit_door.reader_online = not manager_enabled
	exit_door.needs_approval = manager_enabled
	rescue.setup(player, random_seed)
	_running = true
	player.controls_enabled = true
	player.make_camera_current()


## Starts over with the coworker already free, beside the player, and the Manager far away.
func begin_at_checkpoint(checkpoint: Checkpoint, random_seed: int,
		manager_enabled: bool = true) -> void:
	begin(false, random_seed, manager_enabled)
	_intro_sent = 2
	elapsed = checkpoint.elapsed
	player.global_position = rescue.checkpoint.global_position
	player.rotation.y = rescue.checkpoint.global_rotation.y
	player.reset_physics_interpolation()
	player.has_badge = true
	player.battery.restore(maxf(checkpoint.battery, player.tuning.battery_pickup_ratio))
	badge.queue_free()
	rescue.restore()
	exit_door.reader_online = true
	if manager_enabled:
		summon_manager(_far_from(player.global_position), _rng.randf() * TAU)
		director.begin_relief()


func make_checkpoint() -> Checkpoint:
	var checkpoint: Checkpoint = Checkpoint.new()
	checkpoint.elapsed = elapsed
	checkpoint.battery = player.battery.ratio
	return checkpoint


func stop() -> void:
	_running = false
	player.controls_enabled = false
	manager.freeze()
	rescue.companion.freeze()


## Skips the wait; used by the tests and by the screenshot tool.
func summon_manager(at: Vector3 = Vector3.INF, yaw: float = 0.0) -> void:
	_announced = true
	manager_arrived = true
	exit_door.reader_online = true
	manager.global_position = _entry.global_position if at == Vector3.INF else at
	manager.rotation.y = yaw
	manager.region_center = director.region_of(player.global_position)
	manager.activate(player, patrol_positions(), _rng, hiding_spots(), director_tuning)
	if _pending_noise != Vector3.INF:
		manager.hear(_pending_noise, tuning.rollback_noise_radius * 2.0)
		_pending_noise = Vector3.INF


func patrol_positions() -> PackedVector3Array:
	var positions: PackedVector3Array = PackedVector3Array()
	for node: Node in $PatrolPoints.get_children():
		positions.append((node as Marker3D).global_position)
	return positions


func hiding_spots() -> Array[HidingSpot]:
	var spots: Array[HidingSpot] = []
	for node: Node in find_children("*", "HidingSpot"):
		spots.append(node as HidingSpot)
	return spots


func title_view() -> Transform3D:
	return _title_view.global_transform


func _physics_process(delta: float) -> void:
	if not _running:
		return
	elapsed += delta
	_update_messages()
	_update_arrival()
	_update_tension(delta)


func _update_messages() -> void:
	if _intro_sent == 0 and elapsed >= tuning.intro_message_delay:
		_intro_sent = 1
		_send("CI/CD", "Deploy do {deploy_system} FALHOU. {coworker_4} travou na mesa dele, no meio do andar.")
	elif _intro_sent == 1 and elapsed >= tuning.intro_message_delay + tuning.message_seconds + 1.0:
		_intro_sent = 2
		_send("Portaria", "Saída e servidores: só com crachá. O seu ficou na sala do {manager}, junto ao telão.")


func _update_arrival() -> void:
	if not _manager_enabled or manager_arrived:
		return
	if not _announced and elapsed >= _arrival_time:
		_announced = true
		_arrival_time = elapsed + tuning.elevator_lead
		_send("{meetings}", "{manager} convocou você. Agora.")
		_elevator.announce()
	elif _announced and elapsed >= _arrival_time:
		_elevator.open()
		summon_manager()


func _send(sender: String, text: String) -> void:
	_phone.play()
	message_received.emit(_names.fill(sender), _names.fill(text))


func _update_tension(delta: float) -> void:
	var distance: float = INF
	var chasing: bool = false
	if manager.active:
		distance = manager.global_position.distance_to(player.global_position)
		chasing = manager.brain.state == ManagerBrain.State.CHASE
	var nearness: float = clampf(1.0 - distance / tuning.tension_distance, 0.0, 1.0)
	if manager.active and manager.is_occluded:
		nearness *= tuning.occluded_tension_factor
	if _in_server_room:
		nearness *= tuning.server_tension_factor
	if manager.active:
		_consult_director(delta, nearness)
	var wanted: float = maxf(nearness, tuning.chase_tension) if chasing else nearness
	var rate: float = tuning.tension_rise_per_second if wanted > tension \
			else tuning.tension_fall_per_second
	tension = move_toward(tension, wanted, delta * rate)
	player.interference = clampf(
			tuning.flashlight_interference - distance / tuning.flicker_distance, 0.0, 1.0)

	_heartbeat_left -= delta
	if tension > 0.08 and _heartbeat_left <= 0.0:
		_heartbeat_left = lerpf(tuning.heartbeat_slow, tuning.heartbeat_fast, tension)
		_heartbeat.volume_db = lerpf(-24.0, 0.0, tension)
		_heartbeat.play()
	var loop_db: float = -9.0 if chasing else SILENT_DB
	_chase_loop.volume_db = move_toward(_chase_loop.volume_db, loop_db,
			delta * (120.0 if chasing else 22.0))
	if chasing and not _chase_loop.playing:
		_chase_loop.play()
	elif not chasing and _chase_loop.volume_db <= SILENT_DB and _chase_loop.playing:
		_chase_loop.stop()


## The Manager only learns a region and a direction from here, never a position.
func _consult_director(delta: float, nearness: float) -> void:
	director.tick(delta, nearness, manager.is_hunting())
	manager.region_center = director.region_of(player.global_position)
	var pull: TensionDirector.Pull = director.pull()
	if pull != manager.pull:
		manager.pull = pull
		if pull != TensionDirector.Pull.FREE:
			manager.replan()


func _far_from(point: Vector3) -> Vector3:
	var options: Array[Vector3] = []
	var farthest: Vector3 = _entry.global_position
	for position_: Vector3 in patrol_positions():
		if position_.distance_to(point) >= tuning.checkpoint_min_distance:
			options.append(position_)
		if position_.distance_to(point) > farthest.distance_to(point):
			farthest = position_
	return (options[_rng.randi_range(0, options.size() - 1)] if not options.is_empty()
			else farthest) + Vector3.UP * 0.02


func _set_in_server_room(inside: bool) -> void:
	_in_server_room = inside
	manager.masking_db = tuning.server_mask_db if inside else 0.0


## A sign for the player, if it reaches them.
func _give_sign(at: Vector3, reach: float) -> void:
	var muffled: bool = manager.is_occluded or _in_server_room
	if at.distance_to(player.global_position) \
			<= reach * (director_tuning.muffled_factor if muffled else 1.0):
		director.notice_sign()


## Lamps and balloons answer to each step he takes, before he is in sight.
func _on_manager_stepped(at: Vector3) -> void:
	_give_sign(at, director_tuning.step_sign_distance)
	for lamp: FluorescentLamp in _lamps:
		lamp.interference = clampf(tuning.lamp_interference
				- lamp.global_position.distance_to(at) / tuning.flicker_distance, 0.0, 1.0)
	for balloons: Sway in _balloons:
		var gap: float = Vector2(balloons.global_position.x - at.x,
				balloons.global_position.z - at.z).length()
		if gap < tuning.balloon_distance:
			balloons.disturb(1.2 - gap / tuning.balloon_distance)


func _on_manager_voiced(at: Vector3) -> void:
	_give_sign(at, director_tuning.voice_sign_distance)


func _on_director_phase_changed(_previous: TensionDirector.Phase,
		_current: TensionDirector.Phase) -> void:
	manager.pull = director.pull()
	manager.replan()


func _on_player_hid(spot: HidingSpot) -> void:
	manager.notice_hiding(spot.entrance_position())


func _on_badge_collected(_kind: Pickup.Kind) -> void:
	rescue.take_badge()
	if not _announced:
		_arrival_time = minf(_arrival_time, maxf(tuning.arrival_after_badge, elapsed + 1.0))


## If he is not here yet, the noise brings him.
func _on_rollback_noise(at: Vector3, radius: float) -> void:
	if manager.active:
		manager.hear(at, radius)
	elif _manager_enabled:
		_pending_noise = at
		if not _announced:
			_arrival_time = minf(_arrival_time, elapsed + 1.0)


func _on_manager_state_changed(previous: ManagerBrain.State, current: ManagerBrain.State) -> void:
	if current == ManagerBrain.State.CHASE:
		_spotted.play()
	elif current == ManagerBrain.State.SEARCH and previous == ManagerBrain.State.CHASE:
		_vibration.play()
		phone_vibrated.emit()


func _on_manager_caught_player() -> void:
	stop()
	_heartbeat.stop()
	_chase_loop.stop()
	manager.face_player()
	player_caught.emit(manager.brain.reason)


func _on_player_escaped() -> void:
	# The body of a caught player may still slide into the escape zone.
	if not _running or not rescue.mission.escape():
		return
	stop()
	_chase_loop.stop()
	player_escaped.emit()
