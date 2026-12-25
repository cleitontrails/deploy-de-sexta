//! What gives light on a floor without power, and what can be seen by it. The renderer draws these same
//! lights: nothing answers that the screen does not show.

use crate::prelude::*;

/// The few lamps of the ceiling that still work are on their emergency power: a pool under each one.
const LAMP_GAIN: f32 = 0.3;
/// Every lamp of a sector with a new fuse.
const FUSED_GAIN: f32 = 1.1;
/// The lights that never go out by themselves: vending machine, screens, exit.
pub const FIXED_GAIN: f32 = 0.6;
/// This near, a hand finds a locker or a desk without any light: whoever hides from him does not have to
/// turn on what shows them.
const BY_HAND: f32 = 1.0;
/// Less light than this on a thing and it is one more shadow.
const ENOUGH: f32 = 0.03;

impl Light {
    /// How much of it gets to a point, as in the shader but whatever the point is turned to.
    fn at_point(&self, p: Vec3) -> f32 {
        let gap = self.at.distance(p);
        if gap >= self.reach {
            return 0.0;
        }
        let rest = 1.0 - (gap / self.reach).powi(4);
        let strength = self.color.x * 0.3 + self.color.y * 0.59 + self.color.z * 0.11;
        strength * rest * rest * gap.max(0.1).powf(-self.decay)
    }
}

impl Office {
    /// The lights that are on at this moment.
    pub fn lights(&self, lights: &mut Vec<Light>) {
        lights.extend(self.fixed_lights.iter().filter(|l| !self.is_light_out(l)));
        self.scenery_lights(lights);
        for lamp in self.lamps.iter().filter(|lamp| lamp.level >= 0.01) {
            let gain = if self.is_powered_at(lamp.spot.at) { FUSED_GAIN } else { lamp.spot.energy * LAMP_GAIN };
            lights.push(Light {
                at: lamp.spot.at.sub(v3(0.0, 0.45, 0.0)),
                color: to_linear(v3(0.78, 0.92, 0.9)).scale(lamp.level * gain),
                reach: if lamp.spot.strip { 6.0 } else { 5.5 },
                layers: lamp.spot.layers,
                decay: 1.1,
            });
        }
        // The screen of the phone, on the face and on the hand that holds it.
        let raise = self.player.handset.raise;
        if raise > 0.0 {
            lights.push(Light {
                at: self.eye().add(self.player.gaze().scale(0.02)),
                color: to_linear(v3(0.62, 0.8, 0.9)).scale(0.3 * raise),
                reach: 1.6,
                layers: u32::MAX,
                decay: 1.0,
            })
        }
        if self.elevator.ratio > 0.0 {
            lights.push(Light {
                at: ELEVATOR.point(v3(0.0, 2.1, -0.9)),
                color: to_linear(v3(1.0, 0.86, 0.62)).scale(2.2),
                reach: 6.0,
                layers: L_CABIN | L_HALL | L_MOVING,
                decay: 1.0,
            });
        }
        if self.exit.lock != Lock::Unlocking || self.exit.unlock_left.max(0.0).rem_euclid(0.4) > 0.2 {
            let color = match self.exit.lock {
                Lock::Locked => v3(1.0, 0.12, 0.08),
                Lock::Unlocking => v3(1.0, 0.7, 0.2),
                Lock::Open => v3(0.2, 1.0, 0.4),
            };
            lights.push(Light {
                at: EXIT.point(v3(0.9, 1.25, 0.34)),
                color: to_linear(color).scale(0.9),
                reach: 1.6,
                layers: L_OPEN | L_MOVING,
                decay: 1.0,
            });
        }
        if self.is_gun_offered() {
            lights.push(Light {
                at: GUN_CASE.point(v3(0.0, 1.7, 0.6)),
                color: to_linear(v3(1.0, 0.75, 0.3)).scale(1.6),
                reach: 3.0,
                layers: L_OPEN | L_MOVING,
                decay: 1.0,
            });
        }
        for (i, at) in STAPLE_BOXES.into_iter().enumerate().filter(|(i, _)| self.is_box_there(*i)) {
            lights.push(Light {
                at: at.add(v3(0.0, 0.7, 0.0)),
                color: to_linear(v3(1.0, 0.8, 0.2)).scale(if i % 2 == 0 { 1.0 } else { 1.1 }),
                reach: 2.5,
                layers: L_ALL,
                decay: 1.0,
            });
        }
        if self.showdown.recoil() > 0.85 {
            lights.push(Light {
                at: self.eye().add(self.player.gaze().scale(0.7)),
                color: to_linear(v3(1.0, 0.85, 0.5)).scale(2.0),
                reach: 7.0,
                layers: L_ALL,
                decay: 1.0,
            });
        }
        // The phone's cold light on his face is what makes Daniel readable in the dark.
        if self.arrived {
            let pose = self.daniel.pose;
            lights.push(Light {
                at: pose.at.add(turn_y(phone_spot(pose.stance), pose.yaw)),
                color: to_linear(v3(0.6, 0.8, 1.0)).scale(0.55),
                reach: 1.6,
                layers: L_ALL,
                decay: 1.2,
            });
        }
    }

    /// How much light there is on a point without the flashlight.
    pub fn light_at(&self, p: Vec3) -> f32 {
        let layers = zone_of(p).map_or(L_ALL, |zone| layers_of(zone) | L_MOVING);
        let mut all = Vec::new();
        self.lights(&mut all);
        let falls = |l: &&Light| l.layers & layers != 0 && l.at_point(p) > 0.002 && line_clear(&self.solids, l.at, p, ON_WORLD);
        all.iter().filter(falls).map(|l| l.at_point(p)).sum()
    }

    /// From the player to the front of a locker or of a desk.
    fn gap_to_hideout(&self, i: usize) -> f32 {
        let front = if i < self.closed_hideouts { self.closed_hideout_box(i) } else { self.open_desk_box(i) };
        let at = self.player.at;
        flat_distance(at, v3(at.x.clamp(front.lo.x, front.hi.x), 0.0, at.z.clamp(front.lo.z, front.hi.z)))
    }

    /// Whether the player sees what they are looking at: with the flashlight, by the light around it or
    /// because it shines by itself.
    fn is_seen(&self, target: Target, p: Vec3) -> bool {
        #[cfg(test)]
        if self.sees_in_the_dark {
            return true;
        }
        let shines = match target {
            Target::Terminal | Target::Monitor | Target::Totem | Target::Switch(_) | Target::Breaker(_) => true,
            Target::Phone(_) => self.colleagues.roster.help(Who::Meeting) == Help::Ready,
            Target::Place(i) => self.gap_to_hideout(i) <= BY_HAND,
            _ => false,
        };
        shines || self.player.battery.is_on || self.light_at(p) > ENOUGH
    }

    /// What E does something to: within reach, in front of everything else and lit.
    pub fn target(&self) -> Option<Target> {
        let (target, at) = self.aimed_at()?;
        self.is_seen(target, at).then_some(target)
    }

    /// There is something there, but only a hand would find it.
    pub fn is_groping(&self) -> bool {
        self.aimed_at().is_some_and(|(target, at)| !self.is_seen(target, at))
    }
}
