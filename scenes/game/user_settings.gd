class_name UserSettings
extends RefCounted
## User preferences kept between sessions, in a ConfigFile. What the file lacks or has wrong falls
## back to the default.

const PATH: String = "user://settings.cfg"
const MIN_SENSITIVITY: float = 0.2
const MAX_SENSITIVITY: float = 3.0

var path: String = PATH
var mouse_sensitivity: float = 1.0
var volume: float = 1.0 ## 0..1, linear, on the Master bus.
var fullscreen: bool = false


func _init(at: String = PATH) -> void:
	path = at


func load_from_disk() -> void:
	var file: ConfigFile = ConfigFile.new()
	if file.load(path) != OK:
		return
	mouse_sensitivity = _number(file, "input", "mouse_sensitivity", mouse_sensitivity,
			MIN_SENSITIVITY, MAX_SENSITIVITY)
	volume = _number(file, "audio", "volume", volume, 0.0, 1.0)
	var stored: Variant = file.get_value("video", "fullscreen", fullscreen)
	if stored is bool:
		fullscreen = stored


func save_to_disk() -> void:
	var file: ConfigFile = ConfigFile.new()
	file.set_value("input", "mouse_sensitivity", mouse_sensitivity)
	file.set_value("audio", "volume", volume)
	file.set_value("video", "fullscreen", fullscreen)
	var error: Error = file.save(path)
	if error != OK:
		push_warning("Could not save settings: " + error_string(error))


func apply_volume() -> void:
	var master: int = AudioServer.get_bus_index(&"Master")
	AudioServer.set_bus_volume_linear(master, volume)
	AudioServer.set_bus_mute(master, volume <= 0.0)


func apply_window(window: Window) -> void:
	# A maximized window is still a window: stays as it is.
	if fullscreen != (window.mode == Window.MODE_FULLSCREEN):
		window.mode = Window.MODE_FULLSCREEN if fullscreen else Window.MODE_WINDOWED


func _number(file: ConfigFile, section: String, key: String, fallback: float, low: float,
		high: float) -> float:
	var stored: Variant = file.get_value(section, key, fallback)
	if not (stored is float or stored is int):
		return fallback
	var value: float = stored
	return clampf(value, low, high) if is_finite(value) else fallback
