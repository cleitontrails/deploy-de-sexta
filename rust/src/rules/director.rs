//! Alternates pressure and rest. It only leans on which region of the floor the Manager patrols:
//! it never tells him where the player is, nor interrupts him while he hunts.
//!
//! Build -> Peak (he hunts, or stays near for too long) -> Relief (keeps away) -> Build

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Build,
    Peak,
    Relief,
}

/// What it asks of the patrol.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pull {
    Free,
    Closer,
    Away,
}

#[derive(Clone, Copy)]
pub struct TensionDirector {
    pub tuning: DirectorTuning,
    pub phase: Phase,
    /// 0..1, how much the player has just gone through.
    pub stress: f32,
    /// Seconds since the last sign of the Manager.
    pub quiet_time: f32,
    pub phase_time: f32,
}

impl Default for TensionDirector {
    fn default() -> TensionDirector {
        TensionDirector { tuning: DirectorTuning::default(), phase: Phase::Build, stress: 0.0, quiet_time: 0.0, phase_time: 0.0 }
    }
}

impl TensionDirector {
    /// `nearness` is 0..1 as the player feels it; `hunting` covers chase, search and inspection.
    pub fn tick(&mut self, delta: f32, nearness: f32, hunting: bool) {
        self.phase_time += delta;
        self.quiet_time += delta;
        if hunting || nearness >= self.tuning.sign_nearness {
            self.notice_sign()
        }
        let mut gain = nearness / self.tuning.stress_seconds;
        if hunting {
            gain += self.tuning.hunt_stress_per_second;
        }
        if gain <= 0.0 {
            gain = -self.tuning.stress_decay;
        }
        self.stress = (self.stress + gain * delta).clamp(0.0, 1.0);
        match self.phase {
            Phase::Build => {
                if self.stress >= 1.0 {
                    self.enter(Phase::Peak)
                }
            }
            Phase::Peak => {
                if !hunting {
                    self.begin_relief()
                }
            }
            Phase::Relief => {
                if hunting && self.stress >= 1.0 {
                    self.enter(Phase::Peak)
                } else if self.phase_time >= self.tuning.relief_seconds && !hunting {
                    self.enter(Phase::Build)
                }
            }
        }
    }

    /// The player heard, saw or felt him.
    pub fn notice_sign(&mut self) {
        self.quiet_time = 0.0;
    }

    pub fn begin_relief(&mut self) {
        self.stress = 0.0;
        self.enter(Phase::Relief)
    }

    /// From here on the numbers are these; the phase goes on.
    pub fn retune(&mut self, tuning: DirectorTuning) {
        self.tuning = tuning;
    }

    /// The rest is over: he has a reason to come.
    pub fn end_relief(&mut self) {
        self.enter(Phase::Build)
    }

    pub fn pull(&self) -> Pull {
        if self.phase == Phase::Relief {
            return Pull::Away;
        }
        if self.phase == Phase::Build && self.quiet_time >= self.tuning.quiet_seconds {
            return Pull::Closer;
        }
        Pull::Free
    }

    /// Middle of the large square of floor that contains the point.
    pub fn region_of(&self, point: Vec3) -> Vec3 {
        let size = self.tuning.region_size;
        v3(((point.x / size).floor() + 0.5) * size, 0.0, ((point.z / size).floor() + 0.5) * size)
    }

    pub fn enter(&mut self, next: Phase) {
        self.phase = next;
        self.phase_time = 0.0;
    }
}
