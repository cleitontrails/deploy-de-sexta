//! What is seen while the graphics are made: the name of the game and a bar that fills.

use super::interface::{Interface, ink};
use super::rl::{self, Rect};
use crate::prelude::*;
use std::time::{Duration, Instant};

/// Between two pictures of the bar.
const PACE: Duration = Duration::from_millis(90);

/// How much is done, for whoever watches.
pub struct Loading<'a> {
    show: &'a mut dyn FnMut(f32),
    done: f32,
    shown_at: Option<Instant>,
}

impl Loading<'_> {
    pub fn new(show: &mut dyn FnMut(f32)) -> Loading<'_> {
        Loading { show, done: 0.0, shown_at: None }
    }

    fn tell(&mut self, part: f32) {
        if self.shown_at.is_none_or(|at| at.elapsed() >= PACE) {
            (self.show)(part.min(1.0));
            self.shown_at = Some(Instant::now())
        }
    }

    /// So much of the whole is done, from 0 to 1.
    pub fn step(&mut self, share: f32) {
        self.done += share;
        self.tell(self.done)
    }

    /// Makes `count` things with all the processors, which are `share` of the whole; `take` gets each one
    /// on this thread, in any order.
    pub fn each<T: Send>(&mut self, share: f32, count: usize, make: impl Fn(usize) -> T + Sync, mut take: impl FnMut(usize, T)) {
        in_parallel_into(count, make, |i, made| {
            take(i, made);
            self.step(share / count as f32)
        })
    }
}

/// Straight on the window, in the middle of it.
pub fn show_loading(ui: &Interface, what: &str, part: f32) {
    rl::begin_drawing();
    rl::clear(ink(0.012, 0.012, 0.016, 1.0));
    let (left, top, scale) = picture_frame(rl::screen_width() as f32, rl::screen_height() as f32);
    ui.on_window((left, top), scale, || {
        ui.text("DEPLOY DE SEXTA", 160.0, 84.0, 0.0, Anchor::Middle, 2.0, ink(0.86, 0.22, 0.17, 1.0));
        ui.text(what, 160.0, 118.0, 300.0, Anchor::Middle, 1.0, ink(0.7, 0.7, 0.66, 1.0));
        ui.fill(90.0, 146.0, 140.0, 3.0, ink(0.16, 0.16, 0.17, 1.0));
        ui.fill(90.0, 146.0, 140.0 * part, 3.0, ink(0.86, 0.22, 0.17, 1.0));
    });
    rl::show();
    // The system wants to know that the window is alive.
    rl::poll_quietly()
}

/// A rectangle in the picture, with the sides on whole pixels of the screen.
pub fn snapped(place: Rect, scale: f32) -> Rect {
    let snap = |v: f32| (v * scale).round() / scale;
    let (x, y) = (snap(place.x), snap(place.y));
    Rect { x, y, width: snap(place.x + place.width) - x, height: snap(place.y + place.height) - y }
}
