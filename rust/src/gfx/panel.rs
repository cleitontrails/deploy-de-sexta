//! Os papéis lidos de perto e a ligação dos cabos, que o celular também mostra. O painel aberto está em
//! `gfx/close_up.rs`.

use super::interface::{Anchor, Interface, ink};
use super::rl::Color;
use super::scrap::{Said, Scrap};
use crate::prelude::*;

const CABLE_NAMES: [&str; CABLES] = ["vermelho", "amarelo", "azul", "branco"];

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

    /// O desenho dos cabos no celular: nome e cor de cada cabo, e o fio até o número da porta.
    pub fn draw_cable_map(&self, s: &Solutions, x: f32, y: f32, width: f32, row: f32) {
        let (swatch, port) = (x + 52.0, x + width - 16.0);
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        for i in 0..CABLES {
            let at = y + row * i as f32;
            self.text(CABLE_NAMES[i], x, at, 0.0, Anchor::Left, 1.0, pale);
            self.fill(swatch, at + 2.0, 12.0, 8.0, cable_color(i));
            self.frame_of(port, at, 14.0, 12.0, pale);
            self.text(&(i + 1).to_string(), port + 7.0, at, 0.0, Anchor::Middle, 1.0, pale);
        }
        for i in 0..CABLES {
            let to = y + row * s.cables[i] as f32 + 6.0;
            self.wire((swatch + 12.0, y + row * i as f32 + 6.0), (port, to), cable_color(i))
        }
    }

    /// Um papel lido, diante dos olhos.
    pub(super) fn draw_clue(&self, o: &Office, clue: Clue) {
        let yellow = clue == Clue::PostIt;
        let (title, lines) = clue_text(clue, &o.puzzles.solutions);
        let mut said = vec![Said::Title(title.to_string())];
        if clue == Clue::Diagram {
            said.push(Said::Cables(o.puzzles.solutions.cables))
        }
        said.extend(lines.into_iter().map(Said::of));
        let (width, height) = if yellow { (150.0, 150.0) } else { (164.0, 190.0) };
        self.draw_scrap(Scrap { width, height, yellow, said }, 160.0, 10.0);
        let out = "[E] ou Esc: guardar";
        self.text(out, 160.0, 205.0, 0.0, Anchor::Middle, 1.0, ink(0.7, 0.68, 0.6, 1.0));
    }
}
