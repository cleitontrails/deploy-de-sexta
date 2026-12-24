class_name ManagerBody
extends Node3D
## The Manager's look. Moves in few poses per second, detached from the smooth physics body.

@export var glide_fps: float = 14.0
@export var stride_degrees: float = 27.0
@export var chase_lean_degrees: float = 13.0
@export var chase_arm_degrees: float = -72.0

var _pose_clock: float = 0.0
var _glide_clock: float = 0.0

@onready var _torso: Node3D = $Torso
@onready var _head: Node3D = $Torso/Head
@onready var _left_arm: Node3D = $Torso/LeftArm
@onready var _right_arm: Node3D = $Torso/RightArm
@onready var _left_leg: Node3D = $LeftLeg
@onready var _right_leg: Node3D = $RightLeg


func _ready() -> void:
	top_level = true


func snap_to(target: Transform3D) -> void:
	global_transform = target


## [param stride] grows by one for each footstep; [param chasing] stretches the arms forward.
func advance(delta: float, target: Transform3D, stride: float, moving: bool, chasing: bool,
		pose_fps: float) -> void:
	_glide_clock += delta
	if _glide_clock >= 1.0 / glide_fps:
		_glide_clock = 0.0
		global_transform = target
	_pose_clock += delta
	if _pose_clock < 1.0 / pose_fps:
		return
	_pose_clock = 0.0
	var swing: float = sin(stride * PI) * stride_degrees if moving else 0.0
	_left_leg.rotation_degrees.x = swing
	_right_leg.rotation_degrees.x = -swing
	_torso.rotation_degrees.x = -chase_lean_degrees if chasing else 0.0
	_torso.position.y = 1.02 + (absf(cos(stride * PI)) * 0.04 if moving else 0.0)
	_left_arm.rotation_degrees.x = -chase_arm_degrees if chasing else -swing * 0.7
	# The right arm always holds the phone up, lighting his face.
	_right_arm.rotation_degrees.x = -chase_arm_degrees if chasing else 58.0
	_head.rotation_degrees.z = sin(stride * PI * 0.5) * (9.0 if chasing else 5.0)
