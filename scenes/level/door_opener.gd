class_name DoorOpener
extends RefCounted
## For whoever walks through doors without using a key: opens the one ahead and waits for it.

const DOORS: int = 8

var _waiting: Door


## True while the walker has to stand still.
func is_blocked(walker: Node3D, direction: Vector3, reach: float) -> bool:
	if _waiting != null:
		if _waiting.is_blocking():
			# Somebody closed it meanwhile: opens it again, or the wait would never end.
			if not _waiting.is_open:
				_waiting.open_by_itself()
			return true
		_waiting = null
	var origin: Vector3 = walker.global_position + Vector3.UP
	var query: PhysicsRayQueryParameters3D = PhysicsRayQueryParameters3D.create(origin,
			origin + direction * reach, DOORS)
	var hit: Dictionary = walker.get_world_3d().direct_space_state.intersect_ray(query)
	if hit.is_empty():
		return false
	var door: Door = (hit["collider"] as Node).owner as Door
	if door == null:
		return false
	door.open_by_itself()
	_waiting = door
	return true
