class_name Interactable
extends Area3D
## Something the player can use with "interact". The owner reacts to the signal.

signal interacted(player: Player)

@export var prompt: String = "Usar"
@export var enabled: bool = true
@export var needs_key: bool = true ## False when the prompt only informs.


func interact(player: Player) -> void:
	if enabled:
		interacted.emit(player)
