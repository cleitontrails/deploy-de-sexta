//! Who speaks and when: one line at a time, each one once in a match, and the first meeting with each
//! colleague. The phone waits for whoever is speaking, except for what cannot wait.

use crate::prelude::*;
use std::collections::VecDeque;

/// Between two lines.
const PAUSE: f32 = 0.25;
/// A line that waited longer than this is about something that is over.
const STALE: f32 = 7.0;
/// From how near a colleague starts talking, and how far one can go without ending it.
const MEETING_REACH: f32 = 4.5;
const MEETING_LEASH: f32 = 9.0;
/// Between two of Daniel's lines with words, and between two of the partner's.
const HIS_REST: f32 = 35.0;
const PARTNER_REST: f32 = 150.0;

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

pub struct Speech {
    /// Apart from the simulation: what is said changes nothing in it.
    rng: Rng,
    /// Of the line being read, with the pause after it.
    pub busy: f32,
    waiting: VecDeque<Waiting>,
    /// The lines of this match, which do not come back.
    said: Vec<(Pool, usize)>,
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
    rests: [f32; 3],
    /// The group already told not to go into the meeting room.
    warned: bool,
    sent: usize,
    hidden_for: f32,
    was_chased: bool,
    /// He gave up the chase, and nothing was said about it yet.
    escaped: bool,
}

// Of `Speech::rests`.
const HIS: usize = 0;
const PARTNER: usize = 1;
const PARTNER_ALARM: usize = 2;

/// What the phone gets along the night: when, from whom and which line.
const NEWS: [(f32, Pool, usize); 3] = [(24.0, FROM_THE_TEAM, 1), (110.0, FROM_THE_BOARD, 0), (300.0, FROM_THE_TEAM, 2)];

impl Speech {
    pub fn new(seed: usize) -> Speech {
        let mut rng = Rng::seeded(seed as u64 + 4021);
        let password = draw_password(&mut rng);
        Speech {
            rng,
            busy: 0.0,
            waiting: VecDeque::new(),
            said: Vec::new(),
            meeting: None,
            met: [false; 4],
            told: [false; 4],
            password,
            inbox: VecDeque::new(),
            reading: None,
            message_left: 0.0,
            rests: [0.0, 60.0, 0.0],
            warned: false,
            sent: 0,
            hidden_for: 0.0,
            was_chased: false,
            escaped: false,
        }
    }

    /// Nobody is speaking nor about to.
    pub fn is_quiet(&self) -> bool {
        self.busy <= 0.0 && self.waiting.is_empty() && self.meeting.is_none()
    }

    /// One of the lines `from` allows that nobody said yet.
    pub fn pick(&mut self, pool: Pool, from: &[usize]) -> Option<usize> {
        let fresh: Vec<usize> = from.iter().copied().filter(|i| !self.said.contains(&(pool, *i))).collect();
        if fresh.is_empty() {
            return None;
        }
        let i = fresh[self.rng.below(fresh.len())];
        self.note(pool, i);
        Some(i)
    }

    fn note(&mut self, pool: Pool, i: usize) {
        debug_assert!(spoken(pool).contains(&i), "{pool:?} {i} was cut");
        self.said.push((pool, i))
    }

    /// Whether it is time for more of Daniel's words, and not only for his voice.
    pub fn may_have_words(&mut self) -> bool {
        self.may_say(HIS, HIS_REST)
    }

    /// True when the rest of that kind of line is over, which begins again.
    fn may_say(&mut self, what: usize, rest: f32) -> bool {
        let may = self.rests[what] <= 0.0;
        if may {
            self.rests[what] = rest;
        }
        may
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
}

impl Office {
    // --- Saying
    /// As soon as whoever is speaking ends; nothing if it was already said.
    pub fn chat(&mut self, who: Speaker, pool: Pool, i: usize) {
        self.chat_one_of(who, pool, &[i]);
    }

    /// Any line of the moment.
    pub fn chat_any(&mut self, who: Speaker, pool: Pool) {
        self.chat_one_of(who, pool, spoken(pool));
    }

    /// Whether there was still one to say.
    pub fn chat_one_of(&mut self, who: Speaker, pool: Pool, from: &[usize]) -> bool {
        let Some(i) = self.speech.pick(pool, from) else { return false };
        let text = with_pieces(line_of(pool, i), &self.speech.password);
        self.speech.waiting.push_back(Waiting { who, text, since: self.elapsed, keeps: false });
        true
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

    pub fn sees_colleague(&self, who: Who, reach: f32) -> bool {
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
    }

    /// Whatever was left to say about the password comes by the phone.
    fn end_meeting_now(&mut self) {
        let Some((who, _)) = self.speech.meeting.take() else { return };
        if !self.speech.told[who.index()] {
            self.send_piece(who)
        }
        if who == Who::Deploy {
            self.partner_gets_up()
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
            if !self.speech.met[i] && !self.encounters.is_silent(who) && self.sees_colleague(who, MEETING_REACH) {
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
        // The rest is for when Daniel is gone.
        if self.encounters.is_silent(who) {
            return;
        }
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
            About::News => self.mission.case_open,
            About::Outage => self.sabotage.is_done(Job::Network),
            About::MeetingRoom => self.colleagues.roster.is_saved(Who::Meeting),
            About::Help(who) => self.colleagues.roster.help(who) == Help::Used,
        }
    }

    /// Hands over one message at a time, when nobody is speaking; the urgent ones at once.
    fn tick_phone(&mut self, delta: f32) {
        while let Some((when, pool, i)) = NEWS.get(self.speech.sent)
            && self.elapsed >= *when
        {
            self.speech.sent += 1;
            self.post(Mail::new(name_of(*pool), line_of(*pool, *i), About::News))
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

    /// What already arrived before a checkpoint.
    pub fn skip_news(&mut self) {
        self.speech.sent = NEWS.len()
    }

    pub fn forget_messages(&mut self) {
        self.speech.inbox.clear();
        self.speech.message_left = 0.0
    }

    pub fn send(&mut self, sender: &str, text: &str) {
        self.post(Mail::new(sender, text, About::Anything))
    }

    /// Before everything that waits: the call has to come before whoever it announces.
    pub fn break_in(&mut self, mail: Mail) {
        if self.speech.message_left > self.tuning.message_seconds * 0.5
            && let Some(cut) = self.speech.reading.take()
        {
            self.speech.inbox.push_front(cut)
        }
        self.speech.message_left = 0.0;
        self.speech.inbox.push_front(mail)
    }

    pub fn post(&mut self, mail: Mail) {
        self.speech.inbox.push_back(mail)
    }

    // --- Loose lines
    fn tick_remarks(&mut self, delta: f32) {
        self.speech.hidden_for = if self.player.spot.is_some() { self.speech.hidden_for + delta } else { 0.0 };
        self.remark_on_daniel();
        if self.speech.is_quiet() {
            self.remark_on_the_place()
        }
        if self.speech.is_quiet() && self.showdown.stage == Stage::Peace {
            self.remark_of_partner()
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
        let leo = Speaker::Leo;
        let gap = self.daniel.at.distance(self.player.at);
        if chased {
            self.chat(leo, LEO_AFRAID, 2);
            return;
        }
        if self.speech.hidden_for > 1.5 && gap < 12.0 {
            self.chat_any(leo, LEO_HIDDEN);
            return;
        }
        let calm = self.daniel.brain.mood == Mood::Patrol;
        if calm && std::mem::take(&mut self.speech.escaped) {
            self.chat_any(leo, LEO_ESCAPED);
            return;
        }
        let to = self.daniel.eye().sub(self.eye());
        let in_view = gap < 10.0 && !self.daniel.is_occluded && self.player.gaze().dot(to.normalize_or_zero()) > 0.6;
        if in_view && self.player.spot.is_none() {
            self.chat(leo, LEO_AFRAID, 0)
        }
    }

    fn remark_on_the_place(&mut self) {
        let leo = Speaker::Leo;
        if self.fire.is_some() {
            if flat_distance(self.player.at, EXIT_AT) < 7.0 {
                self.chat(leo, LEO_FIGHT, 5)
            }
            return;
        }
        if self.showdown.stage != Stage::Peace {
            return;
        }
        let b = self.player.battery;
        if b.is_on && b.is_empty() {
            self.chat(leo, LEO_IN_THE_DARK, 2)
        } else if b.is_low() && !b.is_empty() {
            self.chat(leo, LEO_IN_THE_DARK, 1)
        }
        match zone_of(self.player.at) {
            Some(15 | 16) => self.chat(leo, LEO_EXPLORES, 1),
            Some(zone) if zone >= SMALL_ROOMS => self.chat(leo, LEO_EXPLORES, 3),
            _ => {}
        }
        if !self.speech.warned
            && self.coworkers[Who::Meeting.index()].is_here
            && flat_distance(self.player.at, coworker_stand(Who::Meeting).at) < 18.0
            && !self.colleagues.roster.is_saved(Who::Meeting)
        {
            self.speech.warned = true;
            self.post(Mail::new(name_of(FROM_THE_TEAM), line_of(FROM_THE_TEAM, 3), About::MeetingRoom))
        }
    }

    fn remark_of_partner(&mut self) {
        if !self.is_partner_along() || !is_near(self, Who::Deploy, 9.0) {
            return;
        }
        let partner = Speaker::Crew(Who::Deploy);
        let gap = self.daniel.at.distance(self.player.at);
        if self.daniel.active && !self.daniel.is_occluded && gap < 9.0 {
            if self.daniel.brain.is_hunting() && self.speech.may_say(PARTNER_ALARM, 45.0) {
                self.chat_any(partner, PARTNER_DANGER)
            }
        } else if self.evacuees[Who::Deploy.index()].state == Leaving::Following && self.speech.may_say(PARTNER, PARTNER_REST) {
            self.chat_any(partner, PARTNER_FOLLOWS)
        }
    }
}

fn is_near(o: &Office, who: Who, reach: f32) -> bool {
    o.place_of(who).is_some_and(|at| flat_distance(at, o.player.at) < reach)
}
