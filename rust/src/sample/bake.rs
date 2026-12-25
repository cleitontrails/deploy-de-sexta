//! Light worked out once, corner by corner, as the games of the time did: the shadow where things
//! meet, how much of the ceiling lamp arrives, and the glow of the screens.

use super::forms::Form;
use crate::prelude::*;

/// What stops the light, simpler than what is drawn.
#[derive(Clone, Copy)]
pub enum Blocker {
    Box { place: Transform, half: Vec3 },
    Ball { at: Vec3, radius: f32 },
}

impl Blocker {
    pub fn of_box(place: Transform, size: Vec3) -> Blocker {
        Blocker::Box { place, half: size.scale(0.5) }
    }

    fn middle_and_reach(&self) -> (Vec3, f32) {
        match self {
            Blocker::Box { place, half } => (place.translation, half.length()),
            Blocker::Ball { at, radius } => (*at, *radius),
        }
    }

    /// How far along the ray it is, if it is there. What the ray starts in does not count.
    fn hit(&self, from: Vec3, way: Vec3, reach: f32) -> Option<f32> {
        match self {
            Blocker::Ball { at, radius } => {
                let to = at.sub(from);
                let along = to.dot(way);
                let gap = to.length_sq() - radius * radius;
                let inside = along * along - gap;
                if gap <= 0.0 || along <= 0.0 || inside <= 0.0 {
                    return None;
                }
                Some(along - inside.sqrt()).filter(|t| *t < reach)
            }
            Blocker::Box { place, half } => {
                let to = from.sub(place.translation);
                let (mut enter, mut leave) = (0.0_f32, reach);
                let mut starts_in = true;
                for (axis, h) in [(place.x, half.x), (place.y, half.y), (place.z, half.z)] {
                    let (p, d) = (to.dot(axis), way.dot(axis));
                    starts_in &= p.abs() < h;
                    if d.abs() < 0.000001 {
                        if p.abs() > h {
                            return None;
                        }
                        continue;
                    }
                    let (a, b) = ((-h - p) / d, (h - p) / d);
                    enter = enter.max(a.min(b));
                    leave = leave.min(a.max(b));
                }
                (!starts_in && enter < leave).then_some(enter)
            }
        }
    }
}

/// A light that never moves nor goes out.
#[derive(Clone, Copy)]
pub struct Glow {
    pub at: Vec3,
    pub color: Vec3,
    pub reach: f32,
}

const RAYS: usize = 48;
/// How far something still darkens.
const DARKENS: f32 = 0.9;

/// Even directions over a half sphere, the same for every corner.
fn directions(normal: Vec3) -> impl Iterator<Item = Vec3> {
    let side = if normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }.cross(normal).normalize_or_zero();
    let up = normal.cross(side);
    (0..RAYS).map(move |i| {
        let part = (i as f32 + 0.5) / RAYS as f32;
        let turn = i as f32 * 2.399_963;
        let out = part.sqrt();
        side.scale(turn.cos() * out).add(up.scale(turn.sin() * out)).add(normal.scale((1.0 - part).sqrt()))
    })
}

/// Darkens the corners. `strength` 1 leaves black what is wholly closed.
pub fn bake_corners(form: &mut Form, blockers: &[Blocker], strength: f32) {
    let mut near: Vec<&Blocker> = Vec::new();
    for c in &mut form.corners {
        let from = c.at.add(c.normal.scale(0.012));
        near.clear();
        near.extend(blockers.iter().filter(|b| {
            let (middle, reach) = b.middle_and_reach();
            middle.distance(from) < reach + DARKENS
        }));
        if near.is_empty() {
            continue;
        }
        let mut closed = 0.0;
        for way in directions(c.normal) {
            let gap = near.iter().filter_map(|b| b.hit(from, way, DARKENS)).fold(DARKENS, f32::min);
            closed += 1.0 - gap / DARKENS;
        }
        let open = 1.0 - (closed / RAYS as f32 * strength).min(0.97);
        c.color = c.color.scale(open * open);
    }
}

/// What arrives of a lamp of this size, facing down.
pub fn bake_lamp(form: &mut Form, blockers: &[Blocker], lamp: Vec3, size: (f32, f32)) {
    for c in &mut form.corners {
        let from = c.at.add(c.normal.scale(0.015));
        let mut seen = 0.0;
        for i in 0..12 {
            let x = (i % 4) as f32 / 3.0 - 0.5;
            let z = (i / 4) as f32 / 2.0 - 0.5;
            let to = lamp.add(v3(x * size.0, 0.0, z * size.1)).sub(from);
            let far = to.length();
            let way = to.scale(1.0 / far);
            if !blockers.iter().any(|b| b.hit(from, way, far - 0.02).is_some()) {
                seen += 1.0 / 12.0;
            }
        }
        c.lamp = seen;
    }
}

pub fn bake_glows(form: &mut Form, blockers: &[Blocker], glows: &[Glow]) {
    for c in &mut form.corners {
        let from = c.at.add(c.normal.scale(0.015));
        for g in glows {
            let to = g.at.sub(from);
            let far = to.length();
            if far >= g.reach {
                continue;
            }
            let way = to.scale(1.0 / far.max(0.001));
            let facing = c.normal.dot(way);
            if facing <= 0.0 || blockers.iter().any(|b| b.hit(from, way, far).is_some()) {
                continue;
            }
            let fall = (1.0 - far / g.reach).powi(2) / far.max(0.25);
            c.glow = c.glow.add(g.color.stretch(c.color).scale(facing * fall));
        }
    }
}
