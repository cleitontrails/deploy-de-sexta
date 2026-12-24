class_name CompanionTuning
extends Resource
## Every number of the rescued coworker. Edit resources/tuning/companion.tres.

@export_group("Following")
@export var follow_start: float = 2.3 ## Starts walking when the player is farther than this.
@export var follow_stop: float = 1.5
@export var personal_space: float = 0.75 ## Closer than this he steps back.
@export var hurry_distance: float = 5.0 ## Farther than this he walks faster to catch up.
@export var lose_distance: float = 14.0 ## Stops and waits, crouched.
@export var rejoin_distance: float = 8.0
@export var join_distance: float = 3.5 ## To start following for the first time.

@export_group("Speed")
@export var walk_speed: float = 2.4
@export var hurry_speed: float = 3.1
@export var run_speed: float = 4.6
@export var crouch_speed: float = 1.5
@export var cover_speed: float = 2.4 ## Bent over, on the way to a desk.
@export var acceleration: float = 14.0
@export var turn_speed: float = 9.0

@export_group("Hiding")
@export var cover_reach: float = 12.0 ## Farther desks are not worth it: he crouches where he is.
@export var tuck_seconds: float = 0.6

@export_group("Noise radius")
@export var walk_noise: float = 1.8
@export var run_noise: float = 7.0

@export_group("Body")
@export var step_distance: float = 1.25
@export var run_step_distance: float = 1.8
@export var stuck_seconds: float = 0.7
@export var stuck_distance: float = 0.12
@export var door_reach: float = 1.1
@export var pose_fps: float = 11.0
@export var stand_eyes: float = 1.62
@export var low_eyes: float = 0.8

@export_group("Voice")
@export var warn_distance: float = 13.0 ## Tells the player when the Manager is this near.
@export var warn_interval: float = 28.0
@export var chat_interval: float = 38.0
@export var subtitle_distance: float = 9.0
