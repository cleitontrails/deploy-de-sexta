//! The rescued coworker on the floor. Same checks as `tests/verify_companion.gd`.

use crate::prelude::*;

pub const OPEN_FLOOR: Vec3 = Vec3 { x: 1.0, y: 0.0, z: -30.9 };

/// Both of them together at a point, with nobody else around.
pub fn together(at: Vec3) -> Office {
    let mut o = joined_office(5, false);
    for i in GLASS_DOORS {
        o.doors[i].locked = false;
    }
    o.player.at = at;
    o.companion.body.at = at.add(v3(0.0, 0.0, 0.9));
    o.companion.body.path_target = None;
    stay(&mut o, 0.05);
    o
}

pub fn gap(o: &Office) -> f32 {
    flat_distance(o.companion.body.at, o.player.at)
}

#[test]
fn companion_through_every_patrol_point_never_left_behind_nor_jumping() {
    let mut o = together(v3(7.4, 0.0, -40.0));
    let mut behind: f32 = 0.0;
    let mut longest: f32 = 0.0;
    let mut widest: f32 = 0.0;
    for goal in patrol_points() {
        let mut bot = Bot::default();
        let mut there = false;
        for _ in 0..3600 {
            if flat_distance(o.player.at, goal) < 0.6 {
                there = true;
                break;
            }
            let before = o.companion.body.at;
            o.tick(STEP, bot.walk_to(&o, goal, false, STEP));
            assert!(before.distance(o.companion.body.at) < 0.2);
            widest = widest.max(gap(&o));
            behind = if gap(&o) > 5.0 { behind + STEP } else { 0.0 };
            longest = longest.max(behind);
        }
        assert!(there);
    }
    stay(&mut o, 2.0);
    assert!(o.companion.brain.state == Company::Follow && gap(&o) < 3.0);
    assert!(widest < 14.0 && longest < 4.0);
}

#[test]
fn companion_runs_and_crouches_with_the_player_and_only_then_in_silence() {
    let mut o = together(v3(7.4, 0.0, -8.0));
    let mut bot = Bot::default();
    let goal = v3(7.4, 0.0, -36.0);
    for _ in 0..120 {
        o.tick(STEP, bot.walk_to(&o, goal, true, STEP))
    }
    assert!(o.companion.brain.gait == Gait::Run && gap(&o) < 5.0);
    for _ in 0..150 {
        o.tick(STEP, Controls { crouch: true, ..bot.walk_to(&o, goal, false, STEP) })
    }
    assert!(o.is_companion_low() && gap(&o) < 4.0 && o.companion.brain.noise_radius() == 0.0);
    for _ in 0..120 {
        o.tick(STEP, bot.walk_to(&o, goal, false, STEP))
    }
    assert!(o.companion.brain.noise_radius() > 0.0 && !o.is_companion_low());
}

#[test]
fn companion_left_behind_he_stops_says_so_however_far_and_follows_again_on_return() {
    let mut o = together(OPEN_FLOOR);
    o.cues.clear();
    o.player.at = v3(7.4, 0.0, -6.0);
    stay(&mut o, 1.0);
    let stopped = o.companion.body.at;
    assert!(o.companion.brain.state == Company::Wait && o.is_companion_low() && subtitles(&o) == "Ei, me espera.|");
    stay(&mut o, 2.0);
    assert!(o.companion.body.at.distance(stopped) < 0.3);
    o.player.at = stopped.add(v3(5.0, 0.0, 0.0));
    stay(&mut o, 0.5);
    assert!(o.companion.brain.state == Company::Follow);
}

#[test]
fn companion_he_can_get_under_every_desk() {
    let o = new_office(5);
    assert!(o.covers.len() >= 60);
    for i in 0..o.covers.len() {
        let approach = o.cover_approach(i);
        let way = o.grid.path(OPEN_FLOOR, approach);
        assert!(!way.is_empty() && way[0].distance(approach) < 0.4 && flat_distance(approach, o.covers[i].at) <= 2.0);
    }
}

#[test]
fn companion_gets_under_a_desk_when_the_player_hides_stays_and_comes_out() {
    for spot in [1_usize, 2, 3] {
        let entrance = new_office(5).hideouts[spot].place.entrance;
        let mut o = together(entrance);
        o.companion.body.at = o.grid.nearest_point(entrance.add(v3(-1.2, 0.0, 0.3)));
        stay(&mut o, 0.3);
        o.enter_hiding(spot);
        assert!(wait_for(&mut o, 10.0, |x| x.companion.is_under_desk()));
        let at = o.companion.body.at;
        assert!(o.is_companion_low() && at == o.covers[o.companion.cover.unwrap_or(0)].at);
        stay(&mut o, 2.0);
        assert!(o.companion.body.at == at);
        o.leave_hiding(false);
        assert!(wait_for(&mut o, 10.0, |x| x.companion.brain.state == Company::Follow
            && gap(x) < 3.0
            && x.companion.tuck == 0.0));
    }
}

#[test]
fn companion_without_a_desk_nearby_he_crouches_where_he_is() {
    let mut o = together(v3(12.6, 0.0, -23.0));
    o.covers = [].to_vec();
    o.enter_hiding(4);
    stay(&mut o, 1.0);
    assert!(o.is_companion_low() && !o.companion.is_under_desk());
}

/// Him standing in the doorway, whoever goes through takes the same time.
#[test]
fn companion_he_holds_neither_the_player_nor_daniel_in_a_doorway() {
    let mut times: Vec<usize> = Vec::new();
    for blocked in [false, true] {
        let mut o = together(v3(11.5, 0.0, -26.2));
        o.set_door(2, true);
        o.companion.active = false;
        o.companion.body.at = if blocked { v3(9.2, 0.0, -26.2) } else { v3(12.0, 0.0, -31.8) };
        let mut bot = Bot::default();
        let mut count: usize = 0;
        while count < 720 && !Bot::is_at(&o, v3(7.4, 0.0, -26.2)) {
            o.tick(STEP, bot.walk_to(&o, v3(7.4, 0.0, -26.2), false, STEP));
            count += 1;
        }
        assert!(count < 720);
        times.push(count)
    }
    assert!(times[0] == times[1]);
    times.clear();
    for blocked in [false, true] {
        let mut o = together(OPEN_FLOOR);
        o.enter_hiding(4);
        o.companion.active = false;
        o.companion.body.at = if blocked { v3(9.2, 0.0, -14.4) } else { OPEN_FLOOR };
        o.summon(v3(7.4, 0.0, -14.4), -PI * 0.5);
        o.make_noise(v3(11.0, 0.0, -14.6), 60.0);
        let mut count: usize = 0;
        while count < 900 && o.daniel.at.x <= 10.2 {
            o.tick(STEP, Controls::default());
            count += 1;
        }
        assert!(count < 900);
        times.push(count)
    }
    assert!(times[0] == times[1]);
}

/// Same place and time: standing, Daniel comes; bent over, he does not.
#[test]
fn companion_standing_in_daniel_s_sight_he_gives_himself_away_not_the_player() {
    for crouched in [false, true] {
        let mut o = together(v3(7.4, 0.0, -30.0));
        o.player.at = v3(12.0, 0.0, -39.0);
        o.companion.body.at = v3(7.4, 0.0, -28.0);
        o.companion.brain.state = if crouched { Company::Wait } else { Company::Follow };
        o.companion.brain.gait = Gait::Stand;
        o.summon(v3(7.4, 0.0, -23.0), 0.0);
        let mut came = false;
        for _ in 0..240 {
            o.check_sight(STEP);
            let mut senses = o.sense();
            o.sense_companion(STEP, &mut senses);
            o.daniel.brain.tick(STEP, senses);
            came = came || o.daniel.brain.mood == Mood::Investigate;
            if came {
                break;
            }
        }
        assert!(came != crouched);
        if came {
            assert!(o.daniel.brain.target.distance(o.companion.body.at) < 0.5);
        }
    }
}
