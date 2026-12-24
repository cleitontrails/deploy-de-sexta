class_name Mission
extends RefCounted
## The rescue, as facts. The order is suggested, not forced: whoever takes the badge before
## finding the coworker loses nothing.

signal advanced(step: Step)

enum Step { FIND, BADGE, SERVERS, FETCH, EXIT, DONE }

const OBJECTIVES: Dictionary[Step, String] = {
	Step.FIND: "Ache {coworker_4} na mesa dele, no meio do andar.",
	Step.BADGE: "Pegue seu crachá na sala do {manager}, ao lado do telão.",
	Step.SERVERS: "Faça o rollback do {deploy_system} na sala de servidores, perto do elevador.",
	Step.FETCH: "Volte à mesa de {coworker_4}.",
	Step.EXIT: "Leve {coworker_4} até a saída, na outra ponta do corredor.",
	Step.DONE: "Vá para casa.",
}

var found: bool = false
var has_badge: bool = false
var rolled_back: bool = false
var joined: bool = false
var escaped: bool = false


func step() -> Step:
	if escaped:
		return Step.DONE
	if joined:
		return Step.EXIT
	if rolled_back:
		return Step.FETCH
	if not found:
		return Step.FIND
	return Step.SERVERS if has_badge else Step.BADGE


func objective() -> String:
	return OBJECTIVES[step()]


## Each returns true only the first time.
func find_coworker() -> bool:
	return _mark(&"found")


func take_badge() -> bool:
	return _mark(&"has_badge")


func roll_back() -> bool:
	return has_badge and _mark(&"rolled_back")


func join() -> bool:
	return rolled_back and _mark(&"joined")


func escape() -> bool:
	return joined and _mark(&"escaped")


## From the moment the coworker is free, a capture starts over from there.
func has_checkpoint() -> bool:
	return rolled_back and not escaped


func restore_checkpoint() -> void:
	found = true
	has_badge = true
	rolled_back = true
	joined = true
	advanced.emit(step())


func _mark(fact: StringName) -> bool:
	if get(fact):
		return false
	set(fact, true)
	advanced.emit(step())
	return true
