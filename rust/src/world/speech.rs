//! Who speaks and when: one line at a time, never the same one twice in a row, and the first meeting with
//! each colleague. The phone waits for whoever is speaking, except for what cannot wait.

use crate::prelude::*;
use std::collections::VecDeque;

/// Between two lines.
const PAUSE: f32 = 0.25;
/// A line that waited longer than this is about something that is over.
const STALE: f32 = 7.0;
/// From how near a colleague starts talking, and how far one can go without ending it.
const MEETING_REACH: f32 = 4.5;
const MEETING_LEASH: f32 = 9.0;
/// A line comes back sooner than this only when there is no other.
const RESTED: f32 = 60.0;

struct Waiting {
    who: Speaker,
    text: String,
    since: f32,
    /// Never gets old: it waits for the end of the conversation.
    keeps: bool,
}

/// What a message is about: once that is over, nobody gets it any more.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum About {
    Anything,
    /// The talk of the office, before the gun.
    News,
    /// The system that is down.
    Outage,
    /// The endless meeting.
    MeetingRoom,
    /// What a colleague left for the player.
    Help(Who),
    /// Daniel beside the exit.
    Exit,
}

pub struct Mail {
    pub sender: String,
    pub text: String,
    pub about: About,
    /// Shows at once, whoever is speaking.
    pub urgent: bool,
}

impl Mail {
    pub fn new(sender: &str, text: &str, about: About) -> Mail {
        Mail { sender: sender.to_string(), text: text.to_string(), about, urgent: false }
    }

    pub fn urgent(self) -> Mail {
        Mail { urgent: true, ..self }
    }
}

/// The lines of a moment that were already used.
struct Bag {
    pool: Pool,
    used: Vec<usize>,
    /// When each one was last said; the latest at the end.
    said: Vec<(usize, f32)>,
}

pub struct Speech {
    /// Apart from the simulation: what is said changes nothing in it.
    rng: Rng,
    /// Of the line being read, with the pause after it.
    pub busy: f32,
    clock: f32,
    waiting: VecDeque<Waiting>,
    bags: Vec<Bag>,
    /// With whom, and the next turn.
    pub meeting: Option<(Who, usize)>,
    /// By `Who::index`: who has already told their story, and whose piece of the password is known.
    pub met: [bool; 4],
    pub told: [bool; 4],
    /// By their place in the password.
    pub password: [String; 4],
    /// Messages that still did not arrive.
    inbox: VecDeque<Mail>,
    reading: Option<Mail>,
    /// Until the phone is free for the next one.
    message_left: f32,
    /// Until each kind of loose line can come again.
    rests: [f32; 7],
    /// What is said only once.
    once: u32,
    sent: usize,
    hidden_for: f32,
    dark_for: f32,
    was_chased: bool,
    /// He gave up the chase, and nothing was said about it yet.
    escaped: bool,
}

// Of `Speech::rests`.
const IDLE: usize = 0;
const AFRAID: usize = 1;
const HIDDEN: usize = 2;
const PARTNER: usize = 3;
const PARTNER_ALARM: usize = 4;
const COLLEAGUE: usize = 5;
/// Between two looks at how dark it is.
const DARKNESS: usize = 6;

// Of `Speech::once`.
const AT_THE_PC: u32 = 1;
const LOW: u32 = 1 << 1;
const EMPTY: u32 = 1 << 2;
const COFFEE: u32 = 1 << 3;
const GLASS: u32 = 1 << 4;
const NEAR_STAIRS: u32 = 1 << 5;
const DARK: u32 = 1 << 6;
const NEAR_MEETING: u32 = 1 << 7;
const TOLD_TO_PRESS: u32 = 1 << 8;

/// What the phone gets along the night: when, from whom and which line.
const NEWS: [(f32, Pool, usize); 7] = [
    (24.0, FROM_THE_TEAM, 1),
    (48.0, FROM_THE_TEAM, 0),
    (110.0, FROM_THE_BOARD, 0),
    (165.0, FROM_THE_SYSTEM, 1),
    (230.0, FROM_THE_BOARD, 1),
    (300.0, FROM_THE_TEAM, 2),
    (390.0, FROM_THE_BOARD, 2),
];

impl Speech {
    pub fn new(seed: usize) -> Speech {
        let mut rng = Rng::seeded(seed as u64 + 4021);
        let password = draw_password(&mut rng);
        Speech {
            rng,
            busy: 0.0,
            clock: 0.0,
            waiting: VecDeque::new(),
            bags: Vec::new(),
            meeting: None,
            met: [false; 4],
            told: [false; 4],
            password,
            inbox: VecDeque::new(),
            reading: None,
            message_left: 0.0,
            rests: [16.0, 0.0, 0.0, 30.0, 0.0, 12.0, 0.0],
            once: 0,
            sent: 0,
            hidden_for: 0.0,
            dark_for: 0.0,
            was_chased: false,
            escaped: false,
        }
    }

    /// Nobody is speaking nor about to.
    pub fn is_quiet(&self) -> bool {
        self.busy <= 0.0 && self.waiting.is_empty() && self.meeting.is_none()
    }

    /// One of the lines `from` allows: every one of them before any comes back, never the last one again,
    /// and the ones said long ago first.
    pub fn pick(&mut self, pool: Pool, from: &[usize]) -> Option<usize> {
        let k = self.bag(pool);
        let bag = &mut self.bags[k];
        let mut left: Vec<usize> = from.iter().copied().filter(|i| !bag.used.contains(i)).collect();
        if left.is_empty() {
            bag.used.retain(|i| !from.contains(i));
            left = from.iter().copied().filter(|i| bag.said.last().is_none_or(|(last, _)| last != i)).collect();
        }
        if left.is_empty() {
            return None;
        }
        let order = |i: usize| bag.said.iter().position(|(said, _)| *said == i);
        let clock = self.clock;
        let is_rested = |i: &usize| order(*i).is_none_or(|k| clock - bag.said[k].1 >= RESTED);
        let rested: Vec<usize> = left.iter().copied().filter(is_rested).collect();
        let i =
            if rested.is_empty() { left.into_iter().min_by_key(|i| order(*i))? } else { rested[self.rng.below(rested.len())] };
        self.note(pool, i);
        Some(i)
    }

    fn bag(&mut self, pool: Pool) -> usize {
        if let Some(k) = self.bags.iter().position(|b| b.pool == pool) {
            return k;
        }
        self.bags.push(Bag { pool, used: Vec::new(), said: Vec::new() });
        self.bags.len() - 1
    }

    fn note(&mut self, pool: Pool, i: usize) {
        let k = self.bag(pool);
        self.bags[k].used.push(i);
        self.bags[k].said.retain(|(said, _)| *said != i);
        self.bags[k].said.push((i, self.clock))
    }

    /// Those of the lines that nobody said for so long.
    pub fn rested(&self, pool: Pool, from: &[usize], seconds: f32) -> Vec<usize> {
        let said = self.bags.iter().find(|b| b.pool == pool).map_or(&[][..], |b| &b.said);
        let is_recent = |i: usize| said.iter().any(|(k, when)| *k == i && self.clock - when < seconds);
        from.iter().copied().filter(|i| !is_recent(*i)).collect()
    }

    /// The last line that was put to wait does it for as long as it takes.
    pub fn keep_last(&mut self) {
        if let Some(w) = self.waiting.back_mut() {
            w.keeps = true
        }
    }

    /// Whether the conversation can stop here for a moment: not between a question and its answer.
    fn may_break_in(&self) -> bool {
        let Some((who, next)) = self.meeting else { return true };
        let speaker = |i: usize| meeting_turn(who, i).map(|(speaker, ..)| speaker);
        next > 0 && speaker(next).is_some() && speaker(next) == speaker(next - 1)
    }

    /// What is said now, among what waits. Over a conversation there is only Daniel.
    fn next_waiting(&mut self) -> Option<Waiting> {
        if self.meeting.is_none() {
            return self.waiting.pop_front();
        }
        let his = self.waiting.iter().position(|w| w.who == Speaker::Daniel)?;
        if self.may_break_in() { self.waiting.remove(his) } else { None }
    }

    /// True only the first time.
    fn first(&mut self, what: u32) -> bool {
        let is_new = self.once & what == 0;
        self.once |= what;
        is_new
    }
}

impl Office {
    // --- Saying
    /// As soon as whoever is speaking ends.
    pub fn chat(&mut self, who: Speaker, pool: Pool, i: usize) {
        self.speech.note(pool, i);
        let text = with_pieces(line_of(pool, i), &self.speech.password);
        self.speech.waiting.push_back(Waiting { who, text, since: self.elapsed, keeps: false })
    }

    /// Any line of the moment.
    pub fn chat_any(&mut self, who: Speaker, pool: Pool) {
        let all: Vec<usize> = (0..lines_of(pool).len()).collect();
        self.chat_one_of(who, pool, &all)
    }

    pub fn chat_one_of(&mut self, who: Speaker, pool: Pool, from: &[usize]) {
        if let Some(i) = self.speech.pick(pool, from) {
            self.chat(who, pool, i)
        }
    }

    /// Cuts whoever is speaking, and whoever was about to.
    pub fn cut_in(&mut self, who: Speaker, pool: Pool, from: &[usize]) {
        let Some(i) = self.speech.pick(pool, from) else { return };
        self.end_meeting_now();
        self.speech.waiting.clear();
        self.utter(who, line_of(pool, i).to_string())
    }

    fn utter(&mut self, who: Speaker, text: String) {
        let seconds = reading_seconds(&text);
        self.speech.busy = seconds + PAUSE;
        self.cues.push(Cue::Line { who, text, seconds, subtitle: true })
    }

    /// Where the voice of a colleague comes from: None out of the building.
    pub fn place_of(&self, who: Who) -> Option<Vec3> {
        let e = &self.evacuees[who.index()];
        match e.state {
            Leaving::Stuck => Some(coworker_stand(who).at),
            Leaving::Gone => None,
            _ => Some(e.body.at),
        }
    }

    fn sees_colleague(&self, who: Who, reach: f32) -> bool {
        let Some(at) = self.place_of(who) else { return false };
        let gap = flat_distance(at, self.player.at);
        if self.player.spot.is_some() || gap > reach {
            return false;
        }
        // Stops short of the colleague, who is solid too; glass does not get in the way.
        let head = at.add(v3(0.0, 1.35, 0.0));
        line_clear(&self.solids, self.eye(), head.lerp(self.eye(), (0.7 / gap.max(0.7)).min(1.0)), BLOCKS_SIGHT)
    }

    // --- The first meeting
    pub fn is_hunted(&self) -> bool {
        self.daniel.active && self.daniel.brain.mood == Mood::Chase
    }

    /// Starts by itself when they see each other, or with the key.
    pub fn start_meeting(&mut self, who: Who) {
        if self.speech.met[who.index()] || self.speech.meeting.is_some() || self.is_hunted() {
            return;
        }
        self.speech.met[who.index()] = true;
        self.speech.waiting.retain(|w| w.who != Speaker::Leo);
        self.speech.meeting = Some((who, 0));
        if who == Who::Deploy {
            self.find_partner()
        }
    }

    /// Whatever was left to say about the password comes by the phone.
    fn end_meeting_now(&mut self) {
        let Some((who, _)) = self.speech.meeting.take() else { return };
        if !self.speech.told[who.index()] {
            self.send_piece(who)
        }
        if who == Who::Deploy {
            self.partner_gets_up()
        } else if !self.colleagues.roster.is_saved(who) {
            self.notice(&self.status(who))
        }
    }

    fn send_piece(&mut self, who: Who) {
        self.speech.told[who.index()] = true;
        self.speech.met[who.index()] = true;
        let text = with_pieces(piece_line(who), &self.speech.password);
        self.send(who.name(), &text)
    }

    /// The key on whoever is talking goes to the next line.
    pub fn skip_line(&mut self) {
        self.speech.busy = 0.0
    }

    fn tick_meeting(&mut self) {
        if let Some((who, _)) = self.speech.meeting {
            let gap = self.place_of(who).map_or(f32::MAX, |at| flat_distance(at, self.player.at));
            if gap > MEETING_LEASH || self.is_hunted() {
                self.end_meeting_now()
            }
            return;
        }
        if self.is_hunted() || self.showdown.stage != Stage::Peace {
            return;
        }
        for who in EVERYBODY {
            let i = who.index();
            if !self.speech.met[i] && self.sees_colleague(who, MEETING_REACH) {
                self.start_meeting(who);
                return;
            }
            // Freed without a word: the piece cannot get lost.
            if !self.speech.told[i] && self.colleagues.roster.is_saved(who) {
                self.send_piece(who)
            }
        }
    }

    /// The next turn, if there is one.
    fn go_on_with_meeting(&mut self) {
        let Some((who, i)) = self.speech.meeting else { return };
        let Some((speaker, text, has_piece)) = meeting_turn(who, i) else {
            self.end_meeting_now();
            return;
        };
        self.speech.meeting = Some((who, i + 1));
        self.speech.told[who.index()] |= has_piece;
        self.utter(speaker, with_pieces(text, &self.speech.password))
    }

    // --- Every step
    pub fn tick_speech(&mut self, delta: f32) {
        self.speech.clock += delta;
        self.speech.busy = (self.speech.busy - delta).max(0.0);
        for rest in &mut self.speech.rests {
            *rest = (*rest - delta).max(0.0)
        }
        self.tick_meeting();
        self.tick_remarks(delta);
        if self.speech.busy <= 0.0 {
            let now = self.elapsed;
            self.speech.waiting.retain(|w| w.keeps || now - w.since < STALE);
            if let Some(w) = self.speech.next_waiting() { self.utter(w.who, w.text) } else { self.go_on_with_meeting() }
        }
        self.tick_phone(delta)
    }

    fn is_over(&self, about: About) -> bool {
        match about {
            About::Anything => false,
            // Nobody asks for an agent once the gun is in the hand.
            About::News => self.mission.everybody_saved,
            About::Outage => self.mission.rolled_back,
            About::MeetingRoom => self.colleagues.roster.is_saved(Who::Meeting),
            About::Help(who) => self.colleagues.roster.help(who) == Help::Used,
            About::Exit => self.showdown.has_fallen(),
        }
    }

    /// Hands over one message at a time, when nobody is speaking; the urgent ones at once.
    fn tick_phone(&mut self, delta: f32) {
        while let Some((when, pool, i)) = NEWS.get(self.speech.sent)
            && self.elapsed >= *when
        {
            self.speech.sent += 1;
            let about = if *pool == FROM_THE_SYSTEM { About::Outage } else { About::News };
            self.post(Mail::new(name_of(*pool), line_of(*pool, *i), about))
        }
        let mut inbox = std::mem::take(&mut self.speech.inbox);
        inbox.retain(|mail| !self.is_over(mail.about));
        let is_busy = self.speech.busy > 0.0;
        let is_urgent = self.speech.reading.as_ref().is_some_and(|mail| mail.urgent);
        if !is_busy || is_urgent {
            self.speech.message_left = (self.speech.message_left - delta).max(0.0)
        }
        let is_reading = self.speech.message_left > 0.0;
        let next = match inbox.iter().position(|mail| mail.urgent) {
            Some(_) if is_reading && is_urgent => None,
            Some(i) => inbox.remove(i),
            None if is_busy || is_reading || self.speech.meeting.is_some() => None,
            None => inbox.pop_front(),
        };
        if let Some(mail) = next {
            // What was hardly read comes again.
            if self.speech.message_left > self.tuning.message_seconds * 0.5
                && let Some(cut) = self.speech.reading.take()
            {
                inbox.push_front(cut)
            }
            self.speech.message_left = self.tuning.message_seconds + 0.6;
            self.sting(S_PHONE, -5.0);
            self.cues.push(Cue::Message { sender: mail.sender.clone(), text: mail.text.clone(), urgent: mail.urgent });
            self.speech.reading = Some(mail)
        }
        self.speech.inbox = inbox
    }

    pub fn forget_messages(&mut self) {
        self.speech.inbox.clear();
        self.speech.message_left = 0.0
    }

    pub fn send(&mut self, sender: &str, text: &str) {
        self.post(Mail::new(sender, text, About::Anything))
    }

    pub fn post(&mut self, mail: Mail) {
        self.speech.inbox.push_back(mail)
    }

    // --- Loose lines
    /// True when the rest of that kind of line is over, which begins again.
    fn may_say(&mut self, what: usize, rest: f32) -> bool {
        let may = self.speech.rests[what] <= 0.0;
        if may {
            self.speech.rests[what] = rest;
        }
        may
    }

    fn tick_remarks(&mut self, delta: f32) {
        self.speech.hidden_for = if self.player.spot.is_some() { self.speech.hidden_for + delta } else { 0.0 };
        if self.speech.once & DARK == 0 && self.may_say(DARKNESS, 1.0) {
            let is_dark = !self.player.battery.is_on && self.player.spot.is_none() && self.light_at(self.eye()) < 0.02;
            self.speech.dark_for = if is_dark { self.speech.dark_for + 1.0 } else { 0.0 };
        }
        self.remark_on_daniel();
        if !self.speech.is_quiet() {
            return;
        }
        self.remark_on_what_was_taken();
        if !self.speech.is_quiet() {
            return;
        }
        self.remark_on_the_place();
        if !self.speech.is_quiet() || self.showdown.stage != Stage::Peace {
            return;
        }
        self.remark_with_colleagues();
        if self.speech.is_quiet() && self.speech.message_left <= 0.0 && self.speech.inbox.is_empty() && self.tension < 0.15 {
            self.remark_on_nothing()
        }
    }

    fn remark_on_daniel(&mut self) {
        if !self.daniel.active || self.showdown.stage != Stage::Peace {
            return;
        }
        let chased = self.is_hunted();
        if self.speech.was_chased && !chased && self.running {
            self.speech.escaped = true;
        }
        self.speech.was_chased = chased;
        if !self.speech.is_quiet() {
            return;
        }
        let gap = self.daniel.at.distance(self.player.at);
        if chased {
            if self.may_say(AFRAID, 24.0) {
                self.chat_one_of(Speaker::Leo, LEO_AFRAID, &[2, 3, 4])
            }
            return;
        }
        if self.speech.hidden_for > 1.5 && gap < 12.0 {
            if self.may_say(HIDDEN, 40.0) {
                self.chat_any(Speaker::Leo, LEO_HIDDEN)
            }
            return;
        }
        let calm = self.daniel.brain.mood == Mood::Patrol;
        if calm && std::mem::take(&mut self.speech.escaped) {
            self.chat_any(Speaker::Leo, LEO_ESCAPED);
            return;
        }
        let to = self.daniel.eye().sub(self.eye());
        let in_view = gap < 10.0 && !self.daniel.is_occluded && self.player.gaze().dot(to.normalize_or_zero()) > 0.6;
        if in_view && self.player.spot.is_none() && self.may_say(AFRAID, 45.0) {
            self.chat_one_of(Speaker::Leo, LEO_AFRAID, &[0, 1])
        }
    }

    fn remark_on_the_place(&mut self) {
        let leo = Speaker::Leo;
        if self.fire.is_some() {
            if flat_distance(self.player.at, EXIT_AT) < 7.0 && self.speech.first(NEAR_STAIRS) {
                self.chat(leo, LEO_FIGHT, 5)
            }
            return;
        }
        if self.showdown.stage != Stage::Peace {
            return;
        }
        if !self.mission.rolled_back && flat_distance(self.player.at, TERMINAL.at) < 2.6 && self.speech.first(AT_THE_PC) {
            self.chat(leo, LEO_AT_THE_PC, 0);
            return;
        }
        let b = self.player.battery;
        if b.is_on && b.is_empty() && self.speech.first(EMPTY) {
            self.chat(leo, LEO_IN_THE_DARK, 2)
        } else if b.is_low() && !b.is_empty() && self.speech.first(LOW) {
            self.chat(leo, LEO_IN_THE_DARK, 1)
        } else if self.speech.dark_for > 5.0 && self.speech.first(DARK) {
            self.chat(leo, LEO_IN_THE_DARK, 0)
        }
        match zone_of(self.player.at) {
            Some(15 | 16) if self.speech.first(COFFEE) => self.chat(leo, LEO_EXPLORES, 1),
            Some(zone) if zone >= SMALL_ROOMS && self.speech.first(GLASS) => self.chat(leo, LEO_EXPLORES, 3),
            _ => {}
        }
        if flat_distance(self.player.at, coworker_stand(Who::Meeting).at) < 18.0
            && !self.colleagues.roster.is_saved(Who::Meeting)
            && self.speech.first(NEAR_MEETING)
        {
            self.post(Mail::new(name_of(FROM_THE_TEAM), line_of(FROM_THE_TEAM, 3), About::MeetingRoom))
        }
    }

    fn remark_with_colleagues(&mut self) {
        if self.is_partner_along() && is_near(self, Who::Deploy, 9.0) {
            let gap = self.daniel.at.distance(self.player.at);
            if self.daniel.active && !self.daniel.is_occluded && gap < 9.0 {
                if self.may_say(PARTNER_ALARM, 45.0) {
                    let which: &[usize] = if self.daniel.brain.is_hunting() { &[0, 1] } else { &[2] };
                    self.chat_one_of(Speaker::Crew(Who::Deploy), PARTNER_DANGER, which)
                }
                return;
            }
            if self.evacuees[Who::Deploy.index()].state == Leaving::Following && self.may_say(PARTNER, 48.0) {
                self.speech.rests[IDLE] = self.speech.rests[IDLE].max(18.0);
                self.chat_any(Speaker::Crew(Who::Deploy), PARTNER_FOLLOWS)
            }
            return;
        }
        for who in OTHERS {
            let waits = self.speech.met[who.index()] && !self.colleagues.roster.is_saved(who);
            if waits && self.sees_colleague(who, 6.0) && self.may_say(COLLEAGUE, 22.0) {
                self.chat_any(Speaker::Crew(who), who.pool(STUCK));
                return;
            }
        }
    }

    /// Alone and with nothing going on.
    fn remark_on_nothing(&mut self) {
        if self.player.spot.is_some() || self.speech.busy > 0.0 || !self.may_say(IDLE, 42.0) {
            return;
        }
        let begins = self.elapsed < 90.0 && !self.mission.found;
        if begins {
            self.chat_one_of(Speaker::Leo, LEO_START, &[1, 2])
        } else {
            self.chat_one_of(Speaker::Leo, LEO_EXPLORES, &[0, 2, 4])
        }
    }

    /// Told once: the key on the partner.
    pub fn tell_about_partner(&mut self) {
        if self.speech.first(TOLD_TO_PRESS) {
            self.notice(&format!("{} segue você. [E] nele: esperar ou seguir.", Who::Deploy.name()))
        }
    }
}

fn is_near(o: &Office, who: Who, reach: f32) -> bool {
    o.place_of(who).is_some_and(|at| flat_distance(at, o.player.at) < reach)
}
