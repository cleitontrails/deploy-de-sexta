//! Who is saved, the three missions, the helps, the escalation, the endings and the last stretch.
//! Same checks as `tests/verify_colleague_logic.gd`.

use crate::prelude::*;

/// The systems back and these colleagues saved.
pub fn roster_with(saved: &[Who]) -> Roster {
    let mut r = Roster::default();
    r.save(Who::Deploy);
    for who in saved {
        r.save(*who);
    }
    r
}

/// Every group of the three that may leave with the first one.
pub fn groups() -> Vec<Vec<Who>> {
    vec![
        Vec::new(),
        vec![Who::Expenses],
        vec![Who::Meeting],
        vec![Who::Contract],
        vec![Who::Expenses, Who::Meeting],
        vec![Who::Expenses, Who::Contract],
        vec![Who::Meeting, Who::Contract],
        vec![Who::Expenses, Who::Meeting, Who::Contract],
    ]
}

#[test]
fn roster_nobody_before_the_systems_are_back_each_counts_once_complete_with_the_four() {
    let mut r = Roster::default();
    assert!(!r.save(Who::Meeting) && r.count() == 0);
    assert!(r.save(Who::Deploy) && r.is_online() && r.escalation() == 0);
    assert!(r.missing() == [Who::Expenses, Who::Meeting, Who::Contract]);
    assert!(r.save(Who::Contract) && !r.save(Who::Contract) && r.count() == 2);
    r.save(Who::Expenses);
    assert!(!r.is_complete() && r.missing() == [Who::Meeting]);
    r.save(Who::Meeting);
    assert!(r.is_complete() && r.escalation() == 3);
}

#[test]
fn help_none_before_the_rescue_each_good_only_once() {
    let mut empty = Roster::default();
    assert!(empty.help(Who::Meeting) == Help::None && !empty.use_help(Who::Meeting));
    let mut r = roster_with(&[Who::Expenses, Who::Meeting, Who::Contract]);
    assert!(r.help(Who::Deploy) == Help::None);
    for who in OTHERS {
        assert!(r.help(who) == Help::Ready && r.use_help(who) && !r.use_help(who) && r.help(who) == Help::Used);
    }
    let mut one = roster_with(&[Who::Expenses]);
    assert!(one.start_help(Who::Expenses) && !one.start_help(Who::Expenses) && one.use_help(Who::Expenses));
}

#[test]
fn roster_what_happens_later_does_not_change_the_checkpoint_nor_does_the_attempt_that_starts_from_it() {
    let mut r = roster_with(&[Who::Meeting]);
    let kept = r;
    r.save(Who::Contract);
    r.use_help(Who::Meeting);
    assert!(kept.count() == 2 && kept.help(Who::Meeting) == Help::Ready);
    r = kept;
    r.use_help(Who::Meeting);
    assert!(r.count() == 2 && kept.help(Who::Meeting) == Help::Ready);
}

#[test]
fn report_refused_without_the_receipt_or_the_systems_attached_once() {
    let mut r = ExpenseReport::default();
    assert!(!r.attach(true));
    assert!(r.take_receipt() && !r.take_receipt());
    assert!(!r.attach(false) && r.has_receipt);
    assert!(r.attach(true) && !r.attach(true));
}

#[test]
fn meeting_goes_on_while_the_systems_are_down_over_with_the_three_off() {
    let mut m = EndlessMeeting::default();
    assert!(!m.switch_off(0, false) && m.remaining() == 3);
    assert!(m.switch_off(2, true) && !m.switch_off(2, true) && !m.is_over());
    m.switch_off(0, true);
    m.switch_off(1, true);
    assert!(m.is_over());
}

#[test]
fn renewal_three_steps_letting_go_loses_the_step_not_what_was_signed() {
    let t = ColleagueTuning::default();
    let mut r = ContractRenewal { seconds: t.renewal_seconds, expiry: t.renewal_expiry, progress: 0.0 };
    let mut signed: usize = 0;
    let mut held: f32 = 0.0;
    while !r.is_done() && held < 60.0 {
        held += TICK;
        if r.hold(TICK) {
            signed += 1;
        }
    }
    assert!(signed == RENEWAL_STEPS && (held - t.renewal_seconds).abs() < 0.2);
    r.progress = 0.0;
    // One step and a half.
    for _ in 0..540 {
        r.hold(TICK);
    }
    for _ in 0..600 {
        r.rest(TICK);
    }
    assert!(r.signed_steps() == 1 && (r.progress - 0.33333334).abs() < 0.0001);
    assert!(!r.rest(TICK));
}

#[test]
fn escalation_nothing_with_only_the_first_one_worse_with_each_colleague_and_still_fair() {
    let e = EscalationTuning::default();
    let base = ManagerTuning::default();
    let calm = DirectorTuning::default();
    let same = e.manager(base, 0);
    assert!(same.inspect_chance == base.inspect_chance && same.patrol_speed == base.patrol_speed);
    assert!(e.director(calm, 0).relief_seconds == calm.relief_seconds);
    assert!(e.director(calm, 0).quiet_seconds == calm.quiet_seconds);
    for level in 1..4 {
        let before = e.manager(base, level - 1);
        let after = e.manager(base, level);
        assert!(after.inspect_chance > before.inspect_chance && after.inspect_radius > before.inspect_radius);
        assert!(after.patrol_speed > before.patrol_speed);
        assert!(e.director(calm, level).relief_seconds < e.director(calm, level - 1).relief_seconds);
    }
    let last = e.manager(base, 3);
    assert!(last.inspect_chance <= e.max_inspect_chance && last.patrol_speed < last.investigate_speed);
    assert!(last.chase_speed == base.chase_speed && last.catch_distance == base.catch_distance);
    assert!(e.director(calm, 3).relief_seconds >= e.min_relief_seconds);
}

#[test]
fn guard_keeps_to_the_guarded_points_whatever_the_director_asks_and_leaves_when_it_is_lifted() {
    let points = (0..12).map(|i| v3(0.0, 0.0, (i as f32) * -4.0)).collect::<Vec<_>>();
    let mut p = PatrolPlanner::new(ManagerTuning::default(), DirectorTuning::default(), points, 4);
    let from = v3(0.0, 0.0, -44.0);
    p.guarded = [9, 10, 11].to_vec();
    for _ in 0..60 {
        assert!(p.next_point(Vec3::ZERO, Pull::Away, Some(from)).z <= -36.0);
    }
    p.guarded = [].to_vec();
    let mut left = false;
    for _ in 0..60 {
        left = left || p.next_point(Vec3::ZERO, Pull::Free, Some(from)).z > -36.0;
    }
    assert!(left);
}

#[test]
fn endings_one_for_each_number_of_saved_and_each_line_tells_who_left() {
    let mut headings: Vec<String> = Vec::new();
    let mut summaries: Vec<String> = Vec::new();
    for group in groups() {
        let r = roster_with(&group);
        if !headings.contains(&r.heading()) {
            headings.push(r.heading())
        }
        if !summaries.contains(&r.summary()) {
            summaries.push(r.summary())
        }
        for who in EVERYBODY {
            assert!(r.ending_line(who).contains("ainda") != r.is_saved(who) || who == Who::Contract);
        }
    }
    assert!(headings.len() == 4 && summaries.len() == 4);
    assert!(roster_with(&[Who::Expenses, Who::Meeting, Who::Contract]).summary().starts_with("Final completo"));
    assert!(roster_with(&Vec::new()).ending_line(Who::Contract).contains("trancado"));
    assert!(roster_with(&[Who::Contract]).ending_line(Who::Contract).contains("renovado"));
}
