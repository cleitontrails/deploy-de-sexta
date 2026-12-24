extends Node
## Stages the slice's key moments and saves one PNG of each, or measures the FPS.
## User args: <output_dir> [shot_name ...]   or   --bench <seconds>

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SHOTS: Array[StringName] = [&"titulo", &"corredor_lanterna", &"sala_baias", &"sala_reuniao",
		&"copa", &"sala_gerente", &"gerente_longe", &"gerente_perto", &"esconderijo_armario",
		&"esconderijo_mesa", &"mensagem", &"saida", &"captura", &"pausa", &"fim"]

var _game: Game


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var args: PackedStringArray = OS.get_cmdline_user_args()
	if args.is_empty() or DisplayServer.get_name() == "headless":
		printerr("usage (needs a display): -- <output_dir> [shot ...] | --bench <seconds>")
		get_tree().quit(1)
		return
	if args[0] == "--bench":
		await _benchmark(args[1].to_float() if args.size() > 1 else 10.0)
		get_tree().quit(0)
		return
	var wanted: Array[StringName] = SHOTS
	if args.size() > 1:
		wanted = []
		for i: int in range(1, args.size()):
			wanted.append(StringName(args[i]))
	var failed: bool = false
	for shot: StringName in wanted:
		await _open()
		await call(&"_stage_" + shot)
		await RenderingServer.frame_post_draw
		var image: Image = get_viewport().get_texture().get_image()
		var path: String = "%s/%s.png" % [args[0], shot]
		failed = image.save_png(path) != OK or failed
		print("%s (%dx%d)" % [path, image.get_width(), image.get_height()])
		_game.queue_free()
		await _frames(2)
	get_tree().quit(1 if failed else 0)


func _open() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 42
	add_child(_game)
	await _frames(8)


func _play(at: Vector3, look: Vector3, light: bool) -> void:
	_game.start_attempt()
	var player: Player = _game.level.player
	player.controls_enabled = false
	player.global_position = at + Vector3.UP * 0.02
	if light:
		player.battery.toggle()
	await _frames(3)
	player.look_at_point(look)
	await _frames(20)


func _summon(at: Vector3, yaw: float, still: bool = true) -> void:
	_game.level.summon_manager(at + Vector3.UP * 0.02, yaw)
	if still:
		_game.level.manager.freeze()


func _frames(count: int) -> void:
	for i: int in count:
		await get_tree().physics_frame


func _stage_titulo() -> void:
	await _frames(20)


func _stage_corredor_lanterna() -> void:
	await _play(Vector3(0.2, 0, -10.5), Vector3(0, 1.1, -22), true)


func _stage_sala_baias() -> void:
	await _play(Vector3(-9.4, 0, -13.4), Vector3(-7.6, 0.9, -6), true)


func _stage_sala_reuniao() -> void:
	await _play(Vector3(3.0, 0, -18.6), Vector3(7.5, 1.0, -14.0), true)


func _stage_copa() -> void:
	await _play(Vector3(2.8, 0, -8.6), Vector3(6.0, 1.0, -4.5), true)


func _stage_sala_gerente() -> void:
	await _play(Vector3(-3.0, 0, -20.2), Vector3(-6.4, 0.8, -21.2), true)


func _stage_gerente_longe() -> void:
	await _play(Vector3(0.3, 0, -18.0), Vector3(0, 1.4, -8), false)
	_summon(Vector3(0.1, 0, -8.6), 0.0)
	await _frames(12)


func _stage_gerente_perto() -> void:
	await _play(Vector3(0.0, 0, -12.6), Vector3(0, 1.55, -9), true)
	_summon(Vector3(0.05, 0, -10.6), 0.0)
	await _frames(4)


func _stage_esconderijo_armario() -> void:
	await _play(Vector3(0, 0, -24), Vector3(1, 1, -24.5), false)
	_game.level.player.enter_hiding(_game.level.find_child("CorridorLocker") as HidingSpot)
	_summon(Vector3(-0.55, 0, -24.3), -PI * 0.5)
	await _frames(20)


func _stage_esconderijo_mesa() -> void:
	await _play(Vector3(-5, 0, -7), Vector3(-6, 1, -7), false)
	_game.level.player.enter_hiding(_game.level.find_child("CubicleHidingDesk") as HidingSpot)
	_summon(Vector3(-4.0, 0, -7.6), PI)
	await _frames(20)


func _stage_mensagem() -> void:
	await _play(Vector3(-10.2, 0, -12.4), Vector3(-11.4, 1.05, -12.4), false)
	_game.level.message_received.emit("Gerente",
			"Vi que você ainda tá online. Tô subindo. Tem um minutinho?")
	await _frames(40)


func _stage_saida() -> void:
	await _play(Vector3(0.1, 0, -26.6), Vector3(0.2, 1.3, -30), false)
	_game.level.player.has_badge = true
	await _frames(3)


func _stage_captura() -> void:
	await _play(Vector3(0.0, 0, -12.5), Vector3(0, 1.5, -9), false)
	_summon(Vector3(0, 0, -10.2), 0.0, false)
	while _game.state != Game.State.CAUGHT:
		await _frames(1)
	await _frames(20)


func _stage_pausa() -> void:
	await _play(Vector3(0.2, 0, -10.5), Vector3(0, 1.1, -22), true)
	_game.pause()
	await _frames(5)


func _stage_fim() -> void:
	await _play(Vector3(0, 0, -28), Vector3(0, 1, -30), false)
	_game.level.elapsed = 201.0
	_game.level.player_escaped.emit()
	await _frames(5)


## Real play conditions: the level drawn at full rate while the Manager patrols near the player.
func _benchmark(seconds: float) -> void:
	await _open()
	await _play(Vector3(0.2, 0, -14.0), Vector3(0, 1.3, -2), true)
	_game.level.player.battery.recharge(1.0)
	# Blind, so that he patrols during the whole measurement instead of ending the game.
	var blind: ManagerTuning = _game.level.manager.tuning.duplicate() as ManagerTuning
	blind.vision_range = 0.0
	blind.proximity_range = 0.0
	_game.level.manager.tuning = blind
	_game.level.summon_manager(Vector3(0, 0.02, -6), 0.0)
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	await _frames(30)
	var worst: float = 0.0
	var walked: float = 0.0
	var position_before: Vector3 = _game.level.manager.global_position
	var frames: int = 0
	var start: int = Time.get_ticks_usec()
	var last: int = start
	while Time.get_ticks_usec() - start < int(seconds * 1_000_000.0):
		await RenderingServer.frame_post_draw
		var now: int = Time.get_ticks_usec()
		worst = maxf(worst, float(now - last) / 1000.0)
		last = now
		walked += position_before.distance_to(_game.level.manager.global_position)
		position_before = _game.level.manager.global_position
		frames += 1
	var elapsed: float = float(last - start) / 1_000_000.0
	print("Benchmark: %d frames in %.2f s = %.1f FPS (mean %.2f ms, worst %.1f ms), Manager active: %s, walked %.1f m, draw calls: %d"
			% [frames, elapsed, frames / elapsed, 1000.0 * elapsed / frames, worst,
			_game.level.manager.active, walked,
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)])
