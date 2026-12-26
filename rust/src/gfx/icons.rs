//! The five things carried, as they show at the bottom of the screen: drawn by their outlines, for the
//! high graphics. The light ones have pictures of 16 pixels.

use crate::prelude::*;

pub const ICONS: usize = 1;

type Shade = [f32; 4];

/// A picture of 16 units by 16 being painted.
struct Card {
    pixels: Vec<Shade>,
    side: usize,
}

/// How far outside a box with round corners a point is; less than zero inside.
fn out_of_box(p: (f32, f32), lo: (f32, f32), hi: (f32, f32), radius: f32) -> f32 {
    let (x, y) = ((lo.0 + hi.0) * 0.5, (lo.1 + hi.1) * 0.5);
    let dx = (p.0 - x).abs() - (hi.0 - lo.0) * 0.5 + radius;
    let dy = (p.1 - y).abs() - (hi.1 - lo.1) * 0.5 + radius;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

fn out_of_line(p: (f32, f32), a: (f32, f32), b: (f32, f32), thick: f32) -> f32 {
    let flat = |p: (f32, f32)| v3(p.0, p.1, 0.0);
    closest_on_segment(flat(p), flat(a), flat(b)).distance(flat(p)) - thick * 0.5
}

impl Card {
    /// Paints wherever `out` is less than zero.
    fn shape(&mut self, color: Vec3, out: impl Fn((f32, f32)) -> f32) {
        let unit = 16.0 / self.side as f32;
        for (i, p) in self.pixels.iter_mut().enumerate() {
            let at = (((i % self.side) as f32 + 0.5) * unit, ((i / self.side) as f32 + 0.5) * unit);
            let cover = (0.5 - out(at) / unit).clamp(0.0, 1.0);
            let left = p[3] * (1.0 - cover);
            let all = cover + left;
            if all > 0.0 {
                let mix = |new: f32, old: f32| (new * cover + old * left) / all;
                *p = [mix(color.x, p[0]), mix(color.y, p[1]), mix(color.z, p[2]), all]
            }
        }
    }

    fn block(&mut self, lo: (f32, f32), hi: (f32, f32), radius: f32, color: Vec3) {
        self.shape(color, |p| out_of_box(p, lo, hi, radius))
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), thick: f32, color: Vec3) {
        self.shape(color, |p| out_of_line(p, a, b, thick))
    }

    fn dot(&mut self, at: (f32, f32), radius: f32, color: Vec3) {
        self.line(at, at, radius * 2.0, color)
    }
}

/// The pictures of `Interface`: only the badge.
pub fn fine_icon(side: usize) -> Vec<[u8; 4]> {
    let mut c = Card { pixels: vec![[0.0; 4]; side * side], side };
    let dark = v3(0.07, 0.08, 0.1);
    let paper = v3(0.93, 0.92, 0.86);
    c.line((4.6, 0.6), (8.0, 4.0), 1.1, v3(0.2, 0.42, 0.85));
    c.line((11.4, 0.6), (8.0, 4.0), 1.1, v3(0.2, 0.42, 0.85));
    c.block((2.6, 3.4), (13.4, 15.6), 1.4, dark);
    c.block((3.1, 3.9), (12.9, 15.1), 1.0, paper);
    c.block((3.1, 3.9), (12.9, 6.6), 0.9, v3(0.22, 0.45, 0.85));
    c.block((4.2, 7.8), (7.8, 12.2), 0.4, v3(0.7, 0.74, 0.78));
    c.dot((6.0, 9.2), 0.95, v3(0.55, 0.38, 0.28));
    c.block((4.7, 10.4), (7.3, 12.2), 0.7, v3(0.25, 0.28, 0.34));
    for (y, to) in [(8.6, 11.8), (10.2, 11.2), (11.8, 11.8)] {
        c.line((9.0, y), (to, y), 0.7, v3(0.42, 0.44, 0.48))
    }
    c.line((4.4, 13.6), (11.6, 13.6), 0.7, v3(0.42, 0.44, 0.48));
    c.pixels.iter().map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8)).collect()
}
