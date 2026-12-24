class_name Roster
extends RefCounted
## Who has already been saved and what each one left behind. The order is free: any colleague may
## come first, and the player may leave with only the first one.

signal saved(who: Who)
signal help_changed(who: Who, help: Help)

## Same order as GameNames.coworkers.
enum Who { EXPENSES, MEETING, CONTRACT, DEPLOY }
## Each help is good for one use.
enum Help { NONE, READY, ACTIVE, USED }

## The three with a mission of their own; DEPLOY is freed by the rollback.
const OTHERS: Array[Who] = [Who.EXPENSES, Who.MEETING, Who.CONTRACT]

var order: Array[Who] = []

var _help: Dictionary[Who, Help] = {}


## The systems only answer after the rollback, which also frees the first one.
func is_online() -> bool:
	return order.has(Who.DEPLOY)


## False when it changes nothing: already saved, or the systems are still down.
func save(who: Who) -> bool:
	if order.has(who) or (who != Who.DEPLOY and not is_online()):
		return false
	order.append(who)
	if who != Who.DEPLOY:
		_set_help(who, Help.READY)
	saved.emit(who)
	return true


func is_saved(who: Who) -> bool:
	return order.has(who)


func count() -> int:
	return order.size()


func is_complete() -> bool:
	return count() == Who.size()


## 0 with only the first one saved, 3 with everybody.
func escalation() -> int:
	return maxi(0, count() - 1)


func missing() -> Array[Who]:
	return OTHERS.filter(func(who: Who) -> bool: return not is_saved(who))


func help(who: Who) -> Help:
	return _help.get(who, Help.NONE)


## READY -> ACTIVE, for the help that lasts.
func start_help(who: Who) -> bool:
	if help(who) != Help.READY:
		return false
	_set_help(who, Help.ACTIVE)
	return true


## True only once.
func use_help(who: Who) -> bool:
	if help(who) != Help.READY and help(who) != Help.ACTIVE:
		return false
	_set_help(who, Help.USED)
	return true


func copy() -> Roster:
	var other: Roster = Roster.new()
	other.order = order.duplicate()
	other._help = _help.duplicate()
	return other


## Takes the facts of the other one without announcing them again.
func restore(from: Roster) -> void:
	order = from.order.duplicate()
	_help = from._help.duplicate()


func _set_help(who: Who, value: Help) -> void:
	_help[who] = value
	help_changed.emit(who, value)
