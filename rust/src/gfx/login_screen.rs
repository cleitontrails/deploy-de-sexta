//! The screen of the player's computer while the password is typed. On the left, so that the phone with
//! the notes fits beside it.

use super::interface::{Anchor, Interface, ink};
use crate::prelude::*;

const LEFT: f32 = 8.0;
const TOP: f32 = 58.0;
const WIDTH: f32 = 170.0;
const HEIGHT: f32 = 106.0;
const BOX: f32 = 15.0;

/// The left of the box of each letter: in pairs, as the pieces come.
pub fn letter_left(i: usize) -> f32 {
    LEFT + 12.0 + (BOX + 2.0) * i as f32 + 4.0 * (i / 2) as f32
}

impl Interface {
    pub fn draw_login(&self, o: &Office) {
        let login = &o.login;
        let pale = ink(0.86, 0.9, 0.92, 1.0);
        let grey = ink(0.55, 0.63, 0.68, 1.0);
        self.fill(LEFT - 3.0, TOP - 3.0, WIDTH + 6.0, HEIGHT + 6.0, ink(0.03, 0.03, 0.04, 1.0));
        self.fill(LEFT, TOP, WIDTH, HEIGHT, ink(0.06, 0.13, 0.2, 1.0));
        self.fill(LEFT, TOP, WIDTH, 14.0, ink(0.12, 0.3, 0.45, 1.0));
        let middle = LEFT + WIDTH * 0.5;
        self.text(&format!("{}: acesso", names().deploy_system), middle, TOP + 1.0, 0.0, Anchor::Middle, 1.0, pale);
        self.text("Usuário: leo   Senha:", LEFT + 12.0, TOP + 18.0, 0.0, Anchor::Left, 1.0, grey);
        let wrong = login.wrong_left > 0.0;
        let mut typed = login.typed.chars();
        for i in 0..PASSWORD_LETTERS {
            let (x, y) = (letter_left(i), TOP + 34.0);
            let is_next = i == login.typed.len() && !wrong && (o.elapsed * 2.0) as usize % 2 == 0;
            let frame = if wrong {
                ink(0.85, 0.25, 0.2, 1.0)
            } else if is_next {
                ink(0.75, 0.9, 1.0, 1.0)
            } else {
                ink(0.25, 0.42, 0.55, 1.0)
            };
            self.fill(x, y, BOX, BOX + 3.0, frame);
            self.fill(x + 1.0, y + 1.0, BOX - 2.0, BOX + 1.0, ink(0.02, 0.05, 0.08, 1.0));
            if let Some(letter) = typed.next() {
                self.text(&letter.to_string(), x + BOX * 0.5, y + 3.0, 0.0, Anchor::Middle, 1.0, pale);
            }
        }
        let missing = o.known_pieces().iter().filter(|piece| piece.is_none()).count();
        let (text, color) = if wrong {
            ("Senha errada.".to_string(), ink(1.0, 0.4, 0.3, 1.0))
        } else if missing > 0 {
            (line_of(OBJECTIVES, 3).to_string(), ink(1.0, 0.8, 0.4, 1.0))
        } else {
            ("Os pedaços estão no celular.".to_string(), grey)
        };
        self.text(&text, middle, TOP + 57.0, WIDTH - 8.0, Anchor::Middle, 1.0, color);
        self.text("Enter confirma   Tab celular\nEsc sai", middle, TOP + 81.0, 0.0, Anchor::Middle, 1.0, grey);
    }
}
