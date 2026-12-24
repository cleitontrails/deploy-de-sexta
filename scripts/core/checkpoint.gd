class_name Checkpoint
extends RefCounted
## What survives a capture, from the moment the first coworker is freed. Taken again at each rescue.

var elapsed: float = 0.0
var battery: float = 1.0
var roster: Roster = Roster.new()
var last_saved: Roster.Who = Roster.Who.DEPLOY ## Starts over from there.
var has_receipt: bool = false
var switches_off: Array[bool] = [false, false, false]
var renewal: float = 0.0
var spare_light: float = 0.0
var taken: Array[StringName] = [] ## Items no longer on the floor.
var open_doors: Array[StringName] = []
