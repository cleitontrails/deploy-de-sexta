//! The password of the player's own computer: four pieces, one with each colleague, typed on the
//! keyboard while the floor goes on.

use crate::prelude::*;

pub const PASSWORD_LETTERS: usize = 8;
/// After a wrong one, until it takes letters again.
const WRONG_SECONDS: f32 = 1.2;
/// Who has each piece, in the order they are typed.
pub const PIECE_ORDER: [Who; 4] = [Who::Deploy, Who::Expenses, Who::Meeting, Who::Contract];

/// The letters typed since the last step. More than these at once are nobody's fingers.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Typed([u8; 8]);

impl Typed {
    #[cfg(test)]
    pub const NONE: Typed = Typed([0; 8]);

    /// Letters and digits only, as capitals.
    pub fn push(&mut self, letter: char) {
        if letter.is_ascii_alphanumeric()
            && let Some(free) = self.0.iter_mut().find(|place| **place == 0)
        {
            *free = letter.to_ascii_uppercase() as u8
        }
    }

    pub fn letters(self) -> impl Iterator<Item = char> {
        self.0.into_iter().take_while(|letter| *letter != 0).map(char::from)
    }

    pub fn and(mut self, later: Typed) -> Typed {
        later.letters().for_each(|letter| self.push(letter));
        self
    }
}

#[derive(Default)]
pub struct Login {
    pub is_open: bool,
    pub typed: String,
    /// The key that opened it is still down, and must not write.
    is_opening: bool,
    /// Accepted: the rollback can begin.
    pub unlocked: bool,
    /// Seconds left of the refusal.
    pub wrong_left: f32,
}

impl Office {
    /// The pieces the player already heard, in the order they are typed.
    pub fn known_pieces(&self) -> [Option<&str>; 4] {
        std::array::from_fn(|i| self.speech.told[PIECE_ORDER[i].index()].then_some(self.speech.password[i].as_str()))
    }

    pub fn open_login(&mut self) {
        self.login.is_open = true;
        self.login.is_opening = true;
        self.login.typed.clear();
        self.login.wrong_left = 0.0;
        self.player.velocity = Vec3::ZERO;
        self.player.running = false;
        self.player.handset.page = PhonePage::Notes;
        self.put_phone_away();
        self.sound(S_KEY, TERMINAL.point(Vec3::Y), 0.0)
    }

    pub fn close_login(&mut self) {
        self.login.is_open = false
    }

    /// With the screen open the keyboard writes on it, except for the one that brings the phone with the
    /// notes. Returns what is left to do.
    pub fn tick_login(&mut self, delta: f32, c: Controls) -> Controls {
        if !self.login.is_open {
            return c;
        }
        // Leans over the keyboard.
        let to = TERMINAL.point(v3(0.0, 1.1, -0.1)).sub(self.eye());
        let near = 1.0 - (-9.0 * delta).exp();
        self.player.yaw += angle_difference(self.player.yaw, yaw_of(to)) * near;
        self.player.pitch += (to.y.atan2(to.x.hypot(to.z)) - self.player.pitch) * near;
        self.login.wrong_left = (self.login.wrong_left - delta).max(0.0);
        self.login.is_opening &= c.use_held;
        if self.login.wrong_left <= 0.0 && !self.login.is_opening {
            self.write_password(c)
        }
        Controls { phone_pressed: c.phone_pressed, ..Controls::default() }
    }

    fn write_password(&mut self, c: Controls) {
        let at = TERMINAL.point(Vec3::Y);
        let before = self.login.typed.len();
        for letter in c.typed.letters().take(PASSWORD_LETTERS - before) {
            self.login.typed.push(letter)
        }
        if c.erase_pressed {
            self.login.typed.pop();
        }
        if self.login.typed.len() != before {
            self.sound(S_KEY, at, 0.0)
        }
        if !c.enter_pressed || self.login.typed.is_empty() {
            return;
        }
        if self.login.typed == self.speech.password.concat() {
            self.login.unlocked = true;
            self.close_login();
            self.put_phone_away();
            self.sound(S_TOTEM_STEP, at, -6.0);
            self.notice("Senha aceita. Segure [E] para voltar a versão.");
            return;
        }
        self.login.typed.clear();
        self.login.wrong_left = WRONG_SECONDS;
        self.sound(S_DENIED_NEAR, at, 4.0);
        self.make_noise(TERMINAL.at, self.tuning.wrong_password_noise);
        if !self.is_hunted() {
            self.cut_in(Speaker::Leo, LEO_AT_THE_PC, &[1])
        }
    }

    /// At once and from anywhere, for the pictures and the tests.
    pub fn finish_rollback(&mut self) {
        self.login.unlocked = true;
        self.hold_terminal(f32::MAX)
    }

    /// The next key of somebody who knows the password, for the players that play by themselves.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn next_key(&self) -> Controls {
        let mut c = Controls::default();
        match self.speech.password.concat().chars().nth(self.login.typed.len()) {
            Some(letter) => c.typed.push(letter),
            None => c.enter_pressed = true,
        }
        c
    }
}
