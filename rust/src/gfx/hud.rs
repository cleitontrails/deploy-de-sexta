//! What is on the screen besides the floor while playing.

use crate::prelude::*;

/// How long the call from the loudspeaker is read.
pub const SHOUT_SECONDS: f32 = 2.6;

#[derive(Default)]
pub struct Hud {
    pub subtitle: String,
    pub subtitle_left: f32,
    pub notice: String,
    pub notice_left: f32,
    pub sender: String,
    pub message: String,
    pub message_left: f32,
    /// It stays up while somebody speaks, whose subtitle goes aside.
    pub is_urgent: bool,
    /// Heard from the loudspeaker while another subtitle was being read.
    pub shout: Option<String>,
    /// 0 with the phone in the pocket, 1 in front of the eyes.
    pub phone: f32,
    pub shake_left: f32,
    /// What to do now, shown for a while when it changes.
    pub objective: String,
    pub objective_left: f32,
}

impl Hud {
    pub fn show_objective(&mut self, text: &str) {
        self.objective = format!("Objetivo: {text}");
        self.objective_left = 6.0;
    }

    fn say(&mut self, who: &str, text: &str, seconds: f32) {
        self.subtitle = format!("{who}: {text}");
        self.subtitle_left = seconds;
        self.shout = None;
    }

    /// Nobody loses the end of what they were reading.
    fn pass_shout(&mut self) {
        if self.subtitle_left <= 0.0
            && let Some(text) = self.shout.take()
        {
            self.say(Who::Meeting.name(), &text, SHOUT_SECONDS)
        }
    }

    pub fn take(&mut self, cue: &Cue, message_seconds: f32) {
        match cue {
            Cue::Line { who, text, seconds, subtitle: true } => self.say(who.name(), text, *seconds),
            Cue::Shout(_) => {
                self.shout = Some(format!("{}, tem um minutinho?", names().manager));
                self.pass_shout()
            }
            Cue::Notice(text) => {
                self.notice.clone_from(text);
                self.notice_left = 3.5;
            }
            Cue::Message { sender, text, urgent } => {
                self.sender.clone_from(sender);
                self.message.clone_from(text);
                self.message_left = message_seconds;
                self.is_urgent = *urgent;
            }
            Cue::Vibrate => self.shake_left = 1.3,
            _ => {}
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.subtitle_left -= delta;
        self.pass_shout();
        self.notice_left -= delta;
        // The phone goes down while somebody speaks: both would be at the same place. Not for what cannot wait.
        let speaks = self.subtitle_left > 0.0 && !self.is_urgent;
        if !speaks {
            self.message_left -= delta;
        }
        self.shake_left -= delta;
        self.objective_left -= delta;
        self.phone = move_toward(self.phone, if self.message_left > 0.0 && !speaks { 1.0 } else { 0.0 }, delta / 0.35);
    }
}
