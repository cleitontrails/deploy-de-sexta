class_name Coworker
extends Node3D
## A colleague as a hung process: frozen mid-gesture, barely trembling. Never moves or reacts.
## Once freed, a Companion or an Evacuee takes his place.

signal examined

@export var index: int = 0 ## Position in GameNames.coworkers.
@export var line: String = "{name} não responde."
@export var tremor_degrees: float = 0.7
@export var pose_fps: float = 11.0
@export_range(0.0, 1.0) var twitch_chance: float = 0.02 ## Per pose, of a stronger jolt.

var _clock: float = 0.0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()

@onready var _torso: Node3D = $Torso
@onready var _head: Node3D = $Torso/Head
@onready var _torso_rest: Vector3 = _torso.rotation_degrees
@onready var _head_rest: Vector3 = _head.rotation_degrees
@onready var _label: Interactable = $Interactable


func _ready() -> void:
	_rng.seed = index + 1
	_label.prompt = GameNames.current().fill(line.format({"name": display_name()}))
	_label.interacted.connect(func(_player: Player) -> void: examined.emit())


func display_name() -> String:
	return GameNames.current().coworkers[index]


## What is read up close from now on. The template uses the placeholders of GameNames.
func set_line(template: String) -> void:
	_label.prompt = GameNames.current().fill(template)


## Something else on his desk answers for him.
func silence() -> void:
	_label.enabled = false


## Leaves the chair empty.
func vanish() -> void:
	visible = false
	set_process(false)
	_label.enabled = false
	(get_node("Body/Shape") as CollisionShape3D).set_deferred(&"disabled", true)


func _process(delta: float) -> void:
	_clock += delta
	if _clock < 1.0 / pose_fps:
		return
	_clock = 0.0
	var reach: float = tremor_degrees * (5.0 if _rng.randf() < twitch_chance else 1.0)
	_torso.rotation_degrees = _torso_rest + _jitter(reach * 0.4)
	_head.rotation_degrees = _head_rest + _jitter(reach)


func _jitter(reach: float) -> Vector3:
	return Vector3(_rng.randf_range(-reach, reach), _rng.randf_range(-reach, reach),
			_rng.randf_range(-reach, reach))
