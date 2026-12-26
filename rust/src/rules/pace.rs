//! Whether the machine keeps up with the graphics, from how long each picture of the game takes to come.

/// Seconds that do not count: the video driver still finishes things in the first ones.
const SETTLE: f32 = 1.5;
/// Seconds of game that a verdict takes.
const WATCH: f32 = 4.0;
/// Slower than this, in seconds, nobody plays well, whatever they asked for.
const UNPLAYABLE: f32 = 1.0 / 22.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Speed {
    Enough,
    /// Playable, but far from the pictures per second that were asked for.
    Slow,
    Unplayable,
}

#[derive(Default)]
pub struct Pace {
    settled: f32,
    times: Vec<f32>,
}

impl Pace {
    /// One more picture, so many seconds after the one before. Tells the speed at the end of each watch.
    pub fn note(&mut self, seconds: f32, frame_limit: u32) -> Option<Speed> {
        if self.settled < SETTLE {
            self.settled += seconds.min(0.5);
            return None;
        }
        self.times.push(seconds);
        if self.times.iter().sum::<f32>() < WATCH || self.times.len() < 5 {
            return None;
        }
        // The slowest tenth is left out: a hitch of the system is not the fault of the graphics.
        self.times.sort_unstable_by(f32::total_cmp);
        let kept = &self.times[..(self.times.len() * 9).div_ceil(10)];
        let usual = kept.iter().sum::<f32>() / kept.len() as f32;
        self.times.clear();
        Some(if usual > UNPLAYABLE {
            Speed::Unplayable
        } else if usual > 1.36 / frame_limit as f32 {
            Speed::Slow
        } else {
            Speed::Enough
        })
    }
}
