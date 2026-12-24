class_name CompanionSenses
extends RefCounted
## What the rescued coworker knows in one physics step. Filled by the body, read by the brain.

var player_position: Vector3 = Vector3.ZERO
var player_distance: float = 0.0
var player_running: bool = false
var player_crouching: bool = false
var player_hidden: bool = false
var cover_approach: Vector3 = Vector3.ZERO ## Where to stand before getting under the desk.
var arrived: bool = false
