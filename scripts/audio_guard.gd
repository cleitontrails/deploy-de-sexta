extends Node
## Autoload. Works around a crash of the engine's audio thread (signal 11, use after free in
## AudioServer::_mix_step): https://github.com/godotengine/godot/issues/124217
##
## When a sound changes volume or position, the main thread swaps its bus details and frees the old
## ones two frames later, without checking whether the audio thread is still reading them. Taking the
## audio lock once per frame waits for the mix in progress to end, so nothing it holds is ever freed
## under it. An autoload because every scene that plays sound needs it: game, tests and tools.
##
## Remove it when the engine is updated to a version with that issue closed.


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS


func _process(_delta: float) -> void:
	AudioServer.lock()
	AudioServer.unlock()
