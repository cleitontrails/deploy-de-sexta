//! What is on the screen besides the floor while playing.

use crate::prelude::*;

#[derive(Default)]
pub struct Hud {
    pub subtitle: String,
    pub subtitle_left: f32,
    pub notice: String,
    pub notice_left: f32,
    pub sender: String,
    pub message: String,
    pub message_left: f32,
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

    fn say(&mut self, text: &str) {
        self.subtitle = format!("- {text}");
        self.subtitle_left = 2.6;
    }

    pub fn take(&mut self, cue: &Cue, message_seconds: f32) {
        match cue {
            Cue::Voice { line, subtitle: true } => self.say(&voice_text(*line)),
            Cue::Speech { who, line, subtitle: true } => self.say(&format!("{}: {}", who.name(), voice_text(*line))),
            Cue::Shout { line, .. } => self.say(&format!("{}: {}", names().coworkers[1], voice_text(*line))),
            Cue::Notice(text) => {
                self.notice.clone_from(text);
                self.notice_left = 3.5;
            }
            Cue::Message { sender, text } => {
                self.sender.clone_from(sender);
                self.message.clone_from(text);
                self.message_left = message_seconds;
            }
            Cue::Vibrate => self.shake_left = 1.3,
            _ => {}
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.subtitle_left -= delta;
        self.notice_left -= delta;
        self.message_left -= delta;
        self.shake_left -= delta;
        self.objective_left -= delta;
        self.phone = move_toward(self.phone, if self.message_left > 0.0 { 1.0 } else { 0.0 }, delta / 0.35);
    }
}
