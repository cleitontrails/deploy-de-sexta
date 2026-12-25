//! Flashlight battery. When it runs out there is still the light of the phone, weak and without end, so
//! that nobody is left in the dark for good.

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

    pub fn toggle(&mut self) {
        self.is_on = !self.is_on;
    }

    /// The light is the one of the phone.
    pub fn is_empty(&self) -> bool {
        self.charge <= 0.0
    }

    pub fn turn_off(&mut self) {
        self.is_on = false;
    }

    /// Returns whether the charge ran out in this very step.
    pub fn tick(&mut self, delta: f32) -> bool {
        if !self.is_on || self.is_empty() {
            return false;
        }
        self.charge = (self.charge - delta).max(0.0);
        self.is_empty()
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
        if self.is_empty() {
            return 0.2;
        }
        let low: f32 = 0.35;
        low.lerp(1.0, (self.ratio() / self.tuning.battery_low_ratio).clamp(0.0, 1.0))
    }
}
