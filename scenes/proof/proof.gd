extends Node3D
## Technical proof scene: a dark room lit only by the player's flashlight.


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"ui_cancel"):
		get_tree().quit()
