class_name UserSettings
extends RefCounted
## User preferences kept between sessions.

const PATH: String = "user://settings.cfg"
const MIN_SENSITIVITY: float = 0.2
const MAX_SENSITIVITY: float = 3.0

var mouse_sensitivity: float = 1.0


func load_from_disk() -> void:
	var file: ConfigFile = ConfigFile.new()
	if file.load(PATH) != OK:
		return
	var stored: Variant = file.get_value("input", "mouse_sensitivity", 1.0)
	if stored is float:
		var value: float = stored
		mouse_sensitivity = clampf(value, MIN_SENSITIVITY, MAX_SENSITIVITY)


func save_to_disk() -> void:
	var file: ConfigFile = ConfigFile.new()
	file.set_value("input", "mouse_sensitivity", mouse_sensitivity)
	var error: Error = file.save(PATH)
	if error != OK:
		push_warning("Could not save settings: " + error_string(error))
