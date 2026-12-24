class_name Colleagues
extends Node
## The three optional rescues in the level: wires each stuck colleague, the objects of his mission,
## the way he leaves and the help he gives to the facts kept by Roster.

signal message_requested(sender: String, text: String)
signal notice_requested(text: String)
signal subtitle_requested(text: String)
signal noise_made(position: Vector3, radius: float)
signal saved(who: Roster.Who)

## What is read up close, once the systems are back. The first one is told by his monitor.
const HINTS: Dictionary[Roster.Who, String] = {
	Roster.Who.MEETING: "{coworker_2}: \"Só mais um ponto...\"\nO painel do telão fica junto ao elevador.",
	Roster.Who.CONTRACT: "{coworker_3}: \"Meu contrato venceu...\"\nO totem fica do outro lado do vidro."}

@export var tuning: ColleagueTuning
@export var coworker_paths: Array[NodePath] = []
@export var receipt_path: NodePath
@export var monitor_path: NodePath
@export var panel_path: NodePath
@export var totem_path: NodePath
@export var pantry_lamp_path: NodePath
@export var glass_door_paths: Array[NodePath] = [] ## Of the room that locks itself.

var roster: Roster = Roster.new()
var report: ExpenseReport = ExpenseReport.new()

var _player: Player
var _manager: Manager
var _exit: ExitDoor
var _crossed: Door
var _crossed_left: float = 0.0
var _monitor_layer: int = 0

@onready var places: Array[Marker3D] = [$Place1, $Place2, $Place3]
@onready var evacuees: Array[Evacuee] = [$Evacuee1, $Evacuee2, $Evacuee3]
@onready var coworkers: Array[Coworker] = []
@onready var receipt: Pickup = get_node(receipt_path)
@onready var monitor: HoldInteractable = get_node(monitor_path)
@onready var panel: MeetingPanel = get_node(panel_path)
@onready var totem: RenewalTotem = get_node(totem_path)
@onready var phones: Array[ExtensionPhone] = []
@onready var doors: Array[Door] = []
@onready var _pantry_lamp: FluorescentLamp = get_node(pantry_lamp_path)
@onready var _shout: AudioStreamPlayer3D = $Shout


func _ready() -> void:
	for path: NodePath in coworker_paths:
		coworkers.append(get_node(path) as Coworker)
	for node: Node in $"../Phones".get_children():
		phones.append(node as ExtensionPhone)
		phones[-1].used.connect(_on_phone_used.bind(phones[-1]))
	for node: Node in $"../Doors".get_children():
		doors.append(node as Door)
		doors[-1].player_crossed.connect(_on_door_crossed.bind(doors[-1]))
	for evacuee: Evacuee in evacuees:
		evacuee.spoke.connect(subtitle_requested.emit)
	monitor.seconds = tuning.attach_seconds
	monitor.locked = true
	_monitor_layer = monitor.collision_layer
	_offer_monitor(false)
	receipt.collected.connect(_on_receipt_collected)
	monitor.interacted.connect(_on_monitor_used)
	monitor.completed.connect(_on_attached)
	panel.message_requested.connect(notice_requested.emit)
	panel.switched.connect(
			func(at: Vector3) -> void: noise_made.emit(at, tuning.switch_noise))
	panel.ended.connect(_on_meeting_ended)
	totem.message_requested.connect(notice_requested.emit)
	totem.step_signed.connect(
			func(at: Vector3) -> void: noise_made.emit(at, tuning.renewal_step_noise))
	totem.completed.connect(_on_renewed)


func setup(player: Player, manager: Manager, exit: ExitDoor) -> void:
	_player = player
	_manager = manager
	_exit = exit
	_exit.opened.connect(_on_exit_opened)
	_exit.relocked.connect(_on_exit_relocked)
	_player.spare_light_started.connect(_on_spare_light_started)
	_player.spare_light_ended.connect(_on_spare_light_ended)


## The rollback freed the first one: the other systems answer again, and one room locks itself.
func start() -> void:
	if roster.save(Roster.Who.DEPLOY):
		_go_online()


## What to do now, once the first coworker is with the player.
func objective() -> String:
	var missing: Array[Roster.Who] = roster.missing()
	if missing.is_empty():
		return "Leve {coworker_4} até a saída. {manager} está esperando lá."
	var names: Array[String] = []
	for who: Roster.Who in missing:
		names.append("{coworker_%d}" % (who + 1))
	var last: String = names.pop_back()
	return "Saia com {coworker_4} ou salve %s." \
			% (last if names.is_empty() else "%s e %s" % [", ".join(names), last])


## One line for each colleague: what is missing, or the help he left.
func status(who: Roster.Who) -> String:
	match who:
		Roster.Who.EXPENSES:
			if not roster.is_saved(who):
				return "{coworker_1}: anexe a nota no monitor dele." if report.has_receipt \
						else "{coworker_1}: falta a nota fiscal, na copa."
			return "{coworker_1}: salvo." + _help_text(who, " Lanterna forte: tecla F.",
					" Lanterna forte: %d s." % ceili(_player.spare_light))
		Roster.Who.MEETING:
			if not roster.is_saved(who):
				return "{coworker_2}: desligue o painel do telão (%d de %d)." \
						% [EndlessMeeting.SWITCHES - panel.meeting.remaining(), EndlessMeeting.SWITCHES]
			return "{coworker_2}: salvo." + _help_text(who, " Chame por um ramal.", "")
		Roster.Who.CONTRACT:
			if not roster.is_saved(who):
				return "{coworker_3}: renove no totem, junto ao vidro."
			return "{coworker_3}: salvo." + _help_text(who, " Segura uma porta de luz verde.", "")
	return ""


func fill_checkpoint(checkpoint: Checkpoint) -> void:
	checkpoint.roster = roster.copy()
	checkpoint.last_saved = roster.order[-1]
	checkpoint.has_receipt = report.has_receipt
	checkpoint.switches_off = panel.meeting.off.duplicate()
	checkpoint.renewal = totem.use_point.renewal.progress
	checkpoint.spare_light = _player.spare_light


func restore(checkpoint: Checkpoint) -> void:
	roster.restore(checkpoint.roster)
	report.has_receipt = checkpoint.has_receipt
	report.attached = roster.is_saved(Roster.Who.EXPENSES)
	panel.restore(checkpoint.switches_off)
	_go_online()
	totem.restore(checkpoint.renewal)
	for who: Roster.Who in Roster.OTHERS:
		if roster.is_saved(who):
			coworkers[who].vanish()
			evacuees[who].put_in_place(_player)
	if checkpoint.spare_light > 0.0:
		_player.give_spare_light(checkpoint.spare_light, tuning,
				roster.help(Roster.Who.EXPENSES) == Roster.Help.ACTIVE)
	_offer_helps()


func freeze() -> void:
	for evacuee: Evacuee in evacuees:
		evacuee.freeze()


func _physics_process(delta: float) -> void:
	if _crossed_left <= 0.0:
		return
	_crossed_left -= delta
	if _can_hold(_crossed) and _crossed.hold_shut(tuning.door_hold_seconds):
		_crossed_left = 0.0
		roster.use_help(Roster.Who.CONTRACT)
		evacuees[Roster.Who.CONTRACT].say(preload("res://resources/voices/hold.tres"), true)
		notice_requested.emit("{coworker_3} segurou a porta por %d segundos. Corre!"
				% int(tuning.door_hold_seconds))
		_offer_helps()


func _go_online() -> void:
	monitor.locked = not report.can_attach(true)
	# From here on it covers him too: whoever aims at either of them can attach.
	_offer_monitor(not report.attached)
	coworkers[Roster.Who.EXPENSES].silence()
	panel.online = true
	totem.online = true
	_pantry_lamp.repair(tuning.pantry_energy)
	for who: Roster.Who in HINTS:
		coworkers[who].set_line(HINTS[who])
	for path: NodePath in glass_door_paths:
		var door: Door = get_node(path) as Door
		if roster.is_saved(Roster.Who.CONTRACT):
			door.unlock()
		else:
			door.lock(coworkers[Roster.Who.CONTRACT].global_position)


## Out of the way of the aim as well, or it would hide his own line.
func _offer_monitor(offered: bool) -> void:
	monitor.enabled = offered
	monitor.collision_layer = _monitor_layer if offered else 0


func _save(who: Roster.Who, help: String, told: String) -> void:
	if not roster.save(who):
		return
	evacuees[who].release(_player, coworkers[who].global_position)
	coworkers[who].vanish()
	_offer_helps()
	notice_requested.emit(help)
	message_requested.emit("{coworker_%d}" % (who + 1), told)
	saved.emit(who)


## Lamps on the phones and marks on the doors: only while the help is there to be used.
func _offer_helps() -> void:
	for phone: ExtensionPhone in phones:
		phone.available = roster.help(Roster.Who.MEETING) == Roster.Help.READY
	for door: Door in doors:
		door.show_mark(roster.help(Roster.Who.CONTRACT) == Roster.Help.READY)


func _help_text(who: Roster.Who, ready: String, active: String) -> String:
	match roster.help(who):
		Roster.Help.READY:
			return ready
		Roster.Help.ACTIVE:
			return active
	return " Ajuda usada."


# --- The rejected expense

func _on_receipt_collected(_kind: Pickup.Kind) -> void:
	report.take_receipt()
	monitor.locked = not report.can_attach(roster.is_online())
	notice_requested.emit("Nota fiscal: 1 café, 4 reais e 50. Anexe no monitor de {coworker_1}.")


func _on_monitor_used(_by: Player) -> void:
	if not monitor.locked:
		return
	notice_requested.emit("{coworker_1}: \"Rejeitado... falta a nota do café da copa...\"" if roster.is_online()
			else "{expenses} fora do ar. Só depois do rollback do {deploy_system}.")


func _on_attached() -> void:
	if report.attach(roster.is_online()):
		_offer_monitor(false)
		_player.battery.recharge(1.0)
		_player.give_spare_light(tuning.spare_light_seconds, tuning)
		_save(Roster.Who.EXPENSES, "{coworker_1} deixou pilhas e uma lanterna forte: F.",
				"Aprovou! Te espero na saída. A lanterna dura %d s." % int(tuning.spare_light_seconds))


func _on_spare_light_started() -> void:
	if roster.start_help(Roster.Who.EXPENSES):
		notice_requested.emit("Lanterna de {coworker_1}: luz forte por %d segundos."
				% int(tuning.spare_light_seconds))


func _on_spare_light_ended() -> void:
	if roster.use_help(Roster.Who.EXPENSES):
		notice_requested.emit("A lanterna de {coworker_1} apagou. Você voltou para a sua.")


# --- The endless meeting

func _on_meeting_ended(at: Vector3) -> void:
	noise_made.emit(at, tuning.meeting_end_noise)
	_save(Roster.Who.MEETING, "Reunião encerrada. {coworker_2} vai distrair {manager} uma vez.",
			"Livre! Me chama por um ramal com luz que eu seguro o {manager}.")


## He answers from the loudspeaker farthest from the player. On the last stretch, also far from the
## exit, or the call would be of no use.
func distraction_point() -> Vector3:
	var best: Vector3 = Vector3.ZERO
	var best_gap: float = -1.0
	for node: Node in $Speakers.get_children():
		var at: Vector3 = (node as Marker3D).global_position
		var gap: float = at.distance_to(_player.global_position)
		if roster.is_complete():
			gap = minf(gap, at.distance_to(_exit.global_position))
		if gap > best_gap:
			best_gap = gap
			best = at
	return best


func _on_phone_used(phone: ExtensionPhone) -> void:
	if roster.help(Roster.Who.MEETING) != Roster.Help.READY:
		return
	if not _manager.active:
		notice_requested.emit("{manager} ainda não chegou. Guarde a ligação.")
		return
	var at: Vector3 = distraction_point()
	if not _manager.distract(at, tuning.distraction_seconds):
		notice_requested.emit("Agora não adianta: {manager} está atrás de você.")
		return
	roster.use_help(Roster.Who.MEETING)
	phone.ring()
	_shout.global_position = at + Vector3.UP * 1.6
	_shout.play()
	subtitle_requested.emit(GameNames.current().fill("{coworker_2}: {manager}, tem um minutinho?"))
	notice_requested.emit("{coworker_2} chamou {manager} para longe daqui.")
	_offer_helps()


# --- The expired contract

func _on_renewed(at: Vector3) -> void:
	noise_made.emit(at, tuning.renewal_step_noise)
	for path: NodePath in glass_door_paths:
		(get_node(path) as Door).unlock()
	_save(Roster.Who.CONTRACT, "Renovado. {coworker_3} vai segurar uma porta.",
			"Se ele correr atrás de você, passe por uma porta com luz verde.")


func _on_door_crossed(door: Door) -> void:
	if _can_hold(door):
		_crossed = door
		_crossed_left = tuning.door_hold_window


## Only when it is worth it: he is running after the player, and still on the other side.
func _can_hold(door: Door) -> bool:
	return door.can_be_held and roster.help(Roster.Who.CONTRACT) == Roster.Help.READY \
			and _manager.active and _manager.brain.state == ManagerBrain.State.CHASE \
			and signf(door.to_local(_manager.global_position).z) \
			!= signf(door.to_local(_player.global_position).z)


func _on_exit_opened() -> void:
	for evacuee: Evacuee in evacuees:
		evacuee.leave()


## Whoever had not reached the door yet waits for the next time.
func _on_exit_relocked() -> void:
	for evacuee: Evacuee in evacuees:
		if _exit.to_local(evacuee.global_position).z > 0.0:
			evacuee.turn_back()
