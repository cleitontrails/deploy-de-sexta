extends TestCase
## Pure logic of phase 4: who is saved, the three missions, the helps, the escalation, the endings
## and the last stretch of the Manager.

const STEP: float = 1.0 / 60.0

var _colleagues: ColleagueTuning = preload("res://resources/tuning/colleagues.tres")
var _escalation: EscalationTuning = preload("res://resources/tuning/escalation.tres")
var _manager: ManagerTuning = preload("res://resources/tuning/manager.tres")
var _director: DirectorTuning = preload("res://resources/tuning/director.tres")


func _run() -> void:
	_test_roster()
	_test_helps()
	_test_roster_copy()
	_test_report()
	_test_meeting()
	_test_renewal()
	_test_escalation()
	_test_guard()
	_test_distraction()
	_test_light()
	_test_endings()


func _roster(saved: Array[Roster.Who]) -> Roster:
	var roster: Roster = Roster.new()
	roster.save(Roster.Who.DEPLOY)
	for who: Roster.Who in saved:
		roster.save(who)
	return roster


func _test_roster() -> void:
	var roster: Roster = Roster.new()
	check(not roster.save(Roster.Who.MEETING) and roster.count() == 0,
			"roster: nobody else before the systems are back")
	check(roster.save(Roster.Who.DEPLOY) and roster.is_online() and roster.escalation() == 0,
			"roster: the first one brings the systems back, with no escalation")
	check(roster.missing() == Roster.OTHERS, "roster: three left to save")
	check(roster.save(Roster.Who.CONTRACT) and not roster.save(Roster.Who.CONTRACT)
			and roster.count() == 2, "roster: each one counts once")
	roster.save(Roster.Who.EXPENSES)
	check(not roster.is_complete() and roster.missing() == [Roster.Who.MEETING],
			"roster: knows who is missing")
	roster.save(Roster.Who.MEETING)
	check(roster.is_complete() and roster.escalation() == 3, "roster: complete with the four")


func _test_helps() -> void:
	var roster: Roster = Roster.new()
	check(roster.help(Roster.Who.MEETING) == Roster.Help.NONE and not roster.use_help(Roster.Who.MEETING),
			"help: none before the rescue")
	roster = _roster(Roster.OTHERS)
	check(roster.help(Roster.Who.DEPLOY) == Roster.Help.NONE, "help: the first one leaves none")
	for who: Roster.Who in Roster.OTHERS:
		check(roster.help(who) == Roster.Help.READY and roster.use_help(who)
				and not roster.use_help(who) and roster.help(who) == Roster.Help.USED,
				"help: %s only once" % Roster.Who.keys()[who])
	roster = _roster([Roster.Who.EXPENSES])
	check(roster.start_help(Roster.Who.EXPENSES) and not roster.start_help(Roster.Who.EXPENSES)
			and roster.use_help(Roster.Who.EXPENSES), "help: the one that lasts starts and ends once")


func _test_roster_copy() -> void:
	var roster: Roster = _roster([Roster.Who.MEETING])
	var copy: Roster = roster.copy()
	roster.save(Roster.Who.CONTRACT)
	roster.use_help(Roster.Who.MEETING)
	check(copy.count() == 2 and copy.help(Roster.Who.MEETING) == Roster.Help.READY,
			"copy: what happens later does not change the checkpoint")
	roster.restore(copy)
	roster.use_help(Roster.Who.MEETING)
	check(roster.count() == 2 and copy.help(Roster.Who.MEETING) == Roster.Help.READY,
			"copy: nor does the attempt that starts from it")


func _test_report() -> void:
	var report: ExpenseReport = ExpenseReport.new()
	check(not report.attach(true), "report: refused without the receipt")
	check(report.take_receipt() and not report.take_receipt(), "report: the receipt is taken once")
	check(not report.attach(false) and report.has_receipt, "report: with the systems down, kept")
	check(report.attach(true) and not report.attach(true), "report: attached once")


func _test_meeting() -> void:
	var meeting: EndlessMeeting = EndlessMeeting.new()
	check(not meeting.switch_off(0, false) and meeting.remaining() == 3,
			"meeting: goes on while the systems are down")
	check(meeting.switch_off(2, true) and not meeting.switch_off(2, true) and not meeting.is_over(),
			"meeting: one switch is not enough, and each counts once")
	meeting.switch_off(0, true)
	meeting.switch_off(1, true)
	check(meeting.is_over(), "meeting: over with the three off")


func _test_renewal() -> void:
	var seconds: float = _colleagues.renewal_seconds
	var renewal: ContractRenewal = ContractRenewal.new(seconds, _colleagues.renewal_expiry)
	var signed: int = 0
	var held: float = 0.0
	while not renewal.is_done() and held < 60.0:
		held += STEP
		signed += 1 if renewal.hold(STEP) else 0
	check(signed == ContractRenewal.STEPS and absf(held - seconds) < 0.2,
			"renewal: three steps in %.1f s" % held)
	renewal = ContractRenewal.new(seconds, _colleagues.renewal_expiry)
	for i: int in int(seconds * 0.5 / STEP): # One step and a half.
		renewal.hold(STEP)
	for i: int in 600:
		renewal.rest(STEP)
	check(renewal.signed_steps() == 1 and is_equal_approx(renewal.progress, 1.0 / 3.0),
			"renewal: letting go loses the step, not what was signed")
	check(not renewal.rest(STEP), "renewal: and then nothing else")


func _test_escalation() -> void:
	var same: ManagerTuning = _escalation.manager(_manager, 0)
	var calm: DirectorTuning = _escalation.director(_director, 0)
	check(is_equal_approx(same.inspect_chance, _manager.inspect_chance)
			and is_equal_approx(same.patrol_speed, _manager.patrol_speed)
			and is_equal_approx(calm.relief_seconds, _director.relief_seconds)
			and is_equal_approx(calm.quiet_seconds, _director.quiet_seconds),
			"escalation: with only the first one, nothing changes")
	var worse: bool = true
	for level: int in range(1, 4):
		var before: ManagerTuning = _escalation.manager(_manager, level - 1)
		var after: ManagerTuning = _escalation.manager(_manager, level)
		worse = worse and after.inspect_chance > before.inspect_chance \
				and after.inspect_radius > before.inspect_radius \
				and after.patrol_speed > before.patrol_speed \
				and _escalation.director(_director, level).relief_seconds \
				< _escalation.director(_director, level - 1).relief_seconds
	check(worse, "escalation: each colleague makes him worse")
	var last: ManagerTuning = _escalation.manager(_manager, 3)
	check(last.inspect_chance <= _escalation.max_inspect_chance
			and last.patrol_speed < last.investigate_speed and last.chase_speed == _manager.chase_speed
			and last.catch_distance == _manager.catch_distance
			and _escalation.director(_director, 3).relief_seconds >= _escalation.min_relief_seconds,
			"escalation: and still fair (same chase, some rest)")


func _points() -> PackedVector3Array:
	var points: PackedVector3Array = PackedVector3Array()
	for i: int in 12:
		points.append(Vector3(0, 0, -4.0 * i))
	return points


func _test_guard() -> void:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	rng.seed = 4
	var planner: PatrolPlanner = PatrolPlanner.new(_manager, _points(), rng, _director)
	planner.guarded = PackedInt32Array([9, 10, 11])
	var inside: bool = true
	for i: int in 60:
		inside = inside and planner.next_point(Vector3.ZERO, TensionDirector.Pull.AWAY,
				Vector3(0, 0, -44)).z <= -36.0
	check(inside, "guard: keeps to the guarded points, whatever the director asks")
	planner.guarded = PackedInt32Array()
	var out: bool = false
	for i: int in 60:
		out = out or planner.next_point(Vector3.ZERO, TensionDirector.Pull.FREE,
				Vector3(0, 0, -44)).z > -36.0
	check(out, "guard: and leaves when it is lifted")


func _test_distraction() -> void:
	var rng: RandomNumberGenerator = RandomNumberGenerator.new()
	var planner: PatrolPlanner = PatrolPlanner.new(_manager, _points(), rng, _director)
	var brain: ManagerBrain = ManagerBrain.new(_manager, planner, Vector3.ZERO)
	check(brain.distract(Vector3(5, 0, 5), 9.0) and brain.state == ManagerBrain.State.INVESTIGATE
			and brain.target == Vector3(5, 0, 5), "distraction: goes to look")
	var senses: ManagerSenses = ManagerSenses.new()
	senses.arrived = true
	senses.player_distance = 60.0
	var stayed: float = 0.0
	while brain.state == ManagerBrain.State.INVESTIGATE and stayed < 30.0:
		brain.tick(STEP, senses)
		stayed += STEP
	check(absf(stayed - 9.0) < 0.2, "distraction: and stays there for %.1f s" % stayed)
	brain._start_chase(ManagerBrain.Reason.SIGHT)
	check(not brain.distract(Vector3(5, 0, 5), 9.0) and brain.state == ManagerBrain.State.CHASE,
			"distraction: refused during a chase")
	# Caught on the way: no noise brought him, so the screen must not blame one.
	for close: bool in [false, true]:
		brain = ManagerBrain.new(_manager, planner, Vector3.ZERO)
		brain.distract(Vector3(5, 0, 5), 9.0)
		senses = ManagerSenses.new()
		senses.can_see_player = true
		senses.too_close = close
		senses.player_distance = 1.0
		senses.sight_range = 10.0
		while brain.state != ManagerBrain.State.CHASE:
			brain.tick(STEP, senses)
		check(brain.reason == (ManagerBrain.Reason.PROXIMITY if close else ManagerBrain.Reason.SIGHT),
				"distraction: the capture is blamed on what gave the player away (%s)"
				% ManagerBrain.Reason.keys()[brain.reason])


func _test_light() -> void:
	var dark: float = DetectionRules.sight_range(_manager, false, false, false, false)
	var lit: float = DetectionRules.sight_range(_manager, false, false, false, true)
	check(is_equal_approx(lit, dark * _manager.lit_range_factor) and lit > dark,
			"bright room: seen from farther (%.1f m, %.1f m in the dark)" % [lit, dark])


func _test_endings() -> void:
	var headings: Dictionary[String, bool] = {}
	var summaries: Dictionary[String, bool] = {}
	for saved: Array[Roster.Who] in _subsets():
		var roster: Roster = _roster(saved)
		headings[Endings.heading(roster)] = true
		summaries[Endings.summary(roster)] = true
		for who: Roster.Who in Roster.Who.values():
			var expected: Dictionary[Roster.Who, String] = Endings.SAVED if roster.is_saved(who) \
					else Endings.LEFT
			if Endings.line(roster, who) != expected[who]:
				check(false, "endings: line of %s" % Roster.Who.keys()[who])
	check(headings.size() == 4 and summaries.size() == 4, "endings: one for each number of saved")
	check(Endings.summary(_roster(Roster.OTHERS)).begins_with("Final completo"),
			"endings: the complete one with the four")


func _subsets() -> Array[Array]:
	var all: Array[Array] = []
	for mask: int in 8:
		var saved: Array[Roster.Who] = []
		for who: Roster.Who in Roster.OTHERS:
			if mask & (1 << who):
				saved.append(who)
		all.append(saved)
	return all
