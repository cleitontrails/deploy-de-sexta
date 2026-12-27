//! O painel em close: as quatro peles das sabotagens. Os objetos que se leem estão em
//! `sheets.rs`. Desenhado no miolo de 320 por 240,
//! por cima do jogo, que continua.

use super::interface::{Anchor, Interface, ink};
use super::rl::Color;
use crate::prelude::*;

const LEFT: f32 = 52.0;
const TOP: f32 = 22.0;
const WIDE: f32 = 216.0;
const TALL: f32 = 164.0;
const MIDDLE: f32 = LEFT + WIDE * 0.5;
/// Com a pista ao lado, o painel chega para a esquerda e o cartão fica à direita dele.
pub const PANEL_ASIDE: f32 = 8.0 - LEFT;
const CARD_LEFT: f32 = LEFT + PANEL_ASIDE + WIDE + 4.0;
const CARD_WIDTH: f32 = 316.0 - CARD_LEFT;

fn cable_color(cable: usize) -> Color {
    [ink(0.86, 0.22, 0.17, 1.0), ink(0.95, 0.78, 0.2, 1.0), ink(0.25, 0.5, 0.95, 1.0), ink(0.9, 0.9, 0.86, 1.0)][cable]
}

impl Interface {
    fn frame_of(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        self.fill(x, y, width, 1.0, color);
        self.fill(x, y + height - 1.0, width, 1.0, color);
        self.fill(x, y, 1.0, height, color);
        self.fill(x + width - 1.0, y, 1.0, height, color)
    }

    /// Um fio entre dois pontos, em quadradinhos.
    fn wire(&self, (x, y): (f32, f32), (to_x, to_y): (f32, f32), color: Color) {
        let steps = (to_x - x).abs().max((to_y - y).abs()).ceil().max(1.0);
        for i in 0..=steps as usize {
            let t = i as f32 / steps;
            self.fill((x + (to_x - x) * t).floor() - 1.0, (y + (to_y - y) * t).floor() - 1.0, 2.0, 2.0, color)
        }
    }

    /// Ao lado do painel aberto, o que se leu sobre ele.
    pub fn draw_clue_card(&self, card: &Entry) {
        let (x, width) = (CARD_LEFT, CARD_WIDTH);
        let gold = ink(1.0, 0.8, 0.3, 1.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        self.fill(x, TOP, width, TALL, ink(0.04, 0.07, 0.08, 0.97));
        self.frame_of(x, TOP, width, TALL, gold);
        let middle = x + width * 0.5;
        let mut y = TOP + 5.0;
        y += self.text(&card.heading, middle, y, width - 8.0, Anchor::Middle, 1.0, gold) + 8.0;
        self.text(&card.text, middle, y, width - 6.0, Anchor::Middle, 1.0, pale);
    }

    pub fn draw_panel(&self, o: &Office) {
        let Some(panel) = o.panel else {
            return;
        };
        match panel {
            Panel::Clue(clue) => self.draw_clue(o, clue),
            Panel::Job(job) => self.draw_job(o, job),
        }
    }

    fn draw_job(&self, o: &Office, job: Job) {
        let p = &o.puzzles;
        let (back, edge, pale, title, keys) = match job {
            Job::Mail => (
                ink(0.02, 0.06, 0.03, 0.97),
                ink(0.2, 0.55, 0.3, 1.0),
                ink(0.55, 0.95, 0.6, 1.0),
                "PONTO E E-MAIL",
                "Cima/baixo: dígito  Lados: casa  E: enviar",
            ),
            Job::Network => (
                ink(0.12, 0.13, 0.14, 0.97),
                ink(0.35, 0.38, 0.4, 1.0),
                ink(0.86, 0.86, 0.8, 1.0),
                "PAINEL DE REDE",
                "Setas: escolher  E: pegar e ligar",
            ),
            Job::Power => (
                ink(0.2, 0.18, 0.13, 0.97),
                ink(0.75, 0.55, 0.12, 1.0),
                ink(0.92, 0.88, 0.74, 1.0),
                "QUADRO GERAL",
                "Lados: escolher  E: subir",
            ),
            Job::Screen => (
                ink(0.1, 0.1, 0.13, 0.97),
                ink(0.4, 0.42, 0.5, 1.0),
                ink(0.86, 0.86, 0.9, 1.0),
                "TELÃO",
                "Setas: escolher  E: apertar",
            ),
        };
        let alarm = o.panel_alarm > 0.0;
        let red = ink(0.95, 0.25, 0.2, 1.0);
        let gold = ink(1.0, 0.92, 0.6, 1.0);
        self.fill(LEFT, TOP, WIDE, TALL, back);
        self.frame_of(LEFT, TOP, WIDE, TALL, if alarm { red } else { edge });
        self.frame_of(LEFT + 1.0, TOP + 1.0, WIDE - 2.0, TALL - 2.0, if alarm { red } else { edge });
        self.text(title, MIDDLE, TOP + 5.0, 0.0, Anchor::Middle, 1.0, pale);
        if o.briefing {
            self.draw_briefing(o, job, pale, gold)
        } else {
            match job {
                Job::Mail => self.draw_terminal(p, pale, gold),
                Job::Network => self.draw_cables(p, pale, gold),
                Job::Power => self.draw_levers(p, pale, gold),
                Job::Screen => self.draw_keypad(p, pale, gold),
            }
            if alarm {
                self.text("ERRADO", MIDDLE, TOP + TALL - 34.0, 0.0, Anchor::Middle, 1.0, red);
            }
        }
        let keys = if o.briefing { "E: ir procurar  Setas: tentar" } else { keys };
        let small = ink(0.6, 0.6, 0.56, 1.0);
        self.text(keys, MIDDLE, TOP + TALL - 13.0, 0.0, Anchor::Middle, 1.0, small);
        self.text("Esc", LEFT + WIDE - 12.0, TOP + 5.0, 0.0, Anchor::Middle, 1.0, small);
    }

    /// O que ele pede, a quem ainda não sabe a resposta.
    fn draw_briefing(&self, o: &Office, job: Job, pale: Color, gold: Color) {
        let (title, hints) = o.briefing_text(job);
        let mut y = TOP + 22.0;
        y += self.text(&title, MIDDLE, y, WIDE - 12.0, Anchor::Middle, 1.0, gold) + 6.0;
        for hint in hints {
            self.fill(LEFT + 8.0, y + 4.0, 3.0, 3.0, gold);
            y += self.text(hint, LEFT + 16.0, y, WIDE - 26.0, Anchor::Left, 1.0, pale) + 5.0;
        }
        self.text("Errar aqui faz barulho.", MIDDLE, TOP + TALL - 28.0, 0.0, Anchor::Middle, 1.0, gold);
    }

    fn draw_terminal(&self, p: &Puzzles, pale: Color, gold: Color) {
        self.text("> acesso de gestor", LEFT + 14.0, TOP + 24.0, 0.0, Anchor::Left, 1.0, pale);
        self.text("> senha:", LEFT + 14.0, TOP + 36.0, 0.0, Anchor::Left, 1.0, pale);
        for i in 0..CODE {
            let x = 100.0 + 32.0 * i as f32;
            let chosen = p.cursor % CODE == i;
            self.frame_of(x, TOP + 62.0, 24.0, 34.0, if chosen { gold } else { pale });
            let digit = p.terminal[i].to_string();
            self.text(&digit, x + 12.0, TOP + 68.0, 0.0, Anchor::Middle, 2.0, if chosen { gold } else { pale });
            if chosen {
                self.text("+", x + 12.0, TOP + 48.0, 0.0, Anchor::Middle, 1.0, gold);
                self.text("-", x + 12.0, TOP + 98.0, 0.0, Anchor::Middle, 1.0, gold);
            }
        }
    }

    fn draw_cables(&self, p: &Puzzles, pale: Color, gold: Color) {
        let row = |i: usize| TOP + 28.0 + 23.0 * i as f32;
        let (from, to) = (LEFT + 84.0, LEFT + 164.0);
        for i in 0..CABLES {
            let y = row(i);
            self.fill(from - 14.0, y, 14.0, 10.0, cable_color(i));
            self.text(CABLE_NAMES[i], LEFT + 8.0, y - 1.0, 0.0, Anchor::Left, 1.0, pale);
            // A porta.
            self.fill(to, y - 2.0, 16.0, 14.0, ink(0.02, 0.02, 0.02, 1.0));
            self.frame_of(to, y - 2.0, 16.0, 14.0, pale);
            self.text(&(i + 1).to_string(), to + 26.0, y - 1.0, 0.0, Anchor::Middle, 1.0, pale);
            let held = p.holding == Some(i);
            if let Some(port) = p.cables[i] {
                self.wire((from, y + 5.0), (to, row(port as usize) + 5.0), cable_color(i))
            } else if held {
                let port = p.cursor % CABLES;
                self.wire((from, y + 5.0), (to - 8.0, row(port) + 5.0), cable_color(i))
            }
            if held {
                self.frame_of(from - 17.0, y - 3.0, 20.0, 16.0, gold);
            }
        }
        match p.holding {
            None => self.frame_of(from - 17.0, row(p.cursor % CABLES) - 3.0, 20.0, 16.0, gold),
            Some(_) => self.frame_of(to - 3.0, row(p.cursor % CABLES) - 5.0, 22.0, 20.0, gold),
        }
    }

    fn draw_levers(&self, p: &Puzzles, pale: Color, gold: Color) {
        for i in 0..LEVERS {
            let x = LEFT + 14.0 + 33.0 * i as f32;
            let up = p.is_up(i);
            self.fill(x + 8.0, TOP + 46.0, 8.0, 54.0, ink(0.04, 0.04, 0.04, 1.0));
            let knob = if up { TOP + 44.0 } else { TOP + 88.0 };
            self.fill(x + 2.0, knob, 20.0, 14.0, ink(0.7, 0.12, 0.1, 1.0));
            self.fill(x + 2.0, knob, 20.0, 3.0, ink(0.95, 0.4, 0.35, 1.0));
            // A lâmpada de cima acende com a alavanca.
            let lamp = if up { ink(0.35, 1.0, 0.45, 1.0) } else { ink(0.15, 0.2, 0.15, 1.0) };
            self.fill(x + 9.0, TOP + 28.0, 6.0, 6.0, lamp);
            let chosen = p.cursor % LEVERS == i;
            if chosen {
                self.frame_of(x - 2.0, TOP + 40.0, 28.0, 66.0, gold);
            }
            let number = (i + 1).to_string();
            self.text(&number, x + 12.0, TOP + 108.0, 0.0, Anchor::Middle, 1.0, if chosen { gold } else { pale });
        }
    }

    fn draw_keypad(&self, p: &Puzzles, pale: Color, gold: Color) {
        self.fill(MIDDLE - 40.0, TOP + 19.0, 80.0, 18.0, ink(0.3, 0.42, 0.3, 1.0));
        let typed: Vec<String> = (0..CODE).map(|i| if i < p.typed_len { p.typed[i].to_string() } else { "_".into() }).collect();
        self.text(&typed.join(" "), MIDDLE, TOP + 21.0, 0.0, Anchor::Middle, 1.0, ink(0.04, 0.1, 0.04, 1.0));
        for (i, key) in KEYPAD.iter().enumerate() {
            let Some(key) = key else { continue };
            let (x, y) = (MIDDLE - 44.0 + 30.0 * (i % 3) as f32, TOP + 42.0 + 20.0 * (i / 3) as f32);
            let chosen = p.cursor % KEYPAD.len() == i;
            self.fill(x, y, 28.0, 18.0, if chosen { ink(0.3, 0.3, 0.36, 1.0) } else { ink(0.18, 0.18, 0.22, 1.0) });
            if chosen {
                self.frame_of(x, y, 28.0, 18.0, gold);
            }
            let label = if *key == ERASE { "<".to_string() } else { key.to_string() };
            self.text(&label, x + 14.0, y + 2.0, 0.0, Anchor::Middle, 1.0, if chosen { gold } else { pale });
        }
    }
}
