class_name FluorescentLamp
extends Node3D
## Office lamp. Flickers when faulty and, whatever its condition, when the Manager is near.

enum Condition { STEADY, FAULTY, DEAD }

const STEPS_PER_SECOND: float = 14.0

@export var condition: Condition = Condition.STEADY
@export var energy: float = 1.1
@export var tube_glow: float = 2.2
@export_flags_3d_render var lit_layers: int = 0xFFFFF
@export_range(0.0, 1.0) var fault_chance: float = 0.05 ## Per step, of starting a flicker.
@export var random_seed: int = 0

## 0..1, set by the level according to the Manager's distance.
var interference: float = 0.0

var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _clock: float = 0.0
var _burst: int = 0
var _tube_material: ShaderMaterial

@onready var _light: OmniLight3D = $Light
@onready var _tube: MeshInstance3D = $Tube
@onready var _hum: AudioStreamPlayer3D = $Hum
@onready var _crackle: AudioStreamPlayer3D = $Crackle


func _ready() -> void:
	_rng.seed = random_seed
	_light.light_cull_mask = lit_layers
	_tube_material = _tube.get_active_material(0).duplicate() as ShaderMaterial
	_tube.material_override = _tube_material
	if condition == Condition.DEAD:
		_hum.stop()
	_apply(0.0 if condition == Condition.DEAD else 1.0)


## Steady from now on.
func repair(new_energy: float) -> void:
	condition = Condition.STEADY
	energy = new_energy
	_burst = 0
	_apply(1.0)


func _process(delta: float) -> void:
	_clock += delta
	if _clock < 1.0 / STEPS_PER_SECOND:
		return
	_clock = fmod(_clock, 1.0 / STEPS_PER_SECOND)
	_step()


func _step() -> void:
	if condition == Condition.DEAD:
		# Even dead tubes spark when he walks under them.
		var spark: bool = interference > 0.55 and _rng.randf() < interference * 0.22
		_apply(_rng.randf_range(0.15, 0.5) if spark else 0.0)
		if spark:
			_play_crackle()
		return
	var chance: float = interference * 0.45
	if condition == Condition.FAULTY:
		chance = maxf(chance, fault_chance)
	if _burst <= 0 and _rng.randf() < chance:
		_burst = _rng.randi_range(2, 7)
		_play_crackle()
	if _burst > 0:
		_burst -= 1
		_apply(_rng.randf_range(0.0, 0.9) if _rng.randf() < 0.6 else 0.0)
	else:
		_apply(1.0)


func _play_crackle() -> void:
	if not _crackle.playing:
		_crackle.pitch_scale = _rng.randf_range(0.85, 1.2)
		_crackle.play()


func _apply(level: float) -> void:
	_light.light_energy = energy * level
	_light.visible = level > 0.01
	_tube_material.set_shader_parameter(&"emission_energy", tube_glow * level)
