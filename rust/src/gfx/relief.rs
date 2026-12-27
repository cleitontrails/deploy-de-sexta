//! Objetos vistos de perto, pintados na memória como relevo: cada ponto tem cor, altura e brilho. O desgaste vai
//! onde a mão e o tempo pegam, e a luz da lanterna, que cai de lado, faz as beiradas e as sombras.

use super::pen::{Leaf, Tint};
use crate::prelude::*;

/// Pontos pintados para cada um do bloco de 320 por 240.
pub const GRAIN: f32 = 3.0;

type Ink = [f32; 3];

#[derive(Clone, Copy)]
struct Dot {
    color: Ink,
    height: f32,
    gloss: f32,
    /// Quanto há de objeto aqui.
    solid: f32,
}

/// Do que uma peça é feita.
#[derive(Clone, Copy)]
pub struct Stuff {
    pub color: u32,
    pub gloss: f32,
}

pub const fn stuff(color: u32, gloss: f32) -> Stuff {
    Stuff { color, gloss }
}

/// Quanto o tempo passou por um objeto, de 0 a 1.
#[derive(Clone, Copy)]
pub struct Age {
    pub dirt: f32,
    pub rust: f32,
    pub scratches: usize,
}

pub fn rgb(code: u32) -> Ink {
    [16, 8, 0].map(|shift| (code >> shift & 255) as f32 / 255.0)
}

fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Um sorteio que só depende do lugar.
fn grit(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ seed.wrapping_mul(0xc2b2_ae3d);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.0
}

/// Manchas macias, de 0 a 1: a mancha tem uns `1` de lado.
fn cloud(x: f32, y: f32, seed: u32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let (u, v) = (smooth(x - left), smooth(y - top));
    let at = |dx: i32, dy: i32| grit(left as i32 + dx, top as i32 + dy, seed);
    (at(0, 0) * (1.0 - u) + at(1, 0) * u) * (1.0 - v) + (at(0, 1) * (1.0 - u) + at(1, 1) * u) * v
}

/// Manchas dentro de manchas.
pub fn clouds(x: f32, y: f32, seed: u32) -> f32 {
    cloud(x, y, seed) * 0.52 + cloud(x * 2.1, y * 2.1, seed + 1) * 0.27 + cloud(x * 4.3, y * 4.3, seed + 2) * 0.21
}

/// Quanto falta até a beirada de um retângulo de cantos redondos; negativo dentro dele.
fn to_edge(a: Area, round: f32, x: f32, y: f32) -> f32 {
    let dx = (x - a.x - a.width * 0.5).abs() - a.width * 0.5 + round;
    let dy = (y - a.z - a.depth * 0.5).abs() - a.depth * 0.5 + round;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round
}

/// Uma figura feita ponto a ponto, com as linhas repartidas entre os processadores.
pub fn in_rows(width: usize, height: usize, pixel: impl Fn(usize) -> [u8; 4] + Sync) -> Vec<[u8; 4]> {
    in_parallel(height, |row| (row * width..(row + 1) * width).map(&pixel).collect::<Vec<_>>()).concat()
}

pub struct Relief {
    pub width: usize,
    pub height: usize,
    /// O canto de cima, no bloco.
    corner: (f32, f32),
    dots: Vec<Dot>,
    /// O que está escrito nele. Em pontos, e não em medidas do bloco.
    pub ink: Leaf,
}

impl Relief {
    /// Nada ainda, do tamanho deste lugar do bloco.
    pub fn new(place: Area) -> Relief {
        let (width, height) = ((place.width * GRAIN) as usize, (place.depth * GRAIN) as usize);
        let dot = Dot { color: [0.0; 3], height: 0.0, gloss: 0.0, solid: 0.0 };
        Relief { width, height, corner: (place.x, place.z), dots: vec![dot; width * height], ink: Leaf::new(width, height) }
    }

    /// De um ponto do bloco para um da pintura.
    pub fn spot(&self, (x, y): (f32, f32)) -> (f32, f32) {
        ((x - self.corner.0) * GRAIN, (y - self.corner.1) * GRAIN)
    }

    /// Passa por cada ponto em volta de um lugar: `(x, y)` no bloco.
    fn each(&mut self, a: Area, mut paint: impl FnMut(f32, f32, &mut Dot)) {
        let ((left, top), (right, foot)) =
            (self.spot((a.x - 1.0, a.z - 1.0)), self.spot((a.x + a.width + 1.0, a.z + a.depth + 1.0)));
        let within = |at: f32, most: usize| (at.max(0.0) as usize).min(most);
        for row in within(top, self.height)..within(foot, self.height) {
            for column in within(left, self.width)..within(right, self.width) {
                let x = self.corner.0 + (column as f32 + 0.5) / GRAIN;
                let y = self.corner.1 + (row as f32 + 0.5) / GRAIN;
                paint(x, y, &mut self.dots[row * self.width + column])
            }
        }
    }

    /// Uma peça de cantos redondos, `lift` acima do que está embaixo dela, ou abaixo, com a beirada em rampa.
    pub fn block(&mut self, a: Area, round: f32, lift: f32, bevel: f32, of: Stuff) {
        let color = rgb(of.color);
        self.each(a, |x, y, dot| {
            let off = to_edge(a, round, x, y);
            let cover = (0.5 - off * GRAIN).clamp(0.0, 1.0);
            if cover > 0.0 {
                dot.color = mix(dot.color, color, if dot.solid > 0.0 { cover } else { 1.0 });
                dot.gloss += (of.gloss - dot.gloss) * cover;
                dot.height += lift * smooth(-off / bevel.max(0.01));
                dot.solid = dot.solid.max(cover)
            }
        })
    }

    /// Uma peça redonda, chata em cima ou, com `bevel` do tamanho do raio, em cúpula.
    pub fn disc(&mut self, (x, y): (f32, f32), radius: f32, lift: f32, bevel: f32, of: Stuff) {
        self.block(Area { x: x - radius, z: y - radius, width: radius * 2.0, depth: radius * 2.0 }, radius, lift, bevel, of)
    }

    /// Um parafuso com a fenda virada.
    pub fn screw(&mut self, (x, y): (f32, f32), radius: f32, turn: f32) {
        self.disc((x, y), radius + 0.8, -0.5, 0.6, stuff(0x1c1a16, 0.0));
        self.disc((x, y), radius, 1.4, radius * 0.8, stuff(0x7d776a, 0.7));
        let (sin, cos) = turn.sin_cos();
        let a = Area { x: x - radius, z: y - radius, width: radius * 2.0, depth: radius * 2.0 };
        self.each(a, |px, py, dot| {
            let (u, v) = ((px - x) * cos + (py - y) * sin, (py - y) * cos - (px - x) * sin);
            if u.abs() < radius * 0.8 && v.abs() < 0.45 {
                dot.height -= 0.9;
                dot.color = mix(dot.color, [0.05, 0.04, 0.03], 0.75)
            }
        })
    }

    /// Um risco fundo ou uma junta, de um ponto a outro.
    pub fn groove(&mut self, from: (f32, f32), to: (f32, f32), width: f32, deep: f32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).max(0.0001);
        let (x, z) = (from.0.min(to.0) - width, from.1.min(to.1) - width);
        let a = Area { x, z, width: dx.abs() + width * 2.0, depth: dy.abs() + width * 2.0 };
        self.each(a, |x, y, dot| {
            let t = (((x - from.0) * dx + (y - from.1) * dy) / long).clamp(0.0, 1.0);
            let off = (x - from.0 - dx * t).hypot(y - from.1 - dy * t);
            let inside = smooth((width * 0.5 - off) * GRAIN + 0.5);
            dot.height -= deep * inside;
            dot.color = mix(dot.color, [0.03, 0.025, 0.02], inside * (deep * 0.6).min(0.7))
        })
    }

    /// Muda só a cor, dentro de um lugar: uma tarja, uma mancha de tinta.
    pub fn stain(&mut self, a: Area, round: f32, color: u32, strong: f32) {
        let color = rgb(color);
        self.each(a, |x, y, dot| {
            let cover = (0.5 - to_edge(a, round, x, y) * GRAIN).clamp(0.0, 1.0);
            dot.color = mix(dot.color, color, cover * strong * dot.solid)
        })
    }

    /// Listras inclinadas de aviso.
    pub fn stripes(&mut self, a: Area, wide: f32, colors: [u32; 2], seed: u32) {
        let colors = colors.map(rgb);
        self.each(a, |x, y, dot| {
            if to_edge(a, 0.5, x, y) < 0.0 && clouds(x * 0.3, y * 0.3, seed) < 0.66 {
                let band = ((x + y) / wide).rem_euclid(2.0) as usize;
                dot.color = mix(dot.color, colors[band.min(1)], 0.85)
            }
        })
    }

    /// Fita crepe com a beirada rasgada.
    pub fn tape(&mut self, a: Area, seed: u32) {
        let color = rgb(0xb9a878);
        self.each(a, |x, y, dot| {
            let torn = 1.6 * (cloud(y * 1.3, 0.0, seed) - 0.5);
            let off = (a.x - x + torn).max(x - a.x - a.width + torn).max(a.z - y).max(y - a.z - a.depth);
            let cover = (0.5 - off * GRAIN).clamp(0.0, 1.0);
            if cover > 0.0 {
                let grain = 0.86 + 0.24 * cloud(x * 2.6, y * 0.5, seed + 3);
                dot.color = mix(dot.color, color.map(|k| k * grain), cover * 0.94);
                dot.height += 0.35 * cover;
                dot.gloss *= 1.0 - cover
            }
        })
    }

    /// O tempo: sujeira que escorre, ferrugem que come a tinta e riscos.
    pub fn weather(&mut self, a: Area, age: Age, seed: u32) {
        let (rust, deep, dirt) = (rgb(0x6a3416), rgb(0x2c140a), rgb(0x17130d));
        self.each(a, |x, y, dot| {
            // Pontos miúdos e manchas largas, e o que escorre para baixo.
            let speck = grit((x * GRAIN) as i32, (y * GRAIN) as i32, seed + 9);
            let blotch = clouds(x * 0.045, y * 0.045, seed);
            let drip = cloud(x * 0.42, y * 0.025, seed + 5) * cloud(x * 0.9, y * 0.05, seed + 6);
            let soil = age.dirt * (0.75 * smooth((blotch - 0.34) * 2.4) + 0.95 * smooth((drip - 0.34) * 3.2) + 0.12 * speck);
            dot.color = mix(dot.color, dirt, soil.min(0.86));
            dot.color = dot.color.map(|k| k * (0.93 + 0.14 * speck));
            // A ferrugem nasce nas beiradas do objeto e de alguns pontos no meio dele.
            let border = (x - a.x).min(a.x + a.width - x).min(y - a.z).min(a.z + a.depth - y);
            let near = (1.0 - border / 26.0).max(0.0) * 0.2;
            let eaten = clouds(x * 0.085, y * 0.075, seed + 20) + near + 0.12 * (drip - 0.3) - (1.02 - 0.5 * age.rust);
            if age.rust > 0.0 && eaten > 0.0 {
                let part = smooth(eaten * 11.0);
                let inner = clouds(x * 0.6, y * 0.6, seed + 30);
                dot.color = mix(dot.color, mix(rust, deep, smooth((inner - 0.3) * 2.2)), part * 0.94);
                // A tinta em volta fica com uma beirada levantada.
                dot.height += part * (0.7 * inner - 0.62);
                dot.gloss *= 1.0 - part
            }
        });
        let mut dice = Rng::seeded(u64::from(seed) + 71);
        for _ in 0..age.scratches {
            let from = (a.x + dice.unit_f32() * a.width, a.z + dice.unit_f32() * a.depth);
            let (way, long) =
                (dice.range_f32(-0.6, 0.6) + if dice.unit_f32() < 0.3 { PI * 0.5 } else { 0.0 }, dice.range_f32(3.0, 26.0));
            let to = (from.0 + way.cos() * long, from.1 + way.sin() * long);
            let (strong, wide) = (dice.range_f32(0.12, 0.5), dice.range_f32(0.2, 0.55));
            self.scratch(from, to, wide, strong)
        }
    }

    fn scratch(&mut self, from: (f32, f32), to: (f32, f32), width: f32, strong: f32) {
        let steps = ((to.0 - from.0).hypot(to.1 - from.1) * GRAIN) as usize + 1;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let at = self.spot((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t + (t * 9.0).sin() * 0.3));
            if at.0 < 0.0 || at.1 < 0.0 || at.0 as usize >= self.width || at.1 as usize >= self.height {
                continue;
            }
            let dot = &mut self.dots[at.1 as usize * self.width + at.0 as usize];
            let part = strong * (1.0 - (t * 2.0 - 1.0).abs()) * (width * 2.4).min(1.0);
            dot.color = mix(dot.color, [0.56, 0.53, 0.46], part);
            dot.height -= part * 0.4
        }
    }

    /// Marcas de dedo engordurado em volta de um lugar que se toca muito.
    pub fn greasy(&mut self, a: Area, strong: f32, seed: u32) {
        let wide = Area { x: a.x - 5.0, z: a.z - 5.0, width: a.width + 10.0, depth: a.depth + 10.0 };
        self.each(wide, |x, y, dot| {
            let near = smooth(1.0 - (to_edge(a, 3.0, x, y) / 5.0).max(0.0));
            let part = near * strong * (0.4 + 0.8 * clouds(x * 0.22, y * 0.22, seed));
            dot.color = mix(dot.color, [0.11, 0.08, 0.05], part.min(0.8));
            dot.gloss += part * 0.35
        })
    }

    /// A tinta do que está escrito passa para o objeto, com as falhas que ela tiver.
    pub fn settle_ink(&mut self) {
        for (dot, over) in self.dots.iter_mut().zip(&mut self.ink.pixels) {
            let [r, g, b, cover]: Tint = std::mem::take(over);
            if cover > 0.0 {
                dot.color = mix(dot.color, [r, g, b], cover)
            }
        }
    }

    /// Média das alturas em volta, para o que é fundo e o que é beirada.
    fn mean_heights(&self) -> Vec<f32> {
        const REACH: usize = 6;
        let mut from: Vec<f32> = self.dots.iter().map(|dot| dot.height).collect();
        for (count, step, lines, jump) in [(self.width, 1, self.height, self.width), (self.height, self.width, self.width, 1)] {
            let mut to = from.clone();
            for line in 0..lines {
                let start = line * jump;
                let at = |k: usize| from[start + k.min(count - 1) * step];
                let mut sum: f32 = (0..=REACH).map(at).sum::<f32>() + at(0) * REACH as f32;
                for k in 0..count {
                    to[start + k * step] = sum / (REACH * 2 + 1) as f32;
                    sum += at(k + REACH + 1) - at(k.saturating_sub(REACH))
                }
            }
            from = to
        }
        from
    }

    /// A luz, vinda de cima e da esquerda. Com `torch`, o facho cai no meio do objeto e as beiradas escurecem.
    pub fn lit(&self, torch: bool) -> Vec<[u8; 4]> {
        const FROM: (f32, f32) = (-0.52, -0.62);
        /// Quanto a luz sobe a cada passo na direção dela.
        const CLIMB: f32 = 0.62;
        const STEPS: i32 = 15;
        let mean = self.mean_heights();
        let (wide, tall) = (self.width as i32, self.height as i32);
        let height =
            |column: i32, row: i32| self.dots[(row.clamp(0, tall - 1) * wide + column.clamp(0, wide - 1)) as usize].height;
        let bright = (FROM.0 * FROM.0 + FROM.1 * FROM.1 + 0.36_f32).sqrt();
        let to_light = v3(FROM.0 / bright, FROM.1 / bright, 0.6 / bright);
        let half = v3(to_light.x, to_light.y, to_light.z + 1.0).normalize_or_zero();
        let bayer = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
        in_rows(self.width, self.height, |i| {
            let dot = self.dots[i];
            if dot.solid <= 0.0 {
                return [0; 4];
            }
            let (column, row) = (i as i32 % wide, i as i32 / wide);
            let across = (height(column + 1, row) - height(column - 1, row)) * GRAIN * 0.5;
            let down = (height(column, row + 1) - height(column, row - 1)) * GRAIN * 0.5;
            let face = v3(-across, -down, 1.35).normalize_or_zero();
            let mut shade = 0.0_f32;
            for k in 1..=STEPS {
                let far = k as f32 * 1.6;
                let above = height(column + (FROM.0 * far) as i32, row + (FROM.1 * far) as i32);
                shade = shade.max((above - dot.height - far * CLIMB / GRAIN) * 1.5)
            }
            let shade = shade.clamp(0.0, 1.0);
            // O fundo guarda sujeira; a quina perde a tinta.
            let sunk = ((mean[i] - dot.height) * 0.42).clamp(0.0, 0.62);
            let worn = ((dot.height - mean[i] - 0.45) * 0.5).clamp(0.0, 0.4) * grit(column / 2, row / 2, 77);
            let color = mix(dot.color, [0.62, 0.58, 0.5], worn);
            let light = face.dot(to_light).max(0.0) / to_light.z * (1.0 - shade * 0.82);
            let shine = face.dot(half).max(0.0).powi(22) * dot.gloss * (1.0 - shade);
            let beam = if torch {
                let off = (column as f32 / wide as f32 - 0.44).hypot((row as f32 / tall as f32 - 0.4) * 0.92);
                1.12 - 0.86 * smooth((off - 0.08) / 0.66)
            } else {
                0.95
            };
            let threshold = (bayer[((row & 3) * 4 + (column & 3)) as usize] + 0.5) / 16.0 - 0.5;
            let lamp = [1.0, 0.93, 0.79];
            let cold = [0.1, 0.125, 0.13];
            let level = |k: usize| {
                let lit = color[k] * (cold[k] + 0.82 * lamp[k] * light * beam) * (1.0 - sunk) + shine * 0.5 * lamp[k] * beam;
                // Trinta e dois tons por cor, com o pontilhado do aparelho da época.
                ((lit.clamp(0.0, 1.0) * 31.0 + threshold * 0.9).round().clamp(0.0, 31.0) * 255.0 / 31.0) as u8
            };
            [level(0), level(1), level(2), (dot.solid * 255.0) as u8]
        })
    }
}
