//! The things there are to do on the floor, for the players that play by themselves: the robots of
//! the tests, the screenshots and the measurements.

// The game itself only needs a few of them for the pictures.
#![cfg_attr(not(test), allow(dead_code))]

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Errand {
    Task(Job),
    /// Ir até um papel e lê-lo.
    Read(Clue),
    Gun,
    /// In the pocket of the body.
    Badge,
    Reader,
    Leave,
}

/// The nearest place around the badge from which it is in sight and can be taken.
fn beside_body(o: &Office) -> Vec3 {
    let badge = o.badge_on_body().unwrap_or(o.daniel.pose.at);
    let around = (0..48).map(|k| {
        let away = v3(0.0, 0.0, 0.7 + 0.3 * (k / 16) as f32);
        o.grid.nearest_point(v3(badge.x, 0.0, badge.z).add(turn_y(away, k as f32 * TAU / 16.0)))
    });
    let serves = |at: &Vec3| {
        let eye = at.add(v3(0.0, 1.58, 0.0));
        flat_distance(*at, badge) < 1.5 && line_clear(&o.solids, eye, badge, BLOCKS_BODY)
    };
    let cost = |at: &Vec3| flat_distance(*at, o.player.at);
    around.filter(serves).min_by(|a, b| cost(a).total_cmp(&cost(b))).unwrap_or(o.grid.nearest_point(badge))
}

impl Errand {
    pub fn is_done(&self, o: &Office) -> bool {
        match *self {
            Errand::Task(job) => o.sabotage.is_done(job),
            Errand::Read(clue) => o.puzzles.has_read(clue),
            Errand::Badge => o.mission.has_badge,
            Errand::Reader => o.exit.lock != Lock::Locked,
            Errand::Leave => o.mission.won,
            Errand::Gun => o.showdown.stage != Stage::Peace,
        }
    }

    /// Where to stand for it.
    pub fn stand(&self, o: &Office) -> Vec3 {
        let at = match *self {
            Errand::Gun => GUN_CASE.point(v3(0.1, 0.0, 1.1)),
            Errand::Badge => return beside_body(o),
            Errand::Task(job) => job.stand().point(v3(0.0, 0.0, if job == Job::Mail { 1.1 } else { 0.9 })),
            Errand::Read(clue) => o.clue_place(clue).front,
            Errand::Reader => EXIT.point(v3(0.4, 0.0, 0.9)),
            Errand::Leave => EXIT.point(v3(0.0, 0.0, 0.7)),
        };
        o.grid.nearest_point(at)
    }

    /// What to look at while doing it.
    pub fn aim(&self, o: &Office) -> Vec3 {
        match *self {
            Errand::Read(clue) => o.clue_place(clue).at,
            Errand::Gun => GUN_CASE.point(v3(0.0, 1.35, 0.12)),
            Errand::Badge => o.badge_on_body().unwrap_or(o.daniel.pose.at),
            Errand::Task(Job::Mail) => MAIL_DESK.point(v3(0.0, 1.0, 0.0)),
            Errand::Task(job) => job.stand().point(v3(0.0, if job == Job::Screen { 1.45 } else { 1.4 }, 0.1)),
            Errand::Leave => EXIT.point(v3(0.0, 1.5, -4.0)),
            Errand::Reader => EXIT.point(v3(0.9, 1.2, 0.1)),
        }
    }
}

/// Entre um toque e outro no painel, como quem lê o que está fazendo.
pub const PRESS_PACE: f32 = 0.3;

impl Bot {
    /// The controls that get it done: goes there, looks and uses, or keeps the key down.
    pub fn run_errand(&mut self, o: &Office, e: Errand, run: bool, delta: f32) -> Controls {
        // Com um painel aberto, as teclas são dele: resolve o que sabe, ou fecha o que não é o pedido.
        match o.panel {
            Some(Panel::Job(job)) if e == Errand::Task(job) => {
                self.press_left -= delta;
                if self.press_left > 0.0 {
                    return Controls::default();
                }
                self.press_left = PRESS_PACE;
                return o.known_press().map_or(Controls::default(), controls_of);
            }
            Some(_) => return Controls { use_pressed: true, ..Controls::default() },
            None => {}
        }
        let goal = e.stand(o);
        // Once there, a small push does not count.
        let near = flat_distance(o.player.at, goal) < (if self.working { 0.6 } else { 0.25 });
        if !near {
            self.working = false;
            return self.walk_to(o, goal, run, delta);
        }
        self.working = true;
        let look = Bot::look_at(o, e.aim(o));
        if e == Errand::Leave {
            return Controls { ahead: 1.0, run, ..look };
        }
        // Looks first, then presses and keeps the key down.
        if look.turn.abs() > 0.02 || look.tilt.abs() > 0.02 {
            return look;
        }
        if o.is_groping() && !o.player.battery.is_on {
            return Controls { light_pressed: true, ..look };
        }
        self.press_left -= delta;
        if self.press_left > 0.0 {
            return Controls { use_held: true, ..look };
        }
        self.press_left = 0.5;
        Controls { use_pressed: true, use_held: true, ..look }
    }
}

/// The closest closed hiding place, in a straight line.
pub fn nearest_hideout(o: &Office, at: Vec3) -> usize {
    let gap = |i: &usize| flat_distance(o.hideouts[*i].place.entrance, at);
    (0..o.closed_hideouts).min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap()
}
