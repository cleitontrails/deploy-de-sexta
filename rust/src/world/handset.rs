//! The phone in the player's hand: comes out of the pocket, is looked at and goes back. The floor does
//! not wait, and meanwhile there is no running and no flashlight.

use crate::prelude::*;

/// Seconds from the pocket to the eyes, and back.
pub const TAKE_OUT_SECONDS: f32 = 0.65;
pub const PUT_AWAY_SECONDS: f32 = 0.45;
/// How fast somebody walks while reading.
const READING_PACE: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum PhonePage {
    #[default]
    Map,
    Notes,
    /// O que os papéis lidos disseram.
    Clues,
}

#[derive(Clone, Copy, Default)]
pub struct Handset {
    /// Where it is going: to the eyes or to the pocket.
    pub is_out: bool,
    /// 0 in the pocket, 1 in front of the eyes.
    pub raise: f32,
    pub page: PhonePage,
    /// Em qual tela da página de pistas.
    pub clue_screen: usize,
    /// The flashlight comes back on when the hand is free.
    pub relight: bool,
}

impl Handset {
    /// Out, and so far up.
    pub fn held(raise: f32) -> Handset {
        Handset { is_out: true, raise, ..Handset::default() }
    }

    pub fn is_in_hand(&self) -> bool {
        self.raise > 0.0
    }

    /// Slower, without the flashlight and without running.
    pub fn pace(&self) -> f32 {
        if self.is_in_hand() { READING_PACE } else { 1.0 }
    }
}

impl Office {
    /// Só há o que mostrar depois do primeiro papel lido ou pedido.
    pub fn has_clue_page(&self) -> bool {
        self.puzzles.read.contains(&true) || self.puzzles.wanted.contains(&true)
    }

    pub fn take_phone_out(&mut self) {
        let hand = &mut self.player.handset;
        hand.is_out = true;
        // Out again before it got to the pocket, it still remembers.
        hand.relight |= self.player.battery.is_on;
        self.player.battery.turn_off();
        self.sting(S_STEP_PLAYER, -16.0)
    }

    pub fn put_phone_away(&mut self) {
        if self.player.handset.is_out {
            self.player.handset.is_out = false;
            self.sting(S_STEP_PLAYER, -18.0)
        }
    }

    /// How loud the phone hisses, from 0 to 1: in the pocket or in the hand, through any wall.
    pub fn static_level(&self) -> f32 {
        if !self.daniel.active || self.showdown.has_fallen() {
            return 0.0;
        }
        static_level(StageTuning::default(), self.daniel.at.distance(self.player.at))
    }

    /// Whatever needs the hand puts the phone away. Returns what is left to do in this step.
    pub fn tick_handset(&mut self, delta: f32, mut c: Controls) -> Controls {
        if c.phone_pressed && self.player.passage.is_none() {
            if self.player.handset.is_out { self.put_phone_away() } else { self.take_phone_out() }
        }
        if self.player.handset.is_in_hand() {
            c.run = false;
            let shoots = c.fire_pressed && self.showdown.is_on();
            if c.fire_pressed && !shoots && self.player.handset.is_out {
                let more =
                    self.player.handset.page == PhonePage::Clues && self.player.handset.clue_screen + 1 < clue_screens(self);
                let has_clues = self.has_clue_page();
                self.player.handset.clue_screen = if more { self.player.handset.clue_screen + 1 } else { 0 };
                let page = &mut self.player.handset.page;
                *page = match *page {
                    PhonePage::Clues if more => PhonePage::Clues,
                    PhonePage::Map => PhonePage::Notes,
                    PhonePage::Notes if has_clues => PhonePage::Clues,
                    _ => PhonePage::Map,
                };
                self.sting(S_FLASHLIGHT, -14.0)
            }
            if c.light_pressed {
                self.player.handset.relight = true;
            }
            if c.light_pressed || c.throw_pressed || shoots {
                self.put_phone_away()
            }
            // The other hand does for a door.
            if c.use_pressed && !matches!(self.target(), None | Some(Target::Door(_))) {
                self.put_phone_away()
            }
            c.light_pressed = false;
            c.fire_pressed = shoots;
        }
        let hand = &mut self.player.handset;
        let was = hand.raise;
        hand.raise = if hand.is_out {
            move_toward(was, 1.0, delta / TAKE_OUT_SECONDS)
        } else {
            move_toward(was, 0.0, delta / PUT_AWAY_SECONDS)
        };
        if was > 0.0 && hand.raise <= 0.0 && std::mem::take(&mut hand.relight) && !self.player.battery.is_on {
            // Hidden, or getting there, the light would only give the player away.
            if self.player.spot.is_none() && self.player.passage.is_none() {
                self.press_flashlight()
            }
        }
        c
    }
}
