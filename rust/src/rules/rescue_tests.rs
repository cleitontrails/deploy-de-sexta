//! The mission. Same checks as the last parts of `tests/verify_rescue_logic.gd`, with the ending of
//! the Rust version.

use crate::prelude::*;

#[test]
fn mission_the_whole_sequence_each_fact_once_and_nothing_out_of_its_time() {
    let mut m = Mission::default();
    assert!(m.step() == Goal::Find && !m.save_everybody() && !m.fell_daniel() && !m.take_badge() && !m.win());
    assert!(m.find_coworker() && !m.find_coworker() && m.step() == Goal::Rescue);
    assert!(m.save_others() && !m.save_others() && m.step() == Goal::Rollback && !m.save_everybody());
    assert!(m.roll_back() && !m.roll_back() && !m.fell_daniel());
    assert!(m.save_everybody() && !m.save_everybody() && m.step() == Goal::Fight && !m.take_badge() && !m.win());
    assert!(m.fell_daniel() && !m.fell_daniel() && m.step() == Goal::Badge && !m.win());
    assert!(m.take_badge() && !m.take_badge() && m.step() == Goal::Exit);
    assert!(m.win() && !m.win() && m.step() == Goal::Done);
}

#[test]
fn mission_the_rollback_before_the_others_or_before_finding_him_loses_nothing() {
    let mut m = Mission::default();
    assert!(m.roll_back() && m.step() == Goal::Rescue && !m.save_everybody());
    assert!(m.save_others() && m.save_everybody() && m.step() == Goal::Fight);
}
