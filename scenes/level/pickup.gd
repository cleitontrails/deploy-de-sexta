class_name Pickup
extends Node3D
## Item picked up with E. The badge opens the exit; batteries recharge the flashlight.

signal collected(kind: Kind)

enum Kind { BADGE, BATTERY }

@export var kind: Kind = Kind.BADGE

@onready var _interactable: Interactable = $Interactable


func _ready() -> void:
	_interactable.prompt = "Pegar crachá" if kind == Kind.BADGE else "Pegar pilhas"
	_interactable.interacted.connect(_on_interacted)
	($Badge as Node3D).visible = kind == Kind.BADGE
	($Batteries as Node3D).visible = kind == Kind.BATTERY


func _on_interacted(player: Player) -> void:
	player.collect(kind)
	collected.emit(kind)
	queue_free()
