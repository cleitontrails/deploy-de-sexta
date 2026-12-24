class_name PlayerTuning
extends Resource
## Every player number that affects balance. Edit resources/tuning/player.tres.

@export_group("Movement")
@export var walk_speed: float = 2.3
@export var run_speed: float = 4.5
@export var crouch_speed: float = 1.15
@export var acceleration: float = 14.0
@export var gravity: float = 18.0

@export_group("Body")
@export var stand_height: float = 1.7
@export var crouch_height: float = 0.95
@export var eye_offset: float = 0.12 ## Distance from the top of the body to the eyes.
@export var crouch_blend_speed: float = 9.0

@export_group("Stamina")
@export var stamina_seconds: float = 4.5
@export var stamina_regen_per_second: float = 0.55
@export var stamina_regen_delay: float = 1.0
@export_range(0.0, 1.0) var stamina_recover_ratio: float = 0.35

@export_group("Flashlight")
@export var battery_seconds: float = 170.0
@export_range(0.0, 1.0) var battery_low_ratio: float = 0.2
@export_range(0.0, 1.0) var battery_pickup_ratio: float = 0.5
@export var flashlight_energy: float = 3.4

@export_group("Noise radius")
@export var walk_noise: float = 2.2
@export var run_noise: float = 9.5
@export var crouch_noise: float = 0.0
@export var hide_noise: float = 2.0
@export var leave_noise: float = 7.0 ## Getting out of a hiding place without crouching.

@export_group("Steps")
@export var step_distance: float = 1.35 ## Metres between two footsteps.
@export var run_step_distance: float = 1.9
@export var head_bob: float = 0.035

@export_group("Look")
@export var pitch_limit_degrees: float = 80.0
@export var radians_per_pixel: float = 0.0025 ## Multiplied by the user's sensitivity.
