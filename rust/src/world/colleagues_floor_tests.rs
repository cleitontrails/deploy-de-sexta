//! The three missions, the exit and the last stretch on the floor. Ported from
//! `tests/verify_colleagues.gd`, `verify_exit_relock.gd`, `verify_last_rescue.gd` and
//! `verify_exit.gd`; the noises are in `noise_tests.blood`.

use crate::prelude::*;

/// The systems back, with the first one on his way out.
pub fn joined_office(seed: usize, with_daniel: bool) -> Office {
    let mut o = new_office(seed);
    if !with_daniel {
        o.without_daniel()
    }
    free_first(&mut o);
    put(&mut o, loop_aisle());
    stay(&mut o, 0.1);
    o.cues.clear();
    o
}

/// The receipt among the pickups, after the batteries.
pub const RECEIPT: usize = 6;

/// Everything that was said near enough to be read.
pub fn subtitles(o: &Office) -> String {
    let said = o.cues.iter().filter_map(|cue| match cue {
        Cue::Line { who, text, subtitle: true, .. } => Some(format!("{}: {text}|", who.name())),
        Cue::Shout(_) => Some("tem um minutinho?|".to_string()),
        _ => None,
    });
    said.collect()
}

pub fn aim_at_switch(o: &mut Office, i: usize) {
    let aim = Errand::Switch(i).aim(o);
    use_at(o, aim)
}

#[test]
fn before_the_rollback_the_three_can_already_be_saved_and_the_glass_room_is_locked() {
    let mut o = new_office(4);
    o.without_daniel();
    assert!(o.doors[GLASS_DOORS[0]].locked && !o.doors[GLASS_DOORS[0]].is_open && o.doors[3].is_open);
    let at = Errand::Attach.stand(&o);
    put(&mut o, at);
    o.tick(STEP, Bot::look_at(&o, coworker_stand(Who::Expenses).at.add(v3(0.0, 0.9, 0.0))));
    assert!(o.prompt().starts_with("[E]"));
    for who in OTHERS {
        finish(&mut o, who);
        assert!(o.colleagues.roster.is_saved(who) && !o.mission.everybody_saved);
    }
    o.mission.find_coworker();
    assert!(o.mission.step() == Goal::Rollback && !o.doors[GLASS_DOORS[0]].locked);
    o.finish_rollback();
    assert!(o.mission.step() == Goal::Fight);
}

#[test]
fn expenses_rejected_without_the_receipt_attached_with_it_and_he_leaves_cells_and_a_light() {
    let mut o = joined_office(4, false);
    let screen = Errand::Attach.aim(&o);
    let at = Errand::Attach.stand(&o);
    put(&mut o, at);
    hold(&mut o, screen, 4.0);
    assert!(!o.colleagues.report.attached && o.status(Who::Expenses).contains("falta a nota"));
    let at = Errand::Receipt.stand(&o);
    put(&mut o, at);
    use_at(&mut o, RECEIPT_AT);
    assert!(o.colleagues.report.has_receipt && o.pickups[RECEIPT].taken);
    o.player.battery.restore(0.1);
    put(&mut o, expense_aisle());
    hold(&mut o, screen, 3.2);
    assert!(o.colleagues.roster.is_saved(Who::Expenses) && o.player.battery.ratio() > 0.95);
    assert!(o.player.spare_light > 0.0 && o.colleagues.roster.help(Who::Expenses) == Help::Ready);
    assert!(!o.coworkers[0].is_here && o.evacuees[0].state == Leaving::Walking);
}

#[test]
fn meeting_two_switches_are_not_enough_and_the_last_one_frees_him() {
    let mut o = joined_office(4, false);
    put(&mut o, PANEL.point(v3(0.0, 0.0, 1.1)));
    aim_at_switch(&mut o, 2);
    aim_at_switch(&mut o, 0);
    assert!(o.colleagues.meeting.remaining() == 1 && !o.colleagues.roster.is_saved(Who::Meeting));
    aim_at_switch(&mut o, 1);
    assert!(o.colleagues.roster.is_saved(Who::Meeting) && o.colleagues.roster.help(Who::Meeting) == Help::Ready);
    let at = Errand::Call(1).stand(&o);
    put(&mut o, at);
    o.tick(STEP, Bot::look_at(&o, Errand::Call(1).aim(&o)));
    assert!(o.prompt() == format!("[E] Chamar {} pelo ramal", names().coworkers[1]));
}

#[test]
fn contract_letting_go_loses_only_the_step_and_at_the_end_the_room_unlocks() {
    let mut o = joined_office(4, false);
    let at = Errand::Renew.stand(&o);
    put(&mut o, at);
    let aim = Errand::Renew.aim(&o);
    hold(&mut o, aim, 9.0);
    stay(&mut o, 7.0);
    assert!(o.colleagues.renewal.signed_steps() == 1 && (o.colleagues.renewal.progress - 0.33333334).abs() < 0.001);
    assert!(o.doors[GLASS_DOORS[0]].locked);
    let from = o.elapsed;
    let aim = Errand::Renew.aim(&o);
    hold(&mut o, aim, 13.0);
    assert!(o.colleagues.roster.is_saved(Who::Contract) && o.elapsed - from > 10.0);
    let mut steps: usize = 0;
    for cue in &o.cues {
        if let Cue::Sound { id, .. } = cue
            && *id == S_TOTEM_STEP
        {
            steps += 1;
        }
    }
    assert!(steps == 3 && !o.doors[GLASS_DOORS[0]].locked);
}

#[test]
fn pantry_lit_inside_but_neither_in_the_locker_nor_in_the_corridor() {
    let mut o = joined_office(4, true);
    assert!(!o.player.lit);
    put(&mut o, v3(6.0, 0.0, -103.0));
    assert!(o.player.lit);
    o.enter_hiding(26);
    stay(&mut o, 0.05);
    assert!(!o.player.lit);
    o.leave_hiding(true);
    put(&mut o, v3(7.4, 0.0, -90.0));
    assert!(!o.player.lit);
}

#[test]
fn glass_room_closed_from_outside_always_open_from_inside_free_after_the_renewal() {
    let mut o = joined_office(4, false);
    stay(&mut o, 1.0);
    for i in GLASS_DOORS {
        assert!(o.doors[i].locked && !o.doors[i].is_open);
        let spot = o.doors[i].spot;
        let place = placed_yaw(spot.at, spot.yaw);
        let side = o.doors[i].side_of(coworker_stand(Who::Contract).at);
        put(&mut o, place.transform_point3(v3(0.0, 0.0, -side)));
        o.use_door(i);
        assert!(!o.doors[i].is_open);
        put(&mut o, place.transform_point3(v3(0.0, 0.0, side)));
        o.use_door(i);
        assert!(o.doors[i].is_open);
    }
    finish(&mut o, Who::Contract);
    for i in GLASS_DOORS {
        assert!(!o.doors[i].locked);
    }
}

#[test]
fn escalation_after_each_rescue_he_complains_looks_more_and_rests_less() {
    let mut o = joined_office(4, true);
    o.summon(MANAGER_ENTRY, 0.0);
    o.enter_hiding(4);
    let mut chance = o.daniel.brain.tuning.inspect_chance;
    let mut relief = o.director.tuning.relief_seconds;
    for i in 0..3 {
        o.cues.clear();
        finish(&mut o, OTHERS[i]);
        stay(&mut o, 8.0);
        // Each complaint once: the third time there is only the voice.
        let said = subtitles(&o);
        assert!((4..=5).all(|line| said.contains(line_of(HE_ROAMS, line)) == (line == 4 + i)), "{said}");
        assert!(o.daniel.brain.tuning.inspect_chance > chance && o.director.tuning.relief_seconds < relief);
        chance = o.daniel.brain.tuning.inspect_chance;
        relief = o.director.tuning.relief_seconds;
    }
}

pub fn gap_to_exit(o: &Office) -> f32 {
    o.daniel.at.distance(EXIT_AT)
}

#[test]
fn last_stretch_he_keeps_to_the_exit_a_far_noise_opens_a_gap_and_then_he_comes_back() {
    let mut o = joined_office(4, true);
    o.summon(MANAGER_ENTRY, 0.0);
    o.enter_hiding(0);
    for who in OTHERS {
        finish(&mut o, who)
    }
    assert!(o.last_stretch && guard_points().len() >= 4);
    o.daniel.brain.enter(Mood::Patrol);
    o.director.enter(Phase::Build);
    o.opening_left = 0.0;
    assert!(wait_for(&mut o, 60.0, |x| gap_to_exit(x) < 9.0));
    let mut farthest: f32 = 0.0;
    for _ in 0..1800 {
        o.tick(STEP, Controls::default());
        if o.is_exit_guarded() {
            farthest = farthest.max(gap_to_exit(&o));
        }
    }
    assert!(farthest < 20.5);
    o.make_noise(v3(0.0, 0.0, -5.0), 99.0);
    assert!(wait_for(&mut o, 40.0, |x| gap_to_exit(x) > 20.0));
    assert!(!o.is_exit_guarded());
    assert!(wait_for(&mut o, 120.0, |x| x.is_exit_guarded() && gap_to_exit(x) < 12.0));
}

/// Whoever is saved last, his complaint is heard to the end and he goes straight to the door.
#[test]
fn last_rescue_whoever_it_is_he_goes_to_the_door_at_once_and_nothing_cuts_what_he_shouts() {
    for last in OTHERS {
        let mut o = joined_office(4, true);
        o.summon(MANAGER_ENTRY, 0.0);
        o.enter_hiding(0);
        for who in OTHERS {
            if who != last {
                finish(&mut o, who)
            }
        }
        stay(&mut o, 4.1);
        assert!(wait_for(&mut o, 90.0, |x| x.daniel.brain.mood == Mood::Patrol));
        o.cues.clear();
        finish(&mut o, last);
        stay(&mut o, 4.1);
        assert!(o.daniel.brain.mood == Mood::Investigate && o.daniel.brain.target.distance(EXIT_AT) < 0.5);
        stay(&mut o, 2.0);
        let said = subtitles(&o);
        assert!(!said.is_empty() || o.cues.iter().any(|c| matches!(c, Cue::Line { who: Speaker::Daniel, .. })), "{said}");
    }
}

/// From wherever the night is to its end.
pub fn leave_now(o: &mut Office) {
    if !o.colleagues.roster.is_complete() {
        o.save_the_four()
    }
    if !o.showdown.has_fallen() {
        fell_him(o)
    }
    o.take_badge();
    let at = Errand::Reader.stand(o);
    put(o, at);
    let aim = Errand::Reader.aim(o);
    use_at(o, aim);
    stay(o, o.tuning.exit_unlock_seconds + 0.1);
    put(o, EXIT.point(v3(0.0, 0.0, -1.1)));
    stay(o, 0.1)
}

/// Nobody has to take them there, and nobody follows them out.
#[test]
fn evacuees_the_four_leave_the_building_on_their_own_unnoticed_and_the_door_shuts_behind_them() {
    let mut o = joined_office(4, true);
    o.summon(MANAGER_ENTRY, 0.0);
    o.enter_hiding(4);
    for who in OTHERS {
        finish(&mut o, who)
    }
    let (mut chased, mut opened) = (false, false);
    for _ in 0..10800 {
        o.tick(STEP, Controls::default());
        chased = chased || o.daniel.brain.mood == Mood::Chase;
        opened = opened || o.exit.angle > 80.0;
        assert!(o.solids[o.exit.solid].layer == ON_DOORS);
        if o.evacuees.iter().all(|e| e.state == Leaving::Gone) {
            break;
        }
    }
    for e in o.evacuees.iter().filter(|e| e.state != Leaving::Gone) {
        eprintln!("{:?} ficou em {:?}, porta {:?}, a caminho de {:?}", e.who, e.body.at, e.body.door, e.body.path.last());
    }
    assert!(o.evacuees.iter().all(|e| e.state == Leaving::Gone) && !chased && opened);
    stay(&mut o, 2.0);
    assert!(
        o.exit.angle == 0.0
            && o.exit.lock == Lock::Locked
            && scene_of(&o)
                .clusters()
                .all(|(_, props)| { props.iter().all(|p| EVERYBODY.iter().all(|who| p.mesh != piece(*who, B_HEAD))) })
    );
}

#[test]
fn evacuees_the_open_door_lets_only_them_out_and_says_so() {
    let mut o = joined_office(4, false);
    put(&mut o, EXIT.point(v3(0.0, 0.0, 0.5)));
    assert!(wait_for(&mut o, 90.0, |x| x.exit.angle > 90.0));
    for _ in 0..120 {
        o.player.yaw = PI * 0.5;
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() })
    }
    assert!(o.running && o.player.at.x > EXIT_AT.x && notices(&o).contains("Um crachá por pessoa"));
}

/// Knocked off the way, with a wall between him and the stairs.
#[test]
fn evacuees_whoever_gets_stuck_on_the_way_out_finds_another_way() {
    let mut o = joined_office(4, false);
    finish(&mut o, Who::Expenses);
    o.evacuees[0].body.path = [STAIRS_AT].to_vec();
    o.evacuees[0].body.at = v3(12.0, 0.0, -38.0);
    assert!(!o.grid.is_straight(o.evacuees[0].body.at, EXIT.point(v3(0.0, 0.0, 0.4))));
    assert!(wait_for(&mut o, 40.0, |x| x.evacuees[0].state == Leaving::Gone));
}
