extends TestCase
## A robot that shows itself with the flashlight on, beside a marked door, and runs through it when the
## Manager comes. The chase is his own decision: nothing in his head is touched.

const LEVEL: PackedScene = preload("res://scenes/level/office.tscn")
const DOORS: Array[String] = ["Pantry", "TreeRoom"]
const DISTANCES: Array[float] = [7.0, 9.0, 11.0]


func _run() -> void:
	var chases: int = 0
	var held: int = 0
	var safe: int = 0
	for id: String in DOORS:
		for i: int in DISTANCES.size():
			var result: Array[bool] = await _run_through(id, DISTANCES[i], 31 + i)
			chases += int(result[0])
			held += int(result[1])
			safe += int(result[2])
	check(chases >= 4, "robot at a door: he sees the light and comes in %d of %d tries"
			% [chases, DOORS.size() * DISTANCES.size()])
	check(held == chases, "robot at a door: held in %d of %d real chases" % [held, chases])
	check(safe == chases, "robot at a door: he does not get through while it is held (%d of %d)" % [safe, chases])


## Whether he came running, whether the door was held, and whether the player was still free when it let go.
func _run_through(id: String, distance: float, seed_value: int) -> Array[bool]:
	var level: Office = LEVEL.instantiate() as Office
	add_child(level)
	var caught: Array[bool] = [false]
	level.player_caught.connect(func(_why: ManagerBrain.Reason) -> void: caught[0] = true)
	var checkpoint: Checkpoint = Checkpoint.new()
	for who: Roster.Who in [Roster.Who.DEPLOY, Roster.Who.CONTRACT]:
		checkpoint.roster.save(who)
	checkpoint.last_saved = Roster.Who.CONTRACT
	checkpoint.renewal = 1.0
	level.begin_at_checkpoint(checkpoint, seed_value)
	await frames(5)
	var door: Door = level.get_node("Doors/" + id) as Door
	door.set_open(true)
	var room: float = 1.0 if door.global_position.x < door.to_global(Vector3(0, 0, 1)).x else -1.0
	var outside: Vector3 = door.to_global(Vector3(0, 0, -room * 1.3))
	level.player.global_position = Vector3(outside.x, 0.02, outside.z)
	var along: float = 1.0 if id == "Pantry" else -1.0 # Down the corridor, towards its middle.
	level.manager.global_position = Vector3(outside.x, 0.02, outside.z + along * distance)
	level.manager.rotation.y = 0.0 if along > 0.0 else PI
	var bot: PlayerBot = PlayerBot.new()
	add_child(bot)
	bot.setup(level.player)
	Input.action_press(&"flashlight")
	await frames(2)
	Input.action_release(&"flashlight")
	var chasing: Callable = func() -> bool:
		return level.manager.brain.state == ManagerBrain.State.CHASE
	var chased: bool = await wait_until(chasing, 10.0)
	Input.action_press(&"run")
	await bot.go_to(door.to_global(Vector3(0, 0, room * 2.4)), 0.4, 5.0)
	Input.action_release(&"run")
	var held: bool = chased and door.is_held()
	await wait_until(func() -> bool: return caught[0] or not door.is_held(), 10.0)
	print("  %s from %.0f m: chased %s, held %s, caught %s" % [id, distance, chased, held, caught[0]])
	bot.release()
	bot.queue_free()
	level.queue_free()
	await frames(3)
	return [chased, held, held and not caught[0]]
