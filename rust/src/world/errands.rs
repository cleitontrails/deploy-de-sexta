//! The things there are to do on the floor, for the players that play by themselves: the robots of
//! the tests, the screenshots and the measurements.

// The game itself only needs a few of them for the pictures.
#![cfg_attr(not(test), allow(dead_code))]

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Errand {
    Shake,
    Badge,
    Rollback,
    /// Fetches the first coworker, wherever he waits.
    Join,
    Receipt,
    Attach,
    Switch(usize),
    Renew,
    Call(usize),
    Reader,
    Leave,
}

impl Errand {
    pub fn is_done(&self, o: &Office) -> bool {
        match *self {
            Errand::Shake => o.mission.found,
            Errand::Badge => o.mission.has_badge,
            Errand::Rollback => o.mission.rolled_back,
            Errand::Join => o.mission.joined,
            Errand::Receipt => o.colleagues.report.has_receipt,
            Errand::Attach => o.colleagues.report.attached,
            Errand::Switch(i) => o.colleagues.meeting.off[i],
            Errand::Renew => o.colleagues.renewal.is_done(),
            Errand::Call(_) => o.colleagues.roster.help(Who::Meeting) == Help::Used,
            Errand::Reader => o.exit.lock != Lock::Locked,
            Errand::Leave => o.mission.escaped,
        }
    }

    /// Where to stand for it.
    pub fn stand(&self, o: &Office) -> Vec3 {
        let at = match *self {
            Errand::Shake => slot_place(LOOP_SLOT).transform_point3(v3(-0.1, 0.0, 1.75)),
            Errand::Badge => v3(-8.4, 0.0, -4.2),
            Errand::Rollback => TERMINAL.point(v3(0.0, 0.0, 0.85)),
            Errand::Join => o.companion.body.at,
            Errand::Receipt => v3(12.45, 0.0, -38.9),
            Errand::Attach => slot_place(EXPENSE_SLOT).transform_point3(v3(0.0, 0.0, 1.8)),
            Errand::Switch(i) => PANEL.point(v3(-0.27 + 0.27 * (i as f32), 0.0, 0.9)),
            Errand::Renew => TOTEM.point(v3(0.0, 0.0, 0.95)),
            Errand::Call(i) => PHONES[i].point(v3(0.0, 0.0, 0.9)),
            Errand::Reader => v3(7.6, 0.0, -47.2),
            Errand::Leave => EXIT_AT.add(v3(0.0, 0.0, 0.7)),
        };
        o.grid.nearest_point(at)
    }

    /// What to look at while doing it.
    pub fn aim(&self) -> Vec3 {
        match *self {
            Errand::Shake => coworker_stand(Who::Deploy).at.add(v3(0.0, 1.1, 0.0)),
            Errand::Badge => v3(-9.35, 0.85, -4.3),
            Errand::Rollback => TERMINAL.point(v3(0.0, 1.3, -0.1)),
            Errand::Join | Errand::Leave => v3(7.4, 1.5, -52.0),
            Errand::Receipt => RECEIPT_AT,
            Errand::Attach => slot_place(EXPENSE_SLOT).transform_point3(v3(0.0, 1.0, 0.0)),
            Errand::Switch(i) => PANEL.point(v3(-0.27 + 0.27 * (i as f32), 1.45, 0.1)),
            Errand::Renew => TOTEM.point(v3(0.0, 1.26, 0.0)),
            Errand::Call(i) => PHONES[i].point(v3(0.0, 1.4, 0.1)),
            Errand::Reader => v3(8.0, 1.2, -48.0),
        }
    }
}

impl Bot {
    /// The controls that get it done: goes there, looks and uses, or keeps the key down.
    pub fn run_errand(&mut self, o: &Office, e: Errand, run: bool, delta: f32) -> Controls {
        let goal = e.stand(o);
        if e == Errand::Join {
            return if flat_distance(o.player.at, goal) < 1.8 { Controls::default() } else { self.walk_to(o, goal, run, delta) };
        }
        // Once there, a small push does not count.
        let near = flat_distance(o.player.at, goal) < (if self.working { 0.6 } else { 0.25 });
        if !near {
            self.working = false;
            return self.walk_to(o, goal, run, delta);
        }
        self.working = true;
        let look = Bot::look_at(o, e.aim());
        if e == Errand::Leave {
            return Controls { ahead: 1.0, run, ..look };
        }
        // Looks first, then presses and keeps the key down.
        if look.turn.abs() > 0.02 || look.tilt.abs() > 0.02 {
            return look;
        }
        self.press_left -= delta;
        if self.press_left > 0.0 {
            return Controls { use_held: true, ..look };
        }
        self.press_left = 0.5;
        Controls { use_pressed: true, use_held: true, ..look }
    }
}
