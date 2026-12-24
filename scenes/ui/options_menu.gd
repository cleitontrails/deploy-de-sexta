class_name OptionsMenu
extends Control
## Volume, window and mouse, reached from the title and from the pause. Changes are heard and seen
## at once, and saved on the way out.

signal closed

var _settings: UserSettings

@onready var _volume: HSlider = $Box/Volume
@onready var _volume_label: Label = $Box/VolumeLabel
@onready var _sensitivity: HSlider = $Box/Sensitivity
@onready var _sensitivity_label: Label = $Box/SensitivityLabel
@onready var _window: Button = $Box/WindowMode
@onready var _back: Button = $Box/Back


func _ready() -> void:
	visible = false
	_sensitivity.min_value = UserSettings.MIN_SENSITIVITY
	_sensitivity.max_value = UserSettings.MAX_SENSITIVITY
	_volume.value_changed.connect(_on_volume_changed)
	_sensitivity.value_changed.connect(_on_sensitivity_changed)
	_window.pressed.connect(_on_window_pressed)
	_back.pressed.connect(close)


func setup(settings: UserSettings) -> void:
	_settings = settings
	_volume.set_value_no_signal(settings.volume)
	_sensitivity.set_value_no_signal(settings.mouse_sensitivity)
	settings.apply_volume()
	settings.apply_window(get_window())
	_refresh()


func open() -> void:
	visible = true
	_volume.grab_focus()


func close() -> void:
	if not visible:
		return
	_settings.save_to_disk()
	visible = false
	closed.emit()


func _refresh() -> void:
	_volume_label.text = "Volume: %d%%" % roundi(_settings.volume * 100.0)
	_sensitivity_label.text = "Sensibilidade do mouse: %.1f" % _settings.mouse_sensitivity
	_window.text = "Tela: %s" % ("cheia" if _settings.fullscreen else "janela")


func _on_volume_changed(value: float) -> void:
	_settings.volume = value
	_settings.apply_volume()
	_refresh()


func _on_sensitivity_changed(value: float) -> void:
	_settings.mouse_sensitivity = value
	_refresh()


func _on_window_pressed() -> void:
	_settings.fullscreen = not _settings.fullscreen
	_settings.apply_window(get_window())
	_refresh()
