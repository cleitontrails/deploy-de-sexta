class_name Office
extends Node3D
## The slice's floor. Connects the pieces: noises reach the Manager, his distance drives
## lamps, heartbeat and tension, and the clock decides when he arrives.

signal message_received(sender: String, text: String)
signal notice_requested(text: String)
signal subtitle_requested(text: String)
signal player_caught(reason: ManagerBrain.Reason)
signal player_escaped

const SILENT_DB: float = -60.0

@export var tuning: SliceTuning = preload("res://resources/tuning/slice.tres")

var elapsed: float = 0.0
## 0..1: how close and how dangerous the Manager is. Drives the HUD's danger effect.
var tension: float = 0.0
var manager_arrived: bool = false

var _running: bool = false
var _manager_enabled: bool = true
var _arrival_time: float = 0.0
var _announced: bool = false
var _intro_sent: int = 0
var _heartbeat_left: float = 0.0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _lamps: Array[FluorescentLamp] = []

@onready var _names: GameNames = GameNames.current()
@onready var player: Player = $Player
@onready var manager: Manager = $Manager
@onready var exit_door: ExitDoor = $ExitDoor
@onready var badge: Pickup = $Navigation/ManagerRoomProps/Badge
@onready var _elevator: Elevator = $Elevator
@onready var _entry: Marker3D = $ManagerEntry
@onready var _title_view: Marker3D = $TitleView
@onready var _heartbeat: AudioStreamPlayer = $Heartbeat
@onready var _chase_loop: AudioStreamPlayer = $ChaseLoop
@onready var _phone: AudioStreamPlayer = $Phone
@onready var _spotted: AudioStreamPlayer = $Spotted


func _ready() -> void:
	for node: Node in find_children("*", "FluorescentLamp"):
		_lamps.append(node as FluorescentLamp)
	for node: Node in $Doors.get_children():
		(node as Door).noise_made.connect(manager.hear)
	player.noise_made.connect(manager.hear)
	player.hid.connect(_on_player_hid)
	player.left_hiding.connect(manager.notice_leaving)
	exit_door.noise_made.connect(manager.hear)
	exit_door.message_requested.connect(notice_requested.emit)
	exit_door.player_escaped.connect(_on_player_escaped)
	badge.collected.connect(_on_badge_collected)
	manager.spoke.connect(subtitle_requested.emit)
	manager.state_changed.connect(_on_manager_state_changed)
	manager.caught_player.connect(_on_manager_caught_player)


## Starts an attempt. After the first one the wait for the Manager is shorter.
func begin(first_attempt: bool, random_seed: int, manager_enabled: bool = true) -> void:
	_rng.seed = random_seed
	_manager_enabled = manager_enabled
	_arrival_time = tuning.arrival_delay if first_attempt else tuning.retry_arrival_delay
	_intro_sent = 0 if first_attempt else 1
	exit_door.reader_online = not manager_enabled
	exit_door.needs_approval = manager_enabled
	_running = true
	player.controls_enabled = true
	player.make_camera_current()


func stop() -> void:
	_running = false
	player.controls_enabled = false
	manager.freeze()


## Skips the wait; used by the tests and by the screenshot tool.
func summon_manager(at: Vector3 = Vector3.INF, yaw: float = 0.0) -> void:
	_announced = true
	manager_arrived = true
	exit_door.reader_online = true
	manager.global_position = _entry.global_position if at == Vector3.INF else at
	manager.rotation.y = yaw
	manager.activate(player, patrol_positions(), _rng)


func patrol_positions() -> PackedVector3Array:
	var positions: PackedVector3Array = PackedVector3Array()
	for node: Node in $PatrolPoints.get_children():
		positions.append((node as Marker3D).global_position)
	return positions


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
		_send("CI/CD", "Deploy do {deploy_system} FALHOU em produção. Rollback só segunda. Vai pra casa.")
	elif _intro_sent == 1 and elapsed >= tuning.intro_message_delay + tuning.message_seconds + 1.0:
		_intro_sent = 2
		_send("Portaria", "A saída só abre com crachá. O seu ficou na sala do {manager}, ao lado do telão.")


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
	var wanted: float = maxf(nearness, tuning.chase_tension) if chasing else nearness
	var rate: float = tuning.tension_rise_per_second if wanted > tension \
			else tuning.tension_fall_per_second
	tension = move_toward(tension, wanted, delta * rate)

	player.interference = clampf(
			tuning.flashlight_interference - distance / tuning.flicker_distance, 0.0, 1.0)
	for lamp: FluorescentLamp in _lamps:
		var gap: float = INF
		if manager.active:
			gap = lamp.global_position.distance_to(manager.global_position)
		lamp.interference = clampf(
				tuning.lamp_interference - gap / tuning.flicker_distance, 0.0, 1.0)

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


func _on_player_hid(spot: HidingSpot) -> void:
	manager.notice_hiding(spot.entrance_position())


func _on_badge_collected(_kind: Pickup.Kind) -> void:
	notice_requested.emit("Crachá recuperado. A saída fica na outra ponta do corredor.")
	if not _announced:
		_arrival_time = minf(_arrival_time, maxf(tuning.arrival_after_badge, elapsed + 1.0))


func _on_manager_state_changed(_previous: ManagerBrain.State, current: ManagerBrain.State) -> void:
	if current == ManagerBrain.State.CHASE:
		_spotted.play()


func _on_manager_caught_player() -> void:
	stop()
	_heartbeat.stop()
	_chase_loop.stop()
	manager.face_player()
	player_caught.emit(manager.brain.reason)


func _on_player_escaped() -> void:
	# The body of a caught player may still slide into the escape zone.
	if not _running:
		return
	stop()
	_chase_loop.stop()
	player_escaped.emit()
