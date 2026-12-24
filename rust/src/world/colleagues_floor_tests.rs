//! The three missions, the exit and the last stretch on the floor. Ported from
//! `tests/verify_colleagues.gd`, `verify_exit_relock.gd`, `verify_last_rescue.gd` and
//! `verify_exit.gd`; the noises are in `noise_tests.blood`.

use crate::prelude::*;

/// The systems back and the first coworker walking with the player.
pub fn joined_office(seed: usize, with_daniel: bool) -> Office {
    let mut o = new_office(seed);
    if !with_daniel {
        o.without_daniel()
    }
    free_first(&mut o);
    let at = o.companion.body.at.add(v3(0.8, 0.0, 0.0));
    put(&mut o, at);
    stay(&mut o, 0.1);
    o.cues.clear();
    o
}

pub fn subtitles(o: &Office) -> String {
    let mut all = String::new();
    for cue in &o.cues {
        match cue {
            Cue::Voice { line, .. } => {
                all = format!("{all}{}|", voice_text(*line));
            }
            Cue::Speech { line, subtitle, .. } => {
                if *subtitle {
                    all = format!("{all}{}|", voice_text(*line));
                }
            }
            Cue::Shout { line, .. } => {
                all = format!("{all}{}|", voice_text(*line));
            }
            _ => {}
        }
    }
    all
}

pub fn aim_at_switch(o: &mut Office, i: usize) {
    use_at(o, Errand::Switch(i).aim())
}

#[test]
fn before_the_rollback_his_own_story_the_panel_and_the_totem_refuse_the_receipt_can_be_taken() {
    let mut o = new_office(4);
    o.without_daniel();
    let at = Errand::Attach.stand(&o);
    put(&mut o, at);
    o.tick(STEP, Bot::look_at(&o, coworker_stand(Who::Expenses).at.add(v3(0.0, 0.9, 0.0))));
    assert!(o.prompt().contains("não responde"));
    let at = Errand::Switch(1).stand(&o);
    put(&mut o, at);
    aim_at_switch(&mut o, 1);
    assert!(!o.colleagues.meeting.off[1] && notices(&o).contains("Só depois do rollback"));
    let at = Errand::Renew.stand(&o);
    put(&mut o, at);
    hold(&mut o, Errand::Renew.aim(), 1.0);
    assert!(o.colleagues.renewal.progress == 0.0 && notices(&o).contains("fora do ar"));
    let at = Errand::Receipt.stand(&o);
    put(&mut o, at);
    use_at(&mut o, RECEIPT_AT);
    assert!(o.colleagues.report.has_receipt && o.colleagues.roster.count() == 0);
    assert!(!o.doors[2].locked && o.doors[3].is_open);
}

#[test]
fn expenses_rejected_without_the_receipt_attached_with_it_and_he_leaves_cells_and_a_light() {
    let mut o = joined_office(4, false);
    let screen = Errand::Attach.aim();
    let at = Errand::Attach.stand(&o);
    put(&mut o, at);
    hold(&mut o, screen, 4.0);
    assert!(!o.colleagues.report.attached && notices(&o).contains("falta a nota"));
    let at = Errand::Receipt.stand(&o);
    put(&mut o, at);
    use_at(&mut o, RECEIPT_AT);
    assert!(o.colleagues.report.has_receipt && o.pickups[3].taken);
    o.player.battery.restore(0.1);
    put(&mut o, restart_stand(Who::Expenses).at);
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
    o.tick(STEP, Bot::look_at(&o, Errand::Call(1).aim()));
    assert!(o.prompt() == format!("[E] Chamar {} pelo ramal", names().coworkers[1]));
}

#[test]
fn contract_letting_go_loses_only_the_step_and_at_the_end_the_room_unlocks() {
    let mut o = joined_office(4, false);
    let at = Errand::Renew.stand(&o);
    put(&mut o, at);
    hold(&mut o, Errand::Renew.aim(), 9.0);
    stay(&mut o, 7.0);
    assert!(o.colleagues.renewal.signed_steps() == 1 && (o.colleagues.renewal.progress - 0.33333334).abs() < 0.001);
    assert!(o.doors[2].locked);
    let from = o.elapsed;
    hold(&mut o, Errand::Renew.aim(), 13.0);
    assert!(o.colleagues.roster.is_saved(Who::Contract) && o.elapsed - from > 10.0);
    let mut steps: usize = 0;
    for cue in &o.cues {
        if let Cue::Sound { id, .. } = cue
            && *id == S_TOTEM_STEP
        {
            steps += 1;
        }
    }
    assert!(steps == 3 && !o.doors[2].locked);
}

#[test]
fn pantry_lit_inside_with_a_warning_but_neither_in_the_locker_nor_in_the_corridor() {
    let mut o = joined_office(4, true);
    assert!(!o.player.lit);
    put(&mut o, v3(12.5, 0.0, -38.5));
    assert!(o.player.lit && notices(&o).contains("Claro demais"));
    o.enter_hiding(4);
    stay(&mut o, 0.05);
    assert!(!o.player.lit);
    o.leave_hiding(true);
    put(&mut o, v3(7.4, 0.0, -38.5));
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

/// One after the other: each checkpoint brings back everything done until then.
#[test]
fn checkpoints_each_rescue_its_help_and_what_was_halfway_come_back() {
    let mut o = joined_office(4, true);
    for (expected, who) in (2..).zip([Who::Contract, Who::Expenses, Who::Meeting]) {
        if who == Who::Expenses {
            // Halfway through another mission, and a help spent before the rescue.
            o.use_switch(0);
            o.colleagues.roster.use_help(Who::Contract);
        }
        finish(&mut o, who);
        stay(&mut o, 0.1);
        // After the checkpoint: none of this may survive.
        for other in OTHERS {
            o.colleagues.roster.use_help(other);
        }
        o.player.spare_light = 0.0;
        let Some(kept) = o.checkpoint else {
            panic!("no checkpoint");
        };
        o = Office::resume(&empty_plan(), kept, 7 + expected, true);
        assert!(o.running && o.colleagues.roster.count() == expected && o.colleagues.roster.is_saved(who));
        assert!(o.player.at.distance(restart_stand(who).at) < 0.6 && o.companion.body.at.distance(o.player.at) < 3.0);
        assert!(o.daniel.active && o.daniel.at.distance(o.player.at) >= 21.5);
        assert!(o.colleagues.roster.help(who) == Help::Ready);
        assert!(o.evacuees[who.index()].state == Leaving::Waiting && !o.coworkers[who.index()].is_here);
        if who == Who::Expenses {
            assert!(o.colleagues.roster.help(Who::Contract) == Help::Used && o.colleagues.meeting.remaining() == 2);
            assert!(o.player.spare_light > 0.0 && o.player.battery.ratio() > 0.95 && o.pickups[3].taken);
        }
        assert!(o.doors[2].locked != o.colleagues.roster.is_saved(Who::Contract));
    }
    assert!(o.last_stretch);
}

#[test]
fn checkpoints_a_half_signed_contract_and_the_doors_come_back_as_they_were() {
    let mut o = joined_office(4, false);
    let at = Errand::Renew.stand(&o);
    put(&mut o, at);
    hold(&mut o, Errand::Renew.aim(), 9.0);
    let door = (0..o.doors.len()).find(|&i| !o.doors[i].locked && !o.doors[i].is_open).unwrap();
    o.swing_door(door, true);
    finish(&mut o, Who::Expenses);
    let kept = o.checkpoint.unwrap();
    let signed = o.colleagues.renewal.progress;
    let open: Vec<bool> = o.doors.iter().map(|d| d.is_open).collect();
    assert!(signed > 0.3 && signed < 1.0 && open[door] && open.contains(&false));
    let o = Office::resume(&empty_plan(), kept, 9, false);
    assert!(o.colleagues.renewal.progress == signed && o.colleagues.renewal.signed_steps() == 1);
    for (d, was_open) in o.doors.iter().zip(open) {
        assert!(d.is_open == was_open && d.angle == if was_open { d.spot.open_degrees } else { 0.0 });
        assert!((o.solids[d.solid].layer == 0) == was_open);
    }
}

#[test]
fn evacuees_the_three_get_to_the_exit_unnoticed_and_leave_when_it_opens() {
    let mut o = joined_office(4, true);
    o.summon(MANAGER_ENTRY, 0.0);
    o.enter_hiding(4);
    for who in OTHERS {
        finish(&mut o, who)
    }
    let mut chased = false;
    let mut arrived = false;
    for _ in 0..3600 {
        o.tick(STEP, Controls::default());
        chased = chased || o.daniel.brain.mood == Mood::Chase;
        arrived = o.evacuees[0].state == Leaving::Waiting
            && o.evacuees[1].state == Leaving::Waiting
            && o.evacuees[2].state == Leaving::Waiting;
        if arrived {
            break;
        }
    }
    assert!(arrived && !chased);
    stay(&mut o, 1.5);
    for e in &o.evacuees {
        assert!(e.pose.at.distance(WAITING[e.who.index()].at) < 0.6 && e.pose.low);
    }
    o.solids[o.exit.solid].layer = 0;
    o.evacuate();
    stay(&mut o, 5.0);
    for e in &o.evacuees {
        assert!(e.body.at.z < -48.3);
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
        assert!(subtitles(&o).contains(&voice_text(V_ANGRY + i)));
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
        assert!(said.ends_with(&format!("{}|", voice_text(V_ANGRY + 2))));
    }
}

#[test]
fn endings_four_different_ones_each_telling_who_left() {
    let mut headings: Vec<String> = Vec::new();
    for count in 0..4 {
        let mut o = joined_office(4, false);
        for i in 0..count {
            finish(&mut o, OTHERS[i])
        }
        leave_now(&mut o);
        assert!(has_escaped(&o));
        headings.push(o.colleagues.roster.heading());
        for i in 0..3 {
            assert!(o.colleagues.roster.is_saved(OTHERS[i]) == (count > i));
        }
    }
    for i in 0..4 {
        for k in 0..i {
            assert!(headings[i] != headings[k]);
        }
    }
}

/// The reader with both of them there, the wait cut short, and out.
pub fn leave_now(o: &mut Office) {
    put(o, o.companion.body.at.add(v3(0.6, 0.0, 0.0)));
    use_exit(o);
    if o.exit.lock == Lock::Unlocking {
        o.exit.unlock_left = 0.02;
        stay(o, 0.1);
        put(o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
        stay(o, 0.2)
    }
}

pub fn use_exit(o: &mut Office) {
    put(o, Errand::Reader.stand(o));
    o.companion.body.at = EXIT_AT.add(v3(-1.0, 0.0, 2.0));
    stay(o, 0.05);
    use_at(o, v3(8.0, 1.2, -48.0))
}

/// He comes to the door, for real as far as the door knows, and goes away again.
pub fn approve(o: &mut Office) -> bool {
    o.daniel.at = EXIT_AT.add(v3(0.6, 0.0, 1.2));
    o.daniel.active = true;
    o.tick_exit(STEP);
    o.daniel.active = false;
    o.daniel.at = v3(0.0, 0.0, -12.0);
    wait_for(o, 20.0, |x| x.exit.lock == Lock::Open)
}

/// An exit opened early does not stay open: after each rescue leaving takes the reader, the alarm
/// and his visit again.
#[test]
fn early_exit_after_each_rescue_it_is_locked_again_and_the_reader_answers_from_the_first_moment() {
    let mut o = joined_office(4, true);
    o.summon(v3(0.0, 0.0, -12.0), 0.0);
    o.daniel.active = false;
    use_exit(&mut o);
    assert!(approve(&mut o));
    for who in OTHERS {
        finish(&mut o, who);
        assert!(o.exit.lock == Lock::Locked && !o.exit.approved && o.solids[o.exit.solid].layer == ON_DOORS);
        put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
        o.companion.body.at = EXIT_AT.add(v3(-0.4, 0.0, -1.0));
        stay(&mut o, 0.2);
        assert!(o.running);
        let at = Errand::Reader.stand(&o);
        put(&mut o, at);
        use_at(&mut o, v3(8.0, 1.2, -48.0));
        assert!(o.exit.lock == Lock::Unlocking);
        stay(&mut o, 9.0);
        assert!(o.exit.lock == Lock::Unlocking);
        assert!(approve(&mut o));
    }
    assert!(messages(&o).contains("trancou de novo"));
    assert!(wait_for(&mut o, 40.0, |x| x.evacuees[0].body.at.z < EXIT_AT.z
        && x.evacuees[1].body.at.z < EXIT_AT.z
        && x.evacuees[2].body.at.z < EXIT_AT.z));
    o.companion.body.at = EXIT_AT.add(v3(-1.0, 0.0, 2.0));
    put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    stay(&mut o, 0.2);
    assert!(has_escaped(&o));
}

/// A rescue finished between the reader and the opening does not carry the approval over, and
/// whoever was already leaving comes back to wait.
#[test]
fn early_exit_a_rescue_in_the_middle_of_the_alarm_locks_it_and_those_inside_wait_by_the_door() {
    let mut o = joined_office(4, true);
    o.summon(v3(0.0, 0.0, -12.0), 0.0);
    o.daniel.active = false;
    use_exit(&mut o);
    o.daniel.at = EXIT_AT.add(v3(0.6, 0.0, 1.2));
    o.daniel.active = true;
    o.tick_exit(STEP);
    o.daniel.active = false;
    assert!(o.exit.approved);
    finish(&mut o, Who::Expenses);
    stay(&mut o, 10.0);
    assert!(o.exit.lock == Lock::Locked);
    use_exit(&mut o);
    assert!(approve(&mut o) && o.evacuees[0].state == Leaving::Outside);
    finish(&mut o, Who::Meeting);
    assert!(wait_for(&mut o, 40.0, |x| x.evacuees[1].state == Leaving::Waiting
        && (x.evacuees[0].state == Leaving::Waiting || x.evacuees[0].body.at.z < EXIT_AT.z)));
    use_exit(&mut o);
    assert!(approve(&mut o));
}

/// Player already at the reader when he steps out of the elevator, on the other side of the floor.
#[test]
fn exit_using_the_reader_and_standing_there_always_ends_in_a_capture() {
    let delays: [f32; 5] = [0.0, 1.0, 2.0, 5.0, 12.0];
    for i in 0..5 {
        let mut o = new_office(21 + i);
        free_first(&mut o);
        let at = Errand::Reader.stand(&o);
        put(&mut o, at);
        o.companion.body.at = EXIT_AT.add(v3(-1.0, 0.0, 2.0));
        o.companion.brain.state = Company::Follow;
        o.mission.join();
        if i % 2 == 1 {
            o.player.battery.toggle(false)
        }
        o.summon(MANAGER_ENTRY, 0.0);
        o.pending_noise = None;
        stay(&mut o, delays[i]);
        use_at(&mut o, v3(8.0, 1.2, -48.0));
        assert!(o.exit.lock == Lock::Unlocking);
        let _ = wait_for(&mut o, 90.0, |x| x.exit.lock == Lock::Open || !x.running);
        if o.running {
            let _ = do_it(&mut o, Errand::Leave, 10.0);
        }
        assert!(caught_by(&o).is_some() && !has_escaped(&o));
    }
}

/// Knocked off the way on the way out, with a wall between him and the stairs.
#[test]
fn evacuees_whoever_gets_stuck_on_the_way_out_finds_another_way() {
    let mut o = joined_office(4, false);
    finish(&mut o, Who::Expenses);
    o.evacuate();
    assert!(o.evacuees[0].state == Leaving::Outside);
    o.evacuees[0].body.path = [STAIRS_AT].to_vec();
    o.evacuees[0].body.at = v3(12.0, 0.0, -38.0);
    assert!(!o.grid.is_straight(o.evacuees[0].body.at, EXIT_AT.add(v3(0.0, 0.0, 0.4))));
    o.solids[o.exit.solid].layer = 0;
    assert!(wait_for(&mut o, 40.0, |x| x.evacuees[0].body.at.z < EXIT_AT.z - 1.0));
    // From the stairs he does not come back to the door.
    o.evacuate();
    stay(&mut o, 0.2);
    assert!(o.evacuees[0].body.at.z < EXIT_AT.z - 1.0);
    assert!(o.evacuees[0].body.path.len() <= 1);
}
