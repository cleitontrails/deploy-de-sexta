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
            PhonePage::Clues => self.paint_clues(o),
        }
        self.fill(0.0, 0.0, WIDTH, 12.0, ink(0.1, 0.16, 0.2, 1.0));
        self.text(&phone_clock(o.elapsed), 3.0, 0.0, 0.0, Anchor::Left, 1.0, grey);
        let (name, other) = match page {
            PhonePage::Map => ("Mapa", "notas"),
            PhonePage::Notes if o.has_clue_page() => ("Notas", "pistas"),
            PhonePage::Notes => ("Notas", "mapa"),
            PhonePage::Clues if o.player.handset.clue_screen + 1 < clue_screens(o) => ("Pistas", "mais"),
            PhonePage::Clues => ("Pistas", "mapa"),
        };
        self.text(name, WIDTH - 20.0, 0.0, 0.0, Anchor::Middle, 1.0, pale);
        self.fill(0.0, HINT_TOP, WIDTH, HEIGHT - HINT_TOP, ink(0.1, 0.16, 0.2, 1.0));
        self.text(&format!("Espaço: {other}"), WIDTH * 0.5, HINT_TOP - 1.0, 0.0, Anchor::Middle, 1.0, grey);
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

    /// O que se procura e o que se leu: cada senha e a ordem com os buracos do que falta.
    fn paint_clues(&self, o: &Office) {
        let cold = ink(0.55, 0.85, 0.95, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let gold = ink(1.0, 0.8, 0.3, 1.0);
        let all = clue_notes(o);
        let screen = o.player.handset.clue_screen.min(clue_screens(o) - 1);
        let mut y = NOTES_TOP;
        let mut said = "";
        for (heading, text) in all.iter().skip(screen * CLUES_PER_SCREEN).take(CLUES_PER_SCREEN) {
            let looking = heading == "A procurar";
            if said != heading {
                y += self.text(heading, 4.0, y, NOTE_WIDTH, Anchor::Left, 1.0, if looking { gold } else { cold });
                said = heading;
            }
            y += self.text(text, 4.0, y, NOTE_WIDTH, Anchor::Left, 1.0, pale) + NOTE_GAP;
        }
        if o.puzzles.has_read(Clue::Diagram) && screen + 1 == clue_screens(o) && y < HINT_TOP - 56.0 {
            y += self.text("Cabos", 4.0, y, NOTE_WIDTH, Anchor::Left, 1.0, cold);
            self.draw_diagram(&o.puzzles.solutions, 8.0, y + 2.0, NOTE_WIDTH - 8.0, 11.0);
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

/// How many read messages the notes show.
const KEPT_MESSAGES: usize = 3;

/// What the player wrote down: the heading and the text of each note.
pub fn notes(o: &Office) -> Vec<(String, String)> {
    let mut all = vec![("Agora".to_string(), o.objective())];
    // The last messages read, the newest first: as many as fit under the objective.
    for (sender, text) in o.speech.read.iter().rev().take(KEPT_MESSAGES) {
        all.push((sender.clone(), text.clone()))
    }
    all
}

/// Quantas entradas cabem numa tela da página de pistas.
const CLUES_PER_SCREEN: usize = 3;

/// As entradas da página de pistas, sem o desenho dos cabos: o que se procura, o que já se sabe e o
/// que foi lido.
pub fn clue_notes(o: &Office) -> Vec<(String, String)> {
    let p = &o.puzzles;
    let mut all: Vec<(String, String)> =
        o.marks().iter().map(|(clue, _)| ("A procurar".to_string(), o.clue_place(*clue).hint.to_string())).collect();
    let digit = |clue, d: u8| if p.has_read(clue) { d.to_string() } else { "_".to_string() };
    if p.has_read(Clue::MailStart) || p.has_read(Clue::MailEnd) {
        let word = |i: usize| digit(if i < 2 { Clue::MailStart } else { Clue::MailEnd }, p.solutions.terminal[i]);
        all.push(("Senha do ponto".to_string(), [0, 1, 2, 3].map(word).join(" ")))
    }
    if p.has_read(Clue::PostIt) {
        all.push(("Senha do telão".to_string(), p.solutions.keypad.map(|d| d.to_string()).join(" ")))
    }
    let pieces = [Clue::Order1, Clue::Order2, Clue::Order3];
    if pieces.iter().any(|clue| p.has_read(*clue)) {
        let lever = |i: usize| digit(pieces[i / 2], p.solutions.breakers[i] + 1);
        all.push(("Ordem das alavancas".to_string(), [0, 1, 2, 3, 4, 5].map(lever).join(" ")))
    }
    let read: Vec<&str> = CLUES.into_iter().filter(|clue| p.has_read(*clue)).map(Clue::name).collect();
    if !read.is_empty() {
        all.push(("Lidos".to_string(), read.join("; ")))
    }
    all
}

/// Em quantas telas a página de pistas se divide.
pub fn clue_screens(o: &Office) -> usize {
    clue_notes(o).len().div_ceil(CLUES_PER_SCREEN).max(1)
}
