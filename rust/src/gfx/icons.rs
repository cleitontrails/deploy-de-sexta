//! The five things carried, as they show at the bottom of the screen: drawn by their outlines, for the
//! high graphics. The light ones have pictures of 16 pixels.

use crate::prelude::*;

pub const ICONS: usize = 5;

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

/// In the order of the pictures of `Interface`: badge, receipt, light, phone and door.
pub fn fine_icon(which: usize, side: usize) -> Vec<[u8; 4]> {
    let mut c = Card { pixels: vec![[0.0; 4]; side * side], side };
    let dark = v3(0.07, 0.08, 0.1);
    let paper = v3(0.93, 0.92, 0.86);
    match which {
        0 => {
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
            c.line((4.4, 13.6), (11.6, 13.6), 0.7, v3(0.42, 0.44, 0.48))
        }
        1 => {
            c.block((3.0, 0.8), (13.0, 15.2), 0.7, dark);
            c.block((3.5, 1.3), (12.5, 14.7), 0.4, paper);
            // Torn from the roll.
            for i in 0..5 {
                let x = 4.4 + 1.8 * i as f32;
                c.shape(dark, |p| (p.0 - x).abs() - (p.1 - 13.7).max(-1.0) * 0.8)
            }
            for (y, to) in [(3.6, 11.0), (5.6, 9.4), (7.6, 11.0)] {
                c.line((5.0, y), (to, y), 0.75, v3(0.45, 0.45, 0.48))
            }
            c.line((5.0, 10.6), (7.0, 10.6), 1.1, v3(0.15, 0.15, 0.18));
            c.line((8.6, 10.6), (11.0, 10.6), 1.1, v3(0.15, 0.5, 0.25))
        }
        2 => {
            for (from, to) in [((9.6, 5.8), (14.8, 0.9)), ((11.0, 7.4), (15.4, 5.6)), ((8.0, 4.6), (9.8, 0.4))] {
                c.line(from, to, 0.9, v3(1.0, 0.88, 0.45))
            }
            c.line((2.0, 14.0), (6.6, 9.4), 4.4, dark);
            c.line((2.2, 13.8), (6.4, 9.6), 3.2, v3(0.42, 0.45, 0.5));
            c.line((5.0, 7.2), (8.8, 11.0), 3.0, dark);
            c.line((5.2, 7.4), (8.6, 10.8), 1.9, v3(0.72, 0.75, 0.8));
            c.line((6.4, 6.4), (9.6, 9.6), 1.3, v3(1.0, 0.94, 0.66));
            c.dot((4.0, 11.4), 0.7, v3(0.85, 0.25, 0.2))
        }
        3 => {
            c.block((3.6, 0.6), (12.4, 15.4), 1.8, dark);
            c.block((4.0, 1.0), (12.0, 15.0), 1.4, v3(0.3, 0.32, 0.36));
            c.block((4.7, 2.4), (11.3, 13.0), 0.4, v3(0.12, 0.4, 0.52));
            c.line((6.9, 1.7), (9.1, 1.7), 0.45, dark);
            c.dot((8.0, 14.0), 0.55, dark);
            c.dot((8.0, 9.6), 0.7, paper);
            for radius in [2.1, 3.7] {
                c.shape(paper, |p| {
                    let (x, y) = (p.0 - 8.0, 9.6 - p.1);
                    ((x.hypot(y) - radius).abs() - 0.4).max(x.abs() * 0.75 - y)
                })
            }
        }
        _ => {
            c.block((2.6, 0.6), (13.4, 15.4), 0.6, dark);
            c.block((3.2, 1.2), (12.8, 15.4), 0.2, v3(0.3, 0.19, 0.11));
            c.block((4.0, 2.0), (12.0, 15.4), 0.2, v3(0.62, 0.4, 0.23));
            for (top, bottom) in [(3.2, 7.6), (9.0, 14.0)] {
                c.block((5.2, top), (10.8, bottom), 0.3, v3(0.46, 0.29, 0.16));
                c.block((5.6, top + 0.5), (10.8, bottom), 0.3, v3(0.55, 0.35, 0.2))
            }
            c.dot((10.9, 8.3), 0.75, v3(0.95, 0.82, 0.4))
        }
    }
    c.pixels.iter().map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8)).collect()
}
