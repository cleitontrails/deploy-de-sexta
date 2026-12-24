extends Node
## Boot check: the proof scene loads and has the expected nodes.

const PROOF_SCENE: String = "res://scenes/proof/proof.tscn"
const EXPECTED_NODES: Dictionary[String, String] = {
	"WorldEnvironment": "WorldEnvironment",
	"Floor": "MeshInstance3D",
	"Boxes": "Node3D",
	"Boxes/BoxA": "MeshInstance3D",
	"Camera3D": "Camera3D",
	"Camera3D/Flashlight": "SpotLight3D",
}

var _passed: int = 0
var _failed: int = 0


func _ready() -> void:
	var packed: PackedScene = load(PROOF_SCENE) as PackedScene
	_check(packed != null, "proof scene loads")
	if packed != null:
		var proof: Node = packed.instantiate()
		add_child(proof)
		_check(proof.get_script() != null, "proof scene has its script")
		for path: String in EXPECTED_NODES:
			var node: Node = proof.get_node_or_null(path)
			_check(node != null and node.is_class(EXPECTED_NODES[path]),
					"%s is a %s" % [path, EXPECTED_NODES[path]])
		var world: WorldEnvironment = proof.get_node_or_null("WorldEnvironment") as WorldEnvironment
		_check(world != null and world.environment != null and world.environment.fog_enabled,
				"fog is enabled")
	print("verify_boot: %d passed, %d failed" % [_passed, _failed])
	get_tree().quit(1 if _failed > 0 else 0)


func _check(condition: bool, label: String) -> void:
	if condition:
		_passed += 1
		print("  ok    " + label)
	else:
		_failed += 1
		printerr("  FALHOU " + label)
