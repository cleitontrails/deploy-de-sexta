class_name ColleagueTuning
extends Resource
## The three optional rescues and what each colleague leaves behind.
## Edit resources/tuning/colleagues.tres.

@export_group("Expense report")
@export var attach_seconds: float = 3.0
@export var pantry_energy: float = 1.15 ## Of its lamp once the systems are back: no longer failing.

@export_group("Endless meeting")
@export var switch_noise: float = 9.0
@export var meeting_end_noise: float = 45.0 ## The last switch: most of the floor hears it.

@export_group("Contract")
@export var renewal_seconds: float = 18.0
@export var renewal_expiry: float = 1.5 ## A step left halfway is lost this many times faster.
@export var renewal_step_noise: float = 16.0 ## The totem reads each signed step aloud.

@export_group("Helps")
@export var spare_light_seconds: float = 60.0
@export var spare_light_energy: float = 1.7 ## Times the player's own flashlight.
@export var spare_light_range: float = 20.0
@export var spare_light_angle: float = 34.0
@export var distraction_seconds: float = 9.0 ## The Manager looks for who called him.
@export var door_hold_seconds: float = 8.0
@export var door_hold_window: float = 0.5 ## After crossing it, how long it still tries to close.

@export_group("Walking out")
@export var walk_speed: float = 2.6
@export var acceleration: float = 14.0
@export var turn_speed: float = 9.0
@export var step_distance: float = 1.25
@export var stuck_seconds: float = 0.7
@export var stuck_distance: float = 0.12
@export var door_reach: float = 1.1
@export var pose_fps: float = 11.0
@export var greet_distance: float = 4.0 ## By the exit, whoever waits speaks once.

@export var message_delay: float = 2.5 ## Of the message with the help, after getting up.

@export_group("Last stretch")
@export var guard_radius: float = 14.5 ## Around the exit: the patrol points he keeps to.
@export var lure_distance: float = 12.0 ## A noise farther than this from the exit pulls him away.
@export var opening_seconds: float = 22.0 ## And he takes this long to come back to it.
@export var exit_check_seconds: float = 3.0 ## With the last one saved, he checks the door first.
