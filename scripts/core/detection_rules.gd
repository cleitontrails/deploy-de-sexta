class_name DetectionRules
extends RefCounted
## Pure rules for what the Manager can see and hear. No scene access:
## the caller does the raycasts and passes the results in.


static func sight_range(tuning: ManagerTuning, chasing: bool, flashlight_on: bool,
		crouching: bool, lit: bool = false) -> float:
	var reach: float = tuning.chase_vision_range if chasing else tuning.vision_range
	if flashlight_on:
		reach *= tuning.flashlight_range_factor
	if crouching:
		reach *= tuning.crouch_range_factor
	if lit:
		reach *= tuning.lit_range_factor
	return reach


## Vision cone on the horizontal plane.
static func in_cone(eye: Vector3, forward: Vector3, target: Vector3, angle_degrees: float) -> bool:
	var flat_forward: Vector2 = Vector2(forward.x, forward.z)
	var flat_target: Vector2 = Vector2(target.x - eye.x, target.z - eye.z)
	if flat_target.is_zero_approx() or flat_forward.is_zero_approx():
		return true
	return absf(flat_forward.angle_to(flat_target)) <= deg_to_rad(angle_degrees * 0.5)


## [param reachable] is false with glass in between: then being near does not count, only the cone.
static func can_see(tuning: ManagerTuning, eye: Vector3, forward: Vector3, target: Vector3,
		line_clear: bool, chasing: bool, flashlight_on: bool, crouching: bool,
		reachable: bool = true, lit: bool = false) -> bool:
	if not line_clear:
		return false
	var distance: float = eye.distance_to(target)
	if reachable and is_too_close(tuning, eye, target):
		return true
	if distance > sight_range(tuning, chasing, flashlight_on, crouching, lit):
		return false
	var angle: float = tuning.chase_vision_angle if chasing else tuning.vision_angle
	return in_cone(eye, forward, target, angle)


## Horizontal, so that the difference in height does not matter.
static func is_too_close(tuning: ManagerTuning, eye: Vector3, target: Vector3) -> bool:
	return Vector2(eye.x - target.x, eye.z - target.z).length() <= tuning.proximity_range


## Seconds of continuous sight needed to be sure of what he is seeing.
static func notice_time(tuning: ManagerTuning, distance: float, reach: float) -> float:
	var t: float = clampf(distance / maxf(reach, 0.01), 0.0, 1.0)
	return lerpf(tuning.notice_time_near, tuning.notice_time_far, t)


static func can_hear(tuning: ManagerTuning, listener: Vector3, source: Vector3, radius: float,
		occluded: bool) -> bool:
	if radius <= 0.0:
		return false
	var reach: float = radius * (tuning.wall_noise_factor if occluded else 1.0)
	return listener.distance_to(source) <= reach
