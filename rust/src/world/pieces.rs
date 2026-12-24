//! The objects of the floor, as in `tools/build_level.gd` and `tools/people_kit.gd`.

use crate::prelude::*;

pub const DOOR_WIDTH: f32 = 1.2;
pub const DOOR_HEIGHT: f32 = 2.2;
pub const DESK_WIDTH: f32 = 1.4;
pub const DESK_DEPTH: f32 = 0.75;
pub const DESK_HEIGHT: f32 = 0.76;
pub const LOCKER_WIDTH: f32 = 0.8;
pub const LOCKER_HEIGHT: f32 = 1.95;
pub const LOCKER_DEPTH: f32 = 0.62;
pub const DRAWER_GREY: Vec3 = Vec3 { x: 0.45, y: 0.43, z: 0.38 };
pub const DIVIDER: Vec3 = Vec3 { x: 0.62, y: 0.62, z: 0.6 };

impl Mesh {
    /// A painted box without a turn of its own, by far the most common.
    pub fn paint(&mut self, at: Transform, size: Vec3, center: Vec3, color: Vec3) {
        self.block(at, size, center, color, PAINT, Vec3::ZERO)
    }

    pub fn box_of(&mut self, at: Transform, size: Vec3, center: Vec3, look: Look) {
        self.block(at, size, center, WHITE, look, Vec3::ZERO)
    }

    /// A shared desk with its half of the low divider; the chair side is +Z.
    pub fn desk(&mut self, at: Transform, equipped: bool) {
        let back = -DESK_DEPTH * 0.5;
        self.paint(at, v3(DESK_WIDTH - 0.01, 0.04, DESK_DEPTH), v3(0.0, 0.74, 0.0), CREAM);
        self.paint(at, v3(DESK_WIDTH - 0.01, 0.24, 0.02), v3(0.0, 0.88, back + 0.01), DIVIDER);
        for side in [-1.0_f32, 1.0] {
            let x = side * (DESK_WIDTH * 0.5 - 0.04);
            self.paint(at, v3(0.05, 0.72, 0.05), v3(x, 0.36, back + 0.06), DARK_METAL);
            self.paint(at, v3(0.05, 0.72, 0.05), v3(x, 0.36, -back - 0.06), DARK_METAL)
        }
        if !equipped {
            self.paint(at, v3(DESK_WIDTH - 0.08, 0.66, 0.03), v3(0.0, 0.39, back + 0.05), CREAM);
            return;
        }
        self.paint(at, v3(0.38, 0.54, 0.52), v3(0.44, 0.3, -0.04), CREAM);
        for y in [0.2_f32, 0.38] {
            self.paint(at, v3(0.39, 0.012, 0.53), v3(0.44, y, -0.04), DRAWER_GREY)
        }
        self.paint(at, v3(0.24, 0.02, 0.16), v3(0.0, 0.77, -0.14), CHAIR_BLACK);
        self.paint(at, v3(0.06, 0.16, 0.05), v3(0.0, 0.85, -0.17), CHAIR_BLACK);
        self.paint(at, v3(0.6, 0.37, 0.04), v3(0.0, 1.07, -0.14), CHAIR_BLACK);
        self.paint(at, v3(0.42, 0.02, 0.14), v3(-0.04, 0.77, 0.14), CHAIR_BLACK);
        self.paint(at, v3(0.06, 0.025, 0.1), v3(0.28, 0.77, 0.14), CHAIR_BLACK)
    }

    /// As seen from afar.
    pub fn simple_desk(&mut self, at: Transform) {
        self.paint(at, v3(DESK_WIDTH - 0.01, 0.04, DESK_DEPTH), v3(0.0, 0.74, 0.0), CREAM);
        self.paint(at, v3(DESK_WIDTH - 0.01, 0.24, 0.02), v3(0.0, 0.88, -DESK_DEPTH * 0.5 + 0.01), DIVIDER);
        self.paint(at, v3(0.38, 0.54, 0.52), v3(0.44, 0.3, -0.04), CREAM);
        self.paint(at, v3(0.05, 0.72, 0.6), v3(-DESK_WIDTH * 0.5 + 0.04, 0.36, 0.0), DARK_METAL);
        self.paint(at, v3(0.6, 0.37, 0.04), v3(0.0, 1.07, -0.14), CHAIR_BLACK)
    }

    pub fn chair(&mut self, at: Transform) {
        self.paint(at, v3(0.46, 0.08, 0.44), v3(0.0, 0.46, 0.0), CHAIR_BLACK);
        self.block(at, v3(0.42, 0.5, 0.06), v3(0.0, 0.8, 0.21), CHAIR_BLACK, PAINT, v3(-6.0, 0.0, 0.0));
        self.paint(at, v3(0.06, 0.34, 0.06), v3(0.0, 0.26, 0.0), DARK_METAL);
        self.paint(at, v3(0.5, 0.04, 0.07), v3(0.0, 0.09, 0.0), DARK_METAL);
        self.paint(at, v3(0.07, 0.04, 0.5), v3(0.0, 0.09, 0.0), DARK_METAL);
        for side in [-0.23_f32, 0.23] {
            self.paint(at, v3(0.07, 0.07, 0.07), v3(side, 0.035, 0.0), CHAIR_BLACK);
            self.paint(at, v3(0.07, 0.07, 0.07), v3(0.0, 0.035, side), CHAIR_BLACK)
        }
    }

    pub fn simple_chair(&mut self, at: Transform) {
        self.paint(at, v3(0.46, 0.08, 0.44), v3(0.0, 0.46, 0.0), CHAIR_BLACK);
        self.block(at, v3(0.42, 0.5, 0.06), v3(0.0, 0.8, 0.21), CHAIR_BLACK, PAINT, v3(-6.0, 0.0, 0.0));
        self.paint(at, v3(0.12, 0.42, 0.12), v3(0.0, 0.22, 0.0), DARK_METAL)
    }

    /// Broad green leaves around a pot.
    pub fn plant(&mut self, at: Transform, pot: f32, tall: f32, seed: usize) {
        let mut rng = Rng::seeded(seed.try_into().unwrap());
        if pot > 0.0 {
            self.paint(at, v3(0.34, pot, 0.34), v3(0.0, pot * 0.5, 0.0), v3(0.86, 0.85, 0.82));
            self.paint(at, v3(0.29, 0.02, 0.29), v3(0.0, pot + 0.005, 0.0), v3(0.2, 0.15, 0.12))
        }
        for i in 0..11 {
            let level = (i as f32) / 10.0;
            let pitch = 25.0 + 47.0 * level + rng.range_f32(-6.0, 6.0);
            let yaw = ((i as f32) * 2.4 + rng.range_f32(-0.2, 0.2)) * 180.0 / PI;
            let place = at.mul(placed(v3(0.0, pot + tall * 0.42 * level, 0.0), v3(pitch, yaw, 0.0)));
            let length = rng.range_f32(0.42, 0.56);
            let width = rng.range_f32(0.2, 0.27);
            self.leaf(place, length, width, 0.16, GREEN.scale(rng.range_f32(0.75, 1.2)))
        }
        self.paint(at, v3(0.05, tall * 0.5, 0.05), v3(0.0, pot + tall * 0.25, 0.0), v3(0.24, 0.32, 0.18))
    }

    /// Poinsettia: green leaves below, a red star above.
    pub fn poinsettia(&mut self, at: Transform) {
        self.paint(at, v3(0.17, 0.14, 0.17), v3(0.0, 0.07, 0.0), v3(0.75, 0.62, 0.3));
        for i in 0..6 {
            self.leaf(at.mul(placed(v3(0.0, 0.15, 0.0), v3(17.2, (i as f32) * 60.0, 0.0))), 0.2, 0.11, 0.05, GREEN)
        }
        for i in 0..8 {
            let high: f32 = if i % 2 == 0 { 0.0 } else { 0.05 };
            let pitch = (0.35 + high * 6.0) * 180.0 / PI;
            self.leaf(
                at.mul(placed(v3(0.0, 0.23 + high, 0.0), v3(pitch, (i as f32) * 45.0 + 11.5, 0.0))),
                0.17,
                0.09,
                0.03,
                RED_LEAF,
            )
        }
        self.paint(at, v3(0.035, 0.03, 0.035), v3(0.0, 0.29, 0.0), v3(1.0, 0.85, 0.3))
    }

    /// Black balloons left over from the party, tied under the ceiling.
    pub fn balloons(&mut self, at: Transform, seed: usize) {
        let mut rng = Rng::seeded(seed.try_into().unwrap());
        let string = v3(0.3, 0.3, 0.34);
        for i in 0..7 {
            let turn = (i as f32) * 2.4;
            let spread: f32 = if i == 0 { 0.0 } else { 0.2 + 0.03 * (i as f32) };
            let p = v3(turn.cos() * spread, -0.3 - rng.range_f32(0.0, 0.3), turn.sin() * spread);
            let tilt = v3(rng.range_f32(-23.0, 23.0), rng.range_f32(0.0, 360.0), rng.range_f32(-23.0, 23.0));
            self.lathe(
                at.mul(placed(p, tilt)),
                &[(0.0, -0.2), (0.12, -0.14), (0.17, 0.0), (0.12, 0.14), (0.0, 0.2)],
                8,
                WHITE,
                BALLOON,
            );
            if i % 2 == 0 {
                let ribbon = rng.range_f32(0.35, 0.75);
                self.paint(at, v3(0.012, ribbon, 0.012), p.sub(v3(0.0, 0.2 + ribbon * 0.5, 0.0)), string)
            }
        }
        self.paint(at, v3(0.012, 0.3, 0.012), v3(0.0, -0.15, 0.0), string)
    }

    pub fn christmas_tree(&mut self, at: Transform) {
        self.paint(at, v3(0.16, 0.4, 0.16), v3(0.0, 0.2, 0.0), v3(0.36, 0.24, 0.15));
        // Radius, bottom and height.
        let tiers: [(f32, f32, f32); 3] = [(0.85, 0.3, 0.9), (0.66, 0.85, 0.75), (0.44, 1.35, 0.65)];
        for t in tiers {
            self.lathe(
                at.mul(placed_yaw(v3(0.0, t.1, 0.0), t.0 * 57.3)),
                &[(0.0, 0.0), (t.0, 0.0), (t.0 * 0.12, t.2)],
                7,
                v3(0.2, 0.5, 0.26),
                PAINT,
            )
        }
        for tilt in [0.0_f32, 45.0] {
            self.block(at, v3(0.17, 0.17, 0.05), v3(0.0, 2.06, 0.0), v3(1.0, 0.85, 0.3), WARM_BULB, v3(0.0, 0.0, tilt))
        }
    }

    /// One of the two strings of bulbs that take turns.
    pub fn tree_string(&mut self, which: usize) {
        let tiers: [(f32, f32, f32); 3] = [(0.85, 0.3, 0.9), (0.66, 0.85, 0.75), (0.44, 1.35, 0.65)];
        let colors: [Vec3; 4] = [v3(1.0, 0.75, 0.3), v3(1.0, 0.25, 0.15), v3(1.0, 0.8, 0.4), v3(0.35, 0.9, 0.4)];
        for i in 0..54 {
            if i % 2 != which {
                continue;
            }
            let t = (i as f32) / 54.0;
            let y = 0.42 + 1.5 * t;
            let mut radius: f32 = 0.0;
            for tier in tiers {
                if y >= tier.1 && y <= tier.1 + tier.2 {
                    radius = radius.max(tier.0 * (1.0 - 0.88 * (y - tier.1) / tier.2));
                }
            }
            let turn = t * TAU * 6.5;
            self.block(
                Transform::IDENTITY,
                v3(0.075, 0.075, 0.075),
                v3(turn.cos() * radius, y, turn.sin() * radius),
                colors[i / 2 % 4],
                BULB,
                Vec3::ZERO,
            )
        }
    }

    pub fn wreath(&mut self, at: Transform) {
        for i in 0..14 {
            let turn = TAU * (i as f32) / 14.0;
            let shade: f32 = if i % 2 == 0 { 0.85 } else { 1.15 };
            self.block(
                at,
                v3(0.17, 0.13, 0.1),
                v3(turn.cos() * 0.32, turn.sin() * 0.32, 0.0),
                v3(0.3, 0.7, 0.36).scale(shade),
                PAINT,
                v3(0.0, 0.0, turn * 180.0 / PI + 90.0),
            );
            if i % 3 == 0 {
                self.block(
                    at,
                    v3(0.05, 0.05, 0.05),
                    v3(turn.cos() * 0.3, turn.sin() * 0.3, 0.07),
                    v3(1.0, 0.7, 0.3),
                    WARM_BULB,
                    Vec3::ZERO,
                )
            }
        }
        for side in [-1.0_f32, 1.0] {
            self.block(at, v3(0.16, 0.1, 0.05), v3(0.09 * side, -0.32, 0.08), RED_LEAF, PAINT, v3(0.0, 0.0, 25.0 * side))
        }
    }

    /// Cabinet of a server, without its lights.
    pub fn rack(&mut self, at: Transform) {
        self.paint(at, v3(0.7, 2.0, 0.7), v3(0.0, 1.0, 0.0), v3(0.1, 0.1, 0.12));
        for i in 0..11 {
            self.paint(at, v3(0.6, 0.12, 0.02), v3(0.0, 0.22 + 0.16 * (i as f32), 0.355), v3(0.24, 0.25, 0.28))
        }
    }

    /// Where the rollback is done; used from the +Z side.
    pub fn terminal(&mut self, at: Transform) {
        self.paint(at, v3(1.0, 0.05, 0.5), v3(0.0, 0.92, 0.0), DARK_METAL);
        for side in [-0.45_f32, 0.45] {
            self.paint(at, v3(0.06, 0.9, 0.4), v3(side, 0.45, 0.0), DARK_METAL)
        }
        self.paint(at, v3(0.94, 0.62, 0.06), v3(0.0, 1.32, -0.18), CHAIR_BLACK);
        self.paint(at, v3(0.46, 0.025, 0.16), v3(0.0, 0.957, 0.12), v3(0.5, 0.5, 0.48));
        self.panel(at.mul(placed_yaw(v3(0.0, 1.32, -0.146), 0.0)), 0.86, 0.54, SCREEN_BLANK)
    }

    /// The kiosk of the access system: a post with a screen.
    pub fn totem(&mut self, at: Transform) {
        self.paint(at, v3(0.5, 0.05, 0.36), v3(0.0, 0.025, 0.0), DARK_METAL);
        self.paint(at, v3(0.2, 0.95, 0.12), v3(0.0, 0.5, -0.04), v3(0.72, 0.72, 0.7));
        self.paint(at, v3(0.66, 0.6, 0.08), v3(0.0, 1.26, -0.04), CHAIR_BLACK);
        self.paint(at, v3(0.14, 0.03, 0.12), v3(0.16, 0.93, 0.05), v3(0.2, 0.45, 0.95));
        self.panel(at.mul(placed_yaw(v3(0.0, 1.26, 0.004), 0.0)), 0.58, 0.52, SCREEN_BLANK)
    }

    /// Three switches in a row on a wall box; their lamps are drawn apart, because they go off.
    pub fn switch_box(&mut self, at: Transform) {
        self.paint(at, v3(0.86, 0.5, 0.07), v3(0.0, 1.45, 0.035), v3(0.62, 0.62, 0.6));
        for x in [-0.27_f32, 0.0, 0.27] {
            self.paint(at, v3(0.2, 0.3, 0.02), v3(x, 1.4, 0.08), DARK_METAL);
            self.paint(at, v3(0.09, 0.14, 0.04), v3(x, 1.42, 0.1), v3(0.85, 0.85, 0.8))
        }
    }

    /// Red wall phone, without its lamp.
    pub fn phone(&mut self, at: Transform) {
        let red = v3(0.75, 0.13, 0.1);
        let dark = red.scale(0.65);
        self.paint(at, v3(0.24, 0.34, 0.07), v3(0.0, 1.4, 0.035), red);
        self.paint(at, v3(0.07, 0.3, 0.06), v3(-0.07, 1.4, 0.1), dark);
        for y in [1.52_f32, 1.28] {
            self.paint(at, v3(0.09, 0.07, 0.08), v3(-0.07, y, 0.1), dark)
        }
        self.paint(at, v3(0.09, 0.14, 0.02), v3(0.06, 1.35, 0.075), v3(0.88, 0.86, 0.8))
    }

    /// The body of the locker, without the leaf in front.
    pub fn locker(&mut self, at: Transform) {
        let w = LOCKER_WIDTH;
        let h = LOCKER_HEIGHT;
        let d = LOCKER_DEPTH;
        self.box_of(at, v3(w, h, 0.03), v3(0.0, h * 0.5, -d * 0.5 + 0.015), LOCKER);
        self.box_of(at, v3(0.03, h, d), v3(-w * 0.5, h * 0.5, 0.0), LOCKER);
        self.box_of(at, v3(0.03, h, d), v3(w * 0.5, h * 0.5, 0.0), LOCKER);
        self.box_of(at, v3(w, 0.03, d), v3(0.0, h, 0.0), LOCKER)
    }

    /// Hinged at the origin and growing along +X.
    pub fn locker_front(&mut self, at: Transform) {
        let w = LOCKER_WIDTH;
        let middle = w * 0.5 - 0.02;
        self.box_of(at, v3(w - 0.04, 1.3, 0.03), v3(middle, 0.65, 0.0), LOCKER);
        self.box_of(at, v3(w - 0.04, 0.24, 0.03), v3(middle, 1.82, 0.0), LOCKER);
        self.box_of(at, v3(0.025, LOCKER_HEIGHT, 0.035), v3(middle, LOCKER_HEIGHT * 0.5, 0.002), PLASTIC_DARK);
        for i in 0..3 {
            self.box_of(at, v3(w - 0.04, 0.035, 0.02), v3(middle, 1.385 + 0.095 * (i as f32), 0.0), LOCKER)
        }
    }

    /// Hinged at the origin and growing along +X.
    pub fn door_leaf(&mut self, at: Transform) {
        self.box_of(at, v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.05), v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0), DOOR)
    }

    pub fn exit_leaf(&mut self, at: Transform) {
        let center = v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0);
        self.box_of(at, v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.07), center, EXIT_DOOR);
        self.box_of(at, v3(0.95, 0.07, 0.07), center.add(v3(0.0, -0.05, 0.07)), METAL)
    }

    pub fn elevator_leaf(&mut self, at: Transform) {
        self.box_of(at, v3(0.7, DOOR_HEIGHT, 0.05), v3(0.0, DOOR_HEIGHT * 0.5, 0.0), METAL)
    }

    pub fn badge(&mut self, at: Transform) {
        self.panel(at.mul(placed(v3(0.0, 0.015, 0.0), v3(-90.0, 0.0, 0.0))), 0.2, 0.26, BADGE);
        self.paint(at, v3(0.03, 0.01, 0.3), v3(0.06, 0.008, -0.24), LANYARD);
        self.block(at, v3(0.03, 0.01, 0.3), v3(-0.04, 0.008, -0.25), LANYARD, PAINT, v3(0.0, 24.0, 0.0))
    }

    pub fn batteries(&mut self, at: Transform) {
        for x in [-0.05_f32, 0.05] {
            self.box_of(at, v3(0.06, 0.17, 0.06), v3(x, 0.085, 0.0), BATTERY)
        }
    }

    pub fn lamp_frame(&mut self, at: Transform, strip: bool) {
        let size = if strip { v3(0.2, 0.05, 6.0) } else { v3(1.24, 0.05, 0.64) };
        self.box_of(at, size, v3(0.0, -0.025, 0.0), PLASTIC_LIGHT)
    }

    pub fn lamp_tube(&mut self, at: Transform, strip: bool) {
        let size = if strip { v3(0.12, 0.03, 5.98) } else { v3(1.12, 0.03, 0.52) };
        self.box_of(at, size, v3(0.0, -0.055, 0.0), TUBE)
    }
}

// --- Daniel, in the pieces that move. Origin of each one at its joint, facing -Z.
#[derive(Default)]
pub struct DanielMeshes {
    pub left_leg: Mesh,
    pub right_leg: Mesh,
    pub torso: Mesh,
    pub head: Mesh,
    pub left_arm: Mesh,
    pub right_arm: Mesh,
}

impl DanielMeshes {
    pub fn build() -> DanielMeshes {
        let mut d = DanielMeshes::default();
        let origin = Transform::IDENTITY;
        daniel_leg(&mut d.left_leg);
        daniel_leg(&mut d.right_leg);
        daniel_arm(&mut d.left_arm);
        daniel_arm(&mut d.right_arm);
        // The phone he never puts down.
        d.right_arm.box_of(origin, v3(0.09, 0.03, 0.17), v3(0.0, -0.89, 0.0), TUBE);
        d.torso.box_of(origin, v3(0.52, 0.74, 0.26), v3(0.0, 0.33, 0.0), SUIT);
        d.torso.box_of(origin, v3(0.62, 0.12, 0.28), v3(0.0, 0.66, 0.0), SUIT);
        d.torso.panel(placed_yaw(v3(0.0, 0.35, -0.145), 180.0), 0.5, 0.72, SHIRT);
        d.torso.paint(origin, v3(0.12, 0.12, 0.12), v3(0.0, 0.76, 0.0), FLESH);
        daniel_lanyard(&mut d.torso, 0.7, 0.34, -0.155);
        daniel_head(&mut d.head);
        d
    }
}

pub fn daniel_leg(m: &mut Mesh) {
    m.paint(Transform::IDENTITY, v3(0.17, 0.96, 0.19), v3(0.0, -0.48, 0.0), v3(0.13, 0.13, 0.16));
    m.paint(Transform::IDENTITY, v3(0.16, 0.09, 0.33), v3(0.0, -0.975, -0.06), BLACK)
}

pub fn daniel_arm(m: &mut Mesh) {
    m.box_of(Transform::IDENTITY, v3(0.12, 0.72, 0.14), v3(0.0, -0.34, 0.0), SUIT);
    m.paint(Transform::IDENTITY, v3(0.1, 0.03, 0.12), v3(0.0, -0.71, 0.0), CLOTH_WHITE);
    m.box_of(Transform::IDENTITY, v3(0.09, 0.16, 0.1), v3(0.0, -0.79, 0.0), SKIN)
}

/// A ribbon from the neck down to the badge.
pub fn daniel_lanyard(m: &mut Mesh, top: f32, bottom: f32, front: f32) {
    let run = top - bottom;
    let origin = Transform::IDENTITY;
    for side in [-1.0_f32, 1.0] {
        let tilt = (0.09_f32).atan2(run) * 180.0 / PI;
        m.block(
            origin,
            v3(0.024, (run * run + 0.0081).sqrt(), 0.012),
            v3(0.045 * side, (top + bottom) * 0.5, front),
            LANYARD,
            PAINT,
            v3(0.0, 0.0, -tilt * side),
        )
    }
    m.paint(origin, v3(0.1, 0.13, 0.012), v3(0.0, bottom - 0.065, front), CLOTH_WHITE);
    m.panel(placed_yaw(v3(0.0, bottom - 0.065, front - 0.008), 180.0), 0.1, 0.13, BADGE)
}

/// Spiky hair, dark on top and grey on the sides; thick moustache and a tuft under the lip.
pub fn daniel_head(m: &mut Mesh) {
    let origin = Transform::IDENTITY;
    let dark = v3(0.13, 0.12, 0.12);
    let grey = v3(0.72, 0.72, 0.74);
    m.box_of(origin, v3(0.25, 0.33, 0.25), v3(0.0, 0.165, 0.0), SKIN);
    m.panel(placed_yaw(v3(0.0, 0.165, -0.13), 180.0), 0.25, 0.33, FACE);
    m.paint(origin, v3(0.265, 0.05, 0.265), v3(0.0, 0.335, 0.002), dark);
    m.paint(origin, v3(0.035, 0.19, 0.22), v3(-0.136, 0.245, 0.03), grey);
    m.paint(origin, v3(0.035, 0.19, 0.22), v3(0.136, 0.245, 0.03), grey);
    m.paint(origin, v3(0.26, 0.2, 0.02), v3(0.0, 0.235, 0.133), grey);
    m.paint(origin, v3(0.15, 0.036, 0.03), v3(0.0, 0.143, -0.142), dark);
    m.paint(origin, v3(0.03, 0.035, 0.03), v3(-0.08, 0.126, -0.14), dark);
    m.paint(origin, v3(0.03, 0.035, 0.03), v3(0.08, 0.126, -0.14), dark);
    m.paint(origin, v3(0.035, 0.035, 0.025), v3(0.0, 0.025, -0.138), dark);
    let mut rng = Rng::seeded(7);
    for x in 0..5 {
        for z in 0..4 {
            let tall = rng.range_f32(0.07, 0.13);
            let tilt = v3(rng.range_f32(-22.0, 10.0), 0.0, (2.0 - (x as f32)) * 7.0 + rng.range_f32(-8.0, 8.0));
            m.block(
                origin,
                v3(0.035, tall, 0.035),
                v3(-0.1 + 0.05 * (x as f32), 0.355 + tall * 0.4, -0.1 + 0.066 * (z as f32)),
                dark,
                PAINT,
                tilt,
            )
        }
    }
}
