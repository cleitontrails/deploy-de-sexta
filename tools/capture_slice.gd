extends Node
## Stages the slice's key moments and saves one PNG of each, or measures the FPS.
## User args: <output_dir> [shot_name ...]   or   --bench <seconds>

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SHOTS: Array[StringName] = [&"titulo", &"andar_aberto", &"fileira_baloes", &"letreiro_koch",
		&"corredor", &"telao", &"plantas", &"colega_gabriel", &"colega_michel", &"colega_ben_hur",
		&"colega_brian", &"colegas_vidro", &"sala_natal", &"copa", &"sala_daniel", &"daniel_longe",
		&"daniel_vidro", &"daniel_perto", &"captura", &"esconderijo_mesa", &"esconderijo_armario",
		&"agachado", &"leitor", &"saida", &"tv_logs", &"mensagem", &"convocacao", &"pausa", &"fim"]

## Where the FPS is measured: from, looking at.
const BENCH_VIEWS: Dictionary[String, Array] = {
	"Andar inteiro, em diagonal:": [Vector3(5.0, 0.02, -39.3), Vector3(-6.0, 0.02, -20.0)],
	"Corredor, com as salas de vidro:": [Vector3(7.2, 0.02, -34.0), Vector3(8.6, 0.02, -15.0)],
}

var _game: Game


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var args: PackedStringArray = OS.get_cmdline_user_args()
	if args.is_empty() or DisplayServer.get_name() == "headless":
		printerr("usage (needs a display): -- <output_dir> [shot ...] | --bench <seconds>")
		get_tree().quit(1)
		return
	if args[0] == "--bench":
		var seconds: float = args[1].to_float() if args.size() > 1 else 10.0
		for view: String in BENCH_VIEWS:
			print(view)
			await _benchmark(seconds, BENCH_VIEWS[view][0], BENCH_VIEWS[view][1])
			_game.queue_free()
			await _frames(2)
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


func _node(id: String) -> Node3D:
	return _game.level.find_child(id, true, false) as Node3D


func _stage_titulo() -> void:
	await _frames(20)


func _stage_andar_aberto() -> void:
	await _play(Vector3(5.0, 0, -34.8), Vector3(-6.5, 0.7, -25.0), true)


func _stage_fileira_baloes() -> void:
	await _play(Vector3(-1.9, 0, -31.3), Vector3(2.2, 1.55, -30.2), true)


func _stage_letreiro_koch() -> void:
	await _play(Vector3(-3.0, 0, -44.3), Vector3(-5.2, 1.45, -48), false)


func _stage_corredor() -> void:
	await _play(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.4, -20), true)


func _stage_telao() -> void:
	await _play(Vector3(1.4, 0, -7.0), Vector3(0.7, 1.4, 0), false)


func _stage_plantas() -> void:
	await _play(Vector3(-5.6, 0, -18.3), Vector3(-7.0, 0.9, -16.2), true)


## Three quarters from the front, as somebody walking around would see them.
func _face(id: String, distance: float, side: float, height: float, light: bool) -> void:
	var person: Node3D = _node(id)
	var at: Vector3 = person.to_global(Vector3(side, 0, -distance))
	at.y = 0.0
	await _play(at, person.global_position + Vector3.UP * height, light)


func _stage_colega_gabriel() -> void:
	await _face("CoworkerHooded", 0.5, 1.2, 1.1, true)


func _stage_colega_michel() -> void:
	await _face("CoworkerRaglan", 1.2, -0.75, 1.3, true)


func _stage_colega_ben_hur() -> void:
	await _face("CoworkerVest", 1.25, 0.5, 1.3, true)


func _stage_colega_brian() -> void:
	await _face("CoworkerCurly", 1.25, 0.35, 1.0, true)


func _stage_colegas_vidro() -> void:
	await _play(Vector3(7.0, 0, -31.2), Vector3(10.8, 1.3, -29.4), false)


func _stage_sala_natal() -> void:
	await _play(Vector3(7.6, 0, -21.8), Vector3(12.6, 1.1, -20.4), false)


func _stage_copa() -> void:
	await _play(Vector3(10.2, 0, -35.6), Vector3(13.2, 1.0, -39.6), true)


func _stage_sala_daniel() -> void:
	await _play(Vector3(-6.0, 0, -7.0), Vector3(-9.6, 0.8, -3.6), true)


func _stage_daniel_longe() -> void:
	await _play(Vector3(7.2, 0, -27.0), Vector3(7.4, 1.5, -15), false)
	_summon(Vector3(7.3, 0, -17.2), 0.0)
	await _frames(12)


## Through the glass front of his own room, while the player gets the badge.
func _stage_daniel_vidro() -> void:
	await _play(Vector3(-8.6, 0, -3.6), Vector3(-7.6, 1.4, -8), false)
	_summon(Vector3(-7.9, 0, -9.4), PI)
	await _frames(12)


func _stage_daniel_perto() -> void:
	await _play(Vector3(7.4, 0, -29.2), Vector3(7.4, 1.5, -26), true)
	_summon(Vector3(7.45, 0, -27.2), 0.0)
	await _frames(4)


func _stage_captura() -> void:
	await _play(Vector3(7.4, 0, -29.5), Vector3(7.4, 1.5, -26), false)
	_summon(Vector3(7.4, 0, -27.2), 0.0, false)
	while _game.state != Game.State.CAUGHT:
		await _frames(1)
	await _frames(20)


func _stage_esconderijo_mesa() -> void:
	await _play(Vector3(2, 0, -9.8), Vector3(0, 1, -11), false)
	var spot: HidingSpot = _node("DeskSouth") as HidingSpot
	_game.level.player.enter_hiding(spot)
	_summon(spot.to_global(Vector3(0.7, 0, 2.6)), 0.6)
	await _frames(20)


func _stage_esconderijo_armario() -> void:
	await _play(Vector3(7.0, 0, -43), Vector3(8, 1, -43.5), false)
	_game.level.player.enter_hiding(_node("CorridorLocker") as HidingSpot)
	_summon(Vector3(7.0, 0, -43.2), -PI * 0.5)
	await _frames(20)


## Crouching behind a row while he walks along the next aisle.
func _stage_agachado() -> void:
	await _play(Vector3(0.0, 0, -19.3), Vector3(-0.3, 1.5, -24), false)
	Input.action_press(&"crouch")
	_game.level.player.controls_enabled = true
	_summon(Vector3(-0.5, 0, -22.7), PI * 0.5)
	await _frames(40)
	Input.action_release(&"crouch")


func _stage_leitor() -> void:
	await _play(Vector3(7.8, 0, -46.6), Vector3(8.0, 1.35, -48), false)
	(_game.level.exit_door.get_node("Reader") as Interactable).interact(_game.level.player)
	await _frames(10)


func _stage_saida() -> void:
	await _play(Vector3(7.3, 0, -42.6), Vector3(7.4, 1.4, -48), false)


func _stage_tv_logs() -> void:
	await _play(Vector3(13.9, 0, -31.8), Vector3(16.1, 1.5, -29.0), false)


func _stage_mensagem() -> void:
	await _play(_game.level.player.global_position, Vector3(-9.8, 1.05, -41.4), false)
	await _frames(150)


func _stage_convocacao() -> void:
	await _play(Vector3(-2.0, 0, -9.8), Vector3(0.6, 1.4, 0), false)
	_game.level.message_received.emit("Convocações", GameNames.current().fill(
			"{manager} convocou você. Agora."))
	await _frames(40)


func _stage_pausa() -> void:
	await _play(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.4, -20), true)
	_game.pause()
	await _frames(5)


func _stage_fim() -> void:
	await _play(Vector3(7.4, 0, -46), Vector3(7.4, 1, -48), false)
	_game.level.elapsed = 201.0
	_game.level.player_escaped.emit()
	await _frames(5)


## Real play conditions: the level drawn at full rate while the Manager patrols near the player.
func _benchmark(seconds: float, from: Vector3, to: Vector3) -> void:
	await _open()
	await _play(from, to, true)
	_game.level.player.battery.recharge(1.0)
	# Blind, so that he patrols during the whole measurement instead of ending the game.
	var blind: ManagerTuning = _game.level.manager.tuning.duplicate() as ManagerTuning
	blind.vision_range = 0.0
	blind.proximity_range = 0.0
	_game.level.manager.tuning = blind
	_game.level.summon_manager(from + (to - from).normalized() * 5.0, 0.0)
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
