//! Decides what the rescued coworker does. Pure logic: imitates the player's pace, stops when left
//! behind and gets under a desk when the player hides.
//!
//! Idle (just freed) -> Follow <-> Wait (too far) ; Follow / Wait -> Hide -> Follow

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Company {
    Idle,
    Follow,
    Wait,
    Hide,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gait {
    Stand,
    Walk,
    Hurry,
    Run,
    Crouch,
    Sneak,
}

/// What he knows in one step. Filled by the body.
#[derive(Clone, Copy)]
pub struct CompanionSenses {
    pub player_position: Vec3,
    pub player_distance: f32,
    pub player_running: bool,
    pub player_crouching: bool,
    pub player_hidden: bool,
    /// Where to stand before getting under the desk.
    pub cover_approach: Vec3,
    pub arrived: bool,
}

impl Default for CompanionSenses {
    fn default() -> CompanionSenses {
        CompanionSenses {
            player_position: Vec3::ZERO,
            player_distance: 0.0,
            player_running: false,
            player_crouching: false,
            player_hidden: false,
            cover_approach: Vec3::ZERO,
            arrived: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct CompanionBrain {
    pub tuning: CompanionTuning,
    pub state: Company,
    pub gait: Gait,
    pub target: Vec3,
    pub under_cover: bool,
}

impl Default for CompanionBrain {
    fn default() -> CompanionBrain {
        CompanionBrain {
            tuning: CompanionTuning::default(),
            state: Company::Idle,
            gait: Gait::Stand,
            target: Vec3::ZERO,
            under_cover: false,
        }
    }
}

impl CompanionBrain {
    /// Returns whether he changed what he is doing.
    pub fn tick(&mut self, senses: CompanionSenses) -> bool {
        let t = self.tuning;
        let before = self.state;
        let next = match self.state {
            Company::Idle => {
                if senses.player_distance <= t.join_distance && !senses.player_hidden {
                    Company::Follow
                } else {
                    Company::Idle
                }
            }
            Company::Follow => {
                if senses.player_hidden {
                    Company::Hide
                } else if senses.player_distance > t.lose_distance {
                    Company::Wait
                } else {
                    Company::Follow
                }
            }
            Company::Wait => {
                if senses.player_distance > t.rejoin_distance {
                    Company::Wait
                } else if senses.player_hidden {
                    Company::Hide
                } else {
                    Company::Follow
                }
            }
            Company::Hide => {
                if senses.player_hidden {
                    Company::Hide
                } else {
                    Company::Follow
                }
            }
        };
        if next != before {
            self.state = next;
            self.under_cover = false;
        }
        match self.state {
            Company::Follow => self.follow(senses),
            Company::Hide => {
                self.target = senses.cover_approach;
                self.under_cover = self.under_cover || senses.arrived;
                self.gait = if self.under_cover { Gait::Stand } else { Gait::Sneak };
            }
            Company::Idle | Company::Wait => {
                self.gait = Gait::Stand;
            }
        }
        next != before
    }

    /// Bent over or under a desk: the Manager does not make him out.
    pub fn is_low(&self, player_crouching: bool) -> bool {
        matches!(self.state, Company::Wait | Company::Hide)
            || self.gait == Gait::Crouch
            || (self.state == Company::Follow && self.gait == Gait::Stand && player_crouching)
    }

    pub fn speed(&self) -> f32 {
        match self.gait {
            Gait::Stand => 0.0,
            Gait::Walk => self.tuning.walk_speed,
            Gait::Hurry => self.tuning.hurry_speed,
            Gait::Run => self.tuning.run_speed,
            Gait::Crouch => self.tuning.crouch_speed,
            Gait::Sneak => self.tuning.cover_speed,
        }
    }

    pub fn noise_radius(&self) -> f32 {
        match self.gait {
            Gait::Walk | Gait::Hurry => self.tuning.walk_noise,
            Gait::Run => self.tuning.run_noise,
            Gait::Stand | Gait::Crouch | Gait::Sneak => 0.0,
        }
    }

    pub fn follow(&mut self, senses: CompanionSenses) {
        self.target = senses.player_position;
        let stop = if self.gait == Gait::Stand { self.tuning.follow_start } else { self.tuning.follow_stop };
        self.gait = if senses.player_distance <= stop {
            Gait::Stand
        } else if senses.player_crouching {
            Gait::Crouch
        } else if senses.player_running {
            Gait::Run
        } else if senses.player_distance > self.tuning.hurry_distance {
            Gait::Hurry
        } else {
            Gait::Walk
        };
    }
}
