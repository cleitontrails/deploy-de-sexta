class_name MeetingPanel
extends Node3D
## Three switches for the two projectors and the big screen. With the last one, the largest light of
## that end of the floor goes out, loudly.

signal switched(position: Vector3)
signal ended(position: Vector3)
signal message_requested(text: String)

const LABELS: Array[String] = ["Desligar projetor 1", "Desligar projetor 2", "Desligar telão"]
const SCREEN: int = 2

@export var lens_paths: Array[NodePath] = []
@export var screen_path: NodePath
@export var light_path: NodePath
@export var text_paths: Array[NodePath] = []

var online: bool = false
var meeting: EndlessMeeting = EndlessMeeting.new()

@onready var _switches: Array[Interactable] = [$Switch1, $Switch2, $Switch3]
@onready var _lamps: Array[Node3D] = [$Lamp1, $Lamp2, $Lamp3]
@onready var _screen: Node3D = get_node(screen_path)
@onready var _light: OmniLight3D = get_node(light_path)
@onready var _full_energy: float = _light.light_energy
@onready var _click: AudioStreamPlayer3D = $Click
@onready var _power_down: AudioStreamPlayer3D = $PowerDown
@onready var _denied: AudioStreamPlayer3D = $Denied


func _ready() -> void:
	for i: int in _switches.size():
		_switches[i].prompt = LABELS[i]
		_switches[i].interacted.connect(_on_switch_used.bind(i))


func switch_position(index: int) -> Vector3:
	return _switches[index].global_position


func restore(off: Array[bool]) -> void:
	meeting.off = off.duplicate()
	_refresh()


func _on_switch_used(_player: Player, index: int) -> void:
	if not meeting.switch_off(index, online):
		_denied.play()
		message_requested.emit("{meetings} não deixa encerrar. Só depois do rollback do {deploy_system}.")
		return
	_refresh()
	if meeting.is_over():
		_power_down.play()
		ended.emit(global_position)
	else:
		_click.play()
		switched.emit(global_position)


func _refresh() -> void:
	for i: int in _switches.size():
		_switches[i].enabled = not meeting.off[i]
		_lamps[i].visible = not meeting.off[i]
	for i: int in lens_paths.size():
		(get_node(lens_paths[i]) as Node3D).visible = not meeting.off[i]
	var showing: bool = not meeting.off[SCREEN]
	_screen.visible = showing
	for path: NodePath in text_paths:
		(get_node(path) as Node3D).visible = showing
	_light.light_energy = _full_energy * meeting.remaining() / EndlessMeeting.SWITCHES
	_light.visible = not meeting.is_over()
