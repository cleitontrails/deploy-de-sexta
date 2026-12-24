class_name ManagerTuning
extends Resource
## Every number of the Manager's behaviour. Edit resources/tuning/manager.tres.

@export_group("Speed")
@export var patrol_speed: float = 1.45
@export var investigate_speed: float = 2.1
@export var search_speed: float = 1.7
@export var chase_speed: float = 3.7
@export var acceleration: float = 9.0
@export var turn_speed: float = 7.0

@export_group("Vision")
@export var vision_range: float = 7.5
@export var chase_vision_range: float = 15.0
@export_range(0.0, 360.0) var vision_angle: float = 100.0
@export_range(0.0, 360.0) var chase_vision_angle: float = 200.0
@export var flashlight_range_factor: float = 1.6
@export var crouch_range_factor: float = 0.5
@export var lit_range_factor: float = 1.35 ## The player stands in the one bright room.
@export var proximity_range: float = 1.4 ## Notices the player even from behind.
@export var notice_time_near: float = 0.25
@export var notice_time_far: float = 1.3
@export var awareness_decay: float = 0.4
## From this doubt on he stops and stares, a warning before the chase.
@export_range(0.0, 1.0) var suspicion_level: float = 0.3
## From this doubt on, he understands that the player is getting into a hiding place.
@export_range(0.0, 1.0) var hiding_notice_level: float = 0.5

@export_group("Hearing")
@export_range(0.0, 1.0) var wall_noise_factor: float = 0.75

@export_group("Timing")
@export var arrival_wait: float = 1.6 ## Stands in the lit elevator before the first patrol.
@export var patrol_wait_min: float = 0.6
@export var patrol_wait_max: float = 2.6
@export var investigate_wait: float = 2.2
@export var chase_grace: float = 0.9 ## Still knows where the player is after losing sight.
@export var chase_timeout: float = 7.0
@export var search_duration: float = 13.0
@export var search_wait: float = 1.3
@export var search_radius: float = 9.0

@export_group("Inspection")
## Chance of looking inside a hiding place after losing the player near it.
@export_range(0.0, 1.0) var inspect_chance: float = 0.65
@export var inspect_radius: float = 6.0 ## Around the last place where he knew the player was.
@export var inspect_warning: float = 2.4 ## Stops and speaks before walking to it.
@export var inspect_speed: float = 1.3
@export var inspect_open_time: float = 1.2 ## Hand on the door, or bending down.
@export var inspect_look_time: float = 1.0 ## Looking into the empty place.
@export var inspect_timeout: float = 14.0

@export_group("Companion")
@export var companion_notice_time: float = 0.8 ## Of seeing somebody standing until he goes there.
@export var companion_interval: float = 4.0

@export_group("Patrol")
## Chance of preferring the point nearer the region the player is in.
@export_range(0.0, 1.0) var player_bias: float = 0.45
@export var patrol_memory: int = 2 ## How many recent points are not repeated.

@export_group("Body")
@export var catch_distance: float = 1.0
@export var arrive_distance: float = 0.6
@export var stuck_seconds: float = 1.2
@export var stuck_distance: float = 0.15
@export var door_reach: float = 1.3
@export var step_distance: float = 1.05
@export var chase_step_distance: float = 1.45
@export var pose_fps: float = 9.0 ## Low on purpose: stiff, stop-motion movement.

@export_group("Voice")
@export var voice_interval_min: float = 7.0
@export var voice_interval_max: float = 15.0
@export var subtitle_distance: float = 14.0
@export var occluded_volume_db: float = -9.0
@export var occluded_cutoff_hz: float = 900.0
