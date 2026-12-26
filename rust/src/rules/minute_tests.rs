//! The meetings with the colleagues and their nerves, without the floor.

use crate::prelude::*;

const T: f32 = 1.0 / 60.0;

fn at(distance: f32, in_sight: bool) -> Option<Threat> {
    Some(Threat { distance, in_sight, cornered: false })
}

fn live(n: &mut Nerves, seconds: f32, threat: Option<Threat>) -> Vec<Nerve> {
    (0..(seconds / T) as usize).filter_map(|_| n.tick(MinuteTuning::default(), T, threat)).collect()
}

fn brain() -> ManagerBrain {
    ManagerBrain::new(ManagerTuning::default(), planner(3), Vec3::ZERO)
}

fn think(b: &mut ManagerBrain, seconds: f32, senses: Senses) {
    for _ in 0..(seconds / T) as usize {
        b.tick(T, senses)
    }
}

#[test]
fn minute_passing_by_he_stops_sometimes_and_called_by_a_noise_always() {
    let t = MinuteTuning::default();
    let (mut stopped, mut all) = (0, 0);
    for seed in 0..400 {
        let mut m = Minutes::new(seed);
        if let Some(seconds) = m.decide(Who::Meeting, Approach::Passing) {
            assert!((t.seconds_min..=t.seconds_max).contains(&seconds));
            stopped += 1
        } else {
            assert!(!m.is_ready(Who::Meeting, Approach::Passing) && m.is_ready(Who::Meeting, Approach::Lured));
        }
        all += usize::from(Minutes::new(seed).decide(Who::Meeting, Approach::Lured).is_some());
    }
    assert!(all == 400 && (270..330).contains(&stopped), "{stopped}");
}

#[test]
fn minute_nobody_holds_him_twice_in_a_row() {
    let mut m = Minutes::new(1);
    let t = m.tuning;
    m.begin(Who::Deploy);
    assert!(m.decide(Who::Expenses, Approach::Lured).is_none());
    m.end(false);
    assert!(m.is_ready(Who::Deploy, Approach::Lured) && !m.is_ready(Who::Deploy, Approach::Visiting));
    m.begin(Who::Deploy);
    m.end(true);
    m.tick(t.rest_between - 0.5);
    assert!(EVERYBODY.iter().all(|who| m.decide(*who, Approach::Lured).is_none()));
    m.tick(1.0);
    assert!(m.is_ready(Who::Expenses, Approach::Lured) && !m.is_ready(Who::Deploy, Approach::Lured));
    m.tick(t.rest - t.rest_between);
    assert!(m.is_ready(Who::Deploy, Approach::Lured));
    // Whoever calls him all the time has him in a meeting for a small part of it.
    assert!(t.seconds_max / (t.rest_between + t.seconds_max) < 0.3 && t.seconds_max / t.rest < 0.15);
}

#[test]
fn meet_he_walks_there_stands_for_the_time_and_goes_back_to_the_patrol() {
    let mut b = brain();
    assert!(b.meet(SPOT, 8.0) && b.mood == Mood::Meet && b.target == SPOT);
    think(&mut b, 2.0, Senses::default());
    assert!(!b.is_standing() && !b.is_seated);
    let there = Senses { arrived: true, ..Senses::default() };
    think(&mut b, 7.8, there);
    assert!(b.mood == Mood::Meet && b.is_standing() && !b.is_hunting());
    think(&mut b, 0.4, there);
    assert!(b.mood == Mood::Patrol);
    // Whoever he cannot get to does not hold him either.
    assert!(b.meet(SPOT, 8.0));
    let limit = b.tuning.meet_timeout;
    think(&mut b, limit + 0.1, Senses::default());
    assert!(b.mood == Mood::Patrol);
}

#[test]
fn meet_he_still_sees_and_hears_the_player() {
    let there = Senses { arrived: true, ..Senses::default() };
    let mut b = brain();
    b.meet(SPOT, 8.0);
    think(&mut b, 1.0, there);
    think(&mut b, 2.0, Senses { can_see_player: true, player_distance: 3.0, sight_range: 7.5, ..there });
    assert!(b.mood == Mood::Chase && b.reason == Reason::Sight);
    let mut b = brain();
    b.meet(SPOT, 8.0);
    think(&mut b, 1.0, there);
    b.tick(T, Senses { heard_noise: true, noise_position: FAR, ..there });
    assert!(b.mood == Mood::Investigate && b.target == FAR);
}

#[test]
fn meet_never_interrupts_a_hunt_nor_a_doubt() {
    for mood in [Mood::Chase, Mood::Search, Mood::Inspect] {
        let mut b = brain();
        b.enter(mood);
        assert!(!b.meet(SPOT, 8.0) && b.mood == mood);
    }
    let mut b = brain();
    b.awareness = 0.2;
    assert!(!b.meet(SPOT, 8.0));
}

/// The end of a meeting does not wipe what he had half seen.
#[test]
fn meet_at_the_end_he_still_has_his_doubt() {
    let mut b = brain();
    b.meet(SPOT, 8.0);
    b.awareness = 0.8;
    b.adjourn();
    assert!(b.mood == Mood::Patrol && b.awareness == 0.8);
}

#[test]
fn nerves_quiet_when_he_comes_and_pointing_after_he_leaves() {
    let mut n = Nerves::default();
    assert!(live(&mut n, 3.0, at(9.0, true)).is_empty() && live(&mut n, 1.0, at(6.0, false)).is_empty());
    assert!(live(&mut n, 1.0, at(6.0, true)) == [Nerve::Hushed] && n.is_silent() && n.hush == 1.0);
    // Between the two distances nothing flickers.
    assert!(live(&mut n, 5.0, at(8.5, true)).is_empty());
    assert!(live(&mut n, 3.0, at(12.0, true)) == [Nerve::Telling] && !n.is_silent() && n.tell == 1.0);
    assert!(live(&mut n, 5.0, at(14.0, false)) == [Nerve::Calm]);
    // Soon after, he hides again but does not tell again.
    assert!(live(&mut n, 1.0, at(3.0, false)) == [Nerve::Hushed]);
    assert!(live(&mut n, 3.0, at(12.0, false)) == [Nerve::Calm]);
}

#[test]
fn nerves_cornered_for_the_whole_meeting_and_calm_without_him() {
    let mut n = Nerves::default();
    let held = Some(Threat { distance: 1.2, in_sight: true, cornered: true });
    assert!(live(&mut n, 9.0, held) == [Nerve::Cornered] && n.fright == 1.0 && n.is_silent());
    assert!(live(&mut n, 1.0, at(2.0, true)) == [Nerve::Hushed]);
    // He fell, or was never there: nobody to point at.
    assert!(live(&mut n, 3.0, None) == [Nerve::Calm] && n.hush == 0.0);
}
