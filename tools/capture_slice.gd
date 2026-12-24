extends Node
## Stages the slice's key moments and saves one PNG of each, or measures the FPS.
## User args: <output_dir> [shot_name ...]   or   --bench <seconds> [part of the view's name]

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const SHOTS: Array[StringName] = [&"titulo", &"andar_aberto", &"fileira_baloes", &"letreiro_koch",
		&"corredor", &"telao", &"plantas", &"colega_gabriel", &"colega_michel", &"colega_ben_hur",
		&"colega_brian", &"colegas_vidro", &"sala_natal", &"copa", &"sala_daniel", &"daniel_longe",
		&"daniel_vidro", &"daniel_perto", &"captura", &"esconderijo_mesa", &"esconderijo_armario",
		&"agachado", &"leitor", &"saida", &"tv_logs", &"mensagem", &"convocacao", &"pausa", &"fim",
		&"brian_laco", &"servidores_porta", &"sala_servidores", &"terminal_rollback", &"brian_seguindo",
		&"brian_agachado", &"brian_mesa", &"revista_aviso", &"revista_armario", &"revista_armario_dentro",
		&"revista_mesa", &"revista_mesa_dentro", &"paineis_piscando", &"celular_vibrando",
		&"paineis_apagados", &"saida_brian", &"captura_revista", &"daniel_ve_brian",
		&"opcoes", &"objetivo", &"gabriel_preso", &"michel_preso", &"ben_hur_preso", &"nota_fiscal",
		&"monitor_despesas", &"painel_telao", &"painel_metade", &"totem", &"totem_etapa",
		&"porta_trancada", &"copa_clara", &"gabriel_salvo", &"michel_salvo", &"ben_hur_salvo",
		&"esperando_saida", &"lanterna_forte", &"lanterna_comum", &"ramal", &"ramal_usado",
		&"porta_marcada", &"porta_segura", &"telao_apagado", &"trecho_final", &"trecho_final_leitor",
		&"fim_1", &"fim_2", &"fim_3", &"fim_4", &"pausa_colegas", &"objetivo_colegas",
		&"saida_trancada"]

## Where the FPS is measured: from, looking at and, for the worst case, true.
const BENCH_VIEWS: Dictionary[String, Array] = {
	"Andar inteiro, em diagonal:": [Vector3(5.0, 0.02, -39.3), Vector3(-6.0, 0.02, -20.0)],
	"Andar em diagonal, lanterna forte e três salvos à vista:": [
			Vector3(5.0, 0.02, -39.3), Vector3(-6.0, 0.02, -20.0), true],
	"Corredor, com as salas de vidro:": [Vector3(7.2, 0.02, -34.0), Vector3(8.6, 0.02, -15.0)],
	"Sala de servidores:": [Vector3(9.9, 0.02, -3.2), Vector3(12.6, 0.02, -6.6)],
	"Telão e painel:": [Vector3(-3.4, 0.02, -7.2), Vector3(4.6, 0.02, -1.0)],
	"Totem, com a sala de vidro:": [Vector3(6.4, 0.02, -31.6), Vector3(11.0, 0.02, -28.6)],
	"Saída, com os três esperando:": [Vector3(7.0, 0.02, -41.0), Vector3(7.3, 0.02, -48.0)],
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
			if args.size() > 2 and not view.contains(args[2]):
				continue
			print(view)
			await _benchmark(seconds, BENCH_VIEWS[view][0], BENCH_VIEWS[view][1],
					BENCH_VIEWS[view].size() > 2)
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
	_game.play_time = 201.0
	_game.level.player_escaped.emit()
	await _frames(5)


# --- Phase 3

## The badge taken and the coworker free, with him at the given place.
func _rescued(at: Vector3, look: Vector3, companion_at: Vector3, light: bool) -> void:
	await _play(at, look, light)
	_game.level._intro_sent = 2
	_game.level.exit_door.reader_online = true
	_game.level.player.has_badge = true
	_game.level.rescue.restore()
	_game.level.rescue.companion.global_position = companion_at
	_game.level.rescue.companion._body.snap_to(_game.level.rescue.companion.global_transform)
	await _frames(3)


func _stage_brian_laco() -> void:
	var desk: Node3D = _node("CoworkerCurly")
	var slot: Vector3 = _node("Row3Bank2").global_position
	await _play(desk.to_global(Vector3(0.62, 0, 0.2)) * Vector3(1, 0, 1),
			Vector3(desk.global_position.x + 0.12, 1.12, slot.z - 0.3), false)
	_game.level._intro_sent = 2
	await _frames(40)


func _stage_servidores_porta() -> void:
	await _play(Vector3(6.6, 0, -5.6), Vector3(9.1, 1.5, -3.6), true)


func _stage_sala_servidores() -> void:
	await _play(Vector3(9.9, 0, -3.2), Vector3(12.6, 1.0, -6.6), true)


func _stage_terminal_rollback() -> void:
	var terminal: RollbackTerminal = _game.level.rescue.terminal
	await _play(terminal.to_global(Vector3(0.15, 0, 1.05)) * Vector3(1, 0, 1),
			terminal.to_global(Vector3(0, 1.3, -0.1)), false)
	terminal = _game.level.rescue.terminal
	terminal.unlock()
	terminal.use_point.hold(_game.tuning.rollback_seconds * 0.47)
	await _frames(10)


func _stage_brian_seguindo() -> void:
	await _rescued(Vector3(7.2, 0, -30.0), Vector3(7.4, 1.2, -26), Vector3(7.7, 0, -25.4), true)
	_game.level.player.look_at_point(Vector3(7.5, 1.15, -26))
	await _frames(28)


## From the side: head-on, the bent legs do not read.
func _stage_brian_agachado() -> void:
	await _rescued(Vector3(7.4, 0, -34.0), Vector3(7.4, 0.6, -30), Vector3(7.4, 0, -30.8), true)
	var player: Player = _game.level.player
	var companion: Companion = _game.level.rescue.companion
	Input.action_press(&"crouch")
	player.controls_enabled = true
	await _frames(45)
	# Still, so that letting go of the key does not raise them before the picture.
	player.set_physics_process(false)
	companion.set_physics_process(false)
	Input.action_release(&"crouch")
	player.global_position = companion.global_position + Vector3(-1.9, 0.02, -1.0)
	player.look_at_point(companion.global_position + Vector3.UP * 0.6)
	await _frames(3)


func _stage_brian_mesa() -> void:
	await _rescued(Vector3(-2.6, 0, -30.9), Vector3(0, 0.6, -30), Vector3(-0.8, 0, -30.9), false)
	var companion: Companion = _game.level.rescue.companion
	var player: Player = _game.level.player
	# Only for him: the camera stays outside to see the desk.
	player._spot = _node("DeskNorth") as HidingSpot
	player.hid.emit(player._spot)
	for i: int in 400:
		await _frames(1)
		if companion.is_under_desk():
			break
	player.set_physics_process(false)
	player._spot = null
	companion.set_physics_process(false)
	var out: Vector3 = -companion.global_basis.x
	var side: Vector3 = out.cross(Vector3.UP)
	player.global_position = companion.global_position + out * 1.25 + side * 1.35
	player.global_position.y = -0.55
	player.battery.toggle()
	player.look_at_point(companion.global_position + Vector3.UP * 0.4)
	await _frames(12)


## The brain straight into the inspection of one place, seen from [param at].
func _inspect(id: String, at: Vector3, look: Vector3, from: Vector3, step: ManagerBrain.InspectStep,
		light: bool) -> void:
	await _play(at, look, light)
	_game.level._intro_sent = 2
	var spot: HidingSpot = _node(id) as HidingSpot
	_summon(from, 0.0, false)
	var manager: Manager = _game.level.manager
	manager.tuning = manager.tuning.duplicate() as ManagerTuning
	manager.tuning.vision_range = 0.0
	manager.tuning.proximity_range = 0.0
	manager.brain._tuning = manager.tuning
	await _frames(2)
	manager.brain.inspected_spot = _game.level.hiding_spots().find(spot)
	manager.brain._change_state(ManagerBrain.State.INSPECT)
	for i: int in 900:
		await _frames(1)
		if manager.brain.inspect_step == step:
			break


## Into the place he is already walking to, without the noise that would change his mind.
func _hide_quietly(id: String) -> void:
	var manager: Manager = _game.level.manager
	_game.level.player.enter_hiding(_node(id) as HidingSpot)
	manager._noise_pending = false
	for i: int in 900:
		if manager.brain.inspect_step == ManagerBrain.InspectStep.OPEN:
			break
		await _frames(1)


func _stage_revista_aviso() -> void:
	await _inspect("CorridorLocker", Vector3(6.1, 0, -46.2), Vector3(7.6, 1.4, -42), Vector3(7.2, 0, -41.0),
			ManagerBrain.InspectStep.WARN, false)
	_game.level.manager.rotation.y = 0.0
	await _frames(25)


func _stage_revista_armario() -> void:
	await _inspect("CorridorLocker", Vector3(6.0, 0, -45.6), Vector3(8.2, 1.2, -43.6),
			Vector3(7.4, 0, -42.6), ManagerBrain.InspectStep.OPEN, true)
	await _frames(50)


func _stage_revista_armario_dentro() -> void:
	await _inspect("CorridorLocker", Vector3(6.0, 0, -45.6), Vector3(8.2, 1.2, -43.6),
			Vector3(7.4, 0, -42.6), ManagerBrain.InspectStep.WALK, false)
	await _hide_quietly("CorridorLocker")
	await _frames(24)


func _stage_revista_mesa() -> void:
	var desk: Node3D = _node("DeskSouth")
	var at: Vector3 = desk.global_position + Vector3(2.4, 0, 1.9)
	await _inspect("DeskSouth", at, desk.global_position + Vector3(0, 0.7, 0.8),
			desk.global_position + Vector3(-0.8, 0, 2.0), ManagerBrain.InspectStep.OPEN, true)
	await _frames(50)


func _stage_revista_mesa_dentro() -> void:
	var desk: Vector3 = _node("DeskSouth").global_position
	await _inspect("DeskSouth", desk + Vector3(2.4, 0, 1.9), desk, desk + Vector3(-0.8, 0, 2.0),
			ManagerBrain.InspectStep.WALK, false)
	await _hide_quietly("DeskSouth")
	await _frames(40)


func _stage_captura_revista() -> void:
	await _stage_revista_armario_dentro()
	for i: int in 300:
		if _game.state == Game.State.CAUGHT:
			break
		await _frames(1)
	await _frames(20)


## The same place an instant later, with the panel above him out.
func _stage_paineis_apagados() -> void:
	await _stage_paineis_piscando()
	var panel: FluorescentLamp = null
	for lamp: FluorescentLamp in _game.level._lamps:
		if lamp.global_position.distance_to(Vector3(3.0, 2.7, -28.8)) < 0.5:
			panel = lamp
	for i: int in 600:
		await _frames(1)
		if not (panel.get_node("Light") as OmniLight3D).visible:
			break


## Balloons pushed aside and lamps failing as he goes by.
func _stage_paineis_piscando() -> void:
	await _play(Vector3(-2.6, 0, -31.0), Vector3(1.6, 1.8, -30.6), true)
	_summon(Vector3(2.6, 0, -31.2), PI * 0.5)
	for i: int in 6:
		_game.level.manager.stepped.emit(_game.level.manager.global_position)
		await _frames(9)


func _stage_celular_vibrando() -> void:
	await _play(Vector3(-2.6, 0, -9.8), Vector3(2, 1.2, -9.4), false)
	_game.level.phone_vibrated.emit()
	_game.get_node("Hud").call(&"show_subtitle", "Cadê você?")
	await _frames(4)


func _stage_saida_brian() -> void:
	await _rescued(Vector3(6.7, 0, -44.0), Vector3(7.6, 1.3, -48), Vector3(8.1, 0, -46.7), true)
	_game.level.rescue.companion.set_physics_process(false)
	_game.level.exit_door.needs_approval = false
	(_game.level.exit_door.get_node("Reader") as Interactable).interact(_game.level.player)
	_game.level.exit_door._unlock_left = 0.1
	await _frames(70)


func _stage_daniel_ve_brian() -> void:
	await _rescued(Vector3(5.0, 0, -26.8), Vector3(7.4, 1.3, -22), Vector3(7.0, 0, -24.0), false)
	_game.level.rescue.companion.set_physics_process(false)
	_summon(Vector3(7.5, 0, -19.6), 0.0)
	await _frames(6)


func _stage_opcoes() -> void:
	await _play(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.4, -20), true)
	_game.pause()
	(_game.get_node("Menus/Pause/Box/Options") as Button).pressed.emit()
	await _frames(5)


## With the notice that comes together with it.
func _stage_objetivo() -> void:
	await _play(Vector3(-8.6, 0, -3.6), Vector3(-7.6, 1.4, -8), false)
	_game.level.rescue.mission.find_coworker()
	_game.level.player.has_badge = true
	_game.level.rescue.take_badge()
	await _frames(10)


# --- Phase 4

## Right after the rollback, with the first coworker out of the picture.
func _online(at: Vector3, look: Vector3, light: bool, saved: Array[Roster.Who] = []) -> void:
	await _rescued(at, look, Vector3(-9.6, 0.02, -14.1), light)
	var level: Office = _game.level
	level.rescue.companion.set_physics_process(false)
	_bring_online(saved)
	await _frames(30)
	level.player.look_at_point(look)
	(_game.get_node("Hud") as Hud).reset()
	await _frames(3)


## As if starting over with these saved: everybody already in place.
func _bring_online(saved: Array[Roster.Who]) -> void:
	var level: Office = _game.level
	level.colleagues.roster.save(Roster.Who.DEPLOY)
	for who: Roster.Who in saved:
		level.colleagues.roster.save(who)
	var checkpoint: Checkpoint = level.make_checkpoint()
	if saved.has(Roster.Who.EXPENSES):
		checkpoint.spare_light = level.colleagues.tuning.spare_light_seconds
	if saved.has(Roster.Who.MEETING):
		checkpoint.switches_off = [true, true, true]
	checkpoint.renewal = 1.0 if saved.has(Roster.Who.CONTRACT) else 0.0
	level.colleagues.restore(checkpoint)
	level._escalate()


## Without the messages that come together with a rescue covering the picture.
func _hide_phone() -> void:
	var hud: Hud = _game.get_node("Hud") as Hud
	hud._phone_tween.kill()
	hud._phone.position.y = hud._hidden_phone_y()


func _stage_gabriel_preso() -> void:
	await _online(Vector3(-6.75, 0, -39.1), Vector3(-5.9, 1.0, -37.6), true)


func _stage_michel_preso() -> void:
	await _online(Vector3(-2.3, 0, -5.4), Vector3(-0.4, 1.2, -0.5), false)


func _stage_ben_hur_preso() -> void:
	await _online(Vector3(7.5, 0, -31.0), Vector3(10.2, 1.2, -29.5), true)


func _stage_nota_fiscal() -> void:
	await _online(Vector3(12.9, 0, -38.4), Vector3(12.2, 0.5, -40.2), false)


func _stage_monitor_despesas() -> void:
	await _online(Vector3(-5.05, 0, -38.55), Vector3(-5.65, 1.05, -37.45), false)
	_game.level.colleagues.report.take_receipt()
	_game.level.colleagues.monitor.locked = false
	_game.level.colleagues.monitor.hold(1.6)
	await _frames(5)


func _stage_painel_telao() -> void:
	await _online(Vector3(5.6, 0, -1.7), Vector3(5.75, 1.45, 0), true)


func _use_switch(index: int) -> void:
	(_game.level.colleagues.panel.get_node("Switch%d" % (index + 1)) as Interactable).interact(
			_game.level.player)


func _stage_painel_metade() -> void:
	await _online(Vector3(4.4, 0, -5.4), Vector3(1.6, 1.4, 0), false)
	_use_switch(0)
	_use_switch(1)
	await _frames(5)


func _stage_telao_apagado() -> void:
	await _online(Vector3(1.4, 0, -7.0), Vector3(0.7, 1.4, 0), false, [Roster.Who.MEETING])


func _stage_totem() -> void:
	await _online(Vector3(7.3, 0, -29.1), Vector3(8.9, 1.25, -29.75), true)


func _stage_totem_etapa() -> void:
	await _online(Vector3(7.55, 0, -29.6), Vector3(8.8, 1.3, -29.6), false)
	var use: RenewalHold = _game.level.colleagues.totem.use_point
	for i: int in 9:
		use.hold(_game.level.colleagues.tuning.renewal_seconds / 18.0)
	await _frames(3)


func _stage_porta_trancada() -> void:
	await _online(Vector3(7.6, 0, -26.2), Vector3(9.1, 1.2, -26.2), true)
	(_game.level.get_node("Doors/Meeting/Hinge/Handle") as Interactable).interact(_game.level.player)
	await _frames(5)


func _stage_copa_clara() -> void:
	await _online(Vector3(10.2, 0, -35.6), Vector3(13.2, 0.8, -40.2), false)
	_game.level.player.global_position.y = 0.02
	_game.level._bright_noticed = false
	_game.level._update_bright_room()
	await _frames(3)


func _stage_gabriel_salvo() -> void:
	await _online(Vector3(-4.0, 0, -39.4), Vector3(-5.8, 1.1, -38.6), true)
	_game.level.colleagues.report.take_receipt()
	_game.level.colleagues.monitor.locked = false
	_game.level.colleagues.monitor.hold(99.0)
	await _frames(14)
	_game.level.player.look_at_point(_game.level.colleagues.evacuees[0].global_position + Vector3.UP)
	_hide_phone()
	await _frames(2)


func _stage_michel_salvo() -> void:
	await _online(Vector3(2.4, 0, -4.7), Vector3(-0.6, 1.2, -2.6), true)
	for i: int in 3:
		_use_switch(i)
	await _frames(18)
	_game.level.player.look_at_point(_game.level.colleagues.evacuees[1].global_position + Vector3.UP)
	_hide_phone()
	await _frames(2)


func _stage_ben_hur_salvo() -> void:
	await _online(Vector3(7.7, 0, -28.4), Vector3(10.3, 1.2, -28.6), true)
	var use: RenewalHold = _game.level.colleagues.totem.use_point
	for i: int in 3:
		use.hold(99.0)
	await _frames(50)
	_game.level.player.look_at_point(_game.level.colleagues.evacuees[2].global_position + Vector3.UP)
	await _frames(2)


const EVERYBODY: Array[Roster.Who] = [Roster.Who.EXPENSES, Roster.Who.MEETING, Roster.Who.CONTRACT]


func _stage_esperando_saida() -> void:
	await _online(Vector3(7.1, 0, -42.9), Vector3(7.2, 0.7, -47.5), true, EVERYBODY)


func _stage_lanterna_comum() -> void:
	await _online(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.2, -20), true, [Roster.Who.EXPENSES])


func _stage_lanterna_forte() -> void:
	await _online(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.2, -20), false, [Roster.Who.EXPENSES])
	_game.level.player.battery.toggle()
	_game.level.player._choose_light()
	await _frames(5)


func _stage_ramal() -> void:
	await _online(Vector3(7.6, 0, -36.4), Vector3(9.0, 1.4, -36.1), true, [Roster.Who.MEETING])
	_game.level.colleagues.phones[1]._clock = 0.0
	await _frames(3)


func _stage_ramal_usado() -> void:
	await _online(Vector3(7.6, 0, -36.4), Vector3(9.0, 1.4, -36.1), true, [Roster.Who.MEETING])
	_summon(Vector3(7.4, 0, -20.0), 0.0, false)
	_game.level.colleagues.phones[1].used.emit()
	await _frames(12)


func _stage_porta_marcada() -> void:
	await _online(Vector3(7.0, 0, -18.4), Vector3(9.1, 1.4, -17.8), false, [Roster.Who.CONTRACT])


func _stage_porta_segura() -> void:
	await _online(Vector3(10.7, 0, -18.6), Vector3(9.1, 1.4, -17.9), true, [Roster.Who.CONTRACT])
	var level: Office = _game.level
	var door: Door = level.get_node("Doors/TreeRoom") as Door
	door.set_open(true)
	_summon(Vector3(7.7, 0, -17.8), -PI * 0.5, false)
	level.manager.brain._start_chase(ManagerBrain.Reason.SIGHT)
	door.player_crossed.emit()
	await _frames(26)


func _stage_trecho_final() -> void:
	await _online(Vector3(7.0, 0, -36.5), Vector3(7.4, 1.3, -46), false, EVERYBODY)
	_summon(Vector3(7.3, 0, -42.2), PI)
	await _frames(12)


## From where the player waits for a gap.
func _stage_trecho_final_leitor() -> void:
	await _online(Vector3(4.6, 0, -43.2), Vector3(7.4, 1.3, -47), false, EVERYBODY)
	_summon(Vector3(7.0, 0, -45.7), -PI * 0.6)
	await _frames(12)


func _ending(saved: Array[Roster.Who], seconds: float) -> void:
	await _online(Vector3(7.4, 0, -46), Vector3(7.4, 1, -48), false, saved)
	_game.play_time = seconds
	_game.level.player_escaped.emit()
	await _frames(5)


func _stage_fim_1() -> void:
	await _ending([], 201.0)


func _stage_fim_2() -> void:
	await _ending([Roster.Who.CONTRACT], 388.0)


func _stage_fim_3() -> void:
	await _ending([Roster.Who.EXPENSES, Roster.Who.MEETING], 655.0)


func _stage_fim_4() -> void:
	await _ending(EVERYBODY, 1012.0)


func _stage_pausa_colegas() -> void:
	await _online(Vector3(7.2, 0, -41.0), Vector3(7.4, 1.4, -20), true, [Roster.Who.CONTRACT])
	_game.pause()
	await _frames(5)


func _stage_objetivo_colegas() -> void:
	await _online(Vector3(1.4, 0, -20.0), Vector3(-3.0, 1.2, -24), true)
	_game._show_objective()
	await _frames(5)


## Opened early, and locked again by the next rescue.
func _stage_saida_trancada() -> void:
	await _online(Vector3(7.4, 0, -45.2), Vector3(7.8, 1.3, -48.1), true)
	var level: Office = _game.level
	level.exit_door._open()
	await _frames(60)
	level.exit_door.relock()
	level._send("{access}", "Mais um voltou ao sistema. A saída trancou de novo: use o leitor.")
	await _frames(60)


## Real play conditions: the level drawn at full rate while the Manager patrols near the player.
## [param worst_case]: the strong light on and the three saved ones ahead.
func _benchmark(seconds: float, from: Vector3, to: Vector3, worst_case: bool = false) -> void:
	await _open()
	await _rescued(from, to, from + (to - from).normalized() * 2.0, true)
	if worst_case or from.z < -40.5: # Where the saved ones wait.
		_bring_online(EVERYBODY)
	_game.level.player.battery.recharge(1.0)
	if worst_case:
		var ahead: Vector3 = (to - from).normalized()
		for i: int in Roster.OTHERS.size():
			var evacuee: Evacuee = _game.level.colleagues.evacuees[i]
			evacuee.freeze()
			evacuee.global_position = from + ahead * 3.5 + ahead.cross(Vector3.UP) * (i - 1) * 0.8
			evacuee._body.snap_to(evacuee.global_transform)
		_game.level.player.spare_light = 600.0
		_game.level.player.battery.is_on = true
		_game.level.player._choose_light()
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
	print("Benchmark: %d frames in %.2f s = %.1f FPS (mean %.2f ms, worst %.1f ms), Manager active: %s, walked %.1f m, companion active: %s, draw calls: %d"
			% [frames, elapsed, frames / elapsed, 1000.0 * elapsed / frames, worst,
			_game.level.manager.active, walked, _game.level.rescue.companion.active,
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)])
