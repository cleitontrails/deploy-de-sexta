//! The password of the player's own computer: four pieces, one with each colleague, typed on the
//! keyboard while the floor goes on.

use crate::prelude::*;

pub const PASSWORD_LETTERS: usize = 8;
/// After a wrong one, until it takes letters again.
const WRONG_SECONDS: f32 = 1.2;
/// Who has each piece, in the order they are typed.
pub const PIECE_ORDER: [Who; 4] = [Who::Deploy, Who::Expenses, Who::Meeting, Who::Contract];

const ERASE: u8 = 8;
/// The key that opened the screen writes nothing until it is up for this long: held down, the system
/// repeats it, and the last one may come late.
const KEY_UP_SECONDS: f32 = 0.1;

/// The letters typed since the last step, and what was erased between them. More than these at once are nobody's fingers.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Typed([u8; 8]);

impl Typed {
    #[cfg(test)]
    pub const NONE: Typed = Typed([0; 8]);

    /// Letters and digits only, as capitals.
    pub fn push(&mut self, letter: char) {
        if letter.is_ascii_alphanumeric() {
            self.put(letter.to_ascii_uppercase() as u8)
        }
    }

    pub fn erase(&mut self) {
        self.put(ERASE)
    }

    fn put(&mut self, key: u8) {
        if let Some(free) = self.0.iter_mut().find(|place| **place == 0) {
            *free = key
        }
    }

    /// In the order they were pressed: None erases.
    pub fn keys(self) -> impl Iterator<Item = Option<char>> {
        self.0.into_iter().take_while(|key| *key != 0).map(|key| (key != ERASE).then_some(char::from(key)))
    }

    pub fn and(mut self, later: Typed) -> Typed {
        later.0.into_iter().take_while(|key| *key != 0).for_each(|key| self.put(key));
        self
    }
}

#[derive(Default)]
pub struct Login {
    pub is_open: bool,
    pub typed: String,
    /// While the key that opened it is down, and a little after.
    opening_left: f32,
    /// The key that crouches is also a letter: while it is down for that, it does not crouch.
    is_c_written: bool,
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
        self.login.opening_left = KEY_UP_SECONDS;
        self.login.is_c_written = false;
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
    /// notes and the click that turns its page. Whoever is low stays low, with the hands free to type.
    /// Returns what is left to do.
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
        self.login.opening_left = if c.use_held { self.login.opening_left } else { self.login.opening_left - delta };
        if self.login.wrong_left <= 0.0 {
            self.write_password(c)
        }
        let is_low = self.player.crouching;
        self.login.is_c_written =
            c.crouch && (self.login.is_c_written || (!is_low && c.typed.keys().any(|key| key == Some('C'))));
        Controls {
            phone_pressed: c.phone_pressed,
            fire_pressed: c.fire_pressed && self.player.handset.is_in_hand(),
            crouch: is_low || (c.crouch && !self.login.is_c_written),
            ..Controls::default()
        }
    }

    fn write_password(&mut self, c: Controls) {
        let at = TERMINAL.point(Vec3::Y);
        let mut has_changed = false;
        for key in c.typed.keys() {
            match key {
                Some('E') if self.login.opening_left > 0.0 => {}
                Some(letter) if self.login.typed.len() < PASSWORD_LETTERS => {
                    self.login.typed.push(letter);
                    has_changed = true
                }
                Some(_) => {}
                None => has_changed |= self.login.typed.pop().is_some(),
            }
        }
        if has_changed {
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
