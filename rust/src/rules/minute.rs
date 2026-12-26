//! "Tem um minutinho?": when the Manager stops to hold a meeting with a colleague, for how long, and what
//! the colleagues do when he comes near. Pure logic: the floor says who is where.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct MinuteTuning {
    /// On his way, from how near a colleague he sees may stop him.
    pub passing_reach: f32,
    /// Called by a noise, from how near the place of the noise.
    pub lured_reach: f32,
    /// He does not go around the floor to get to somebody.
    pub longest_way: f32,
    /// Between two legs of the patrol he may go and see a colleague this far, by the way he walks. Without it,
    /// the patrol hardly passed by anybody: one meeting in twelve whole matches.
    pub visit_way: f32,
    /// Of stopping when he only passes by, and of going to see somebody. Called by a noise, he always does.
    pub chance: f32,
    pub visit_chance: f32,
    pub seconds_min: f32,
    pub seconds_max: f32,
    /// Looks at the place of the noise before he notices who is beside it.
    pub lured_look: f32,
    /// Before the same colleague is good for another one.
    pub rest: f32,
    /// Before anybody is.
    pub rest_between: f32,
    /// After walking past somebody without stopping.
    pub refused_rest: f32,
    /// How far from the colleague he stands.
    pub stand_gap: f32,
    /// From how near a colleague who sees him goes quiet, and from how near one who only hears him.
    pub fear_reach: f32,
    pub fear_unseen: f32,
    /// Out of sight or farther than this for `calm_seconds`, he is gone.
    pub calm_reach: f32,
    pub calm_seconds: f32,
    /// How long they point to where he went, and before the same one does it again.
    pub tell_seconds: f32,
    pub tell_rest: f32,
    /// From one pose to another.
    pub pose_seconds: f32,
}

impl Default for MinuteTuning {
    fn default() -> MinuteTuning {
        MinuteTuning {
            passing_reach: 6.0,
            lured_reach: 6.0,
            longest_way: 9.0,
            visit_way: 16.0,
            chance: 0.75,
            visit_chance: 0.5,
            seconds_min: 7.0,
            seconds_max: 10.0,
            lured_look: 1.0,
            rest: 80.0,
            rest_between: 25.0,
            refused_rest: 20.0,
            stand_gap: 1.35,
            fear_reach: 7.5,
            fear_unseen: 3.5,
            calm_reach: 9.5,
            calm_seconds: 1.2,
            tell_seconds: 4.0,
            tell_rest: 40.0,
            pose_seconds: 0.35,
        }
    }
}

/// What brought him to a colleague.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Approach {
    Passing,
    /// Nobody in sight: he remembers that somebody is there.
    Visiting,
    Lured,
}

/// Who is good for a meeting now.
pub struct Minutes {
    pub tuning: MinuteTuning,
    /// Apart from the simulation, so that everything else stays the same.
    rng: Rng,
    /// By `Who::index`.
    pub rests: [f32; 4],
    /// The same after a draw that said no; a noise does not care about it.
    pub refused: [f32; 4],
    pub rest_between: f32,
    pub with: Option<Who>,
    /// Every meeting of the match, to balance them.
    #[cfg(test)]
    pub held: Vec<Who>,
}

impl Minutes {
    pub fn new(seed: usize) -> Minutes {
        Minutes {
            tuning: MinuteTuning::default(),
            rng: Rng::seeded(seed as u64 + 8081),
            rests: [0.0; 4],
            refused: [0.0; 4],
            rest_between: 0.0,
            with: None,
            #[cfg(test)]
            held: Vec::new(),
        }
    }

    pub fn tick(&mut self, delta: f32) {
        self.rest_between = (self.rest_between - delta).max(0.0);
        for rest in self.rests.iter_mut().chain(&mut self.refused) {
            *rest = (*rest - delta).max(0.0)
        }
    }

    pub fn is_ready(&self, who: Who, how: Approach) -> bool {
        let i = who.index();
        self.with.is_none()
            && self.rest_between <= 0.0
            && self.rests[i] <= 0.0
            && (how == Approach::Lured || self.refused[i] <= 0.0)
    }

    /// He is beside somebody: for how many seconds he stays, if he does. Asked once for each time he passes.
    pub fn decide(&mut self, who: Who, how: Approach) -> Option<f32> {
        if !self.is_ready(who, how) {
            return None;
        }
        let t = self.tuning;
        let chance = match how {
            Approach::Passing => t.chance,
            Approach::Visiting => t.visit_chance,
            Approach::Lured => 1.0,
        };
        if chance < 1.0 && self.rng.unit_f32() >= chance {
            self.refused[who.index()] = t.refused_rest;
            return None;
        }
        Some(self.rng.range_f32(t.seconds_min, t.seconds_max))
    }

    pub fn begin(&mut self, who: Who) {
        self.with = Some(who)
    }

    /// However it ended: calling him again and again does not hold him. Called away before it began, he has
    /// only lost interest in that one.
    pub fn end(&mut self, has_begun: bool) {
        let Some(who) = self.with.take() else { return };
        if !has_begun {
            self.refused[who.index()] = self.tuning.refused_rest
        } else {
            self.rests[who.index()] = self.tuning.rest;
            self.rest_between = self.tuning.rest_between;
            #[cfg(test)]
            self.held.push(who)
        }
    }
}

/// What a colleague is doing about him.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nerve {
    Calm,
    /// Quiet, making themselves small or pretending to work.
    Hushed,
    /// In the meeting.
    Cornered,
    /// He left: points to where he went.
    Telling,
}

/// Where the Manager is for a colleague.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Threat {
    pub distance: f32,
    pub in_sight: bool,
    pub cornered: bool,
}

#[derive(Clone, Copy)]
pub struct Nerves {
    pub state: Nerve,
    pub time: f32,
    gone_for: f32,
    tell_rest: f32,
    /// 0..1, how much of each pose shows.
    pub hush: f32,
    pub fright: f32,
    pub tell: f32,
}

impl Default for Nerves {
    fn default() -> Nerves {
        Nerves { state: Nerve::Calm, time: 0.0, gone_for: 0.0, tell_rest: 0.0, hush: 0.0, fright: 0.0, tell: 0.0 }
    }
}

impl Nerves {
    /// Without a threat, he is not on the floor or is no matter of theirs. The new state, when it changes.
    pub fn tick(&mut self, t: MinuteTuning, delta: f32, threat: Option<Threat>) -> Option<Nerve> {
        self.time += delta;
        self.tell_rest = (self.tell_rest - delta).max(0.0);
        let before = self.state;
        let is_near = threat.is_some_and(|x| x.distance < if x.in_sight { t.fear_reach } else { t.fear_unseen });
        let is_gone = threat.is_none_or(|x| x.distance > if x.in_sight { t.calm_reach } else { t.fear_unseen + 1.0 });
        self.gone_for = if is_gone { self.gone_for + delta } else { 0.0 };
        let next = match before {
            _ if threat.is_some_and(|x| x.cornered) => Nerve::Cornered,
            _ if threat.is_none() => Nerve::Calm,
            Nerve::Cornered => Nerve::Hushed,
            _ if is_near => Nerve::Hushed,
            Nerve::Hushed if self.gone_for < t.calm_seconds => Nerve::Hushed,
            Nerve::Hushed if self.tell_rest <= 0.0 => Nerve::Telling,
            Nerve::Telling if self.time < t.tell_seconds => Nerve::Telling,
            _ => Nerve::Calm,
        };
        if next != before {
            self.state = next;
            self.time = 0.0;
            if next == Nerve::Telling {
                self.tell_rest = t.tell_rest
            }
        }
        let step = delta / t.pose_seconds;
        let toward = |now: f32, is_on: bool| move_toward(now, if is_on { 1.0 } else { 0.0 }, step);
        self.hush = toward(self.hush, next == Nerve::Hushed);
        self.fright = toward(self.fright, next == Nerve::Cornered);
        self.tell = toward(self.tell, next == Nerve::Telling);
        (next != before).then_some(next)
    }

    /// Too afraid to say anything.
    pub fn is_silent(&self) -> bool {
        matches!(self.state, Nerve::Hushed | Nerve::Cornered)
    }
}
