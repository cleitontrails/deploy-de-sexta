//! Flashlight battery. Turns itself off when it runs out.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Battery {
    pub tuning: PlayerTuning,
    pub charge: f32,
    pub is_on: bool,
}

impl Battery {
    pub fn new(tuning: PlayerTuning) -> Battery {
        Battery { tuning, charge: tuning.battery_seconds, is_on: false }
    }

    pub fn ratio(&self) -> f32 {
        self.charge / self.tuning.battery_seconds
    }

    #[cfg(test)]
    pub fn restore(&mut self, ratio: f32) {
        self.charge = ratio.clamp(0.0, 1.0) * self.tuning.battery_seconds;
    }

    /// `has_other_light`: there is a light that does not need the charge.
    pub fn toggle(&mut self, has_other_light: bool) {
        self.is_on = !self.is_on && (self.charge > 0.0 || has_other_light);
    }

    pub fn turn_off(&mut self) {
        self.is_on = false;
    }

    /// Returns whether the charge ran out in this very step.
    pub fn tick(&mut self, delta: f32) -> bool {
        if !self.is_on {
            return false;
        }
        self.charge = (self.charge - delta).max(0.0);
        if self.charge <= 0.0 {
            self.is_on = false;
        }
        !self.is_on
    }

    pub fn recharge(&mut self, amount_ratio: f32) {
        self.charge = (self.charge + amount_ratio * self.tuning.battery_seconds).clamp(0.0, self.tuning.battery_seconds);
    }

    pub fn is_low(&self) -> bool {
        self.ratio() <= self.tuning.battery_low_ratio
    }

    /// 1 with a healthy battery, fading as it dies.
    pub fn brightness(&self) -> f32 {
        if !self.is_on {
            return 0.0;
        }
        let low: f32 = 0.35;
        low.lerp(1.0, (self.ratio() / self.tuning.battery_low_ratio).clamp(0.0, 1.0))
    }
}
