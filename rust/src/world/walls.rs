//! Walls with doors in them, and what they hide from whoever is on the other side.

use crate::prelude::*;

/// A gap in a wall: from, to and the door in it, by index in `Plan.doors`.
#[derive(Clone, Copy)]
pub struct Gap {
    pub from: f32,
    pub to: f32,
    pub door: Option<usize>,
}

/// A wall from the floor to the ceiling that hides what is behind it, except through its gaps.
#[derive(Clone)]
pub struct Barrier {
    pub vertical: bool,
    pub line: f32,
    pub from: f32,
    pub to: f32,
    pub gaps: Vec<Gap>,
}

impl Barrier {
    /// Whether nothing of the box shows from the eye. `is_shut` tells about the doors.
    pub fn hides(&self, eye: Vec3, lo: Vec3, hi: Vec3, is_shut: impl Fn(usize) -> bool) -> bool {
        // `across` goes through the wall and `along` follows it.
        let flat = |p: Vec3| if self.vertical { (p.x - self.line, p.z) } else { (p.z - self.line, p.x) };
        let (eye_across, eye_along) = flat(eye);
        let (near, far) = (flat(lo), flat(hi));
        let behind = if eye_across < 0.0 { near.0 >= -0.001 } else { far.0 <= 0.001 };
        if !behind || eye_across.abs() < 0.2 {
            return false;
        }
        // The shadow of the box on the wall, as thrown from the eye.
        let mut first = f32::MAX;
        let mut last = f32::MIN;
        for across in [near.0, far.0] {
            for along in [near.1, far.1] {
                let t = eye_across / (eye_across - across);
                let at = eye_along + (along - eye_along) * t;
                first = first.min(at);
                last = last.max(at);
            }
        }
        if first < self.from || last > self.to {
            return false;
        }
        !self.gaps.iter().any(|g| first < g.to && last > g.from && !g.door.is_some_and(&is_shut))
    }
}

pub const fn door(middle: f32, door: usize) -> Gap {
    Gap { from: middle - 0.6, to: middle + 0.6, door: Some(door) }
}

pub const fn opening(middle: f32, width: f32) -> Gap {
    Gap { from: middle - width * 0.5, to: middle + width * 0.5, door: None }
}

impl Plan {
    /// A wall with gaps as high as a door.
    #[allow(clippy::too_many_arguments)]
    pub fn pierced(&mut self, vertical: bool, line: f32, from: f32, to: f32, gaps: &[Gap], look: Look, layers: u32) {
        let mut cursor = from;
        for g in gaps {
            self.wall(WallRun { vertical, line, from: cursor, to: g.from, bottom: 0.0, top: HEIGHT }, look, layers);
            self.wall(WallRun { vertical, line, from: g.from, to: g.to, bottom: DOOR_HEIGHT, top: HEIGHT }, look, layers);
            cursor = g.to;
        }
        self.wall(WallRun { vertical, line, from: cursor, to, bottom: 0.0, top: HEIGHT }, look, layers)
    }

    /// Whatever is behind that wall is not drawn.
    pub fn hide(&mut self, vertical: bool, line: f32, from: f32, to: f32, gaps: Vec<Gap>) {
        self.barriers.push(Barrier { vertical, line, from, to, gaps })
    }
}
