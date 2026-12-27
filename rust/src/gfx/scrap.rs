//! Um pedaço de papel escrito à mão: o que se anotou, preso com fita ao lado do painel, ou o papel achado, de perto.

use super::pen::{Face, Leaf, Letters, Tint, shake, tint};
use super::relief::{clouds, in_rows};
use crate::prelude::*;

/// Pontos pintados para cada um do bloco: a letra precisa de mais do que o objeto.
pub const FINE_GRAIN: f32 = 4.0;

const BLUE: Tint = tint(0x21357a, 1.0);
const RED: Tint = tint(0x8f140e, 1.0);
const PENCIL: Tint = tint(0x3a3733, 0.9);
/// As cores dos cabos em caneta; o branco é só o contorno.
const PENS: [u32; CABLES] = [0xb3261a, 0xc99712, 0x2450a8, 0xe9e4d4];
const PEN_NAMES: [&str; CABLES] = ["vermelho", "amarelo", "azul", "branco"];

/// O que vai escrito, de cima para baixo.
#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    Title(String),
    /// Uma senha ou uma ordem: grande, do tamanho que couber.
    Answer(String),
    Text(String),
    /// O que ainda falta achar, a lápis.
    Missing(String),
    /// A porta de cada cabo.
    Cables([u8; CABLES]),
}

impl Said {
    /// Só números e lacunas são a resposta; o resto é recado.
    pub fn of(text: String) -> Said {
        if text.chars().all(|c| c.is_ascii_digit() || " _-".contains(c)) { Said::Answer(text) } else { Said::Text(text) }
    }
}

/// Um papel: o tamanho dele no bloco, a cor e o que diz.
#[derive(Clone, PartialEq, Debug)]
pub struct Scrap {
    pub width: f32,
    pub height: f32,
    pub yellow: bool,
    pub said: Vec<Said>,
}

impl Scrap {
    /// Cada papel com as manchas dele, sempre as mesmas.
    pub fn seed(&self) -> u64 {
        format!("{:?}", self.said).bytes().fold(7, |sum, byte| (sum * 31 + u64::from(byte)) % 9973)
    }
}

/// Quebra um texto em linhas que cabem.
fn lines_of(letters: &Letters, text: &str, size: f32, limit: f32) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for part in text.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && letters.width_of(Face::Hand, &longer, size) > limit {
                all.push(std::mem::replace(&mut line, word.to_string()))
            } else {
                line = longer
            }
        }
        all.push(line)
    }
    all
}

/// A letra à mão não tem todos os sinais: a lacuna vira interrogação, e a barra se escreve por extenso.
pub fn legible(text: &str) -> String {
    text.replace('_', "?").replace('/', " de ")
}

struct Writer<'a> {
    letters: &'a Letters,
    leaf: Leaf,
    dice: Rng,
    left: f32,
    limit: f32,
    y: f32,
    /// Encolhe tudo por igual quando o papel é pequeno para o que há a dizer.
    scale: f32,
}

impl Writer<'_> {
    fn write(&mut self, text: &str, size: f32, color: Tint, centred: bool) {
        let size = size * self.scale * FINE_GRAIN;
        for line in lines_of(self.letters, text, size, self.limit) {
            let wide = self.letters.width_of(Face::Hand, &line, size);
            let x = if centred { self.left + self.limit * 0.5 } else { self.left + wide * 0.5 + shake(&mut self.dice, 3.0) };
            self.leaf.hand(self.letters, &mut self.dice, &line, (x, self.y + size * 0.5), size, color);
            self.y += size * 0.86
        }
    }

    fn cables(&mut self, ports: [u8; CABLES]) {
        let size = 11.0 * self.scale * FINE_GRAIN;
        let row = size * 2.05;
        let (from, to) = (self.left + size * 0.9, self.left + self.limit - size * 0.9);
        let top = self.y + size * 0.9;
        let at = |i: usize| top + row * i as f32;
        for i in 0..CABLES {
            let port = usize::from(ports[i]).min(CABLES - 1);
            let bend = [
                (from + size * 0.5, at(i)),
                (from + (to - from) * 0.5, at(i)),
                (to - (to - from) * 0.2, at(port)),
                (to - size * 0.7, at(port)),
            ];
            let pen = tint(PENS[i], 1.0);
            // O branco não aparece no papel sem o contorno a lápis.
            self.leaf.stroke(&mut self.dice, &bend, 11.0, tint(0x2b2722, 0.85), 0.8);
            self.leaf.stroke(&mut self.dice, &bend, 6.5, pen, 0.8);
            self.leaf.ring(&mut self.dice, (from, at(i)), (size * 0.42, size * 0.42), size * 0.5, tint(0x2b2722, 0.9));
            self.leaf.ring(&mut self.dice, (from, at(i)), (size * 0.3, size * 0.3), size * 0.55, pen);
        }
        for i in 0..CABLES {
            let half = size * 0.62;
            let (x, y) = (to, at(i));
            let corners =
                [(x - half, y - half), (x + half, y - half), (x + half, y + half), (x - half, y + half), (x - half, y - half)];
            self.leaf.stroke(&mut self.dice, &corners, 3.0, PENCIL, 1.0);
            self.leaf.hand(self.letters, &mut self.dice, &(i + 1).to_string(), (x, y), size * 1.15, BLUE);
            let name = PEN_NAMES[i];
            let small = size * 0.85;
            let x = from + size * 0.62 + self.letters.width_of(Face::Hand, name, small) * 0.5;
            self.leaf.hand(self.letters, &mut self.dice, name, (x, y - size * 0.5), small, PENCIL)
        }
        self.y = at(CABLES)
    }

    fn all(&mut self, said: &[Said]) {
        let gap = 5.0 * self.scale * FINE_GRAIN;
        for (i, what) in said.iter().enumerate() {
            match what {
                Said::Title(text) => {
                    self.write(&legible(text), 14.0, BLUE, true);
                    let (y, half) = (self.y + 3.0, self.limit * 0.36);
                    let middle = self.left + self.limit * 0.5;
                    self.leaf.stroke(&mut self.dice, &[(middle - half, y + 2.0), (middle + half, y - 2.0)], 3.0, BLUE, 1.6);
                }
                Said::Answer(text) => {
                    let text = legible(text);
                    let wide = self.letters.width_of(Face::Hand, &text, FINE_GRAIN * self.scale);
                    let size = (self.limit * 0.96 / wide.max(1.0)).min(27.0);
                    self.write(&text, size, RED, true)
                }
                Said::Text(text) => self.write(&legible(text), 12.0, BLUE, true),
                Said::Missing(text) => {
                    if !matches!(said.get(i.wrapping_sub(1)), Some(Said::Missing(_))) {
                        self.write("falta achar:", 12.0, RED, false)
                    }
                    self.write(&format!("- {}", legible(text)), 10.5, PENCIL, false)
                }
                Said::Cables(ports) => self.cables(*ports),
            }
            self.y += gap
        }
    }
}

/// Quanto o texto ocupa até embaixo, nesta escala.
fn written<'a>(letters: &'a Letters, scrap: &Scrap, scale: f32, seed: u64) -> Writer<'a> {
    let (wide, tall) = ((scrap.width * FINE_GRAIN) as usize, (scrap.height * FINE_GRAIN) as usize);
    let margin = 8.0 * FINE_GRAIN;
    let mut w = Writer {
        letters,
        leaf: Leaf::new(wide, tall),
        dice: Rng::seeded(seed),
        left: margin,
        limit: wide as f32 - margin * 2.0,
        y: 17.0 * FINE_GRAIN,
        scale,
    };
    w.all(&scrap.said);
    w
}

/// O papel pronto, com a sombra dele, a beirada rasgada e a fita em cima. Os pontos têm `FINE_GRAIN` por medida.
pub fn paint_scrap(letters: &Letters, scrap: &Scrap, seed: u64) -> (Vec<[u8; 4]>, usize) {
    let mut w = written(letters, scrap, 1.0, seed);
    let most = (scrap.height - 9.0) * FINE_GRAIN;
    for scale in [0.88, 0.78, 0.68, 0.6] {
        if w.y <= most {
            break;
        }
        w = written(letters, scrap, scale, seed)
    }
    let mut leaf = w.leaf;
    leaf.wear(&mut Rng::seeded(seed + 1), leaf.width * leaf.height / 60, 2.2, [0.5, 0.25]);
    let (width, height) = (leaf.width, leaf.height);
    let (across, down) = (width as f32, height as f32);
    let ground = if scrap.yellow { tint(0xc9a63a, 1.0) } else { tint(0xbfb08a, 1.0) };
    let seed = seed as u32;
    let pixel = |i: usize| {
        let over = leaf.pixels[i];
        let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        // A folha está um pouco torta, com a beirada mordida.
        let lean = (y / down - 0.5) * 5.0;
        let bite = |along: f32, side: u32| 5.0 * (clouds(along * 0.05, 3.0, seed + side) - 0.5);
        let (left, right) = (14.0 + lean + bite(y, 1), across - 15.0 + lean + bite(y, 2));
        let (top, foot) = (24.0 + bite(x, 3) + x / across * 5.0, down - 16.0 + bite(x, 4) - x / across * 4.0);
        let inside = (x - left).min(right - x).min(y - top).min(foot - y);
        let cover = (inside + 0.5).clamp(0.0, 1.0);
        let shadow =
            0.55 * ((x - left - 6.0).min(right + 9.0 - x).min(y - top - 6.0).min(foot + 10.0 - y) / 9.0 + 0.3).clamp(0.0, 1.0);
        // Manchas, fibras, as dobras em cruz e as beiradas encardidas.
        let blot = clouds(x * 0.012, y * 0.012, seed + 11);
        let fibre = clouds(x * 0.5, y * 0.14, seed + 12);
        let mut light = 0.62 + 0.4 * blot + 0.13 * (fibre - 0.5);
        for off in [(y - down * 0.47) / 9.0, (x - across * 0.55) / 9.0] {
            if off.abs() < 1.0 {
                light += if off < 0.0 { -0.16 } else { 0.1 } * (1.0 - off.abs())
            }
        }
        light *= 0.72 + 0.28 * (inside / 34.0).clamp(0.0, 1.0);
        // A luz cai do lado do objeto e morre para o canto de baixo.
        light *= 1.08 - 0.42 * (x / across * 0.45 + y / down * 0.75);
        let stain = clouds(x * 0.02, y * 0.02, seed + 13);
        let brown = ((stain - 0.68) * 5.0).clamp(0.0, 0.5);
        let mut color = [0, 1, 2].map(|k| {
            let paper = ground[k] * light;
            let paper = paper + ([0.33, 0.2, 0.09][k] * light - paper) * brown;
            paper * (1.0 - over[3] + over[3] * over[k])
        });
        let mut solid = cover.max(shadow);
        color = color.map(|k| k * cover);
        if solid > 0.0 {
            color = color.map(|k| k / solid.max(cover))
        }
        // A fita, atravessada no alto.
        let (sin, cos) = (-0.07_f32).sin_cos();
        let (px, py) = (x - across * 0.5, y - 21.0);
        let (u, v) = (px * cos + py * sin, py * cos - px * sin);
        let teeth = across * 0.2 - ((v * 0.34).fract().abs() * 5.0 - 2.5).abs();
        let tape = (teeth - u.abs() + 0.5).clamp(0.0, 1.0) * (17.0 - v.abs() + 0.5).clamp(0.0, 1.0);
        if tape > 0.0 {
            let grain = 0.72 + 0.3 * clouds(u * 0.3, v * 0.03, seed + 14);
            let part = 0.86 * tape;
            color = [0, 1, 2].map(|k| color[k] + ([0.72, 0.65, 0.44][k] * grain - color[k]) * part);
            solid = solid.max(part)
        }
        [color[0], color[1], color[2], solid].map(|k| (k.clamp(0.0, 1.0) * 255.0) as u8)
    };
    (in_rows(width, height, pixel), width)
}
