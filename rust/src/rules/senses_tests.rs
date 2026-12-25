//! Stamina, battery and detection. Same checks as `tests/verify_logic.gd`.

use crate::prelude::*;

pub const STEP: f32 = 0.016666668;

#[test]
fn stamina_drains_while_running_and_exhausts_at_the_end() {
    let tuning = PlayerTuning::default();
    let mut s = Stamina::new(tuning);
    assert!(s.ratio() == 1.0 && s.can_run());
    assert!(!s.tick(1.0, false) && s.ratio() == 1.0);
    assert!(s.tick(1.0, true) && s.ratio() < 1.0);
    let _ = s.tick(tuning.stamina_seconds, true);
    assert!(s.ratio() == 0.0 && s.exhausted);
    assert!(!s.tick(STEP, true));
}

#[test]
fn stamina_waits_before_recovering_and_never_exceeds_the_maximum() {
    let tuning = PlayerTuning::default();
    let mut s = Stamina::new(tuning);
    let _ = s.tick(tuning.stamina_seconds, true);
    let _ = s.tick(STEP, true);
    let before = s.ratio();
    let _ = s.tick(tuning.stamina_regen_delay * 0.5, false);
    assert!(s.ratio() == before);
    let _ = s.tick(tuning.stamina_regen_delay, false);
    assert!(s.ratio() > before && s.exhausted);
    for _ in 0..600 {
        let _ = s.tick(STEP, false);
    }
    assert!(!s.exhausted && s.can_run());
    for _ in 0..6000 {
        let _ = s.tick(STEP, false);
    }
    assert!(s.ratio() <= 1.0);
}

pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

#[test]
fn battery_drains_only_while_on_dims_when_low_and_leaves_the_phone_when_empty() {
    let tuning = PlayerTuning::default();
    let mut b = Battery::new(tuning);
    assert!(!b.tick(10.0));
    assert!(b.ratio() == 1.0 && b.brightness() == 0.0);
    b.toggle();
    let _ = b.tick(tuning.battery_seconds * 0.5);
    assert!(b.is_on && near(b.ratio(), 0.5));
    assert!(b.brightness() == 1.0);
    let _ = b.tick(tuning.battery_seconds * 0.4);
    assert!(b.is_low() && b.brightness() < 1.0);
    let depleted = b.tick(tuning.battery_seconds);
    assert!(b.is_on && depleted && b.is_empty() && b.brightness() > 0.1 && b.brightness() < 0.3);
    // For as long as it takes.
    assert!(!b.tick(999.0) && b.is_on);
    b.toggle();
    assert!(!b.is_on && b.brightness() == 0.0);
}

#[test]
fn spare_batteries_recharge_up_to_a_ceiling() {
    let tuning = PlayerTuning::default();
    let mut b = Battery::new(tuning);
    b.toggle();
    let _ = b.tick(tuning.battery_seconds);
    b.recharge(tuning.battery_pickup_ratio);
    assert!(b.is_on && near(b.ratio(), 0.5));
    b.recharge(5.0);
    assert!(b.ratio() == 1.0);
}

pub const NORTH: Vec3 = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
pub const SOUTH: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

pub fn sees(distance: f32, line_clear: bool, facing: Vec3, how: Exposure) -> bool {
    can_see(ManagerTuning::default(), Vec3::ZERO, facing, NORTH.scale(distance), line_clear, true, how)
}

#[test]
fn vision_has_a_range_that_light_posture_and_a_chase_change() {
    let reach = ManagerTuning::default().vision_range;
    assert!(sees(reach * 0.9, true, NORTH, Exposure::default()));
    assert!(!sees(reach * 1.1, true, NORTH, Exposure::default()));
    assert!(!sees(reach * 0.5, false, NORTH, Exposure::default()));
    assert!(sees(reach * 1.3, true, NORTH, Exposure { flashlight_on: true, ..Default::default() }));
    assert!(!sees(reach * 0.7, true, NORTH, Exposure { crouching: true, ..Default::default() }));
    let chasing = Exposure { chasing: true, ..Default::default() };
    let farther = ManagerTuning::default().chase_vision_range;
    assert!(farther > reach * 1.1 && sees(farther * 0.95, true, NORTH, chasing) && !sees(farther * 1.05, true, NORTH, chasing));
    assert!(!sees(reach * 0.5, true, SOUTH, Exposure::default()));
}

#[test]
fn proximity_works_from_behind_but_not_through_walls_nor_glass() {
    let tuning = ManagerTuning::default();
    let near = tuning.proximity_range * 0.9;
    assert!(sees(near, true, SOUTH, Exposure { crouching: true, ..Default::default() }));
    assert!(!sees(near, false, NORTH, Exposure::default()));
    assert!(!can_see(tuning, Vec3::ZERO, SOUTH, NORTH.scale(near), true, false, Exposure::default()));
    assert!(can_see(tuning, Vec3::ZERO, NORTH, NORTH.scale(near), true, false, Exposure::default()));
    assert!(notice_time(tuning, 0.0, 10.0) < notice_time(tuning, 10.0, 10.0));
}

#[test]
fn hearing_depends_on_the_radius_and_on_walls() {
    let tuning = ManagerTuning::default();
    let ear = Vec3::ZERO;
    assert!(can_hear(tuning, ear, v3(5.0, 0.0, 0.0), 6.0, false));
    assert!(!can_hear(tuning, ear, v3(7.0, 0.0, 0.0), 6.0, false));
    assert!(!can_hear(tuning, ear, v3(5.0, 0.0, 0.0), 6.0, true));
    assert!(!can_hear(tuning, ear, ear, 0.0, false));
}

#[test]
fn balance_running_is_louder_than_walking_and_escapes_where_walking_does_not() {
    let player = PlayerTuning::default();
    let manager = ManagerTuning::default();
    assert!(player.run_noise > player.walk_noise && player.walk_noise > player.crouch_noise);
    assert!(player.run_speed > manager.chase_speed && manager.chase_speed > player.walk_speed);
}
