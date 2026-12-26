//! Every noise the player and the rescues make, and whether Daniel hears it. Same checks as the
//! noises of `tests/verify_level.gd`, `verify_inspection.gd` and `verify_colleagues.gd`, but from
//! the act to his ear: taking the noise away from any of them fails here.

use crate::prelude::*;

/// Daniel there, blind and with his back to everything, so that only noises count.
pub fn listener(seed: usize, daniel: Vec3) -> Office {
    let mut o = quiet_office(seed);
    o.daniel.tuning.vision_range = 0.0;
    o.daniel.tuning.chase_vision_range = 0.0;
    o.daniel.tuning.proximity_range = 0.0;
    o.summon(daniel, PI);
    o.daniel.noise = None;
    o
}

/// Whether he has heard something since the last time.
pub fn has_heard(o: &mut Office) -> bool {
    o.daniel.noise.take().is_some()
}

/// Along the corridor, away from him, with the keys of the real controls.
pub fn walk_near_him(gap: f32, c: Controls) -> Office {
    let mut o = listener(6, v3(7.4, 0.0, -13.0));
    o.player.at = v3(7.4, 0.0, -13.0 - gap);
    o.player.step_left = 0.3;
    for _ in 0..90 {
        o.tick(STEP, c);
        if o.daniel.brain.mood != Mood::Patrol {
            break;
        }
    }
    o
}

#[test]
fn noise_running_near_him_makes_him_investigate_walking_or_crouched_at_the_same_distance_does_not() {
    let ran = walk_near_him(5.0, Controls { ahead: 1.0, run: true, ..Default::default() });
    assert!(ran.daniel.brain.mood == Mood::Investigate);
    assert!(flat_distance(ran.daniel.brain.target, ran.player.at) < 1.0);
    assert!(walk_near_him(5.0, Controls { ahead: 1.0, ..Default::default() }).daniel.brain.mood == Mood::Patrol);
    assert!(
        walk_near_him(5.0, Controls { ahead: 1.0, run: true, crouch: true, ..Default::default() }).daniel.brain.mood
            == Mood::Patrol
    );
}

#[test]
fn noise_walking_is_heard_only_at_arm_s_length_and_crouched_not_even_there() {
    assert!(walk_near_him(1.6, Controls { ahead: 1.0, ..Default::default() }).daniel.brain.mood == Mood::Investigate);
    assert!(walk_near_him(1.6, Controls { ahead: 1.0, crouch: true, ..Default::default() }).daniel.brain.mood == Mood::Patrol);
}

#[test]
fn noise_getting_into_a_locker_is_heard_from_beside_it_and_not_from_down_the_corridor() {
    for gap in [1.2_f32, 4.0] {
        let mut o = listener(6, v3(7.4, 0.0, -13.0));
        o.daniel.at = o.hideouts[24].place.entrance.add(v3(0.0, 0.0, gap));
        o.player.at = v3(-28.7, 0.0, -120.0);
        o.tick_player(STEP, Bot::look_at(&o, v3(-29.6, 1.4, -120.0)));
        o.daniel.noise = None;
        o.tick_player(STEP, Controls { use_pressed: true, ..Default::default() });
        assert!(o.player.passage.is_some_and(|way| way.place == 24) && has_heard(&mut o) == (gap < 2.0));
    }
}

#[test]
fn noise_getting_out_in_a_hurry_is_heard_and_crouched_it_is_not() {
    for crouch in [false, true] {
        let mut o = listener(6, v3(7.4, 0.0, -13.0));
        o.enter_hiding(9);
        o.daniel.at = o.hideouts[9].place.entrance.add(v3(0.0, 0.0, 4.5));
        o.daniel.noise = None;
        o.use_target(crouch);
        assert!(o.player.spot.is_none() && has_heard(&mut o) != crouch);
    }
}

#[test]
fn noise_the_doors_are_heard() {
    for gap in [2.0_f32, 8.0] {
        let mut o = listener(6, v3(7.4, 0.0, -29.0 - gap));
        o.player.at = v3(8.0, 0.0, -29.0);
        o.use_door(1);
        assert!(o.doors[1].is_open && has_heard(&mut o) == (gap < 4.0));
    }
}

/// From the brain to the phone: still while he does not know, and once when he loses the player.
#[test]
fn omens_the_phone_vibrates_when_he_starts_to_search_and_only_then() {
    let mut o = quiet_office(6);
    o.enter_hiding(4);
    o.summon(v3(7.4, 0.0, -13.0), PI);
    o.cues.clear();
    o.daniel.brain.enter(Mood::Investigate);
    o.follow_brain();
    assert!(vibrations(&o) == 0);
    o.daniel.brain.start_chase(Reason::Sight);
    o.follow_brain();
    assert!(vibrations(&o) == 0);
    o.daniel.brain.enter(Mood::Search);
    o.follow_brain();
    assert!(vibrations(&o) == 1);
    let mut shaken: usize = 0;
    for cue in &o.cues {
        if let Cue::Sound { id, .. } = cue
            && *id == S_VIBRATE
        {
            shaken += 1;
        }
    }
    assert!(shaken == 1);
    let mut h = Hud::default();
    for cue in &o.cues {
        h.take(cue, 3.0)
    }
    assert!(h.shake_left > 0.0);
}

pub fn vibrations(o: &Office) -> usize {
    let mut count: usize = 0;
    for cue in &o.cues {
        if let Cue::Vibrate = cue {
            count += 1;
        }
    }
    count
}
