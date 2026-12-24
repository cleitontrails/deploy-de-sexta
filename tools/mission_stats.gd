extends Node
## Measures the rescue with the robots of tests/support, over many seeds.
## User args: <cautious|careless|newcomer> <first_seed> <count> [verbose] [all|alone] [early] [once]
## "all" saves everybody, in an order that changes with the seed; "alone" does it wasting the helps.
## "early" opens the exit before saving the others. "once" stops at the first capture.

const GAME: PackedScene = preload("res://scenes/game/game.tscn")
const MAX_CAPTURES: int = 12

var _game: Game
var _quiet: Array[float] = [] ## Every stretch without a sign of the Manager.
var _rests: Array[float] = [] ## From the end of a hunt until he is felt nearby again.
var _last_quiet: float = 0.0
var _rest: float = -1.0
var _was_hunting: bool = false
var _everybody: bool = false
var _alone: bool = false
var _once: bool = false
var _early: bool = false
var _clean: int = 0 ## Escapes without a single capture.
var _escapes: int = 0
var _last_legs: Array[float] = [] ## From the last rescue until the escape.
var _helps: Dictionary[String, int] = {}


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var args: PackedStringArray = OS.get_cmdline_user_args()
	var verbose: bool = args.has("verbose")
	_alone = args.has("alone")
	_everybody = _alone or args.has("all")
	_once = args.has("once")
	_early = args.has("early")
	for i: int in args[2].to_int():
		await _measure(StringName(args[0]), args[1].to_int() + i, verbose)
	_quiet.sort()
	_rests.sort()
	print("quiet stretches: %d, median %.0f s, p90 %.0f s, max %.0f s, over 40 s: %d | rests: %d, min %.0f s, median %.0f s"
			% [_quiet.size(), _at(_quiet, 0.5), _at(_quiet, 0.9), _at(_quiet, 1.0),
			_quiet.filter(func(value: float) -> bool: return value > 40.0).size(), _rests.size(),
			_at(_rests, 0.0), _at(_rests, 0.5)])
	_last_legs.sort()
	print("escaped: %d of %d, without captures: %d | helps used: %s | last rescue to escape: min %.0f s, median %.0f s, max %.0f s"
			% [_escapes, args[2].to_int(), _clean, _helps, _at(_last_legs, 0.0), _at(_last_legs, 0.5),
			_at(_last_legs, 1.0)])
	get_tree().quit(0)


func _at(sorted: Array[float], ratio: float) -> float:
	return sorted[int(ratio * (sorted.size() - 1))] if not sorted.is_empty() else 0.0


func _physics_process(_delta: float) -> void:
	if not is_instance_valid(_game) or _game.state != Game.State.PLAYING \
			or not _game.level.manager.active:
		_last_quiet = 0.0
		_rest = -1.0
		_was_hunting = false
		return
	var level: Office = _game.level
	if level.director.quiet_time < _last_quiet and _last_quiet > 3.0:
		_quiet.append(_last_quiet)
	_last_quiet = level.director.quiet_time
	if _was_hunting and not level.manager.is_hunting():
		_rest = 0.0
	_was_hunting = level.manager.is_hunting()
	if _rest >= 0.0:
		_rest += 1.0 / 60.0
		if _rest > 3.0 and level.manager.global_position.distance_to(level.player.global_position) < 7.0:
			_rests.append(_rest)
			_rest = -1.0


func _measure(kind: StringName, seed_value: int, verbose: bool) -> void:
	var careless: bool = kind == &"careless"
	var game: Game = GAME.instantiate() as Game
	_game = game
	game.random_seed = seed_value
	add_child(game)
	await _frames(5)
	var captures: Array[String] = []
	var hides: int = 0
	var chases: int = 0
	var played: float = 0.0
	while captures.size() < (1 if careless or _once else MAX_CAPTURES):
		game.start_attempt()
		game.random_seed += 1000
		await _frames(3)
		var from: float = game.level.elapsed
		var bot: MissionBot = RescueBot.new() if _everybody else MissionBot.new()
		if _everybody:
			(bot as RescueBot).order = RescueBot.order_for(seed_value)
			(bot as RescueBot).use_helps = not _alone
			(bot as RescueBot).opens_early = _early
		add_child(bot)
		bot.start(game, kind)
		await bot.play_mission(1500.0)
		hides += bot.hides
		chases += bot.chases
		played += game.level.elapsed - from
		if verbose:
			print("\n".join(bot.log_lines))
		if _everybody:
			for help: String in (bot as RescueBot).helps_used():
				_helps[help] = _helps.get(help, 0) + 1
		if game.state != Game.State.CAUGHT:
			if game.state == Game.State.ESCAPED:
				_escapes += 1
				_clean += 1 if captures.is_empty() else 0
				if _everybody:
					_last_legs.append(game.level.elapsed - (bot as RescueBot).last_saved_at)
			bot.queue_free()
			break
		captures.append("%s@%s" % [ManagerBrain.Reason.keys()[game.level.manager.brain.reason],
				Mission.Step.keys()[bot.mission().step()]])
		bot.queue_free()
		await _frames(int(game.tuning.capture_look_seconds * 60.0) + 5)
	print("%s seed %d: %s, %.0f s played, clock %.0f s, %d captures %s, %d chases, %d hides, %d saved"
			% [kind, seed_value, Game.State.keys()[game.state], played,
			game.level.elapsed, captures.size(), captures, chases, hides,
			game.level.colleagues.roster.count()])
	game.queue_free()
	await _frames(3)


func _frames(count: int) -> void:
	for i: int in count:
		await get_tree().physics_frame
