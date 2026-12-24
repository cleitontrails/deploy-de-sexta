class_name ManagerSenses
extends RefCounted
## What the Manager's body perceived in one physics step. Filled by the body, read by the brain.

var can_see_player: bool = false
var player_position: Vector3 = Vector3.ZERO
var player_distance: float = INF
var sight_range: float = 1.0
var too_close: bool = false
var flashlight_gave_away: bool = false ## Only visible because the flashlight is on.
var heard_noise: bool = false
var noise_position: Vector3 = Vector3.ZERO
var arrived: bool = false
var blocked: bool = false ## The body gave up reaching the current target.
