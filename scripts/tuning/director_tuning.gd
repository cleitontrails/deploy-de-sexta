class_name DirectorTuning
extends Resource
## How the tension director alternates pressure and rest. Edit resources/tuning/director.tres.

@export_group("Signs")
## Metres at which a footstep or a line of his tells the player that he is around.
@export var step_sign_distance: float = 14.0
@export var voice_sign_distance: float = 22.0
@export_range(0.0, 1.0) var muffled_factor: float = 0.7 ## Behind walls signs carry less.
@export_range(0.0, 1.0) var sign_nearness: float = 0.3 ## Heartbeat and lamps already tell.

@export_group("Build")
@export var quiet_seconds: float = 9.0 ## Without a sign for this long, he is drawn closer.

@export_group("Peak")
@export var stress_seconds: float = 16.0 ## At arm's length, seconds until the peak.
@export var stress_decay: float = 0.04
@export var hunt_stress_per_second: float = 0.5

@export_group("Relief")
@export var relief_seconds: float = 20.0 ## He keeps away for at least this long after a peak.

@export_group("Regions")
@export var region_size: float = 12.0 ## All the director knows about where the player is.
@export var closer_radius: float = 13.0
@export var away_radius: float = 20.0
