class_name TestCase
extends Node
## Base for the verification scenes: counts checks, prints the result and quits with 0 or 1.
## Waits are counted in physics frames, never in wall-clock time.

var _passed: int = 0
var _failed: int = 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	await _run()
	print("%s: %d passed, %d failed" % [name, _passed, _failed])
	get_tree().quit(1 if _failed > 0 else 0)


## Overridden by each test.
func _run() -> void:
	pass


func check(condition: bool, label: String) -> void:
	if condition:
		_passed += 1
		print("  ok    " + label)
	else:
		_failed += 1
		printerr("  FALHOU " + label)


func frames(count: int) -> void:
	for i: int in count:
		await get_tree().physics_frame


## Skips to the last leg of the rescue: badge taken, coworker free and beside the player.
func free_companion(level: Office) -> void:
	level.player.has_badge = true
	level.rescue.restore()
	level.rescue.companion.global_position = level.player.global_position + Vector3(-0.9, 0, 0.6)
	await frames(2)


## Steps physics until the condition holds or the simulated time runs out.
func wait_until(condition: Callable, seconds: float) -> bool:
	for i: int in int(seconds * Engine.physics_ticks_per_second):
		if condition.call():
			return true
		await get_tree().physics_frame
	return condition.call()
