class_name CompanionBody
extends Node3D
## The rescued coworker's look: walks, bends over and curls up under a desk, in few poses a second.

const HIP: float = 0.88
const LOW_HIP: float = 0.52
const TUCKED_HIP: float = 0.17

@export var stride_degrees: float = 30.0
@export var glide_fps: float = 18.0

var _pose_clock: float = 0.0
var _glide_clock: float = 0.0

@onready var _torso: Node3D = $Torso
@onready var _head: Node3D = $Torso/Head
@onready var _arms: Array[Node3D] = [$Torso/LeftArm, $Torso/RightArm]
@onready var _legs: Array[Node3D] = [$LeftLeg, $RightLeg]
@onready var _shins: Array[Node3D] = [$LeftLeg/Shin, $RightLeg/Shin]


func _ready() -> void:
	top_level = true


func snap_to(target: Transform3D) -> void:
	global_transform = target


## [param stride] grows by one for each footstep; [param tuck] is 0..1, getting under the desk.
func advance(delta: float, target: Transform3D, stride: float, moving: bool, low: bool,
		tuck: float, pose_fps: float) -> void:
	_glide_clock += delta
	if _glide_clock >= 1.0 / glide_fps:
		_glide_clock = 0.0
		global_transform = target
	_pose_clock += delta
	if _pose_clock < 1.0 / pose_fps:
		return
	_pose_clock = 0.0
	var hip: float = lerpf(LOW_HIP if low else HIP, TUCKED_HIP, tuck)
	var thigh: float = lerpf(68.0 if low else 0.0, 88.0, tuck)
	var shin: float = lerpf(-112.0 if low else 0.0, -150.0, tuck)
	var swing: float = sin(stride * PI) * stride_degrees * (0.6 if low else 1.0) if moving else 0.0
	_torso.position.y = hip + (absf(cos(stride * PI)) * 0.035 if moving else 0.0)
	_torso.rotation_degrees.x = -lerpf(34.0 if low else 0.0, 66.0, tuck)
	_head.rotation_degrees = Vector3(lerpf(26.0 if low else 0.0, 50.0, tuck),
			sin(stride * PI * 0.5) * 14.0 if moving else 0.0, 0.0)
	for i: int in 2:
		var side: float = 1.0 if i == 0 else -1.0
		_legs[i].position.y = hip
		_legs[i].rotation_degrees.x = thigh + swing * side
		_shins[i].rotation_degrees.x = shin - absf(minf(0.0, swing * side)) * 0.8
		_arms[i].rotation_degrees.x = lerpf(22.0 if low else 0.0, 95.0, tuck) - swing * side * 0.8
