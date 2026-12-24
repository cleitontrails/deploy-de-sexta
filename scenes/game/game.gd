class_name Game
extends Node
## Flow of the slice: title, play, pause, capture and end. Owns the current level.

signal state_changed(current: State)

enum State { TITLE, PLAYING, PAUSED, CAUGHT, ESCAPED }

const REASONS: Dictionary[ManagerBrain.Reason, String] = {
	ManagerBrain.Reason.NONE: "{manager} encontrou você.",
	ManagerBrain.Reason.SIGHT: "{manager} viu você no campo de visão dele.",
	ManagerBrain.Reason.FLASHLIGHT: "A luz da lanterna entregou você de longe.",
	ManagerBrain.Reason.NOISE: "{manager} ouviu um barulho e veio conferir.",
	ManagerBrain.Reason.PROXIMITY: "Você passou perto demais dele.",
	ManagerBrain.Reason.HIDING: "{manager} viu você entrar no esconderijo.",
	ManagerBrain.Reason.COMPANION: "{manager} viu {coworker_4} em pé e veio conferir.",
	ManagerBrain.Reason.INSPECTION: "{manager} perdeu você ali perto e revistou o esconderijo.",
}

@export var level_scene: PackedScene
@export var tuning: SliceTuning
## 0 draws a different seed for each attempt; any other value makes patrols reproducible.
@export var random_seed: int = 0
@export var manager_enabled: bool = true

var state: State = State.TITLE
var level: Office
var settings: UserSettings = UserSettings.new()
## Seconds played since the title, captures included. The level's clock goes back with each one.
var play_time: float = 0.0

var _attempts: int = 0
var _shown_step: Mission.Step = Mission.Step.FIND
var _checkpoint: Checkpoint
var _restart_locked: float = 0.0

@onready var _world: Node = $World
@onready var _hud: Hud = $Hud
@onready var _post: ShaderMaterial = ($Post/Filter as ColorRect).material as ShaderMaterial
@onready var _title_camera: Camera3D = $TitleCamera
@onready var _title: Control = $Menus/Title
@onready var _pause: Control = $Menus/Pause
@onready var _caught: Control = $Menus/Caught
@onready var _escaped: Control = $Menus/Escaped
@onready var _retry: Button = $Menus/Caught/Box/Retry
@onready var _reason: Label = $Menus/Caught/Reason
@onready var _objective: Label = $Menus/Pause/Objective
@onready var _escaped_time: Label = $Menus/Escaped/Time
@onready var _escaped_heading: Label = $Menus/Escaped/Heading
@onready var _escaped_line: Label = $Menus/Escaped/Line
@onready var _escaped_summary: Label = $Menus/Escaped/Summary
@onready var _pause_colleagues: Label = $Menus/Pause/Colleagues
@onready var _options: OptionsMenu = $Menus/Options
@onready var _caught_sound: AudioStreamPlayer = $CaughtSound


func _ready() -> void:
	settings.load_from_disk()
	for node: Node in $Menus.find_children("*", "Label"):
		(node as Label).text = GameNames.current().fill((node as Label).text)
	_options.setup(settings)
	_options.closed.connect(_on_options_closed)
	($Menus/Title/Box/Options as Button).pressed.connect(_open_options)
	($Menus/Pause/Box/Options as Button).pressed.connect(_open_options)
	($Menus/Title/Box/Start as Button).pressed.connect(start_attempt)
	($Menus/Title/Box/Quit as Button).pressed.connect(_quit)
	($Menus/Pause/Box/Resume as Button).pressed.connect(resume)
	($Menus/Pause/Box/Quit as Button).pressed.connect(_quit)
	($Menus/Caught/Box/Retry as Button).pressed.connect(_on_retry_pressed)
	($Menus/Escaped/Box/Again as Button).pressed.connect(show_title)
	($Menus/Escaped/Box/Quit as Button).pressed.connect(_quit)
	show_title()


func _process(delta: float) -> void:
	_restart_locked = maxf(0.0, _restart_locked - delta)
	var danger: float = 0.0
	if state == State.PLAYING:
		_hud.update_player(level.player)
		_hud.update_items(level.colleagues, level.player)
		danger = level.tension * 0.8
	elif state == State.CAUGHT:
		danger = 1.0
	_post.set_shader_parameter(&"danger", danger)


func _physics_process(delta: float) -> void:
	if state == State.PLAYING:
		play_time += delta


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT and state == State.PLAYING:
		pause()
	elif what == NOTIFICATION_WM_CLOSE_REQUEST:
		settings.save_to_disk()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"pause"):
		if _options.visible:
			_options.close()
			get_viewport().set_input_as_handled()
			return
		match state:
			State.PLAYING:
				pause()
			State.PAUSED:
				resume()
		get_viewport().set_input_as_handled()
	elif event.is_action_pressed(&"interact") and state == State.CAUGHT:
		get_viewport().set_input_as_handled()
		_on_retry_pressed()


func show_title() -> void:
	_attempts = 0
	play_time = 0.0
	_checkpoint = null
	_load_level()
	_title_camera.global_transform = level.title_view()
	_title_camera.make_current()
	_change_state(State.TITLE)
	($Menus/Title/Box/Start as Button).grab_focus()


func start_attempt() -> void:
	# The title already shows a fresh level.
	if state != State.TITLE:
		_load_level()
	var attempt_seed: int = random_seed if random_seed != 0 else int(randi()) + 1
	level.player.mouse_sensitivity = settings.mouse_sensitivity
	if _checkpoint != null:
		level.begin_at_checkpoint(_checkpoint, attempt_seed, manager_enabled)
	else:
		level.begin(_attempts == 0, attempt_seed, manager_enabled)
	_attempts += 1
	_hud.reset()
	_shown_step = level.rescue.mission.step()
	_show_objective()
	_change_state(State.PLAYING)


func pause() -> void:
	_objective.text = _objective_text()
	_pause_colleagues.text = _colleagues_text()
	_change_state(State.PAUSED)
	($Menus/Pause/Box/Resume as Button).grab_focus()


func resume() -> void:
	level.player.mouse_sensitivity = settings.mouse_sensitivity
	_change_state(State.PLAYING)


func _load_level() -> void:
	if level != null:
		_world.remove_child(level)
		level.queue_free()
	level = level_scene.instantiate() as Office
	level.tuning = tuning
	_world.add_child(level)
	level.message_received.connect(_on_message_received)
	level.notice_requested.connect(_hud.show_notice)
	level.subtitle_requested.connect(_hud.show_subtitle)
	level.phone_vibrated.connect(_hud.shake)
	level.rescue.mission.advanced.connect(_on_mission_advanced)
	level.checkpoint_reached.connect(_on_checkpoint_reached)
	level.player_caught.connect(_on_player_caught)
	level.player_escaped.connect(_on_player_escaped)


func _change_state(next: State) -> void:
	state = next
	_world.process_mode = Node.PROCESS_MODE_DISABLED if next == State.PAUSED \
			else Node.PROCESS_MODE_INHERIT
	_title.visible = next == State.TITLE
	_pause.visible = next == State.PAUSED
	_caught.visible = next == State.CAUGHT
	_escaped.visible = next == State.ESCAPED
	_hud.process_mode = _world.process_mode
	_hud.visible = next == State.PLAYING or next == State.PAUSED
	if next == State.PAUSED:
		_hud.hide_objective()
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if next == State.PLAYING \
			else Input.MOUSE_MODE_VISIBLE
	state_changed.emit(next)


func _quit() -> void:
	settings.save_to_disk()
	get_tree().quit()


func _on_message_received(sender: String, text: String) -> void:
	_hud.show_message(sender, text, tuning.message_seconds)


func _objective_text() -> String:
	var step: Mission.Step = level.rescue.mission.step()
	return GameNames.current().fill(level.colleagues.objective() if step == Mission.Step.EXIT
			else level.rescue.mission.objective())


## Empty until the systems are back: before that there is nothing to do for them.
func _colleagues_text() -> String:
	if not level.colleagues.roster.is_online():
		return ""
	var lines: PackedStringArray = PackedStringArray()
	for who: Roster.Who in Roster.OTHERS:
		lines.append(level.colleagues.status(who))
	return GameNames.current().fill("\n".join(lines))


## A colleague saved: what is left to do changes too.
func _on_checkpoint_reached() -> void:
	_checkpoint = level.make_checkpoint()
	if level.rescue.mission.step() == Mission.Step.EXIT:
		_show_objective()


func _show_objective() -> void:
	_hud.show_objective(_objective_text())


## Not every fact changes what to do next: the badge taken early does not.
func _on_mission_advanced(step: Mission.Step) -> void:
	if state != State.PLAYING or step == _shown_step or step == Mission.Step.DONE:
		return
	_shown_step = step
	_show_objective()


func _on_player_caught(reason: ManagerBrain.Reason) -> void:
	_caught_sound.play()
	level.player.battery.turn_off()
	level.player.look_at_point(level.manager.eye_position())
	_reason.text = GameNames.current().fill(REASONS[reason])
	_retry.text = GameNames.current().fill(_retry_text())
	_restart_locked = tuning.capture_look_seconds
	_change_state(State.CAUGHT)
	_retry.grab_focus()


func _retry_text() -> String:
	if _checkpoint == null:
		return "[E] Tentar de novo"
	return "[E] Voltar até {coworker_4}" if _checkpoint.last_saved == Roster.Who.DEPLOY \
			else "[E] Voltar ao último resgate"


func _on_retry_pressed() -> void:
	if state == State.CAUGHT and _restart_locked <= 0.0:
		start_attempt()


func _on_player_escaped() -> void:
	var roster: Roster = level.colleagues.roster
	var names: GameNames = GameNames.current()
	_escaped_heading.text = Endings.heading(roster)
	_escaped_summary.text = names.fill(Endings.summary(roster))
	var lines: PackedStringArray = PackedStringArray()
	for who: Roster.Who in Roster.Who.values():
		lines.append(names.fill(Endings.line(roster, who)))
	_escaped_line.text = "\n".join(lines)
	var seconds: int = int(play_time)
	@warning_ignore("integer_division")
	_escaped_time.text = "Tempo: %d:%02d" % [seconds / 60, seconds % 60]
	_change_state(State.ESCAPED)
	($Menus/Escaped/Box/Again as Button).grab_focus()


## The menu behind is hidden, or the keyboard could still walk into it.
func _open_options() -> void:
	_title.visible = false
	_pause.visible = false
	_options.open()


func _on_options_closed() -> void:
	var menu: Control = _pause if state == State.PAUSED else _title
	menu.visible = true
	(menu.get_node("Box/Options") as Button).grab_focus()
