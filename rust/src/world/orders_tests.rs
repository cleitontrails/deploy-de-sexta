//! Whatever the order, nobody gets stuck. Same checks as `tests/verify_orders.gd` and
//! `verify_colleague_orders.gd`.

use crate::prelude::*;

/// Every order of the first `count` numbers.
pub fn orders_of(count: usize) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    for next in 0..count {
        let mut longer: Vec<Vec<usize>> = Vec::new();
        for order in all {
            for place in 0..=order.len() {
                let mut grown: Vec<usize> = Vec::new();
                for i in 0..order.len() {
                    if i == place {
                        grown.push(next)
                    }
                    grown.push(order[i])
                }
                if place == order.len() {
                    grown.push(next)
                }
                longer.push(grown)
            }
        }
        all = longer;
    }
    all
}

pub fn pass(o: &mut Office, steps: usize) {
    for _ in 0..steps {
        o.tick(STEP, Controls::default())
    }
}

pub fn floor_alone(plan: &Plan) -> Office {
    let mut o = Office::new(plan, 9);
    o.sees_in_the_dark = true;
    o.without_daniel();
    o.begin();
    o
}

/// 0 receipt, 1 attach, 2 meeting, 3 renew, 4 rollback. Returns whoever this saved, or 9.
pub fn try_colleague(o: &mut Office, step: usize) -> usize {
    let before = o.colleagues.roster;
    match step {
        0 => {
            if !o.pickups[RECEIPT].taken {
                o.take(RECEIPT)
            }
        }
        1 => o.hold_monitor(99.0),
        2 => {
            for i in 0..3 {
                o.use_switch(i)
            }
        }
        3 => {
            for _ in 0..3 {
                o.hold_totem(99.0)
            }
        }
        _ => {
            if !o.mission.rolled_back {
                o.hold_terminal(999.0)
            }
        }
    }
    pass(o, 1);
    for who in OTHERS {
        if o.colleagues.roster.is_saved(who) && !before.is_saved(who) {
            return who.index();
        }
    }
    9
}

#[test]
fn orders_everybody_leaves_in_all_120_saved_in_the_six_possible_orders() {
    let plan = empty_plan();
    let mut rescues: Vec<usize> = Vec::new();
    for order in orders_of(5) {
        let mut o = floor_alone(&plan);
        let mut sequence: usize = 0;
        // What was refused is tried again, in the same order.
        for _ in 0..3 {
            for step in &order {
                let saved = try_colleague(&mut o, *step);
                if saved < 9 {
                    sequence = sequence * 10 + saved + 1;
                }
            }
        }
        if !rescues.contains(&sequence) {
            rescues.push(sequence)
        }
        leave_now(&mut o);
        assert!(has_won(&o) && o.colleagues.roster.is_complete());
    }
    assert!(rescues.len() == 6);
}

#[test]
fn orders_the_switches_of_the_meeting_in_any_order() {
    let plan = empty_plan();
    for order in orders_of(3) {
        let mut o = floor_alone(&plan);
        let _ = try_colleague(&mut o, 4);
        for i in &order {
            o.use_switch(*i)
        }
        assert!(o.colleagues.roster.is_saved(Who::Meeting));
    }
}
