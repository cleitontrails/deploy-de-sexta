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
        o.daniel.at = o.hideouts[3].place.entrance.add(v3(0.0, 0.0, gap));
        o.player.at = v3(7.7, 0.0, -43.6);
        o.tick_player(STEP, Bot::look_at(&o, v3(8.6, 1.4, -43.6)));
        o.daniel.noise = None;
        o.tick_player(STEP, Controls { use_pressed: true, ..Default::default() });
        assert!(o.player.spot == Some(3) && has_heard(&mut o) == (gap < 2.0));
    }
}

#[test]
fn noise_getting_out_in_a_hurry_is_heard_and_crouched_it_is_not() {
    for crouch in [false, true] {
        let mut o = listener(6, v3(7.4, 0.0, -13.0));
        o.enter_hiding(3);
        o.daniel.at = o.hideouts[3].place.entrance.add(v3(0.0, 0.0, 4.5));
        o.daniel.noise = None;
        o.use_target(crouch);
        assert!(o.player.spot.is_none() && has_heard(&mut o) != crouch);
    }
}

#[test]
fn noise_the_doors_are_heard() {
    for gap in [2.0_f32, 8.0] {
        let mut o = listener(6, v3(7.4, 0.0, -3.6 - gap));
        o.player.has_badge = true;
        o.player.at = v3(8.0, 0.0, -3.6);
        o.use_door(7);
        assert!(o.doors[7].is_open && has_heard(&mut o) == (gap < 4.0));
    }
}

#[test]
fn noise_brian_running_after_the_player_is_heard_and_crouched_he_is_not() {
    for gait in [Gait::Run, Gait::Crouch] {
        let mut o = joined_office(6, false);
        o.companion.body.at = v3(7.4, 0.0, -18.0);
        o.summon(v3(7.4, 0.0, -14.0), PI);
        o.companion.brain.gait = gait;
        o.daniel.noise = None;
        o.companion_steps(3.0);
        assert!(has_heard(&mut o) == (gait == Gait::Run));
    }
}

/// The first two clicks carry across a room, the last one across most of the floor.
#[test]
fn noise_each_switch_of_the_meeting_is_heard_and_the_last_one_from_far_away() {
    for far in [false, true] {
        let mut o = joined_office(6, false);
        let gap: f32 = if far { 25.0 } else { 5.0 };
        o.summon(PANEL.at.add(v3(0.0, 0.0, -gap)), PI);
        for i in 0..3 {
            o.daniel.noise = None;
            o.use_switch(i);
            assert!(has_heard(&mut o) == (!far || i == 2));
        }
        assert!(o.colleagues.meeting.is_over());
    }
}

#[test]
fn noise_the_totem_reads_each_of_the_three_signed_steps_aloud() {
    for gap in [10.0_f32, 20.0] {
        let mut o = joined_office(6, false);
        o.summon(TOTEM.at.add(v3(0.0, 0.0, gap)), PI);
        for step in 1..4 {
            o.daniel.noise = None;
            o.hold_totem(1.0);
            assert!(!has_heard(&mut o));
            for _ in 0..600 {
                if o.colleagues.renewal.signed_steps() >= step || o.colleagues.renewal.is_done() {
                    break;
                }
                o.hold_totem(STEP)
            }
            assert!(has_heard(&mut o) == (gap < 12.0));
        }
        assert!(o.colleagues.renewal.is_done());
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
