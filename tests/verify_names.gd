extends TestCase
## Names come only from resources/names.tres, and the four coworkers are where they should be.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const LOOKS: Array[String] = ["CoworkerHooded", "CoworkerRaglan", "CoworkerVest", "CoworkerCurly"]
const SOURCES: Array[String] = ["res://scenes", "res://scripts", "res://resources"]
## Metres between a coworker and the path everybody has to walk, traced as if they were not there: half a body (0.25) plus the
## radius the navmesh keeps for the Manager (0.4).
const CLEARANCE: float = 0.65

var _game: Game


func _run() -> void:
	_test_resource()
	_test_nothing_spelled_out()
	await _test_coworkers()
	await _test_renaming()


func _open_game() -> void:
	_game = GAME.instantiate() as Game
	_game.random_seed = 4
	_game.manager_enabled = false
	add_child(_game)
	await frames(5)


func _close_game() -> void:
	_game.queue_free()
	await frames(3)


func _test_resource() -> void:
	var names: GameNames = GameNames.current()
	# Filled in, not which ones: changing a name is supposed to be safe.
	check(not names.company.is_empty() and not names.company_long.is_empty(), "names: company")
	check(not names.manager.is_empty(), "names: the Manager")
	check(names.coworkers.size() == LOOKS.size() and not names.coworkers.has(""),
			"names: the four coworkers")
	check(not [names.deploy_system, names.expenses, names.projects, names.meetings,
			names.access].has(""), "names: the five systems")


## No scene, script or resource may contain a name: only the names resource.
func _test_nothing_spelled_out() -> void:
	var names: GameNames = GameNames.current()
	var words: Array[String] = [names.company, names.manager, names.deploy_system, names.expenses,
			names.projects, names.meetings, names.access]
	words.append_array(Array(names.coworkers))
	var pattern: RegEx = RegEx.create_from_string("(?i)\\b(%s)\\b" % "|".join(words))
	check(pattern.search("%s, FIM" % names.company_long.to_upper()) != null,
			"names: the search also finds capital letters")
	var files: Array[String] = ["res://project.godot"]
	for folder: String in SOURCES:
		_collect_files(folder, files)
	var guilty: Array[String] = []
	for path: String in files:
		if path != GameNames.PATH and pattern.search(FileAccess.get_file_as_string(path)) != null:
			guilty.append(path)
	check(files.size() > 40 and guilty.is_empty(), "names: spelled out nowhere else (%d files) %s"
			% [files.size(), guilty])


func _collect_files(folder: String, files: Array[String]) -> void:
	for name_: String in DirAccess.get_files_at(folder):
		if name_.get_extension() in ["gd", "tscn", "tres"]:
			files.append(folder.path_join(name_))
	for name_: String in DirAccess.get_directories_at(folder):
		_collect_files(folder.path_join(name_), files)


func _test_coworkers() -> void:
	await _open_game()
	_game.start_attempt()
	await frames(3)
	var level: Office = _game.level
	level.player.controls_enabled = false
	var start: Vector3 = level.player.global_position
	var badge: Vector3 = level.badge.global_position
	var exit: Vector3 = level.exit_door.global_position + Vector3(0, 0, 1.0)
	var route: PackedVector3Array = await _route_without_coworkers([start, badge, exit])
	var prompt: Label = _game.get_node("Hud/Prompt") as Label
	for i: int in LOOKS.size():
		var person: Coworker = level.find_child(LOOKS[i]) as Coworker
		check(person != null and person.display_name() == GameNames.current().coworkers[i],
				"coworker: %s is on the floor" % GameNames.current().coworkers[i])
		var gap: float = _distance_to_route(person.global_position, route)
		check(gap >= CLEARANCE, "coworker: %s is out of the required path (%.1f m)"
				% [GameNames.current().coworkers[i], gap])
		# From behind, where there is room for the player.
		var spot: Vector3 = person.to_global(Vector3(0, 0, 1.1))
		level.player.global_position = Vector3(spot.x, 0.02, spot.z)
		await frames(3)
		level.player.look_at_point(person.global_position + Vector3.UP * 1.1)
		var before: Transform3D = person.global_transform
		await frames(20)
		check(prompt.text.begins_with(GameNames.current().coworkers[i]), "coworker: up close, the prompt says \"%s\""
				% prompt.text)
		check(person.global_transform == before, "coworker: %s does not move" % GameNames.current().coworkers[i])
	await _close_game()


## The route as if the coworkers were not there. The level's own navmesh already goes around them,
## so it could never show that one of them is in the way.
func _route_without_coworkers(stops: Array[Vector3]) -> PackedVector3Array:
	var region: NavigationRegion3D = _game.level.get_node("Navigation") as NavigationRegion3D
	var bodies: Array[StaticBody3D] = []
	for look: String in LOOKS:
		bodies.append(_game.level.find_child(look).get_node("Body") as StaticBody3D)
	for body: StaticBody3D in bodies:
		body.collision_layer = 0
	var open_mesh: NavigationMesh = region.navigation_mesh.duplicate() as NavigationMesh
	var source: NavigationMeshSourceGeometryData3D = NavigationMeshSourceGeometryData3D.new()
	NavigationServer3D.parse_source_geometry_data(open_mesh, source, region)
	NavigationServer3D.bake_from_source_geometry_data(open_mesh, source)
	for body: StaticBody3D in bodies:
		body.collision_layer = 1
	var original: NavigationMesh = region.navigation_mesh
	region.navigation_mesh = open_mesh
	await frames(5)
	var map: RID = _game.level.get_world_3d().navigation_map
	var route: PackedVector3Array = PackedVector3Array()
	for i: int in stops.size() - 1:
		route.append_array(NavigationServer3D.map_get_path(map, stops[i], stops[i + 1], true))
	region.navigation_mesh = original
	await frames(5)
	return route


func _distance_to_route(at: Vector3, route: PackedVector3Array) -> float:
	var best: float = INF
	var flat: Vector2 = Vector2(at.x, at.z)
	for i: int in route.size() - 1:
		best = minf(best, flat.distance_to(Geometry2D.get_closest_point_to_segment(flat,
				Vector2(route[i].x, route[i].z), Vector2(route[i + 1].x, route[i + 1].z))))
	return best


func _test_renaming() -> void:
	var names: GameNames = GameNames.current()
	var original: GameNames = names.duplicate() as GameNames
	names.company = "Acme"
	names.company_long = "Acme Ltda"
	names.manager = "Fulano"
	names.coworkers = PackedStringArray(["Um", "Dois", "Três", "Quatro"])
	names.deploy_system = "XPTO"
	names.expenses = "Gastos"
	names.projects = "Prazos"
	names.meetings = "Chamados"
	names.access = "Catraca"
	await _open_game()
	check((_game.get_node("Menus/Title/Tagline") as Label).text.contains("Acme Ltda"),
			"renaming: title")
	_game.start_attempt()
	await frames(3)
	var level: Office = _game.level
	var said: Array[String] = []
	level.message_received.connect(
			func(sender: String, text: String) -> void: said.append(sender + ": " + text))
	level.notice_requested.connect(func(text: String) -> void: said.append(text))
	level.subtitle_requested.connect(func(text: String) -> void: said.append(text))
	level._send("{meetings}", "{manager} convocou você. Agora.")
	(level.exit_door.get_node("Reader") as Interactable).interact(level.player)
	check(said == ["Chamados: Fulano convocou você. Agora.", "Catraca: crachá não reconhecido."],
			"renaming: phone and reader %s" % [said])
	level.summon_manager(level.player.global_position + Vector3(3, 0, 0))
	said.clear()
	for lines: Array[VoiceLine] in [level.manager.patrol_lines, level.manager.noise_lines,
			level.manager.search_lines, level.manager.chase_lines]:
		for line: VoiceLine in lines:
			level.manager._senses.player_distance = 1.0
			level.manager._say([line] as Array[VoiceLine])
	var spoken: String = " ".join(said)
	check(spoken.contains("XPTO") and spoken.contains("Gastos") and not spoken.contains("{"),
			"renaming: the Manager's lines")
	var world: String = ""
	for node: Node in level.find_children("*", "WorldText", true, false):
		var text: WorldText = node as WorldText
		world += "\n" + "\n".join(text._lines)
	var all_there: bool = not world.contains("{")
	for word: String in ["Fulano", "XPTO", "Gastos", "Prazos", "Chamados", "Catraca"]:
		all_there = all_there and world.contains(word)
	check(all_there, "renaming: screens, posters and signs")
	check((level.find_child("CompanySign", true, false) as PixelSign).text == "ACME",
			"renaming: the sign on the wall")
	check((level.find_child("CoworkerCurly") as Coworker).get_node("Interactable").get(&"prompt")
			.begins_with("Quatro"), "renaming: the coworkers' prompts")
	level.player_caught.emit(ManagerBrain.Reason.HIDING)
	check((_game.get_node("Menus/Caught/Reason") as Label).text
			== "Fulano viu você entrar no esconderijo.", "renaming: the capture screen")
	await _close_game()
	for property: String in ["company", "company_long", "manager", "coworkers", "deploy_system",
			"expenses", "projects", "meetings", "access"]:
		names.set(property, original.get(property))
	await _open_game()
	check((_game.get_node("Menus/Title/Tagline") as Label).text.contains(original.company_long),
			"renaming: the original names are back")
	await _close_game()
