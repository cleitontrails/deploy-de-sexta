class_name Hud
extends CanvasLayer
## Minimal HUD: battery, breath, what the player carries, prompt, subtitles and the phone that rises
## with messages.

@export var subtitle_seconds: float = 2.6
@export var notice_seconds: float = 3.5
@export var objective_seconds: float = 6.0
@export var phone_slide_seconds: float = 0.35
@export var shake_pixels: float = 2.0
@export var shake_seconds: float = 1.3

var _subtitle_left: float = 0.0
var _notice_left: float = 0.0
var _objective_left: float = 0.0
var _phone_tween: Tween
var _shake_tween: Tween

@onready var _battery_cells: HBoxContainer = $Battery/Cells
@onready var _battery: Control = $Battery
@onready var _stamina: ColorRect = $Stamina
@onready var _stamina_fill: ColorRect = $Stamina/Fill
@onready var _prompt: Label = $Prompt
@onready var _crosshair: ColorRect = $Crosshair
@onready var _subtitle: Label = $Subtitle
@onready var _notice: Label = $Notice
@onready var _objective: Label = $Objective
@onready var _badge: TextureRect = $Badge
@onready var _receipt: TextureRect = $Receipt
@onready var _light: TextureRect = $Light
@onready var _light_left: ColorRect = $Light/LightLeft
@onready var _call: TextureRect = $Call
@onready var _hold: TextureRect = $Hold
@onready var _phone: Control = $Phone
@onready var _phone_sender: Label = $Phone/Screen/Margin/Lines/Sender
@onready var _phone_text: Label = $Phone/Screen/Margin/Lines/Text


func _ready() -> void:
	reset()


func _process(delta: float) -> void:
	_subtitle_left -= delta
	_subtitle.visible = _subtitle_left > 0.0
	_notice_left -= delta
	_notice.visible = _notice_left > 0.0
	_objective_left -= delta
	_objective.visible = _objective_left > 0.0


func reset() -> void:
	_subtitle_left = 0.0
	_notice_left = 0.0
	_objective_left = 0.0
	_prompt.text = ""
	if _phone_tween != null:
		_phone_tween.kill()
	_phone.position.y = _hidden_phone_y()
	if _shake_tween != null:
		_shake_tween.kill()
	offset = Vector2.ZERO


## The phone vibrates in the pocket: the whole HUD trembles for a moment.
func shake() -> void:
	if _shake_tween != null:
		_shake_tween.kill()
	_shake_tween = create_tween()
	var jolts: int = ceili(shake_seconds / 0.05)
	for i: int in jolts:
		var reach: float = shake_pixels * (1.0 - float(i) / jolts)
		var side: float = 1.0 if i % 2 == 0 else -1.0
		_shake_tween.tween_property(self, ^"offset", Vector2(side, side * 0.5) * reach, 0.0)
		_shake_tween.tween_interval(0.05)
	_shake_tween.tween_property(self, ^"offset", Vector2.ZERO, 0.0)


func update_player(player: Player) -> void:
	var cells: int = _battery_cells.get_child_count()
	var lit: int = ceili(player.battery.ratio * cells)
	for i: int in cells:
		var cell: ColorRect = _battery_cells.get_child(i) as ColorRect
		cell.color = Color(0.2, 0.2, 0.2)
		if i < lit:
			cell.color = Color(0.8, 0.2, 0.15) if player.battery.is_low() else Color(0.75, 0.74, 0.6)
	_battery.modulate.a = 0.9 if player.battery.is_on or player.battery.is_low() else 0.45
	_stamina.visible = player.stamina.ratio < 0.99
	_stamina_fill.size.x = _stamina.size.x * player.stamina.ratio
	_stamina_fill.color = Color(0.7, 0.2, 0.15) if player.stamina.exhausted else Color(0.7, 0.72, 0.68)
	_badge.visible = player.has_badge
	var action: String = player.interaction_prompt()
	if not action.is_empty() and player.prompt_needs_key():
		action = "[E] " + action
	_prompt.text = action
	_crosshair.visible = not player.is_hidden()


## The receipt while it is in hand, and each help until it is used.
func update_items(colleagues: Colleagues, player: Player) -> void:
	var roster: Roster = colleagues.roster
	_receipt.visible = colleagues.report.has_receipt and not colleagues.report.attached
	_light.visible = player.spare_light > 0.0
	_light_left.size.x = 16.0 * player.spare_light / colleagues.tuning.spare_light_seconds
	_light.modulate.a = 1.0 if player.is_spare_light_on() else 0.6
	_call.visible = roster.help(Roster.Who.MEETING) == Roster.Help.READY
	_hold.visible = roster.help(Roster.Who.CONTRACT) == Roster.Help.READY


func show_subtitle(text: String) -> void:
	_subtitle.text = "- %s" % text
	_subtitle_left = subtitle_seconds


func show_notice(text: String) -> void:
	_notice.text = text
	_notice_left = notice_seconds


## What to do now, when it changes. Below the notices, which come at the same time.
func show_objective(text: String) -> void:
	_objective.text = "Objetivo: %s" % text
	_objective_left = objective_seconds


## The pause shows it by itself. Comes back, with the time it had left, when the HUD runs again.
func hide_objective() -> void:
	_objective.visible = false


func show_message(sender: String, text: String, seconds: float) -> void:
	_phone_sender.text = sender
	_phone_text.text = text
	if _phone_tween != null:
		_phone_tween.kill()
	_phone_tween = create_tween()
	_phone_tween.tween_property(_phone, ^"position:y", _phone_home_y(), phone_slide_seconds)
	_phone_tween.tween_interval(seconds)
	_phone_tween.tween_property(_phone, ^"position:y", _hidden_phone_y(), phone_slide_seconds)


func _phone_home_y() -> float:
	return get_viewport().get_visible_rect().size.y - _phone.size.y + 6.0


func _hidden_phone_y() -> float:
	return get_viewport().get_visible_rect().size.y + 4.0
