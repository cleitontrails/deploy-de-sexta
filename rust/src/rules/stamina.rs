//! Running breath: drains while running, recovers after a short delay. Once empty the player
//! cannot run again until part of it is back.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Stamina {
    pub tuning: PlayerTuning,
    pub amount: f32,
    pub rest: f32,
    pub exhausted: bool,
}

impl Stamina {
    pub fn new(tuning: PlayerTuning) -> Stamina {
        Stamina { tuning, amount: tuning.stamina_seconds, rest: 0.0, exhausted: false }
    }

    pub fn ratio(&self) -> f32 {
        self.amount / self.tuning.stamina_seconds
    }

    pub fn can_run(&self) -> bool {
        !self.exhausted && self.amount > 0.0
    }

    /// Advances time and returns whether the player really ran in this step.
    pub fn tick(&mut self, delta: f32, wants_to_run: bool) -> bool {
        if wants_to_run && self.can_run() {
            self.rest = 0.0;
            self.amount = (self.amount - delta).max(0.0);
            if self.amount <= 0.0 {
                self.exhausted = true;
            }
            return true;
        }
        self.rest += delta;
        if self.rest >= self.tuning.stamina_regen_delay {
            self.amount = (self.amount + self.tuning.stamina_regen_per_second * delta).min(self.tuning.stamina_seconds);
        }
        if self.exhausted && self.ratio() >= self.tuning.stamina_recover_ratio {
            self.exhausted = false;
        }
        false
    }
}
