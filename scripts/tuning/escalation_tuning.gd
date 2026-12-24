class_name EscalationTuning
extends Resource
## How much worse the Manager gets for each colleague saved after the first one. With only the first
## one, everything is as in the base tunings. Edit resources/tuning/escalation.tres.

@export_group("Per colleague")
@export var relief_seconds: float = -3.0 ## Shorter rests.
@export var quiet_seconds: float = -1.0 ## Drawn closer sooner.
@export var inspect_chance: float = 0.1 ## Looks into hiding places more often.
@export var inspect_radius: float = 1.0
@export var patrol_speed: float = 0.1

@export_group("Limits")
@export var min_relief_seconds: float = 10.0
@export var min_quiet_seconds: float = 5.0
@export var max_inspect_chance: float = 0.95

@export_group("Voice")
@export var vent_delay: float = 4.0 ## From the rescue until he complains about it.


func director(base: DirectorTuning, level: int) -> DirectorTuning:
	var tuned: DirectorTuning = base.duplicate() as DirectorTuning
	tuned.relief_seconds = maxf(min_relief_seconds, base.relief_seconds + relief_seconds * level)
	tuned.quiet_seconds = maxf(min_quiet_seconds, base.quiet_seconds + quiet_seconds * level)
	return tuned


func manager(base: ManagerTuning, level: int) -> ManagerTuning:
	var tuned: ManagerTuning = base.duplicate() as ManagerTuning
	tuned.inspect_chance = minf(max_inspect_chance, base.inspect_chance + inspect_chance * level)
	tuned.inspect_radius = base.inspect_radius + inspect_radius * level
	tuned.patrol_speed = base.patrol_speed + patrol_speed * level
	return tuned
