class_name Rescue
extends Node
## The mission in the level: wires the frozen coworker, the badge, the terminal and the freed
## companion to the facts kept by Mission.

signal message_requested(sender: String, text: String)
signal notice_requested(text: String)
signal noise_made(position: Vector3, radius: float)
signal checkpoint_reached

@export var tuning: SliceTuning
@export var covers: PackedVector3Array = PackedVector3Array()
@export var cover_yaws: PackedFloat32Array = PackedFloat32Array()
@export var coworker_path: NodePath
@export var terminal_path: NodePath

var mission: Mission = Mission.new()

var _player: Player
var _seed: int = 0

@onready var companion: Companion = $Companion
@onready var checkpoint: Marker3D = $Checkpoint
@onready var coworker: Coworker = get_node(coworker_path)
@onready var terminal: RollbackTerminal = get_node(terminal_path)


func _ready() -> void:
	companion.covers = covers
	companion.cover_yaws = cover_yaws
	companion.joined.connect(_on_companion_joined)
	coworker.examined.connect(_on_coworker_examined)
	terminal.completed.connect(_on_rollback_completed)
	terminal.message_requested.connect(notice_requested.emit)


func setup(player: Player, random_seed: int) -> void:
	_player = player
	_seed = random_seed


func take_badge() -> void:
	terminal.unlock()
	if mission.take_badge():
		notice_requested.emit("Crachá recuperado. Ele abre a sala de servidores e a saída.")


## Starting over from where the last colleague was freed: both side by side.
func restore(at: Marker3D = checkpoint) -> void:
	mission.restore_checkpoint()
	terminal.finish_silently()
	free_companion(at.to_global(Vector3(1.0, 0, 0.6)))


func free_companion(at: Vector3) -> void:
	coworker.vanish()
	companion.release(_player, at, _seed)


func _on_coworker_examined() -> void:
	if mission.find_coworker():
		notice_requested.emit("Preso num laço de {meetings}. Só o rollback do {deploy_system} solta.")
		message_requested.emit("Infra",
				"Rollback do {deploy_system} só na sala de servidores, perto do elevador. Faz barulho.")


func _on_rollback_completed(position: Vector3) -> void:
	if not mission.roll_back():
		return
	noise_made.emit(position, tuning.rollback_noise_radius)
	free_companion(checkpoint.global_position)
	message_requested.emit("{coworker_4}", "Voltei?! Tô na minha mesa. Vem me buscar. Não faz barulho.")
	checkpoint_reached.emit()


func _on_companion_joined() -> void:
	if mission.join():
		notice_requested.emit("{coworker_4} está com você. Saiam juntos.")
