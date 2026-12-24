//! The rescue on the floor. Ported from `tests/verify_mission.gd`; the masking is in
//! `masking_tests.blood` and the vibration of the phone in `noise_tests.blood`.

use crate::prelude::*;

pub fn quiet_office(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.without_daniel();
    o
}

/// Does it, or gives up after so many seconds.
pub fn do_it(o: &mut Office, e: Errand, seconds: f32) -> bool {
    let mut bot = Bot::default();
    for _ in 0..((seconds / STEP) as usize) {
        if e.is_done(o) {
            return true;
        }
        if !o.running {
            return false;
        }
        o.tick(STEP, bot.run_errand(o, e, true, STEP))
    }
    e.is_done(o)
}

pub fn notices(o: &Office) -> String {
    let mut all = String::new();
    for cue in &o.cues {
        if let Cue::Notice(text) = cue {
            all = format!("{all}{text}|");
        }
    }
    all
}

pub fn messages(o: &Office) -> String {
    let mut all = String::new();
    for cue in &o.cues {
        if let Cue::Message { sender, text } = cue {
            all = format!("{all}{sender}: {text}|");
        }
    }
    all
}

#[test]
fn mission_played_alone_from_the_desk_to_the_stairs_with_everybody_saved() {
    let mut o = quiet_office(3);
    for e in [Errand::Shake, Errand::Badge, Errand::Rollback, Errand::Join] {
        assert!(do_it(&mut o, e, 120.0));
    }
    assert!(o.colleagues.roster.count() == 1 && o.mission.step() == Goal::Exit);
    for e in [Errand::Receipt, Errand::Attach, Errand::Switch(0), Errand::Switch(1), Errand::Switch(2), Errand::Renew] {
        assert!(do_it(&mut o, e, 120.0));
    }
    assert!(o.colleagues.roster.is_complete() && o.last_stretch);
    assert!(do_it(&mut o, Errand::Reader, 120.0));
    stay(&mut o, 10.0);
    assert!(o.exit.lock == Lock::Open);
    assert!(do_it(&mut o, Errand::Leave, 60.0));
    assert!(has_escaped(&o) && o.colleagues.roster.heading() == "NINGUÉM FICOU");
}

/// Stands somewhere at once.
pub fn put(o: &mut Office, at: Vec3) {
    o.player.at = at;
    o.player.velocity = Vec3::ZERO;
    stay(o, 0.05)
}

/// Looks at the thing and keeps the key down for so long.
pub fn hold(o: &mut Office, aim: Vec3, seconds: f32) {
    o.tick(STEP, Bot::look_at(o, aim));
    o.tick(STEP, Controls { use_pressed: true, use_held: true, ..Default::default() });
    for _ in 0..((seconds / STEP) as usize) {
        o.tick(STEP, Controls { use_held: true, ..Default::default() })
    }
}

/// Freed, and beside the player.
pub fn free_first(o: &mut Office) {
    o.mission.take_badge();
    o.player.has_badge = true;
    o.hold_terminal(999.0);
    o.cues.clear()
}

pub fn finish(o: &mut Office, who: Who) {
    match who {
        Who::Expenses => {
            o.colleagues.report.take_receipt();
            for i in 0..o.pickups.len() {
                if o.pickups[i].spot.item == Item::Receipt {
                    o.pickups[i].taken = true;
                }
            }
            o.hold_monitor(999.0)
        }
        Who::Meeting => {
            for i in 0..3 {
                o.use_switch(i)
            }
        }
        Who::Contract => {
            for _ in 0..3 {
                o.hold_totem(999.0)
            }
        }
        Who::Deploy => o.hold_terminal(999.0),
    }
}

pub fn wait_for(o: &mut Office, seconds: f32, done: impl Fn(&Office) -> bool) -> bool {
    for _ in 0..((seconds / STEP) as usize) {
        if done(o) {
            return true;
        }
        o.tick(STEP, Controls::default())
    }
    done(o)
}

pub const TERMINAL_AIM: Vec3 = Vec3 { x: 13.4, y: 1.25, z: -3.8 };

#[test]
fn servers_reached_on_foot_shut_without_the_badge_open_with_it() {
    let mut o = quiet_office(6);
    for goal in [Errand::Rollback.stand(&o), o.hideouts[6].place.entrance] {
        let way = o.grid.path(MANAGER_ENTRY, goal);
        assert!(!way.is_empty() && way[0].distance(goal) < 0.4);
    }
    put(&mut o, v3(8.0, 0.0, -3.6));
    use_at(&mut o, v3(9.1, 1.1, -3.6));
    assert!(!o.doors[7].is_open && notices(&o) == format!("{}: só com crachá.|", names().access));
    o.player.has_badge = true;
    use_at(&mut o, v3(9.1, 1.1, -3.6));
    assert!(o.doors[7].is_open);
    let at = Errand::Rollback.stand(&o);
    assert!(walk(&mut o, at, false));
}

/// Slipping in behind Daniel, before having the badge: refused, but nothing is lost.
#[test]
fn servers_without_the_badge_the_terminal_refuses_one_can_leave_and_later_it_works() {
    let mut o = quiet_office(6);
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    hold(&mut o, TERMINAL_AIM, 21.0);
    assert!(o.colleagues.rollback == 0.0 && notices(&o) == format!("{}: rollback só com crachá.|", names().access));
    put(&mut o, v3(10.4, 0.0, -3.6));
    use_at(&mut o, v3(9.1, 1.1, -3.6));
    assert!(o.doors[7].is_open);
    assert!(walk(&mut o, v3(8.0, 0.0, -3.6), false));
    assert!(do_it(&mut o, Errand::Badge, 90.0));
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    hold(&mut o, TERMINAL_AIM, 21.0);
    assert!(o.mission.rolled_back);
}

#[test]
fn rollback_half_the_time_is_half_the_way_letting_go_keeps_it_and_then_he_is_on_his_feet() {
    let mut o = quiet_office(6);
    o.mission.take_badge();
    o.player.has_badge = true;
    let at = Errand::Rollback.stand(&o);
    put(&mut o, at);
    hold(&mut o, TERMINAL_AIM, 10.0);
    let half = o.colleagues.rollback;
    assert!(half > 0.45 && half < 0.55);
    stay(&mut o, 2.0);
    assert!(o.colleagues.rollback == half);
    let behind = o.player.at.sub(forward_of(o.player.yaw).scale(3.0));
    assert!(behind.distance(v3(9.2, 0.0, -3.6)) < 1.5);
    assert!(!o.companion.active && o.coworkers[3].is_here);
    hold(&mut o, TERMINAL_AIM, 11.0);
    assert!(o.mission.rolled_back && o.companion.active && !o.coworkers[3].is_here && o.companion.brain.state == Company::Idle);
    let home = o.companion.body.at;
    assert!(home.distance(coworker_stand(Who::Deploy).at) < 1.6);
    stay(&mut o, 5.0);
    assert!(o.companion.body.at.distance(home) < 0.2);
    put(&mut o, home.add(v3(2.0, 0.0, 0.0)));
    stay(&mut o, 0.2);
    assert!(o.mission.joined);
}

#[test]
fn rollback_from_the_other_side_of_the_floor_daniel_comes_and_hidden_there_it_can_be_survived() {
    let mut o = new_office(6);
    o.mission.take_badge();
    o.player.has_badge = true;
    // Not by the desk where the first one gets up: he would stop there to look.
    o.summon(v3(7.4, 0.0, -45.6), 0.0);
    o.enter_hiding(6);
    stay(&mut o, 0.05);
    o.hold_terminal(999.0);
    stay(&mut o, 0.05);
    assert!(o.daniel.brain.mood == Mood::Investigate);
    assert!(wait_for(&mut o, 60.0, |x| x.daniel.at.x > 9.6));
    stay(&mut o, 20.0);
    assert!(o.running);
}

#[test]
fn rollback_finished_before_he_arrives_the_noise_brings_him() {
    let mut o = new_office(6);
    o.mission.take_badge();
    o.player.has_badge = true;
    o.enter_hiding(6);
    o.hold_terminal(999.0);
    assert!(wait_for(&mut o, 10.0, |x| x.daniel.active));
    stay(&mut o, 0.1);
    assert!(o.daniel.brain.mood == Mood::Investigate);
}

#[test]
fn servers_the_racks_drown_the_warning_of_the_heartbeat() {
    let mut tension: Vec<f32> = Vec::new();
    for at in [v3(11.0, 0.0, -4.6), v3(11.0, 0.0, -12.4)] {
        let mut o = new_office(6);
        put(&mut o, at);
        o.summon(at.add(v3(-3.2, 0.0, 0.0)), 90.0);
        for _ in 0..90 {
            o.tick_tension(STEP)
        }
        tension.push(o.tension)
    }
    assert!(tension[0] < tension[1]);
}

#[test]
fn exit_alone_it_refuses_with_him_far_too_and_nobody_leaves_without_him() {
    let mut o = quiet_office(6);
    o.player.has_badge = true;
    let front = Errand::Reader.stand(&o);
    put(&mut o, front);
    use_at(&mut o, v3(8.0, 1.2, -48.0));
    assert!(o.exit.lock == Lock::Locked && notices(&o).contains("ainda consta no prédio"));
    free_first(&mut o);
    o.companion.brain.state = Company::Follow;
    o.mission.join();
    o.companion.body.at = v3(-6.0, 0.0, -30.9);
    use_at(&mut o, v3(8.0, 1.2, -48.0));
    assert!(o.exit.lock == Lock::Locked);
    o.companion.body.at = EXIT_AT.add(v3(-1.0, 0.0, 2.0));
    stay(&mut o, 0.3);
    use_at(&mut o, v3(8.0, 1.2, -48.0));
    assert!(o.exit.lock == Lock::Unlocking);
    assert!(wait_for(&mut o, 20.0, |x| x.exit.lock == Lock::Open));
    o.companion.body.at = v3(-6.0, 0.0, -30.9);
    put(&mut o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    stay(&mut o, 0.5);
    assert!(o.running);
    o.companion.body.at = EXIT_AT.add(v3(0.0, 0.0, 1.5));
    stay(&mut o, 0.2);
    assert!(has_escaped(&o));
    for who in OTHERS {
        assert!(o.colleagues.roster.ending_line(who).contains(who.name()));
    }
}

#[test]
fn checkpoint_three_times_over_he_is_beside_daniel_is_far_and_there_is_time_to_breathe() {
    let mut o = new_office(6);
    assert!(o.checkpoint.is_none());
    o.elapsed = 200.0;
    o.player.battery.restore(0.05);
    free_first(&mut o);
    let Some(kept) = o.checkpoint else {
        panic!("no checkpoint");
    };
    for seed in [1_usize, 2, 3] {
        let next = Office::resume(&empty_plan(), kept, seed, true);
        assert!(next.mission.step() == Goal::Exit && next.player.has_badge && next.running);
        assert!(next.companion.active && next.companion.body.at.distance(next.player.at) < 3.0);
        assert!(next.daniel.active && next.daniel.at.distance(next.player.at) >= 21.5);
        assert!(next.director.phase == Phase::Relief && next.exit.reader_online && next.colleagues.rollback == 1.0);
        assert!(next.elapsed >= 200.0 && next.player.battery.ratio() >= 0.45);
    }
}

/// On his way to the noise of the rollback, with the player between.
#[test]
fn checkpoint_a_real_capture_stops_everything_and_the_attempt_goes_on_from_beside_him() {
    let mut o = new_office(6);
    free_first(&mut o);
    o.player.at = v3(7.4, 0.0, -29.5);
    o.summon(v3(7.4, 0.0, -31.8), PI);
    assert!(wait_for(&mut o, 20.0, |x| !x.running));
    assert!(caught_by(&o).is_some());
    let Some(kept) = o.checkpoint else {
        panic!("no checkpoint");
    };
    let next = Office::resume(&empty_plan(), kept, 9, true);
    assert!(next.running && next.mission.step() == Goal::Exit && next.companion.active);
}

#[test]
fn region_daniel_cannot_tell_where_in_it_the_player_is_on_arrival_or_while_he_patrols() {
    let mut o = new_office(6);
    o.daniel.tuning.vision_range = 0.0;
    o.daniel.tuning.proximity_range = 0.0;
    let mut centers: Vec<Vec3> = Vec::new();
    for at in [v3(1.0, 0.0, -30.9), v3(7.4, 0.0, -25.5), v3(7.4, 0.0, -34.5)] {
        put(&mut o, at);
        o.summon(v3(-9.0, 0.0, -10.0), 0.0);
        centers.push(o.daniel.region_center);
        stay(&mut o, 0.05);
        centers.push(o.daniel.region_center)
    }
    for c in &centers {
        assert!(*c == centers[0]);
    }
    put(&mut o, v3(7.4, 0.0, -8.0));
    assert!(o.daniel.region_center != centers[0]);
}

#[test]
fn omens_lamps_and_balloons_answer_to_his_steps_and_the_balloons_settle() {
    let mut o = new_office(6);
    o.enter_hiding(4);
    assert!(o.lamps[0].interference == 0.0 && o.balloons[1].disturbance == 0.0);
    o.daniel.at = o.lamps[0].spot.at.add(v3(1.0, -HEIGHT, 0.0));
    o.on_daniel_step();
    assert!(o.lamps[0].interference > 0.8);
    o.daniel.at = o.balloons[1].at.add(v3(2.0, -HEIGHT, 0.0));
    o.on_daniel_step();
    assert!(o.balloons[1].disturbance > 0.5);
    let mut swing: f32 = 0.0;
    for _ in 0..90 {
        o.tick(STEP, Controls::default());
        swing = swing.max(o.balloons[1].tilt_x.abs());
    }
    assert!(swing > 10.0);
    assert!(wait_for(&mut o, 6.0, |x| x.balloons[1].disturbance == 0.0));
}

/// After a chase he leaves the player's region for a while, then comes back.
#[test]
fn rhythm_after_a_hunt_he_keeps_away_and_then_he_comes_back() {
    for seed in [31_usize, 32, 33, 34] {
        let mut o = new_office(seed);
        o.enter_hiding(1);
        o.summon(v3(1.0, 0.0, -30.9), 0.0);
        stay(&mut o, 0.03);
        o.daniel.brain.start_chase(Reason::Sight);
        o.daniel.brain.target = v3(7.4, 0.0, -40.0);
        o.daniel.brain.unseen_time = 2.0;
        assert!(wait_for(&mut o, 60.0, |x| !x.daniel.brain.is_hunting()));
        stay(&mut o, 19.0);
        assert!(o.director.phase == Phase::Relief && o.daniel.at.distance(o.player.at) > 11.0);
        assert!(wait_for(&mut o, 50.0, |x| x.daniel.at.distance(x.player.at) < 14.0));
    }
}
