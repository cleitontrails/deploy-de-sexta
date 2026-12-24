extends "res://tools/level_kit.gd"
## The Manager and the four coworkers: block caricatures made only from written descriptions.
## They are told apart by silhouette and colour; the names live in resources/names.tres.

const SKIN: Color = Color(0.9, 0.76, 0.64)
const NAVY: Color = Color(0.12, 0.17, 0.36)
const JEANS: Color = Color(0.2, 0.25, 0.36)
const BLACK: Color = Color(0.09, 0.09, 0.1)
const WHITE_CLOTH: Color = Color(0.9, 0.9, 0.88)
const ROYAL: Color = Color(0.14, 0.3, 0.95)
const CURLY_TROUSER: Color = Color(0.26, 0.26, 0.3)
const VEST_TROUSER: Color = Color(0.17, 0.17, 0.2)
const VEST_SHIRT: Color = Color(0.11, 0.11, 0.12)
const LANYARD: Color = Color(0.1, 0.32, 0.85)
const HIP: float = 0.88
const SEAT: float = 0.54


func _build_manager_body() -> Node3D:
	var root: Node3D = _scripted("ManagerBody", "res://scenes/manager/manager_body.gd")
	# Origin at the feet, facing -Z, 2.15 m tall.
	var trouser: Color = Color(0.13, 0.13, 0.16)
	for side: int in [-1, 1]:
		var leg: Node3D = _pivot(root, "LeftLeg" if side < 0 else "RightLeg",
				Vector3(0.12 * side, 1.02, 0))
		_shape_mesh(leg, "Mesh", [
			_block(Vector3(0.17, 0.96, 0.19), Vector3(0, -0.48, 0), trouser),
			_block(Vector3(0.16, 0.09, 0.33), Vector3(0, -0.975, -0.06), BLACK)])
	var torso: Node3D = _pivot(root, "Torso", Vector3(0, 1.02, 0))
	var chest: Array[Dictionary] = [
		_block(Vector3(0.52, 0.74, 0.26), Vector3(0, 0.33, 0), Color.WHITE, "suit"),
		_block(Vector3(0.62, 0.12, 0.28), Vector3(0, 0.66, 0), Color.WHITE, "suit"),
		_panel(Vector2(0.5, 0.72), Vector3(0, 0.35, -0.145), "shirt"),
		_block(Vector3(0.12, 0.12, 0.12), Vector3(0, 0.76, 0), SKIN)]
	_lanyard(chest, 0.7, 0.34, -0.155, LANYARD, Color.WHITE)
	_shape_mesh(torso, "Mesh", chest)
	var head: Node3D = _pivot(torso, "Head", Vector3(0, 0.8, 0))
	_shape_mesh(head, "Mesh", _manager_head())
	for side: int in [-1, 1]:
		var arm: Node3D = _pivot(torso, "LeftArm" if side < 0 else "RightArm",
				Vector3(0.33 * side, 0.68, 0))
		var pieces: Array[Dictionary] = [
			_block(Vector3(0.12, 0.72, 0.14), Vector3(0, -0.34, 0), Color.WHITE, "suit"),
			_block(Vector3(0.1, 0.03, 0.12), Vector3(0, -0.71, 0), WHITE_CLOTH),
			_block(Vector3(0.09, 0.16, 0.1), Vector3(0, -0.79, 0), Color.WHITE, "skin")]
		if side > 0:
			pieces.append(_block(Vector3(0.09, 0.03, 0.17), Vector3(0, -0.89, 0), Color.WHITE, "tube"))
		_shape_mesh(arm, "Mesh", pieces)
	# The phone's cold light on his face is what makes him readable in the dark.
	var glow: OmniLight3D = _omni(torso, "PhoneGlow", Vector3(0.12, 0.72, -0.5),
			Color(0.6, 0.8, 1.0), 0.55, 1.6, 0xFFFFF)
	glow.omni_attenuation = 1.2
	return root


## Spiky hair, dark on top and grey on the sides; thick moustache and a tuft under the lip.
func _manager_head() -> Array[Dictionary]:
	var dark: Color = Color(0.13, 0.12, 0.12)
	var grey: Color = Color(0.72, 0.72, 0.74)
	var parts: Array[Dictionary] = [
		_block(Vector3(0.25, 0.33, 0.25), Vector3(0, 0.165, 0), Color.WHITE, "skin"),
		_panel(Vector2(0.25, 0.33), Vector3(0, 0.165, -0.13), "face"),
		_block(Vector3(0.265, 0.05, 0.265), Vector3(0, 0.335, 0.002), dark),
		_block(Vector3(0.035, 0.19, 0.22), Vector3(-0.136, 0.245, 0.03), grey),
		_block(Vector3(0.035, 0.19, 0.22), Vector3(0.136, 0.245, 0.03), grey),
		_block(Vector3(0.26, 0.2, 0.02), Vector3(0, 0.235, 0.133), grey),
		_block(Vector3(0.15, 0.036, 0.03), Vector3(0, 0.143, -0.142), dark),
		_block(Vector3(0.03, 0.035, 0.03), Vector3(-0.08, 0.126, -0.14), dark),
		_block(Vector3(0.03, 0.035, 0.03), Vector3(0.08, 0.126, -0.14), dark),
		_block(Vector3(0.035, 0.035, 0.025), Vector3(0, 0.025, -0.138), dark)]
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 7
	for x: int in 5:
		for z: int in 4:
			var tall: float = rng.randf_range(0.07, 0.13)
			parts.append(_block(Vector3(0.035, tall, 0.035),
					Vector3(-0.1 + 0.05 * x, 0.355 + tall * 0.4, -0.1 + 0.066 * z), dark, "paint",
					Vector3(rng.randf_range(-22, 10), 0, (2 - x) * 7 + rng.randf_range(-8, 8))))
	return parts


## A ribbon from the neck down to the badge.
func _lanyard(parts: Array[Dictionary], top: float, bottom: float, front: float, ribbon: Color,
		card: Color) -> void:
	var run: float = top - bottom
	for side: int in [-1, 1]:
		var tilt: float = rad_to_deg(atan2(0.09, run))
		parts.append(_block(Vector3(0.024, sqrt(run * run + 0.0081), 0.012),
				Vector3(0.045 * side, (top + bottom) * 0.5, front), ribbon, "paint",
				Vector3(0, 0, -tilt * side)))
	if card == Color.WHITE:
		parts.append(_block(Vector3(0.1, 0.13, 0.012), Vector3(0, bottom - 0.065, front), WHITE_CLOTH))
		parts.append(_panel(Vector2(0.1, 0.13), Vector3(0, bottom - 0.065, front - 0.008), "badge"))
	else:
		parts.append(_block(Vector3(0.1, 0.13, 0.014), Vector3(0, bottom - 0.065, front), card))
		parts.append(_block(Vector3(0.05, 0.05, 0.014), Vector3(0, bottom - 0.05, front - 0.003), SKIN))


# --- Coworkers

func _save_coworkers() -> void:
	_save(_build_hooded(), "res://scenes/coworkers/hooded.tscn")
	_save(_build_raglan(), "res://scenes/coworkers/raglan.tscn")
	_save(_build_vest(), "res://scenes/coworkers/vest.tscn")
	_save(_build_curly(), "res://scenes/coworkers/curly.tscn")
	_save(_build_standing_body(_curly_look, CURLY_TROUSER, WHITE_CLOTH, ROYAL, SKIN),
			"res://scenes/coworkers/companion_body.tscn")
	_save(_build_standing_body(_hooded_look, JEANS, BLACK, Color.WHITE, Color.WHITE, "plaid"),
			"res://scenes/coworkers/hooded_body.tscn")
	_save(_build_standing_body(_raglan_look, JEANS, BLACK, NAVY, NAVY),
			"res://scenes/coworkers/raglan_body.tscn")
	_save(_build_standing_body(_vest_look, VEST_TROUSER, BLACK, VEST_SHIRT, SKIN),
			"res://scenes/coworkers/vest_body.tscn")


## Legs, torso and head pivots, collision and the prompt. Facing -Z, origin on the floor.
func _coworker(index: int, line: String, seated: bool, trouser: Color) -> Node3D:
	var root: Node3D = _scripted("Coworker", "res://scenes/coworkers/coworker.gd")
	root.set(&"index", index)
	root.set(&"line", line)
	var hip: float = SEAT if seated else HIP
	var legs: Array[Dictionary] = []
	for side: int in [-1, 1]:
		var x: float = 0.11 * side
		if seated:
			legs.append(_block(Vector3(0.16, 0.16, 0.46), Vector3(x, hip, -0.2), trouser))
			legs.append(_block(Vector3(0.14, 0.44, 0.15), Vector3(x, 0.28, -0.38), trouser))
			legs.append(_block(Vector3(0.13, 0.08, 0.27), Vector3(x, 0.04, -0.43), BLACK))
		else:
			legs.append(_block(Vector3(0.16, 0.82, 0.18), Vector3(x, 0.47, 0), trouser))
			legs.append(_block(Vector3(0.14, 0.08, 0.28), Vector3(x, 0.04, -0.05), BLACK))
	_shape_mesh(root, "Legs", legs)
	var torso: Node3D = _pivot(root, "Torso", Vector3(0, hip, 0))
	_pivot(torso, "Head", Vector3(0, 0.63, 0))
	var tall: float = hip + 0.95
	_collider(root, "Body", Vector3(0.5, tall, 0.44), Vector3(0, tall * 0.5, 0))
	_interactable(root, "Interactable", Vector3(0.75, tall, 0.75), Vector3(0, tall * 0.5, 0), "")
	(root.get_node("Interactable") as Area3D).set(&"needs_key", false)
	return root


func _torso_parts(cloth: Color, material: String = "paint") -> Array[Dictionary]:
	return [
		_block(Vector3(0.43, 0.58, 0.25), Vector3(0, 0.27, 0), cloth, material),
		_block(Vector3(0.5, 0.1, 0.25), Vector3(0, 0.51, 0), cloth, material),
		_block(Vector3(0.12, 0.1, 0.12), Vector3(0, 0.6, 0), SKIN)]


func _head_parts(face: String) -> Array[Dictionary]:
	return [
		_block(Vector3(0.24, 0.29, 0.24), Vector3(0, 0.145, 0), Color.WHITE, "skin"),
		_panel(Vector2(0.24, 0.29), Vector3(0, 0.145, -0.124), face)]


## Upper arm and forearm. The angles are the shoulder's and the elbow's; positive X is forward.
func _arm(torso: Node3D, side: int, shoulder: Vector3, elbow: Vector3, upper: Color, lower: Color,
		held: Array[Dictionary] = [], material: String = "paint") -> void:
	var arm: Node3D = _pivot(torso, "LeftArm" if side < 0 else "RightArm",
			Vector3(0.28 * side, 0.5, 0))
	arm.rotation_degrees = shoulder
	var bare: bool = lower == SKIN
	_shape_mesh(arm, "Mesh", [_block(Vector3(0.13, 0.32, 0.14), Vector3(0, -0.13, 0), upper, material)])
	var forearm: Node3D = _pivot(arm, "Forearm", Vector3(0, -0.28, 0))
	forearm.rotation_degrees = elbow
	var pieces: Array[Dictionary] = [
		_block(Vector3(0.09 if bare else 0.115, 0.28, 0.1 if bare else 0.12), Vector3(0, -0.13, 0),
				lower, "paint" if bare else material),
		_block(Vector3(0.08, 0.12, 0.09), Vector3(0, -0.32, 0), SKIN)]
	pieces.append_array(held)
	_shape_mesh(forearm, "Mesh", pieces)


## Plaid hooded sweatshirt with the hood up and a full dark beard; hands stopped over the keys.
func _build_hooded() -> Node3D:
	var root: Node3D = _coworker(0, "{name} não responde.\nMas o cursor dele voltou a piscar.", true, JEANS)
	var torso: Node3D = root.get_node("Torso") as Node3D
	var head: Node3D = torso.get_node("Head") as Node3D
	_hooded_look(torso, head)
	head.rotation_degrees = Vector3(-4, -52, 4) # Over the shoulder, towards who arrives.
	for side: int in [-1, 1]:
		_arm(torso, side, Vector3(38, 0, -4 * side), Vector3(48 + 8 * side, 0, 0), Color.WHITE,
				Color.WHITE, [], "plaid")
	return root


func _hooded_look(torso: Node3D, head: Node3D) -> void:
	var grey: Color = Color(0.6, 0.6, 0.62)
	var body: Array[Dictionary] = _torso_parts(Color.WHITE, "plaid")
	body.append(_block(Vector3(0.3, 0.14, 0.03), Vector3(0, 0.12, -0.13), Color.WHITE, "plaid"))
	body.append(_block(Vector3(0.36, 0.12, 0.32), Vector3(0, 0.6, 0.02), Color.WHITE, "plaid"))
	_lanyard(body, 0.55, 0.3, -0.14, LANYARD, Color.WHITE)
	_shape_mesh(torso, "Mesh", body)
	var parts: Array[Dictionary] = _head_parts("face_hooded")
	var beard: Color = Color(0.24, 0.16, 0.12)
	parts.append(_block(Vector3(0.22, 0.12, 0.05), Vector3(0, 0.02, -0.13), beard))
	parts.append(_block(Vector3(0.15, 0.07, 0.05), Vector3(0, -0.05, -0.12), beard))
	parts.append(_block(Vector3(0.36, 0.07, 0.36), Vector3(0, 0.335, 0.01), Color.WHITE, "plaid"))
	parts.append(_block(Vector3(0.24, 0.05, 0.26), Vector3(0, 0.385, 0.04), Color.WHITE, "plaid"))
	parts.append(_block(Vector3(0.36, 0.4, 0.06), Vector3(0, 0.15, 0.16), Color.WHITE, "plaid"))
	parts.append(_block(Vector3(0.3, 0.03, 0.04), Vector3(0, 0.292, -0.165), grey))
	for side: int in [-1, 1]:
		parts.append(_block(Vector3(0.055, 0.4, 0.34), Vector3(0.155 * side, 0.13, 0.01), Color.WHITE,
				"plaid"))
		parts.append(_block(Vector3(0.03, 0.34, 0.04), Vector3(0.137 * side, 0.13, -0.165), grey))
	_shape_mesh(head, "Mesh", parts)


## White T-shirt with navy raglan sleeves, sunglasses on the collar, hair combed up; a sip of
## coffee that never ends.
func _build_raglan() -> Node3D:
	var root: Node3D = _coworker(1, "{name} não responde. O café esfriou.\nOs olhos dele seguem você. Ele ouve.", false, JEANS)
	var torso: Node3D = root.get_node("Torso") as Node3D
	var head: Node3D = torso.get_node("Head") as Node3D
	_raglan_look(torso, head)
	head.rotation_degrees = Vector3(6, -8, 0)
	var mug: Array[Dictionary] = [
		_block(Vector3(0.09, 0.09, 0.1), Vector3(0, -0.35, -0.09), Color(0.85, 0.2, 0.16))]
	_arm(torso, 1, Vector3(42, 0, -10), Vector3(82, 0, -14), NAVY, NAVY, mug)
	_arm(torso, -1, Vector3(-4, 0, -5), Vector3(14, 0, 0), NAVY, NAVY)
	return root


func _raglan_look(torso: Node3D, head: Node3D) -> void:
	var body: Array[Dictionary] = _torso_parts(WHITE_CLOTH)
	for side: int in [-1, 1]:
		# The raglan seam: the sleeve's colour climbs diagonally to the collar.
		body.append(_block(Vector3(0.13, 0.27, 0.262), Vector3(0.185 * side, 0.45, 0), NAVY, "paint",
				Vector3(0, 0, 24 * side)))
	body.append(_block(Vector3(0.17, 0.03, 0.26), Vector3(0, 0.555, 0), NAVY))
	body.append(_block(Vector3(0.075, 0.05, 0.03), Vector3(-0.045, 0.45, -0.15), BLACK))
	body.append(_block(Vector3(0.075, 0.05, 0.03), Vector3(0.045, 0.45, -0.15), BLACK))
	body.append(_block(Vector3(0.18, 0.014, 0.03), Vector3(0, 0.478, -0.15), BLACK))
	_lanyard(body, 0.55, 0.26, -0.138, LANYARD, Color.WHITE)
	_shape_mesh(torso, "Mesh", body)
	var dark: Color = Color(0.15, 0.12, 0.11)
	var parts: Array[Dictionary] = _head_parts("face_stubble")
	parts.append(_block(Vector3(0.255, 0.06, 0.25), Vector3(0, 0.3, 0.005), dark))
	parts.append(_block(Vector3(0.255, 0.18, 0.05), Vector3(0, 0.22, 0.11), dark))
	parts.append(_block(Vector3(0.012, 0.13, 0.16), Vector3(-0.125, 0.24, 0.03), dark))
	parts.append(_block(Vector3(0.012, 0.13, 0.16), Vector3(0.125, 0.24, 0.03), dark))
	parts.append(_block(Vector3(0.23, 0.11, 0.07), Vector3(0, 0.355, -0.085), dark, "paint",
			Vector3(14, 0, 0)))
	parts.append(_block(Vector3(0.21, 0.07, 0.1), Vector3(0, 0.345, 0.0), dark))
	_shape_mesh(head, "Mesh", parts)


## Black leather vest with white patches over a black T-shirt, a very long beard, long hair tied
## back, arms crossed.
func _build_vest() -> Node3D:
	var root: Node3D = _coworker(2, "{name} travou de braços cruzados.\nUm dedo bate no braço: S.O.S.", false, VEST_TROUSER)
	var torso: Node3D = root.get_node("Torso") as Node3D
	var head: Node3D = torso.get_node("Head") as Node3D
	_vest_look(torso, head, true)
	head.rotation_degrees = Vector3(-4, 0, -3)
	for side: int in [-1, 1]:
		var arm: Node3D = _pivot(torso, "LeftArm" if side < 0 else "RightArm",
				Vector3(0.3 * side, 0.51, 0))
		arm.rotation_degrees = Vector3(28, 0, 0)
		_shape_mesh(arm, "Mesh", [
			_block(Vector3(0.15, 0.17, 0.16), Vector3(0, -0.05, 0), VEST_SHIRT),
			_block(Vector3(0.11, 0.2, 0.12), Vector3(0, -0.21, 0), SKIN)])
	return root


func _vest_look(torso: Node3D, head: Node3D, arms_crossed: bool = false) -> void:
	var leather: Color = Color(0.21, 0.19, 0.19)
	var brown: Color = Color(0.66, 0.46, 0.29)
	var body: Array[Dictionary] = [
		_block(Vector3(0.48, 0.6, 0.27), Vector3(0, 0.27, 0), leather),
		_block(Vector3(0.52, 0.08, 0.26), Vector3(0, 0.53, 0), leather),
		_panel(Vector2(0.48, 0.6), Vector3(0, 0.27, -0.14), "vest"),
		_block(Vector3(0.13, 0.1, 0.13), Vector3(0, 0.6, 0), SKIN),
		# Patches on the back too: he is often seen from behind.
		_block(Vector3(0.3, 0.07, 0.01), Vector3(0, 0.46, 0.138), WHITE_CLOTH),
		_block(Vector3(0.2, 0.16, 0.01), Vector3(0, 0.3, 0.138), WHITE_CLOTH),
		_block(Vector3(0.3, 0.06, 0.01), Vector3(0, 0.13, 0.138), WHITE_CLOTH)]
	if arms_crossed:
		# Forearms one over the other.
		body.append(_block(Vector3(0.4, 0.095, 0.1), Vector3(-0.02, 0.21, -0.22), SKIN, "paint",
				Vector3(0, 0, 9)))
		body.append(_block(Vector3(0.36, 0.095, 0.1), Vector3(0.03, 0.25, -0.27), SKIN, "paint",
				Vector3(0, 0, -10)))
		body.append(_block(Vector3(0.09, 0.09, 0.08), Vector3(-0.19, 0.29, -0.27), SKIN))
	_lanyard(body, 0.55, 0.12, -0.152, LANYARD, Color.WHITE)
	_shape_mesh(torso, "Mesh", body)
	var parts: Array[Dictionary] = _head_parts("face_longbeard")
	parts.append(_block(Vector3(0.26, 0.06, 0.26), Vector3(0, 0.3, 0.006), brown))
	parts.append(_block(Vector3(0.26, 0.24, 0.05), Vector3(0, 0.19, 0.12), brown))
	parts.append(_block(Vector3(0.015, 0.2, 0.18), Vector3(-0.127, 0.21, 0.04), brown))
	parts.append(_block(Vector3(0.015, 0.2, 0.18), Vector3(0.127, 0.21, 0.04), brown))
	parts.append(_block(Vector3(0.1, 0.09, 0.09), Vector3(0, 0.2, 0.18), brown))
	parts.append(_block(Vector3(0.09, 0.34, 0.06), Vector3(0, 0.0, 0.19), brown))
	parts.append(_block(Vector3(0.26, 0.15, 0.1), Vector3(0, 0.03, -0.12), brown))
	parts.append(_block(Vector3(0.23, 0.14, 0.1), Vector3(0, -0.1, -0.14), brown.darkened(0.08)))
	parts.append(_block(Vector3(0.16, 0.13, 0.08), Vector3(0, -0.22, -0.15), brown.darkened(0.16)))
	_shape_mesh(head, "Mesh", parts)


## The youngest: short curly hair, no beard, royal blue T-shirt, dark lanyard with a light green
## badge; one hand on the head, looking at the screen.
func _build_curly() -> Node3D:
	var root: Node3D = _coworker(3, "{name} não responde. Carregando...", true, CURLY_TROUSER)
	var interactable: Area3D = root.get_node("Interactable") as Area3D
	interactable.set(&"needs_key", true)
	root.set(&"line", "Sacudir {name}")
	var torso: Node3D = root.get_node("Torso") as Node3D
	var head: Node3D = torso.get_node("Head") as Node3D
	head.rotation_degrees = Vector3(-4, 12, 7)
	_curly_look(torso, head)
	_arm(torso, -1, Vector3(40, 0, 6), Vector3(46, 0, 0), ROYAL, SKIN)
	_arm(torso, 1, Vector3(96, 0, 24), Vector3(104, 0, 20), ROYAL, SKIN)
	return root


## Somebody on his feet: legs with knees, so that he can bend over and curl up. [param look] dresses
## torso and head like the one who was stuck.
func _build_standing_body(look: Callable, trouser: Color, shoes: Color, sleeve: Color, forearm: Color,
		cloth: String = "paint") -> Node3D:
	var root: Node3D = _scripted("CompanionBody", "res://scenes/coworkers/companion_body.gd")
	for side: int in [-1, 1]:
		var leg: Node3D = _pivot(root, "LeftLeg" if side < 0 else "RightLeg",
				Vector3(0.11 * side, HIP, 0))
		_shape_mesh(leg, "Mesh", [
			_block(Vector3(0.16, 0.44, 0.18), Vector3(0, -0.2, 0), trouser)])
		var shin: Node3D = _pivot(leg, "Shin", Vector3(0, -0.42, 0))
		_shape_mesh(shin, "Mesh", [
			_block(Vector3(0.14, 0.42, 0.15), Vector3(0, -0.19, 0), trouser),
			_block(Vector3(0.14, 0.08, 0.28), Vector3(0, -0.42, -0.05), shoes)])
	var torso: Node3D = _pivot(root, "Torso", Vector3(0, HIP, 0))
	look.call(torso, _pivot(torso, "Head", Vector3(0, 0.63, 0)))
	for side: int in [-1, 1]:
		_arm(torso, side, Vector3.ZERO, Vector3(12, 0, 0), sleeve, forearm, [], cloth)
	return root


func _curly_look(torso: Node3D, head: Node3D) -> void:
	var body: Array[Dictionary] = _torso_parts(ROYAL)
	_lanyard(body, 0.55, 0.28, -0.14, Color(0.1, 0.1, 0.12), Color(0.62, 1.0, 0.62))
	_shape_mesh(torso, "Mesh", body)
	head.scale = Vector3(0.96, 0.96, 0.96)
	var parts: Array[Dictionary] = _head_parts("face_young")
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 21
	for x: int in 5:
		for y: int in 4:
			for z: int in 5:
				var at: Vector3 = Vector3(-0.12 + 0.06 * x, 0.17 + 0.055 * y, -0.11 + 0.06 * z)
				# Only a cap around the skull, leaving the face clear.
				var outside: bool = absf(at.x) > 0.1 or at.y > 0.29 or at.z > 0.1
				if not outside or (at.z < -0.08 and at.y < 0.29) or (at.z < -0.02 and at.y < 0.2):
					continue
				var size: float = rng.randf_range(0.055, 0.08)
				var shade: float = rng.randf_range(0.8, 1.2)
				parts.append(_block(Vector3(size, size, size), at, Color(0.5, 0.33, 0.2) * shade,
						"paint", Vector3(rng.randf_range(0, 45), rng.randf_range(0, 45), 0)))
	_shape_mesh(head, "Mesh", parts)
