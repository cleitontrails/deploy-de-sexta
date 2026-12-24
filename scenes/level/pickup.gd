class_name Pickup
extends Node3D
## Item picked up with E. The badge opens the exit; batteries recharge the flashlight; the receipt
## belongs to somebody's expense report.

signal collected(kind: Kind)

enum Kind { BADGE, BATTERY, RECEIPT }

const PROMPTS: Dictionary[Kind, String] = {
	Kind.BADGE: "Pegar crachá", Kind.BATTERY: "Pegar pilhas", Kind.RECEIPT: "Pegar nota fiscal"}

@export var kind: Kind = Kind.BADGE

@onready var _interactable: Interactable = $Interactable


func _ready() -> void:
	_interactable.prompt = PROMPTS[kind]
	_interactable.interacted.connect(_on_interacted)
	($Badge as Node3D).visible = kind == Kind.BADGE
	($Batteries as Node3D).visible = kind == Kind.BATTERY
	($Receipt as Node3D).visible = kind == Kind.RECEIPT


func _on_interacted(player: Player) -> void:
	player.collect(kind)
	collected.emit(kind)
	queue_free()
