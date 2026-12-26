//! The screen of the phone: the map and the notes, painted on a texture of its own and then laid over the
//! phone the player holds.

use super::interface::{Anchor, Interface, ink};
use super::rl::{self, Rect, RenderTexture};
use crate::prelude::*;

const WIDTH: f32 = PHONE_SCREEN.0;
const HEIGHT: f32 = PHONE_SCREEN.1;
/// The screen comes on when it is already turned to the face.
const LIT_FROM: f32 = 0.5;
pub const HINT_TOP: f32 = 188.0;
const NOTES_TOP: f32 = 15.0;
const NOTE_WIDTH: f32 = WIDTH - 8.0;
const NOTE_GAP: f32 = 5.0;

/// In whole pixels, with the steps.
pub fn phone_sway(p: &Player) -> (f32, f32) {
    let pace = (p.velocity.length() / p.tuning.walk_speed).min(1.0);
    ((p.bob.sin() * 2.0 * pace).round(), (-(p.bob.sin().abs()) * 2.0 * pace).round())
}

/// The clock of the phone: the match begins at six in the evening.
pub fn phone_clock(elapsed: f32) -> String {
    let minutes = (elapsed / 60.0) as usize;
    format!("{}:{:02}", 18 + minutes / 60, minutes % 60)
}

impl Interface {
    /// Before anything else is drawn in the picture.
    pub fn paint_phone(&self, target: RenderTexture, h: &Hud, o: &Office) {
        rl::begin_texture(target);
        let scale = target.texture.width as f32 / WIDTH;
        rl::scale_drawing(scale, scale, 1.0);
        self.fill(0.0, 0.0, WIDTH, HEIGHT, ink(0.06, 0.08, 0.1, 1.0));
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.66, 0.68, 1.0);
        let page = o.player.handset.page;
        match page {
            PhonePage::Map => self.paint_map(o),
            PhonePage::Notes => self.paint_notes(o),
        }
        self.fill(0.0, 0.0, WIDTH, 12.0, ink(0.1, 0.16, 0.2, 1.0));
        self.text(&phone_clock(o.elapsed), 3.0, 0.0, 0.0, Anchor::Left, 1.0, grey);
        let (name, other) = if page == PhonePage::Map { ("Mapa", "notas") } else { ("Notas", "mapa") };
        self.text(name, WIDTH - 20.0, 0.0, 0.0, Anchor::Middle, 1.0, pale);
        self.fill(0.0, HINT_TOP, WIDTH, HEIGHT - HINT_TOP, ink(0.1, 0.16, 0.2, 1.0));
        self.text(&format!("Clique: {other}"), WIDTH * 0.5, HINT_TOP - 1.0, 0.0, Anchor::Middle, 1.0, grey);
        if h.message_left > 0.0 && page == PhonePage::Notes {
            let (top, text) = message_under_notes(&self.font, h, o);
            self.fill(0.0, top, WIDTH, HINT_TOP - top, ink(0.35, 0.6, 0.68, 1.0));
            self.fill(0.0, top + 1.0, WIDTH, HINT_TOP - top - 1.0, ink(0.13, 0.19, 0.24, 1.0));
            self.text(&text, 4.0, top + 1.0, NOTE_WIDTH, Anchor::Left, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        } else if h.message_left > 0.0 {
            self.fill(3.0, 14.0, WIDTH - 6.0, 112.0, ink(0.35, 0.6, 0.68, 1.0));
            self.fill(4.0, 15.0, WIDTH - 8.0, 110.0, ink(0.13, 0.19, 0.24, 1.0));
            self.text(&h.sender, 7.0, 16.0, WIDTH - 14.0, Anchor::Left, 1.0, ink(0.55, 0.85, 0.95, 1.0));
            self.text(&h.message, 7.0, 29.0, WIDTH - 14.0, Anchor::Left, 1.0, pale);
        }
        rl::end_texture();
    }

    fn paint_notes(&self, o: &Office) {
        let cold = ink(0.55, 0.85, 0.95, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let mut y = NOTES_TOP;
        for (heading, text) in notes(o) {
            y += self.text(&heading, 4.0, y, NOTE_WIDTH, Anchor::Left, 1.0, cold);
            y += self.text(&text, 4.0, y, NOTE_WIDTH, Anchor::Left, 1.0, pale) + NOTE_GAP;
        }
    }

    /// Lays the painted screen over the phone in the hand.
    pub fn lay_phone_screen(&self, painted: RenderTexture, p: &Player) {
        let raise = p.handset.raise;
        if raise <= LIT_FROM {
            return;
        }
        let light = ((raise - LIT_FROM) / 0.25).min(1.0);
        let tint = ink(light, light, light, 1.0);
        let sway = phone_sway(p);
        if raise >= 1.0 {
            // Pixel for pixel. What is painted in a texture is upside down.
            let whole = painted.texture;
            let from = Rect { x: 0.0, y: 0.0, width: whole.width as f32, height: -whole.height as f32 };
            let corner = phone_corner(self.frame);
            let to = Rect { x: corner.0 + sway.0, y: corner.1 - sway.1, width: WIDTH, height: HEIGHT };
            rl::draw_texture(painted.texture, from, to, tint);
            return;
        }
        let pose = phone_pose(self.frame, raise, sway);
        let corner = |u: f32, v: f32| {
            let at = v3((u - 0.5) * WIDTH * PHONE_PIXEL, (0.5 - v) * HEIGHT * PHONE_PIXEL, 0.0);
            on_picture(self.frame, pose.transform_point3(at))
        };
        // In small pieces, because each one is flat to the video card.
        let (columns, rows) = (6, 10);
        for row in 0..rows {
            for column in 0..columns {
                let part = |c: usize, r: usize| (c as f32 / columns as f32, r as f32 / rows as f32);
                let uv = [part(column, row), part(column, row + 1), part(column + 1, row + 1), part(column + 1, row)];
                let at = uv.map(|(u, v)| corner(u, v));
                if let [Some(a), Some(b), Some(c), Some(d)] = at {
                    rl::draw_warped(painted.texture, uv.map(|(u, v)| (u, 1.0 - v)), [a, b, c, d], tint)
                }
            }
        }
    }
}

/// Where the last note ends.
pub fn notes_bottom(font: &Font, o: &Office) -> f32 {
    let tall = |text: &str| font.layout(text, NOTE_WIDTH, false).height;
    notes(o).iter().fold(NOTES_TOP, |y, (heading, text)| y + tall(heading) + tall(text) + NOTE_GAP) - NOTE_GAP
}

/// A message never covers the notes: where it begins under them, and the text. What does not fit there
/// only tells who it is from, and is read on the other page.
pub fn message_under_notes(font: &Font, h: &Hud, o: &Office) -> (f32, String) {
    let top = |text: &str| HINT_TOP - 2.0 - font.layout(text, NOTE_WIDTH, false).height;
    let whole = format!("{}: {}", h.sender, h.message);
    let text = if top(&whole) >= notes_bottom(font, o) { whole } else { format!("Msg: {}", h.sender) };
    (top(&text), text)
}

/// What the player wrote down: the heading and the text of each note.
pub fn notes(o: &Office) -> Vec<(String, String)> {
    let mut all = vec![("Agora".to_string(), o.objective())];
    let known = o.known_pieces();
    if known.iter().any(Option::is_some) && !o.sabotage.is_done(Job::Network) {
        let lines = PIECE_ORDER.iter().zip(known).map(|(who, piece)| format!("{}: {}", who.name(), piece.unwrap_or("?")));
        all.push(("Senha do meu PC".to_string(), lines.collect::<Vec<_>>().join("\n")))
    }
    all
}
