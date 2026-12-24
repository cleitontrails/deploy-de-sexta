//! What Godot does to a sound between the file and the ear: the echo of the room, and the treble
//! lost with distance or behind a wall. Both run while the sound plays.

use super::SAMPLE_RATE;
use std::f32::consts::TAU;

/// Treble beyond which each version is dull, and how dull the dullest is.
pub const CLEAR_CUTOFF: f32 = 5000.0;
const DULLEST_DB: f32 = -24.0;
const RATE: f32 = SAMPLE_RATE as f32;

/// How much of the treble goes for a sound that arrives with this loudness, from 0 to 1.
pub fn dullness(loudness: f32) -> f32 {
    let weakest = 10.0_f32.powf(DULLEST_DB / 10.0);
    let treble = 10.0_f32.powf((1.0 - loudness.min(1.0)) * DULLEST_DB / 10.0);
    ((1.0 - treble) / (1.0 - weakest)).clamp(0.0, 1.0)
}

/// Godot's high shelf at its strongest: takes away the treble above a cutoff.
#[derive(Clone, Copy)]
pub struct Shelf {
    b: [f32; 3],
    a: [f32; 2],
}

/// The last samples that went through a shelf.
#[derive(Clone, Copy, Default)]
pub struct ShelfMemory {
    x: [f32; 2],
    y: [f32; 2],
}

impl Shelf {
    pub fn new(cutoff: f32) -> Shelf {
        let gain = 10.0_f32.powf(DULLEST_DB / 20.0);
        let (sin, cos) = (TAU * cutoff / RATE).sin_cos();
        let beta = gain.sqrt() * sin;
        let (more, less) = (gain + 1.0, gain - 1.0);
        let a0 = more - less * cos + beta;
        Shelf {
            b: [
                gain * (more + less * cos + beta) / a0,
                -2.0 * gain * (less + more * cos) / a0,
                gain * (more + less * cos - beta) / a0,
            ],
            a: [2.0 * (less - more * cos) / a0, (more - less * cos - beta) / a0],
        }
    }

    pub fn pass(&self, m: &mut ShelfMemory, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * m.x[0] + self.b[2] * m.x[1] - self.a[0] * m.y[0] - self.a[1] * m.y[1];
        *m = ShelfMemory { x: [x, m.x[0]], y: [y, m.y[0]] };
        y
    }
}

/// A row of samples that comes back later.
struct Delay {
    line: Vec<f32>,
    at: usize,
    kept: f32,
}

impl Delay {
    fn of(seconds: f32) -> Delay {
        Delay { line: vec![0.0; (seconds * RATE).round() as usize], at: 0, kept: 0.0 }
    }

    /// Leaves a sample to come back when the line goes around.
    fn put(&mut self, sample: f32) {
        self.line[self.at] = sample;
        self.at = if self.at + 1 == self.line.len() { 0 } else { self.at + 1 };
    }
}

const COMBS: [f32; 8] = [0.025306122, 0.026938776, 0.028956916, 0.0307483, 0.032_244_9, 0.03380952, 0.035306122, 0.036666667];
const SPREADS: [f32; 4] = [0.0051020408, 0.0077324263, 0.01, 0.01260771];

/// The echo alone of one ear, with the arithmetic of Godot's reverb (Freeverb) and the numbers of
/// the game's "World" bus: room 0.45, damping 0.7, hipass 0.2, wet 0.18, predelay 150 ms coming
/// back at 0.4.
pub struct Echo {
    early: Delay,
    combs: [Delay; 8],
    spreads: [Delay; 4],
    last_in: f32,
    last_out: f32,
    pass: f32,
    damp: f32,
}

const FEEDBACK: f32 = 0.7 + 0.45 * 0.28;

impl Default for Echo {
    fn default() -> Echo {
        Echo {
            early: Delay::of(0.15),
            combs: COMBS.map(Delay::of),
            spreads: SPREADS.map(Delay::of),
            last_in: 0.0,
            last_out: 0.0,
            pass: (-TAU * 0.2 * 6000.0 / RATE).exp(),
            damp: (-TAU * 0.7225 * 10000.0 / RATE).exp(),
        }
    }
}

impl Echo {
    pub fn pass(&mut self, sample: f32) -> f32 {
        // What enters the room is what was said 150 ms ago and its repetitions.
        let early = self.early.line[self.early.at] * 0.4 + sample;
        self.early.put(early);
        let high = (early - self.last_in) * (1.0 + self.pass) * 0.5 + self.last_out * self.pass;
        self.last_in = early;
        self.last_out = high;
        let mut sum = 0.0;
        for c in &mut self.combs {
            c.kept = c.line[c.at] * FEEDBACK * (1.0 - self.damp) + c.kept * self.damp;
            c.put(high + c.kept);
            sum += c.kept;
        }
        for a in &mut self.spreads {
            let old = a.line[a.at];
            let kept = 0.7 * old + sum;
            a.put(kept);
            sum = old - 0.7 * kept;
        }
        sum * 0.18 * 0.6
    }

    /// Forgets whatever was still coming back.
    pub fn hush(&mut self) {
        for d in self.combs.iter_mut().chain(&mut self.spreads).chain([&mut self.early]) {
            d.line.fill(0.0);
            d.kept = 0.0;
        }
        (self.last_in, self.last_out) = (0.0, 0.0);
    }
}
