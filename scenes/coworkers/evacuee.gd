class_name Evacuee
extends CharacterBody3D
## A saved colleague: walks by himself to the exit, waits there crouched and leaves when it opens.
## He has clocked out, so the Manager ignores him. No collision layer: never in anybody's way.

signal spoke(text: String)
signal arrived

enum State { AWAY, WALKING, WAITING, LEAVING }

@export var index: int = 0 ## Position in GameNames.coworkers.
@export var body_scene: PackedScene
@export var tuning: ColleagueTuning
@export var footsteps: Array[AudioStream] = []
@export var thanks: VoiceLine
@export var greeting: VoiceLine
@export var place_path: NodePath ## Where he waits, and which way he looks.
@export var stairs_path: NodePath

var state: State = State.AWAY

var _player: Player
var _body: CompanionBody
var _greeted: bool = false
var _doors: DoorOpener = DoorOpener.new()
var _stuck_origin: Vector3 = Vector3.ZERO
var _stuck_time: float = 0.0
var _stride: float = 0.0
var _step_left: float = 0.0
var _step_index: int = 0

@onready var place: Marker3D = get_node(place_path)
@onready var _stairs: Marker3D = get_node(stairs_path)
@onready var _agent: NavigationAgent3D = $Agent
@onready var _collision: CollisionShape3D = $Collision
@onready var _step_sound: AudioStreamPlayer3D = $StepSound
@onready var _voice: AudioStreamPlayer3D = $Voice


func _ready() -> void:
	_body = body_scene.instantiate() as CompanionBody
	add_child(_body)
	visible = false
	_body.visible = false
	_collision.set_deferred(&"disabled", true)


## Gets up beside the chair and starts walking.
func release(player: Player, at: Vector3) -> void:
	_appear(player, NavigationServer3D.map_get_closest_point(_agent.get_navigation_map(), at))
	state = State.WALKING
	_agent.target_position = place.global_position
	say(thanks, true)


## Already there, when an attempt starts over.
func put_in_place(player: Player) -> void:
	_appear(player, place.global_position)
	rotation.y = place.global_rotation.y
	_body.snap_to(global_transform)
	state = State.WAITING


## The door is open.
func leave() -> void:
	if state != State.AWAY:
		state = State.LEAVING
		_agent.target_position = _stairs.global_position


## The door closed before he got there.
func turn_back() -> void:
	if state == State.LEAVING:
		state = State.WALKING
		_agent.target_position = place.global_position


func freeze() -> void:
	set_physics_process(false)


func is_waiting() -> bool:
	return state == State.WAITING


func say(line: VoiceLine, from_afar: bool = false) -> void:
	_voice.stream = line.stream
	_voice.play()
	if from_afar or _flat(_player.global_position - global_position).length() <= tuning.greet_distance:
		spoke.emit(GameNames.current().fill("{coworker_%d}: %s" % [index + 1, line.text]))


func _appear(player: Player, at: Vector3) -> void:
	_player = player
	global_position = at
	_stuck_origin = at
	visible = true
	_body.visible = true
	_body.snap_to(global_transform)
	_collision.set_deferred(&"disabled", false)


func _physics_process(delta: float) -> void:
	if state == State.AWAY or NavigationServer3D.map_get_iteration_id(_agent.get_navigation_map()) == 0:
		return
	var before: Vector3 = global_position
	if state == State.WAITING:
		_wait(delta)
	else:
		_walk(delta)
	var walked: float = _flat(global_position - before).length()
	_advance_steps(walked)
	_body.advance(delta, global_transform, _stride, walked > 0.2 * delta, state == State.WAITING, 0.0,
			tuning.pose_fps)


func _wait(delta: float) -> void:
	rotation.y = lerp_angle(rotation.y, place.global_rotation.y, 1.0 - exp(-tuning.turn_speed * delta))
	if not _greeted and _flat(_player.global_position - global_position).length() <= tuning.greet_distance:
		_greeted = true
		say(greeting)


func _walk(delta: float) -> void:
	if _agent.is_navigation_finished():
		if state == State.WALKING:
			state = State.WAITING
			velocity = Vector3.ZERO
			arrived.emit()
		return
	var direction: Vector3 = _flat(_agent.get_next_path_position() - global_position).normalized()
	if direction != Vector3.ZERO and _doors.is_blocked(self, direction, tuning.door_reach):
		direction = Vector3.ZERO
	var flat: Vector3 = _flat(velocity).move_toward(direction * tuning.walk_speed,
			tuning.acceleration * delta)
	velocity = Vector3(flat.x, -2.0, flat.z)
	move_and_slide()
	if direction == Vector3.ZERO:
		_stuck_time = 0.0
		return
	rotation.y = lerp_angle(rotation.y, atan2(-direction.x, -direction.z),
			1.0 - exp(-tuning.turn_speed * delta))
	_update_stuck(delta)


func _update_stuck(delta: float) -> void:
	if global_position.distance_to(_stuck_origin) > tuning.stuck_distance:
		_stuck_origin = global_position
		_stuck_time = 0.0
		return
	_stuck_time += delta
	if _stuck_time >= tuning.stuck_seconds:
		_stuck_time = 0.0
		_agent.target_position = _agent.target_position # A new path from here.


func _advance_steps(distance: float) -> void:
	_stride += distance / tuning.step_distance
	_step_left -= distance
	if _step_left > 0.0 or footsteps.is_empty():
		return
	_step_left = tuning.step_distance
	_step_index = (_step_index + 1) % footsteps.size()
	_step_sound.stream = footsteps[_step_index]
	_step_sound.play()


func _flat(vector: Vector3) -> Vector3:
	return Vector3(vector.x, 0.0, vector.z)
