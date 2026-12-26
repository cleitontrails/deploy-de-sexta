//! Daniel and the colleagues he passes by: now and then he stops one of them for a meeting, and all of them go
//! quiet when he comes. What the player learns from it comes from their bodies and from the sounds.

use crate::prelude::*;

/// Between two looks around.
const LOOK_SECONDS: f32 = 0.1;
/// From how near the player hears a colleague whisper.
const WHISPER_REACH: f32 = 7.0;
/// How long he leans over somebody before he straightens up again.
const LEAN_SECONDS: f32 = 1.7;

pub struct Encounters {
    pub minutes: Minutes,
    /// By `Who::index`.
    pub nerves: [Nerves; 4],
    /// From each colleague to him, the last time they knew where he was.
    pub toward: [Vec3; 4],
    in_sight: [bool; 4],
    look_left: f32,
    /// He got to whoever he was going to talk to.
    has_begun: bool,
}

impl Encounters {
    pub fn new(seed: usize) -> Encounters {
        Encounters {
            minutes: Minutes::new(seed),
            nerves: [Nerves::default(); 4],
            toward: [Vec3::Z; 4],
            in_sight: [false; 4],
            look_left: 0.0,
            has_begun: false,
        }
    }

    pub fn nerve(&self, who: Who) -> Nerves {
        self.nerves[who.index()]
    }

    /// Nobody answers with him around.
    pub fn is_silent(&self, who: Who) -> bool {
        self.nerve(who).is_silent()
    }
}

impl Office {
    /// Stuck at a desk, or told to wait: whoever does not go anywhere.
    pub fn is_standing_by(&self, who: Who) -> bool {
        match self.evacuees[who.index()].state {
            Leaving::Stuck => self.coworkers[who.index()].is_here,
            Leaving::Waiting => true,
            _ => false,
        }
    }

    /// Whether he sees a colleague. Glass does not get in the way.
    fn he_sees(&self, who: Who) -> bool {
        let Some(at) = self.place_of(who) else { return false };
        let (eye, head) = (self.daniel.eye(), at.add(v3(0.0, 1.25, 0.0)));
        // Stops short of the colleague, who is solid too.
        line_clear(&self.solids, eye, head.lerp(eye, (0.7 / eye.distance(head).max(0.7)).min(1.0)), BLOCKS_SIGHT)
    }

    pub fn tick_encounters(&mut self, delta: f32) {
        self.encounters.minutes.tick(delta);
        self.encounters.look_left -= delta;
        let looks = self.encounters.look_left <= 0.0;
        if looks {
            self.encounters.look_left = LOOK_SECONDS;
        }
        self.follow_meeting();
        if looks {
            self.look_for_a_minute()
        }
        for who in EVERYBODY {
            self.tick_nerves(who, delta, looks)
        }
    }

    // --- The meeting
    fn follow_meeting(&mut self) {
        let Some(who) = self.encounters.minutes.with else { return };
        if self.daniel.brain.mood == Mood::Meet && self.daniel.active {
            if self.is_standing_by(who) {
                self.encounters.has_begun |= self.daniel.brain.is_seated;
                return;
            }
            // Freed in the middle of it.
            self.daniel.brain.adjourn()
        }
        self.encounters.minutes.end(self.encounters.has_begun);
        self.encounters.has_begun = false
    }

    /// Whom he would stop now, and why.
    fn look_for_a_minute(&mut self) {
        let brain = &self.daniel.brain;
        // What he has just heard comes first.
        if !self.daniel.active
            || self.daniel.noise.is_some()
            || self.showdown.stage != Stage::Peace
            || self.last_stretch
            || brain.awareness > 0.0
        {
            return;
        }
        let t = self.encounters.minutes.tuning;
        let how = match brain.mood {
            Mood::Patrol => Approach::Passing,
            // A noise brought him, he is there and saw nobody. A call from a colleague is another matter.
            Mood::Investigate
                if brain.lead == Reason::Noise
                    && self.daniel.arrived
                    && brain.wait < self.daniel.tuning.investigate_wait - t.lured_look =>
            {
                Approach::Lured
            }
            _ => return,
        };
        let reach = if how == Approach::Passing { t.passing_reach } else { t.lured_reach };
        for who in EVERYBODY {
            if self.place_of(who).is_some_and(|at| flat_distance(at, self.daniel.at) <= reach)
                && (how == Approach::Lured || self.he_sees(who))
                && self.asks_for_a_minute(who, how, t.longest_way)
            {
                return;
            }
        }
        // At the end of a leg, and unless he is being kept away from where the player is.
        if how == Approach::Passing && self.daniel.arrived && self.daniel.pull != Pull::Away {
            for who in EVERYBODY {
                if self.asks_for_a_minute(who, Approach::Visiting, t.visit_way) {
                    return;
                }
            }
        }
    }

    /// Whether he goes. The draw comes last: only for whoever he could get to.
    fn asks_for_a_minute(&mut self, who: Who, how: Approach, longest: f32) -> bool {
        if !self.is_standing_by(who) || !self.encounters.minutes.is_ready(who, how) {
            return false;
        }
        let Some(stand) = self.place_of(who).and_then(|at| self.meeting_place(at, longest)) else { return false };
        let Some(seconds) = self.encounters.minutes.decide(who, how) else { return false };
        let goes = self.daniel.brain.meet(stand, seconds);
        if goes {
            self.encounters.minutes.begin(who)
        }
        goes
    }

    /// The nearest place beside a colleague where he can stand and lean over them.
    pub fn meeting_place(&self, at: Vec3, longest: f32) -> Option<Vec3> {
        let t = self.encounters.minutes.tuning;
        let mut best = None;
        let mut shortest = longest;
        for i in 0..12 {
            let place = self.grid.nearest_point(at.add(turn_y(Vec3::Z, i as f32 * TAU / 12.0).scale(t.stand_gap)));
            let gap = flat_distance(place, at);
            if gap > t.stand_gap + 0.5 || flat_distance(place, self.daniel.at) >= shortest {
                continue;
            }
            let (from, head) = (place.add(v3(0.0, 1.9, 0.0)), at.add(v3(0.0, 1.25, 0.0)));
            if !line_clear(&self.solids, from, head.lerp(from, (0.7 / from.distance(head)).min(1.0)), BLOCKS_BODY) {
                continue;
            }
            // The last corner is the first of the list.
            let corners = self.grid.path(self.daniel.at, place);
            if corners.first().is_none_or(|end| flat_distance(*end, place) > 0.3) && flat_distance(self.daniel.at, place) > 0.3 {
                continue;
            }
            let ends = corners.iter().chain([&self.daniel.at]);
            let length: f32 = corners.iter().zip(ends.skip(1)).map(|(a, b)| flat_distance(*a, *b)).sum();
            if length < shortest {
                shortest = length;
                best = Some(place)
            }
        }
        best
    }

    /// Whom he is talking to, once he is there.
    pub fn is_meeting_with(&self) -> Option<Vec3> {
        if self.daniel.brain.mood != Mood::Meet || !self.daniel.brain.is_seated {
            return None;
        }
        self.place_of(self.encounters.minutes.with?)
    }

    /// Leans over whoever cannot leave, and straightens up, again and again.
    pub fn leans_over(&self) -> bool {
        self.is_meeting_with().is_some() && (self.daniel.brain.state_time / LEAN_SECONDS) as usize % 3 != 2
    }

    // --- The nerves
    fn tick_nerves(&mut self, who: Who, delta: f32, looks: bool) {
        let i = who.index();
        let place = match self.evacuees[i].state {
            Leaving::Stuck | Leaving::Waiting | Leaving::Following if self.daniel.active => self.place_of(who),
            _ => None,
        };
        let t = self.encounters.minutes.tuning;
        let threat = place.map(|at| {
            let distance = flat_distance(at, self.daniel.at);
            if looks {
                self.encounters.in_sight[i] = distance < t.calm_reach && self.he_sees(who);
            }
            if self.encounters.nerves[i].is_silent() && (self.encounters.in_sight[i] || distance < t.fear_unseen) {
                self.encounters.toward[i] = self.daniel.at.sub(at);
            }
            let cornered = self.encounters.minutes.with == Some(who) && self.daniel.brain.is_seated;
            Threat { distance, in_sight: self.encounters.in_sight[i], cornered }
        });
        let was = self.encounters.nerves[i].state;
        let now = self.encounters.nerves[i].tick(t, delta, threat);
        let Some(at) = self.place_of(who) else { return };
        let head = at.add(v3(0.0, 1.2, 0.0));
        match now {
            Some(Nerve::Hushed) if was != Nerve::Cornered => {
                self.encounters.toward[i] = self.daniel.at.sub(at);
                self.sound(S_PSST, head, -4.0)
            }
            Some(Nerve::Telling) => self.whisper(who),
            _ => {}
        }
        // Whoever has a keyboard in front of them was working all along.
        if who == Who::Expenses && self.encounters.nerves[i].state == Nerve::Hushed {
            self.cues.push(Cue::Keep { id: S_TYPING_CREW, at: head, db: -4.0 })
        } else if who == Who::Expenses && was == Nerve::Hushed && now.is_some() {
            self.cues.push(Cue::Stop(S_TYPING_CREW))
        }
    }

    /// The arm tells where he went; the words, only to whoever is there and has not heard them yet.
    fn whisper(&mut self, who: Who) {
        if !self.sees_colleague(who, WHISPER_REACH) || !self.speech.is_quiet() || self.is_hunted() {
            return;
        }
        let speaker = Speaker::Crew(who);
        if !self.chat_one_of(speaker, who.pool(HE_LEFT), spoken(who.pool(HE_LEFT))) {
            self.cues.push(Cue::Line { who: speaker, seconds: 1.5, text: String::new(), subtitle: false })
        }
    }

    /// How a colleague shows what they feel, seen from a body that faces `yaw`.
    pub fn manner(&self, who: Who, yaw: f32) -> Manner {
        let n = self.encounters.nerve(who);
        // A few poses on the way from one to another, as everything that moves here.
        let stepped = |x: f32| (x * 5.0).round() / 5.0;
        let toward = degrees_of(angle_difference(yaw, yaw_of(self.encounters.toward[who.index()])));
        Manner { hush: stepped(n.hush), fright: stepped(n.fright), tell: stepped(n.tell), toward }
    }
}
