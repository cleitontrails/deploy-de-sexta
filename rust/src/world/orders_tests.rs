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

pub fn try_main(o: &mut Office, step: usize) {
    match step {
        0 => o.examine(Who::Deploy),
        1 => {
            if !o.pickups[2].taken {
                o.take(2)
            }
        }
        2 => {
            // Inside even without the badge, as whoever slips in behind Daniel.
            put(o, Errand::Rollback.stand(o));
            o.hold_terminal(999.0)
        }
        3 => {
            put(o, restart_stand(Who::Deploy).at);
            pass(o, 3)
        }
        _ => try_exit(o),
    }
    pass(o, 1)
}

pub fn try_exit(o: &mut Office) {
    put(o, Errand::Reader.stand(o));
    if o.mission.joined {
        o.companion.body.at = EXIT_AT.add(v3(-1.0, 0.0, 2.0));
        pass(o, 2)
    }
    if o.exit.lock == Lock::Locked {
        o.use_reader()
    }
    if o.exit.lock != Lock::Unlocking {
        return;
    }
    o.exit.unlock_left = 0.02;
    pass(o, 3);
    put(o, EXIT_AT.add(v3(0.0, 0.0, -1.1)));
    pass(o, 10)
}

/// The door, closed, from the inside.
pub fn can_leave_servers(o: &mut Office) -> bool {
    put(o, v3(10.4, 0.0, -3.6));
    o.use_door(7);
    let opened = o.doors[7].is_open;
    if opened {
        o.use_door(7)
    }
    opened
}

pub fn floor_alone(plan: &Plan) -> Office {
    let mut o = Office::new(plan, false, 9);
    o.without_daniel();
    o.begin();
    o
}

#[test]
fn orders_the_mission_can_be_finished_in_all_120_and_the_server_room_always_left() {
    let plan = empty_plan();
    let orders = orders_of(5);
    assert!(orders.len() == 120);
    for order in orders {
        let mut o = floor_alone(&plan);
        for step in &order {
            try_main(&mut o, *step);
            if *step == 2 && o.running {
                assert!(can_leave_servers(&mut o));
            }
        }
        // From here on, only what the pause menu tells the player to do.
        for _ in 0..5 {
            match o.mission.step() {
                Goal::Find => try_main(&mut o, 0),
                Goal::Badge => try_main(&mut o, 1),
                Goal::Servers => try_main(&mut o, 2),
                Goal::Fetch => try_main(&mut o, 3),
                Goal::Exit => try_main(&mut o, 4),
                Goal::Done => {}
            }
        }
        assert!(has_escaped(&o));
    }
}

/// 0 receipt, 1 attach, 2 meeting, 3 renew, 4 rollback. Returns whoever this saved, or 9.
pub fn try_colleague(o: &mut Office, step: usize) -> usize {
    let before = o.colleagues.roster;
    match step {
        0 => {
            if !o.pickups[3].taken {
                o.take(3)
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
                if !o.pickups[2].taken {
                    o.take(2)
                }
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
        assert!(has_escaped(&o) && o.colleagues.roster.is_complete());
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

/// Even with a mission halfway, the exit works.
#[test]
fn orders_the_player_may_leave_with_any_of_the_eight_combinations_saved() {
    let plan = empty_plan();
    let mut locked: usize = 0;
    for mask in 0..8 {
        let mut o = floor_alone(&plan);
        let _ = try_colleague(&mut o, 4);
        let _ = try_colleague(&mut o, 0);
        if mask % 2 == 1 {
            let _ = try_colleague(&mut o, 1);
        }
        if mask / 2 % 2 == 1 {
            let _ = try_colleague(&mut o, 2);
        } else {
            o.use_switch(1)
        }
        // A third of the first step: a single long hold signs it.
        if mask / 4 == 1 {
            let _ = try_colleague(&mut o, 3);
        } else {
            o.hold_totem(2.0)
        }
        let mut saved: usize = 0;
        for who in OTHERS {
            if o.colleagues.roster.is_saved(who) {
                saved += bit(who.index());
            }
        }
        assert!(saved == mask);
        if o.doors[2].locked {
            locked += 1;
        }
        leave_now(&mut o);
        assert!(has_escaped(&o));
    }
    assert!(locked == 4);
}
