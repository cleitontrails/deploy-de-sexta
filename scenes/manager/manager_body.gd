class_name ManagerBody
extends Node3D
## The Manager's look. Moves in few poses per second, detached from the smooth physics body.

## STOOP bends down to look under a desk; REACH stretches a hand to a locker.
enum Pose { WALK, CHASE, REACH, STOOP }

const HIP: float = 1.02
const STOOPED_HIP: float = 0.46
const STOOP_BACK: float = 0.42 ## Steps back, so that the face stops at the edge of the desk.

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


## [param stride] grows by one for each footstep; a chase stretches the arms forward.
func advance(delta: float, target: Transform3D, stride: float, moving: bool, pose: Pose,
		pose_fps: float) -> void:
	var chasing: bool = pose == Pose.CHASE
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
	_left_leg.position.y = HIP
	_right_leg.position.y = HIP
	_left_leg.position.z = 0.0
	_right_leg.position.z = 0.0
	_torso.position.z = 0.0
	_head.rotation_degrees.x = 0.0
	_torso.position.y = HIP + (absf(cos(stride * PI)) * 0.04 if moving else 0.0)
	_left_arm.rotation_degrees.x = -chase_arm_degrees if chasing else -swing * 0.7
	# The right arm always holds the phone up, lighting his face.
	_right_arm.rotation_degrees.x = -chase_arm_degrees if chasing else 58.0
	_head.rotation_degrees.z = sin(stride * PI * 0.5) * (9.0 if chasing else 5.0)
	if pose == Pose.REACH:
		_left_arm.rotation_degrees.x = 84.0
		_torso.rotation_degrees.x = -9.0
	elif pose == Pose.STOOP:
		_stoop()


## One knee back, chest over the other, face at the height of the desk.
func _stoop() -> void:
	_left_leg.position.y = STOOPED_HIP
	_right_leg.position.y = STOOPED_HIP
	_left_leg.position.z = STOOP_BACK
	_right_leg.position.z = STOOP_BACK
	_left_leg.rotation_degrees.x = 62.0
	_right_leg.rotation_degrees.x = -64.0
	_torso.position.y = STOOPED_HIP
	_torso.position.z = STOOP_BACK
	_torso.rotation_degrees.x = -84.0
	_head.rotation_degrees.x = 74.0
	_head.rotation_degrees.z = 14.0
	_left_arm.rotation_degrees.x = 40.0
	_right_arm.rotation_degrees.x = 100.0
