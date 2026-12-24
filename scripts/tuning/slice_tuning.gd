class_name SliceTuning
extends Resource
## Pacing of the slice as a whole. Edit resources/tuning/slice.tres.

@export_group("Pacing")
@export var arrival_delay: float = 75.0 ## Seconds without the Manager on the first attempt.
@export var arrival_after_badge: float = 60.0 ## With the badge in hand he can arrive this early.
@export var retry_arrival_delay: float = 20.0
@export var elevator_lead: float = 4.0 ## From the phone message until he steps out.
@export var intro_message_delay: float = 2.0
@export var message_seconds: float = 7.0

@export_group("Exit")
@export var exit_unlock_seconds: float = 8.0 ## Minimum, even if the Manager is already there.
@export var exit_open_delay: float = 5.0 ## From the Manager's visit until the door opens.
@export var exit_noise_radius: float = 90.0 ## The whole floor, even through walls.
@export var exit_noise_interval: float = 2.0

@export var exit_companion_distance: float = 5.0 ## The reader wants both of them there.

@export_group("Rescue")
@export var rollback_seconds: float = 20.0 ## Holding the key, with the back to the door.
@export var rollback_noise_radius: float = 60.0
@export var server_mask_db: float = -14.0 ## How much the racks drown his steps and voice.
@export_range(0.0, 1.0) var server_tension_factor: float = 0.45 ## And the heartbeat's warning.
@export var checkpoint_min_distance: float = 22.0 ## From the Manager when starting over.

@export_group("Omens")
@export var balloon_distance: float = 6.5 ## His footsteps swing the balloons this near.

@export_group("Tension")
@export var flicker_distance: float = 8.0
@export var tension_distance: float = 13.0
@export_range(0.0, 1.0) var occluded_tension_factor: float = 0.6 ## With a wall between them.
@export_range(0.0, 1.0) var chase_tension: float = 0.75 ## Minimum during a chase.
@export var tension_rise_per_second: float = 1.5
@export var tension_fall_per_second: float = 0.35
## Interference at distance zero; above 1, it is already total before he gets there.
@export var flashlight_interference: float = 1.2
@export var lamp_interference: float = 1.25
@export var heartbeat_slow: float = 1.25
@export var heartbeat_fast: float = 0.42

@export_group("Capture")
@export var capture_look_seconds: float = 0.9
