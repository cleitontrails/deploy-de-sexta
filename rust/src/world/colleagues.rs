//! What is left of the colleagues: nobody on the floor asks for anything any more.

use crate::prelude::*;

/// The state of the four rescues.
#[derive(Clone, Copy)]
pub struct Colleagues {
    pub tuning: ColleagueTuning,
    pub roster: Roster,
    pub report: ExpenseReport,
    pub renewal: ContractRenewal,
    /// Whether the totem was held in this step.
    pub renewing: bool,
    /// The door the player has just crossed, and for how long it can still be slammed.
    pub crossed: Option<usize>,
    pub crossed_left: f32,
}

impl Default for Colleagues {
    fn default() -> Colleagues {
        let tuning = ColleagueTuning::default();
        Colleagues {
            tuning,
            roster: Roster::default(),
            report: ExpenseReport::default(),
            renewal: ContractRenewal { seconds: tuning.renewal_seconds, expiry: tuning.renewal_expiry, progress: 0.0 },
            renewing: false,
            crossed: None,
            crossed_left: 0.0,
        }
    }
}

impl Office {
    // --- The first one
    /// Nobody in that chair any more, nor in the way.
    pub fn free_coworker(&mut self, who: Who) {
        self.coworkers[who.index()].is_here = false;
        self.solids[self.coworkers[who.index()].solid].layer = 0;
    }

    /// The key on somebody: talks, goes to the next line, or tells the partner to wait or to come.
    pub fn examine(&mut self, who: Who) {
        if self.speech.meeting.is_some_and(|(with, _)| with == who) {
            self.skip_line()
        } else if !self.speech.met[who.index()] {
            self.start_meeting(who)
        } else if self.encounters.is_silent(who) {
            // Not a word with Daniel around: the body says why.
        } else if who == Who::Deploy && self.is_partner_along() {
            self.order_partner()
        } else if who != Who::Deploy && self.speech.is_quiet() {
            self.chat_any(Speaker::Crew(who), who.pool(STUCK))
        }
    }

    // --- The other systems
}

impl Area {
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.x && p.x <= self.x + self.width && p.z >= self.z && p.z <= self.z + self.depth
    }
}

impl Office {
    pub fn on_spare_light_started(&mut self) {
        self.colleagues.roster.start_help(Who::Expenses);
    }

    pub fn on_spare_light_ended(&mut self) {
        self.colleagues.roster.use_help(Who::Expenses);
    }

    pub fn on_door_crossed(&mut self, i: usize) {
        if !self.can_hold_door(i) {
            return;
        }
        self.colleagues.crossed = Some(i);
        self.colleagues.crossed_left = self.colleagues.tuning.door_hold_window;
    }

    /// Only when it is worth it: he is running after the player, and still on the other side.
    pub fn can_hold_door(&self, i: usize) -> bool {
        i < HOLDABLE_DOORS
            && self.colleagues.roster.help(Who::Contract) == Help::Ready
            && self.daniel.active
            && self.daniel.brain.mood == Mood::Chase
            && self.doors[i].side_of(self.daniel.at) != self.doors[i].side_of(self.player.at)
    }

    pub fn tick_colleagues(&mut self, delta: f32) {
        if !self.colleagues.renewing {
            self.colleagues.renewal.rest(delta);
        }
        self.colleagues.renewing = false;
        if self.colleagues.crossed_left <= 0.0 {
            return;
        }
        self.colleagues.crossed_left -= delta;
        let Some(i) = self.colleagues.crossed else {
            return;
        };
        if !self.can_hold_door(i) || !self.hold_door(i, self.colleagues.tuning.door_hold_seconds) {
            return;
        }
        self.colleagues.crossed_left = 0.0;
        self.colleagues.roster.use_help(Who::Contract);
        self.sting(S_HOLD, -4.0);
        self.notice(&format!("{} travou a porta.", names().coworkers[2]))
    }
}
