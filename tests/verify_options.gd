extends TestCase
## Options (volume, window, sensitivity): take effect at once, survive a restart and tolerate a
## damaged file. And the objective, which shows up on the screen when it changes.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const PATH: String = "user://test_settings.cfg" ## Never the player's own file.

var _game: Game
var _options: OptionsMenu


func _run() -> void:
	_remove_file()
	_test_file()
	_test_damaged_file()
	_remove_file()
	await _test_from_title()
	await _test_after_restart()
	await _test_from_pause()
	_remove_file()
	UserSettings.new(PATH).apply_volume()
	UserSettings.new(PATH).apply_window(get_window())
	await _test_objective()


func _remove_file() -> void:
	if FileAccess.file_exists(PATH):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(PATH))


func _open() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 3
	_game.manager_enabled = false
	_game.settings = UserSettings.new(PATH)
	add_child(_game)
	await frames(5)
	_options = _game.get_node("Menus/Options") as OptionsMenu


func _close() -> void:
	_game.queue_free()
	await frames(3)


func _press(path: String) -> void:
	(_game.get_node("Menus/" + path) as Button).pressed.emit()
	await frames(2)


func _press_escape() -> void:
	var event: InputEventAction = InputEventAction.new()
	event.action = &"pause"
	event.pressed = true
	get_viewport().push_input(event)
	await frames(2)


func _slide(slider: String, value: float) -> void:
	(_options.get_node("Box/" + slider) as HSlider).value = value


func _master_volume() -> float:
	return AudioServer.get_bus_volume_linear(AudioServer.get_bus_index(&"Master"))


## Headless there is no window to look at: only the choice. Run it under xvfb for the real thing.
func _is_fullscreen() -> bool:
	if DisplayServer.get_name() == "headless":
		return _game.settings.fullscreen
	return get_window().mode == Window.MODE_FULLSCREEN


func _test_file() -> void:
	var settings: UserSettings = UserSettings.new(PATH)
	settings.load_from_disk()
	check(settings.volume == 1.0 and settings.mouse_sensitivity == 1.0 and not settings.fullscreen,
			"file: without one, the defaults")
	settings.volume = 0.35
	settings.mouse_sensitivity = 2.4
	settings.fullscreen = true
	settings.save_to_disk()
	var loaded: UserSettings = UserSettings.new(PATH)
	loaded.load_from_disk()
	check(is_equal_approx(loaded.volume, 0.35) and is_equal_approx(loaded.mouse_sensitivity, 2.4)
			and loaded.fullscreen, "file: comes back as it was saved")


func _test_damaged_file() -> void:
	var file: ConfigFile = ConfigFile.new()
	file.set_value("audio", "volume", -3)
	file.set_value("input", "mouse_sensitivity", "rápido")
	file.set_value("video", "fullscreen", 7)
	file.save(PATH)
	var settings: UserSettings = UserSettings.new(PATH)
	settings.load_from_disk()
	check(settings.volume == 0.0 and settings.mouse_sensitivity == 1.0 and not settings.fullscreen,
			"file: out of range is limited, the wrong type is ignored")
	file.set_value("audio", "volume", NAN)
	file.save(PATH)
	settings = UserSettings.new(PATH)
	settings.load_from_disk()
	check(settings.volume == 1.0, "file: not even a number that is not one gets through")
	var text: FileAccess = FileAccess.open(PATH, FileAccess.WRITE)
	text.store_string("[input]\nmouse_sensitivity=1.5\n")
	text.close()
	settings.load_from_disk()
	check(settings.mouse_sensitivity == 1.5 and settings.volume == 1.0,
			"file: the one from the previous version still works")


func _test_from_title() -> void:
	await _open()
	check(not _options.visible, "title: the options start closed")
	await _press("Title/Box/Options")
	check(_options.visible and not (_game.get_node("Menus/Title") as Control).visible,
			"title: they open in place of the menu")
	_slide("Volume", 0.5)
	check(is_equal_approx(_master_volume(), 0.5), "title: the volume changes at once")
	_slide("Volume", 0.0)
	check(AudioServer.is_bus_mute(AudioServer.get_bus_index(&"Master")), "title: zero is silence")
	_slide("Volume", 0.25)
	_slide("Sensitivity", 1.7)
	await _press("Options/Box/WindowMode")
	check(_is_fullscreen(), "title: fullscreen")
	await _press("Options/Box/WindowMode")
	check(not _is_fullscreen(), "title: and window again")
	await _press("Options/Box/WindowMode")
	await _press_escape()
	check(not _options.visible and _game.state == Game.State.TITLE
			and (_game.get_node("Menus/Title") as Control).visible, "title: Esc goes back to the menu")
	await _close()


func _test_after_restart() -> void:
	UserSettings.new(PATH).apply_volume()
	UserSettings.new(PATH).apply_window(get_window())
	await _open()
	check(is_equal_approx(_master_volume(), 0.25)
			and not AudioServer.is_bus_mute(AudioServer.get_bus_index(&"Master")),
			"restart: the volume is the saved one (%.2f)" % _master_volume())
	check(_is_fullscreen(), "restart: and so is fullscreen")
	_game.start_attempt()
	check(is_equal_approx(_game.level.player.mouse_sensitivity, 1.7), "restart: and the sensitivity")
	check((_options.get_node("Box/VolumeLabel") as Label).text == "Volume: 25%"
			and (_options.get_node("Box/Volume") as HSlider).value == 0.25
			and (_options.get_node("Box/WindowMode") as Button).text == "Tela: cheia",
			"restart: the menu shows what is set")
	await _close()


func _test_from_pause() -> void:
	await _open()
	_game.start_attempt()
	await frames(2)
	_game.pause()
	await _press("Pause/Box/Options")
	check(_options.visible and _game.state == Game.State.PAUSED, "pause: the options open")
	_slide("Sensitivity", 0.6)
	await _press_escape()
	check(not _options.visible and _game.state == Game.State.PAUSED
			and (_game.get_node("Menus/Pause") as Control).visible, "pause: Esc closes only the options")
	await _press_escape()
	check(_game.state == Game.State.PLAYING
			and is_equal_approx(_game.level.player.mouse_sensitivity, 0.6),
			"pause: the new sensitivity is already in use")
	await _close()


func _test_objective() -> void:
	await _open()
	_game.start_attempt()
	await frames(3)
	var hud: Hud = _game.get_node("Hud") as Hud
	var label: Label = hud.get_node("Objective") as Label
	var rescue: Rescue = _game.level.rescue
	check(label.visible and label.text.contains(GameNames.current().coworkers[3]),
			"objective: shown at the start (%s)" % label.text)
	check(await wait_until(func() -> bool: return not label.visible, hud.objective_seconds + 1.0),
			"objective: goes away by itself")
	rescue.take_badge()
	await frames(3)
	check(not label.visible, "objective: what does not change it shows nothing")
	var shown: Array[String] = []
	for advance: Callable in [rescue.mission.find_coworker, rescue.mission.roll_back, rescue.mission.join]:
		var before: String = label.text
		advance.call()
		await frames(3)
		if label.visible and label.text != before and not label.text.contains("{"):
			shown.append(label.text)
	check(shown.size() == 3, "objective: shown at each change %s" % [shown])
	_game.pause()
	await frames(int(hud.objective_seconds * 60.0) + 60)
	check(not label.visible, "objective: the pause has its own")
	_game.resume()
	await frames(3)
	check(label.visible, "objective: the pause does not use up its time")
	check(label.get_line_count() <= 2, "objective: fits")
	await _close()
