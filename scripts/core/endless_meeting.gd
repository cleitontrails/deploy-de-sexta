class_name EndlessMeeting
extends RefCounted
## The meeting that never ends: it only does when everything that shows it is off, in any order.

const SWITCHES: int = 3

var off: Array[bool] = [false, false, false]


func switch_off(index: int, online: bool) -> bool:
	if not online or off[index]:
		return false
	off[index] = true
	return true


func remaining() -> int:
	return off.count(false)


func is_over() -> bool:
	return remaining() == 0
