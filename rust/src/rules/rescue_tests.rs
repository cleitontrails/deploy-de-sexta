//! The rescued coworker's brain and the mission. Same checks as the last parts of
//! `tests/verify_rescue_logic.gd`.

use crate::prelude::*;

pub fn apart(distance: f32) -> CompanionSenses {
    CompanionSenses { player_position: v3(distance, 0.0, 0.0), player_distance: distance, ..Default::default() }
}

pub fn following() -> CompanionBrain {
    let mut b = CompanionBrain::default();
    b.tick(apart(1.0));
    b
}

#[test]
fn companion_waits_to_be_fetched_then_follows_without_stuttering() {
    let t = CompanionTuning::default();
    let mut b = CompanionBrain::default();
    b.tick(apart(t.join_distance + 1.0));
    assert!(b.state == Company::Idle);
    b.tick(apart(1.0));
    assert!(b.state == Company::Follow && b.gait == Gait::Stand);
    b.tick(apart(t.follow_start + 0.2));
    assert!(b.gait == Gait::Walk);
    b.tick(apart(t.follow_stop + 0.2));
    assert!(b.gait == Gait::Walk);
    b.tick(apart(t.follow_stop - 0.1));
    assert!(b.gait == Gait::Stand);
}

#[test]
fn companion_imitates_the_pace_and_keeps_up_at_every_one() {
    let t = CompanionTuning::default();
    let mut b = following();
    b.tick(CompanionSenses { player_running: true, ..apart(3.0) });
    assert!(b.gait == Gait::Run && b.noise_radius() > 0.0);
    b.tick(CompanionSenses { player_crouching: true, ..apart(3.0) });
    assert!(b.gait == Gait::Crouch && b.noise_radius() == 0.0 && b.is_low(true));
    b.tick(apart(t.hurry_distance + 0.5));
    assert!(b.gait == Gait::Hurry);
    let p = PlayerTuning::default();
    assert!(t.walk_speed >= p.walk_speed && t.run_speed >= p.run_speed && t.crouch_speed >= p.crouch_speed);
}

#[test]
fn companion_waits_when_left_behind_hides_when_the_player_hides() {
    let t = CompanionTuning::default();
    let mut b = following();
    b.tick(apart(t.lose_distance + 1.0));
    assert!(b.state == Company::Wait && b.speed() == 0.0);
    b.tick(apart(t.rejoin_distance + 1.0));
    assert!(b.state == Company::Wait);
    b.tick(apart(t.rejoin_distance - 1.0));
    assert!(b.state == Company::Follow);
    let hidden = CompanionSenses { player_hidden: true, cover_approach: v3(5.0, 0.0, 5.0), ..apart(2.0) };
    b.tick(hidden);
    assert!(b.state == Company::Hide && b.target == v3(5.0, 0.0, 5.0) && b.noise_radius() == 0.0);
    b.tick(CompanionSenses { arrived: true, ..hidden });
    b.tick(hidden);
    assert!(b.under_cover && b.speed() == 0.0);
    b.tick(apart(2.0));
    assert!(b.state == Company::Follow && !b.under_cover);
}

#[test]
fn companion_standing_beside_he_imitates_the_player_waiting_he_is_bent_over() {
    let mut b = following();
    assert!(!b.is_low(false) && b.is_low(true));
    b.tick(apart(CompanionTuning::default().lose_distance + 1.0));
    assert!(b.is_low(false));
}

#[test]
fn mission_the_whole_sequence_each_fact_once_and_nothing_out_of_its_time() {
    let mut m = Mission::default();
    assert!(m.step() == Goal::Find && !m.roll_back() && !m.join() && !m.escape());
    assert!(m.find_coworker() && !m.find_coworker() && m.step() == Goal::Badge);
    m.take_badge();
    assert!(!m.has_checkpoint() && m.step() == Goal::Servers);
    m.roll_back();
    assert!(m.has_checkpoint() && m.step() == Goal::Fetch);
    m.join();
    assert!(m.step() == Goal::Exit);
    m.escape();
    assert!(m.step() == Goal::Done);
}

#[test]
fn mission_another_order_loses_nothing_and_the_checkpoint_is_the_way_out() {
    let mut m = Mission::default();
    m.take_badge();
    assert!(m.step() == Goal::Find && m.roll_back() && m.step() == Goal::Fetch);
    let mut again = Mission::default();
    again.restore_checkpoint();
    assert!(again.step() == Goal::Exit);
}
