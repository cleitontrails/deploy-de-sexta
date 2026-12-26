//! The whole rescue played by robots, with Daniel on the floor. Same checks and same limits as
//! `tests/verify_robot_*.gd`; one test for each group of seeds, so that they run side by side.

use crate::prelude::*;

pub struct Tally {
    pub wins: usize,
    pub caught: usize,
    pub times: String,
    pub quietest: f32,
}

impl Default for Tally {
    fn default() -> Tally {
        Tally { wins: 0, caught: 0, times: "".to_string(), quietest: 0.0 }
    }
}

pub fn play_seeds(first: usize, last: usize, careless: bool, use_helps: bool, seconds: f32) -> Tally {
    let mut t = Tally::default();
    let plan = empty_plan();
    for seed in first..=last {
        let mut o = Office::new(plan, seed);
        o.begin();
        let mut r = Robot { careless, use_helps, seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, seconds);
        let ending = if has_won(&o) {
            "venceu".to_string()
        } else if let Some(why) = caught_by(&o) {
            format!("pego({why:?})")
        } else {
            format!("tempo({:?})", o.mission.step())
        };
        t.times = format!("{} {seed}:{ending}/{}/{:.0}s/{:.0}", t.times, o.colleagues.roster.count(), o.elapsed, r.quietest);
        t.wins += usize::from(has_won(&o));
        t.caught += usize::from(caught_by(&o).is_some());
        t.quietest = t.quietest.max(r.quietest);
        assert!(o.arrived || careless);
    }
    eprintln!("{} venceu {}, pego {}:{}", if careless { "descuidado" } else { "cauteloso" }, t.wins, t.caught, t.times);
    t
}

/// The whole night: the four, the gun, his fall, the badge and the stairs.
#[test]
fn robot_cautious_plays_the_whole_night_and_leaves_in_16_of_48() {
    // It was 5 of 8, by luck: in 240 nights he leaves in half of them, 120 before the meetings and 124 after,
    // and most groups of 8 have fewer than 5.
    let parts: Vec<Tally> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..6).map(|i| all.spawn(move || play_seeds(1 + i * 8, 8 + i * 8, false, true, 1200.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let wins: usize = parts.iter().map(|t| t.wins).sum();
    assert!(wins >= 16, "{wins}");
    // From one end of the floor to the other he takes more than a minute. In 72 nights, before and after
    // the lockers answered in the dark, the longest silence was 139 s.
    assert!(parts.iter().all(|t| t.quietest <= 150.0));
}

#[test]
fn robot_without_helps_still_leaves_in_12_of_36() {
    // With only 6 nights it was a matter of luck: any small change took them from 3 victories to none.
    let wins: usize = std::thread::scope(|all| {
        let parts = [1, 13, 25].map(|first| all.spawn(move || play_seeds(first, first + 11, false, false, 1200.0).wins));
        parts.into_iter().map(|part| part.join().unwrap()).sum()
    });
    assert!(wins >= 12, "{wins}");
}

#[test]
fn robot_running_with_the_light_on_caught_in_more_than_half() {
    let t = play_seeds(1, 8, true, true, 400.0);
    assert!(t.caught > 4);
}

/// Shows itself with the flashlight on beside a marked door, and runs through it when he comes.
/// The chase is his own decision: nothing in his head is touched.
#[test]
fn robot_at_a_door_he_comes_it_is_held_in_every_real_chase_and_he_does_not_get_through() {
    let mut chases: usize = 0;
    for id in [0_usize, 4] {
        for i in 0..3 {
            let mut o = joined_office(31 + i, true);
            finish(&mut o, Who::Contract);
            // Nothing else calls him: neither the noise of the rollback nor a word about the rescue.
            o.pending_noise = None;
            o.later.clear();
            o.summon(MANAGER_ENTRY, 0.0);
            stay(&mut o, 0.08);
            o.set_door(id, true);
            let spot = o.doors[id].spot;
            let place = placed_yaw(spot.at, spot.yaw);
            let room: f32 = if place.transform_point3(Vec3::Z).x > spot.at.x { 1.0 } else { -1.0 };
            let outside = place.transform_point3(v3(0.0, 0.0, -room * 1.3));
            // Down the corridor, towards its middle.
            let along: f32 = if id == 0 { 1.0 } else { -1.0 };
            put(&mut o, outside);
            o.daniel.at = outside.add(v3(0.0, 0.0, along * (7.0 + 2.0 * (i as f32))));
            o.daniel.yaw = if along > 0.0 { 0.0 } else { PI };
            o.tick(STEP, Controls { light_pressed: true, ..Default::default() });
            if !wait_for(&mut o, 10.0, |x| x.daniel.brain.mood == Mood::Chase) {
                continue;
            }
            chases += 1;
            let mut bot = Bot::default();
            let goal = place.transform_point3(v3(0.0, 0.0, room * 2.4));
            for _ in 0..300 {
                if flat_distance(o.player.at, goal) < 0.4 {
                    break;
                }
                o.tick(STEP, bot.walk_to(&o, goal, true, STEP))
            }
            assert!(o.doors[id].is_held());
            let _ = wait_for(&mut o, 10.0, |x| !x.running || !(x.doors[0].is_held() || x.doors[4].is_held()));
            assert!(o.running);
        }
    }
    assert!(chases >= 4);
}

/// By the key and the eyes, not by calling what the key does.
#[test]
fn hiding_every_hiding_place_is_entered_with_the_key_standing_or_crouched() {
    let mut o = new_office(3);
    o.without_daniel();
    for i in 0..o.closed_hideouts {
        for crouch in [false, true] {
            let place = o.hideouts[i].place;
            put(&mut o, place.entrance);
            for _ in 0..40 {
                o.tick(STEP, Controls { crouch, ..Default::default() })
            }
            o.tick(STEP, Controls { crouch, ..Bot::look_at(&o, hideout_aim(place)) });
            o.tick(STEP, Controls { crouch, use_pressed: true, ..Default::default() });
            finish_passage(&mut o);
            assert!(o.player.spot == Some(i));
            o.leave_hiding(true)
        }
    }
}
