//! The four colleagues as meshes: stuck in a gesture, and on their feet. Origin at the feet, facing -Z.

use crate::prelude::*;

const fn cloth(tint: Vec3) -> Look {
    stuff(T_WEAVE, tint, 2.2)
}

const JEANS: Look = cloth(v3(0.62, 0.8, 1.2));
const TROUSERS: [Look; 4] = [JEANS, JEANS, cloth(v3(0.5, 0.48, 0.52)), cloth(v3(0.75, 0.72, 0.8))];
const DARK_SHOE: Look = stuff(T_PLASTIC, v3(0.3, 0.28, 0.28), 3.0);
const SHOES: [Look; 4] = [DARK_SHOE, DARK_SHOE, DARK_SHOE, stuff(T_PLAIN, v3(0.95, 0.94, 0.9), 3.0)];
const NAVY: Look = cloth(v3(0.34, 0.46, 0.95));
const PALE_COTTON: Look = cloth(v3(1.85, 1.75, 1.6));
const ROYAL: Look = cloth(v3(0.38, 0.72, 2.1));
const LEATHER: Look = stuff(T_PLASTIC, v3(0.42, 0.36, 0.35), 2.0);
const SLEEVES: [Look; 4] = [PLAID, NAVY, cloth(v3(0.34, 0.33, 0.35)), ROYAL];
const RIBBON: Vec3 = v3(0.16, 0.36, 0.85);
pub const STAND_HIP: f32 = 0.88;
pub const SEAT_HIP: f32 = 0.54;

/// The pieces of each colleague, in the order they are built.
pub const B_THIGH: usize = 0;
pub const B_SHIN: usize = 1;
pub const B_TORSO: usize = 2;
pub const B_HEAD: usize = 3;
pub const B_ARM: usize = 4;
pub const B_FOREARM: usize = 5;
pub const B_STUCK_LEGS: usize = 6;
pub const B_STUCK_TORSO: usize = 7;

/// What only the stuck one has: the mug, or an arm that is crossed.
pub const B_STUCK_ARM: usize = 8;
pub const BODY_PIECES: usize = 9;

/// The pieces of the four, one after the other.
pub fn build_people(detail: u8) -> Vec<Mesh> {
    let everybody = [Who::Expenses, Who::Meeting, Who::Contract, Who::Deploy];
    let builders: [fn(&mut Mesh, Who); BODY_PIECES] = [
        Mesh::thigh_of,
        Mesh::shin_of,
        |m, who| m.torso_of(who, false),
        Mesh::head_of,
        Mesh::arm_of,
        Mesh::forearm_of,
        Mesh::stuck_legs,
        |m, who| m.torso_of(who, true),
        Mesh::stuck_arm,
    ];
    in_parallel(everybody.len() * BODY_PIECES, |i| {
        let mut m = Mesh { detail, ..Mesh::default() };
        builders[i % BODY_PIECES](&mut m, everybody[i / BODY_PIECES]);
        m.bake_parts();
        m
    })
}

pub const HERE: Transform = Transform::IDENTITY;
pub const NO_TURN: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

/// Of the head of somebody, as `head_point` is of his: from the neck, 0.29 m high.
pub fn human_point(turn: f32, high: f32) -> Vec3 {
    let r = (1.0 - high.abs().powf(2.6)).max(0.0).sqrt();
    let side = turn.abs();
    let bump = |a: f32, b: f32| (-(a * a + b * b)).exp();
    let low = (-high).max(0.0);
    let wide = 0.088 * r * (1.0 - 0.24 * low * low);
    let deep = 0.106 * r;
    let mut ahead = 0.022 * bump(turn / 0.12, (high + 0.12) / 0.13) + 0.012 * bump(turn / 0.17, (high + 0.22) / 0.07);
    ahead += 0.006 * bump((side - 0.4) / 0.36, (high - 0.27) / 0.08)
        - 0.011 * bump((side - HUMAN_EYE.0) / 0.2, (high - HUMAN_EYE.1) / 0.1);
    ahead += 0.005 * bump(turn / 0.24, (high - HUMAN_MOUTH) / 0.09) + 0.01 * bump(turn / 0.3, (high + 0.86) / 0.13);
    v3(turn.sin() * wide, 0.148 + 0.15 * high, -turn.cos() * deep - ahead)
}

/// From one turn to another, going behind the head.
fn around(from: f32, count: usize) -> Vec<f32> {
    (0..=count).map(|i| from + (TAU - 2.0 * from) * i as f32 / count as f32).collect()
}

const fn hair(tint: Vec3) -> Look {
    stuff(T_HAIR, tint, 5.0)
}

impl Mesh {
    /// A tube through points of (x, y, z), half width and half depth, with its width along X.
    pub fn tube(&mut self, points: &[(f32, f32, f32, f32, f32)], sides: usize, look: Look) {
        let points: Vec<_> = points.iter().map(|(x, y, z, w, d)| (v3(*x, *y, *z), *w, *d)).collect();
        self.limb(&points, Vec3::X, round(sides), 1.0, look)
    }

    fn thigh_of(&mut self, who: Who) {
        let leg = [
            (0.0, 0.05, 0.0, 0.085, 0.095),
            (0.0, -0.1, 0.0, 0.086, 0.097),
            (0.0, -0.3, -0.005, 0.07, 0.078),
            (0.0, -0.45, 0.0, 0.062, 0.068),
        ];
        self.tube(&leg, 9, TROUSERS[who.index()])
    }

    fn shoe(&mut self, at: Vec3, look: Look) {
        let sole = [
            (0.05, 0.062, 0.026, 0.026),
            (0.045, 0.03, 0.042, 0.044),
            (0.042, -0.05, 0.043, 0.042),
            (0.03, -0.13, 0.048, 0.03),
            (0.026, -0.19, 0.03, 0.022),
        ]
        .map(|(y, z, w, d)| (at.add(v3(0.0, y, z)), w, d));
        self.limb(&sole, Vec3::X, round(8), 1.0, look)
    }

    fn shin_of(&mut self, who: Who) {
        let leg = [
            (0.0, 0.03, 0.0, 0.063, 0.069),
            (0.0, -0.1, 0.006, 0.062, 0.07),
            (0.0, -0.28, 0.0, 0.056, 0.062),
            (0.0, -0.41, 0.0, 0.062, 0.07),
        ];
        self.tube(&leg, 9, TROUSERS[who.index()]);
        self.shoe(v3(0.0, -0.46, 0.0), SHOES[who.index()])
    }

    fn arm_of(&mut self, who: Who) {
        let wide = if who == Who::Contract { 1.18 } else { 1.0 };
        let arm = [(0.035, 0.052, 0.058), (0.0, 0.066, 0.07), (-0.14, 0.056, 0.06), (-0.3, 0.05, 0.053)]
            .map(|(y, w, d)| (0.0, y, 0.0, w * wide, d * wide));
        if self.detail == RICH {
            return self.rich_arm(&arm, SLEEVES[who.index()]);
        }
        self.tube(&arm, 9, SLEEVES[who.index()])
    }

    fn forearm_of(&mut self, who: Who) {
        let i = who.index();
        self.tube(&[(0.0, 0.02, 0.0, 0.043, 0.046), (0.0, -0.1, 0.0, 0.041, 0.043), (0.0, -0.27, 0.0, 0.029, 0.027)], 8, SKIN);
        if who == Who::Contract || who == Who::Deploy {
            // The sleeve ends above the elbow.
            self.tube(&[(0.0, 0.03, 0.0, 0.052, 0.055), (0.0, -0.03, 0.0, 0.054, 0.057)], 9, SLEEVES[i])
        } else {
            self.tube(
                &[(0.0, 0.03, 0.0, 0.051, 0.054), (0.0, -0.1, 0.0, 0.049, 0.051), (0.0, -0.23, 0.0, 0.042, 0.043)],
                9,
                SLEEVES[i],
            )
        }
        self.fist(v3(0.0, -0.27, 0.0), v3(0.0, -1.0, 0.0), Vec3::Z)
    }

    /// A hand half closed. `across` goes from one knuckle to the other.
    fn fist(&mut self, wrist: Vec3, way: Vec3, across: Vec3) {
        if self.detail == RICH {
            return self.rich_fist(wrist, way, across);
        }
        let palm = way.cross(across).normalize_or_zero();
        let at = |along: f32, out: f32| wrist.add(way.scale(along)).add(palm.scale(out));
        self.limb(
            &[(at(-0.01, 0.0), 0.027, 0.023), (at(0.04, 0.0), 0.041, 0.02), (at(0.085, 0.002), 0.042, 0.018)],
            across,
            round(8),
            1.0,
            SKIN,
        );
        for i in 0..4 {
            let side = across.scale((i as f32 - 1.5) * 0.02);
            let finger = [(0.08, 0.0), (0.115, 0.008), (0.14, 0.026), (0.145, 0.045)]
                .map(|(along, out)| (at(along, out).add(side), 0.0098, 0.0098));
            self.limb(&finger, across, round(5), 1.0, SKIN)
        }
        let thumb = [(0.025, 0.008, 0.03), (0.06, 0.02, 0.052), (0.095, 0.03, 0.05)]
            .map(|(along, out, off)| (at(along, out).sub(across.scale(off)), 0.011, 0.011));
        self.limb(&thumb, across, round(5), 1.0, SKIN)
    }

    pub fn stuck_legs(&mut self, who: Who) {
        let look = TROUSERS[who.index()];
        for side in [-0.11_f32, 0.11] {
            if who.is_seated() {
                let leg = [
                    (side * 0.9, SEAT_HIP + 0.02, 0.06, 0.085, 0.085),
                    (side, SEAT_HIP + 0.02, -0.1, 0.085, 0.09),
                    (side, SEAT_HIP + 0.01, -0.32, 0.07, 0.074),
                    (side, SEAT_HIP - 0.05, -0.41, 0.064, 0.07),
                    (side, 0.32, -0.4, 0.06, 0.066),
                    (side, 0.1, -0.38, 0.058, 0.064),
                ];
                self.tube(&leg, 9, look);
                self.shoe(v3(side, 0.0, -0.37), SHOES[who.index()])
            } else {
                let leg = [
                    (side, 0.93, 0.0, 0.085, 0.095),
                    (side, 0.76, 0.0, 0.086, 0.096),
                    (side * 1.05, 0.46, -0.015, 0.064, 0.072),
                    (side * 1.1, 0.34, 0.0, 0.062, 0.07),
                    (side * 1.1, 0.07, 0.01, 0.062, 0.07),
                ];
                self.tube(&leg, 9, look);
                self.shoe(v3(side * 1.1, 0.0, 0.01), SHOES[who.index()])
            }
        }
    }

    /// The arm that holds the mug, or the one that is crossed: its forearm belongs to the chest.
    fn stuck_arm(&mut self, who: Who) {
        if who == Who::Contract {
            self.arm_of(who);
            return;
        }
        self.forearm_of(who);
        let red = stuff(T_PLASTIC, v3(1.5, 0.36, 0.3), 3.0);
        self.cup(placed(v3(0.0, -0.4, -0.07), v3(0.0, 90.0, 0.0)), red)
    }

    /// A ribbon from the neck down to the badge. `front` is where the chest ends.
    pub fn ribbon(&mut self, top: f32, bottom: f32, front: f32, color: Vec3, card: Option<Vec3>) {
        let look = stuff(T_WEAVE, color.scale(1.7), 3.0);
        for side in [-1.0_f32, 1.0] {
            let points = [
                (0.07 * side, top + 0.02, -0.03, 0.01, 0.003),
                (0.07 * side, top - 0.06, front * 0.93, 0.01, 0.003),
                (0.04 * side, (top + bottom) * 0.5, front - 0.004, 0.01, 0.003),
                (0.004 * side, bottom, front - 0.004, 0.01, 0.003),
            ];
            self.tube(&points, 4, look)
        }
        let at = placed(v3(0.0, bottom - 0.065, front - 0.004), v3(0.0, 180.0, 4.0));
        self.rounded(at, v3(0.1, 0.13, 0.008), 0.0, stuff(T_PLASTIC, card.unwrap_or(grey(1.3)), 2.0));
        self.panel(at.mul(placed(v3(0.0, 0.0, 0.006), Vec3::ZERO)), 0.09, 0.12, BADGE)
    }

    /// From the hips to the neck. `belly` is how much rounder than the others.
    fn trunk(&mut self, look: Look, belly: f32) {
        let rows = [
            (-0.07, 0.0, 0.15, 0.11),
            (0.03, 0.0, 0.172, 0.122 + belly * 0.5),
            (0.16, -belly * 0.4, 0.172 + belly * 0.5, 0.122 + belly),
            (0.33, 0.0, 0.196, 0.13 + belly * 0.4),
            (0.45, 0.004, 0.222, 0.118),
            (0.52, 0.01, 0.188, 0.094),
            (0.57, 0.014, 0.09, 0.075),
        ]
        .map(|(y, z, w, d)| (v3(0.0, y, z), w, d));
        self.limb(&rows, Vec3::X, Wrap { square: 0.88, ..round(16) }, 1.0, look);
        self.tube(&[(0.0, 0.53, 0.012, 0.062, 0.062), (0.0, 0.6, 0.005, 0.054, 0.056), (0.0, 0.68, 0.0, 0.05, 0.055)], 9, SKIN)
    }

    pub fn torso_of(&mut self, who: Who, stuck: bool) {
        match who {
            Who::Expenses => {
                self.trunk(PLAID, 0.01);
                // The pocket, and the hood around the neck.
                self.rounded(placed(v3(0.0, 0.1, -0.126), v3(3.0, 0.0, 0.0)), v3(0.27, 0.15, 0.03), 0.013, PLAID);
                let collar = around(0.55, 12)
                    .into_iter()
                    .map(|turn| (v3(turn.sin() * 0.115, 0.565 - 0.025 * turn.cos(), 0.02 - turn.cos() * 0.105), 0.032, 0.04))
                    .collect::<Vec<_>>();
                self.limb(&collar, Vec3::Y, round(7), 2.0, PLAID);
                for side in [-0.05, 0.05] {
                    self.wire(
                        HERE,
                        &[(side, 0.53, -0.1), (side * 1.1, 0.44, -0.137), (side, 0.36, -0.145)],
                        0.005,
                        4,
                        PALE_COTTON,
                    )
                }
                self.ribbon(0.55, 0.3, -0.146, RIBBON, None)
            }
            Who::Meeting => {
                self.trunk(PALE_COTTON, 0.0);
                // The raglan seam: the sleeve's colour climbs diagonally to the collar.
                for side in [-1.0_f32, 1.0] {
                    let seam = [
                        (0.235 * side, 0.4, 0.004, 0.045, 0.085),
                        (0.2 * side, 0.475, 0.006, 0.055, 0.113),
                        (0.13 * side, 0.535, 0.012, 0.05, 0.095),
                        (0.075 * side, 0.572, 0.014, 0.035, 0.074),
                    ];
                    self.tube(&seam, 9, NAVY)
                }
                // Sunglasses hanging from the collar.
                for side in [-0.034_f32, 0.034] {
                    self.ball(placed(v3(side, 0.44, -0.133), v3(10.0, 0.0, 0.0)), v3(0.03, 0.022, 0.008), 9, DARK_SHOE)
                }
                self.wire(HERE, &[(-0.06, 0.455, -0.132), (0.0, 0.452, -0.138), (0.06, 0.455, -0.132)], 0.005, 5, DARK_SHOE);
                self.ribbon(0.55, 0.26, -0.138, RIBBON, None)
            }
            Who::Contract => {
                self.trunk(cloth(v3(0.34, 0.33, 0.35)), 0.035);
                // The vest: the front as it was drawn, and leather over the back and the sides.
                let rows = [
                    (-0.05, 0.0, 0.18, 0.137),
                    (0.06, -0.006, 0.194, 0.156),
                    (0.17, -0.012, 0.2, 0.168),
                    (0.33, 0.0, 0.208, 0.156),
                    (0.45, 0.004, 0.216, 0.132),
                    (0.545, 0.014, 0.15, 0.098),
                ]
                .map(|(y, z, w, d)| (v3(0.0, y, z), w, d));
                let first = self.vertices.len();
                let front = Wrap { sides: 12, from: PI * 0.5, to: PI * 1.5, square: 0.88, closed: false };
                self.limb(&rows, Vec3::X, front, 1.0, Look { tile: T_VEST, ..PAINT });
                for c in &mut self.vertices[first..] {
                    c.uv = Vec2::new((0.5 - c.at.x / 0.44).clamp(0.0, 0.999), (0.56 - c.at.y) / 0.62)
                }
                self.limb(&rows, Vec3::X, Wrap { from: -PI * 0.5, to: PI * 0.5, ..front }, 1.0, LEATHER);
                // Patches on the back too: he is often seen from behind.
                for (y, w, h) in [(0.43, 0.27, 0.06), (0.28, 0.18, 0.15), (0.11, 0.27, 0.055)] {
                    self.rounded(
                        placed(v3(0.0, y, 0.158 - 0.12 * (y - 0.28).abs()), v3(if y > 0.4 { 9.0 } else { 0.0 }, 0.0, 0.0)),
                        v3(w, h, 0.012),
                        0.0,
                        stuff(T_PAPER, WHITE, 2.0),
                    )
                }
                if stuck {
                    // Forearms one over the other.
                    let left = [
                        (-0.29, 0.27, -0.12, 0.05, 0.05),
                        (-0.2, 0.2, -0.22, 0.046, 0.048),
                        (0.0, 0.225, -0.255, 0.04, 0.042),
                        (0.13, 0.26, -0.225, 0.03, 0.032),
                    ];
                    let right = left.map(|(x, y, z, w, d)| (-x, y + 0.045, z - 0.035, w, d));
                    for arm in [left, right] {
                        let points = arm.map(|(x, y, z, w, d)| (v3(x, y, z), w, d));
                        self.limb(&points, Vec3::Y, round(8), 1.0, SKIN)
                    }
                    self.fist(v3(0.13, 0.26, -0.225), v3(0.95, 0.2, 0.25).normalize_or_zero(), Vec3::Y);
                    self.fist(v3(-0.13, 0.305, -0.26), v3(-0.95, 0.2, 0.25).normalize_or_zero(), Vec3::Y)
                }
                self.ribbon(0.55, 0.12, -0.18, RIBBON, None)
            }
            Who::Deploy => {
                self.trunk(ROYAL, 0.0);
                for side in [-1.0_f32, 1.0] {
                    let collar = [
                        (0.075 * side, 0.565, 0.06, 0.02, 0.012),
                        (0.085 * side, 0.57, -0.02, 0.024, 0.012),
                        (0.045 * side, 0.545, -0.085, 0.03, 0.01),
                        (0.02 * side, 0.5, -0.112, 0.012, 0.006),
                    ];
                    self.tube(&collar, 6, ROYAL)
                }
                self.ribbon(0.55, 0.28, -0.136, v3(0.1, 0.1, 0.12), Some(v3(0.62, 1.2, 0.62)))
            }
        }
    }

    fn face_of(&mut self, face: u32) {
        if self.detail == RICH {
            return self.rich_face(face);
        }
        let (first, begin) = (self.vertices.len(), self.indices.len());
        let (heights, front, back) = head_cuts(self);
        head_patch(self, human_point, HERE, &front, &heights, 0.0, stuff(face, WHITE, 1.0), true);
        head_patch(self, human_point, HERE, &back, &heights, 0.0, SKIN, false);
        self.smooth(first, begin);
        for side in [-1.0_f32, 1.0] {
            let ear = human_point(side * PI * 0.53, 0.0);
            self.ball(placed(ear, v3(8.0, side * -22.0, 0.0)), v3(0.01, 0.032, 0.02), 7, SKIN)
        }
        self.blockers.push(Blocker::Ball { at: v3(0.0, 0.15, 0.0), radius: 0.08 })
    }

    /// Over the skull and down behind the ears to `low`.
    fn short_hair(&mut self, low: f32, off: f32, look: Look) {
        let (first, begin) = (self.vertices.len(), self.indices.len());
        let count = if self.is_fine() { 14 } else { 8 };
        head_patch(self, human_point, HERE, &around(0.0, count), &[1.0, 0.93, 0.8, 0.62], off * 1.3, look, false);
        let rows = [0.7, 0.45, 0.2, (0.2 + low) * 0.5, low];
        head_patch(self, human_point, HERE, &around(1.18, count), &rows, off, look, false);
        self.smooth(first, begin)
    }

    pub fn head_of(&mut self, who: Who) {
        match who {
            Who::Expenses => {
                self.face_of(T_FACE_HOODED);
                let dark = hair(v3(0.62, 0.45, 0.36));
                self.tube(
                    &[(0.0, 0.045, -0.085, 0.052, 0.03), (0.0, 0.005, -0.09, 0.045, 0.034), (0.0, -0.035, -0.088, 0.02, 0.016)],
                    8,
                    dark,
                );
                // The hood, open around the face.
                let (first, begin) = (self.vertices.len(), self.indices.len());
                let count = if self.is_fine() { 16 } else { 9 };
                head_patch(self, human_point, HERE, &around(0.0, count), &[1.0, 0.95, 0.86, 0.74], 0.04, PLAID, false);
                head_patch(
                    self,
                    human_point,
                    HERE,
                    &around(0.92, count),
                    &[0.78, 0.5, 0.2, -0.15, -0.5, -0.8],
                    0.04,
                    PLAID,
                    false,
                );
                self.smooth(first, begin);
                let out = |turn: f32, high: f32| {
                    let p = human_point(turn, high);
                    p.add(p.sub(v3(0.0, 0.14, 0.0)).normalize_or_zero().scale(0.034))
                };
                let edge = [(0.92, -0.8), (0.94, -0.45), (0.93, 0.0), (0.9, 0.4), (0.66, 0.7), (0.0, 0.8)];
                let mut hem: Vec<_> = edge.iter().map(|(t, h)| (out(-t, *h), 0.016, 0.016)).collect();
                hem.extend(edge.iter().rev().skip(1).map(|(t, h)| (out(*t, *h), 0.016, 0.016)));
                self.limb(&hem, Vec3::Z, round(6), 1.0, PLAID)
            }
            Who::Meeting => {
                let dark = hair(v3(0.5, 0.42, 0.38));
                self.face_of(T_FACE_STUBBLE);
                self.short_hair(-0.2, 0.009, dark);
                // Combed up at the front.
                let quiff = [
                    (-0.07, 0.265, -0.07, 0.02, 0.02),
                    (-0.03, 0.305, -0.085, 0.032, 0.034),
                    (0.03, 0.312, -0.08, 0.032, 0.034),
                    (0.07, 0.27, -0.065, 0.018, 0.02),
                ];
                let points = quiff.map(|(x, y, z, w, d)| (v3(x, y, z), w, d));
                self.limb(&points, Vec3::Y, round(8), 1.0, dark)
            }
            Who::Contract => {
                let brown = hair(v3(1.35, 0.92, 0.6));
                self.face_of(T_FACE_LONGBEARD);
                self.short_hair(-0.45, 0.011, brown);
                self.ball(placed(v3(0.0, 0.215, 0.135), Vec3::ZERO), v3(0.045, 0.045, 0.04), 9, brown);
                self.tube(
                    &[
                        (0.0, 0.2, 0.15, 0.03, 0.028),
                        (0.0, 0.1, 0.165, 0.036, 0.028),
                        (0.0, -0.04, 0.16, 0.032, 0.024),
                        (0.0, -0.16, 0.15, 0.006, 0.006),
                    ],
                    8,
                    brown,
                );
                let beard = [
                    (0.0, 0.075, -0.062, 0.066, 0.045),
                    (0.0, 0.025, -0.085, 0.07, 0.05),
                    (0.0, -0.07, -0.115, 0.066, 0.045),
                    (0.0, -0.17, -0.135, 0.046, 0.033),
                    (0.0, -0.26, -0.135, 0.008, 0.008),
                ];
                self.tube(&beard, 10, brown);
                // The moustache that joins it.
                for side in [-1.0_f32, 1.0] {
                    let lip = [(0.004, -0.36), (0.3, -0.42), (0.62, -0.62)]
                        .map(|(turn, high)| (human_point(side * turn, high).sub(v3(0.0, 0.0, 0.004)), 0.011, 0.011));
                    self.limb(&lip, Vec3::Y, round(6), 1.0, brown)
                }
            }
            Who::Deploy => {
                self.face_of(T_FACE_YOUNG);
                let brown = hair(v3(1.0, 0.68, 0.46));
                self.short_hair(-0.1, 0.008, brown);
                // Short curls around the skull, leaving the face clear.
                let mut rng = Rng::seeded(21);
                let count = if self.is_fine() { 64 } else { 26 };
                for i in 0..count {
                    let turn = i as f32 * 2.4;
                    let high = 0.98 - 1.05 * i as f32 / count as f32;
                    if turn.cos() > 0.35 && high < 0.62 {
                        continue;
                    }
                    let root = human_point(turn, high);
                    let out = root.sub(v3(0.0, 0.15, 0.0)).normalize_or_zero().scale(0.014);
                    let size = rng.range_f32(0.02, 0.03) * if self.is_fine() { 1.0 } else { 1.35 };
                    let look = Look { tint: brown.tint.scale(rng.range_f32(0.75, 1.25)), ..brown };
                    self.ball(
                        placed(root.add(out), v3(rng.range_f32(0.0, 90.0), turn * 50.0, 0.0)),
                        v3(size, size * 0.8, size),
                        6,
                        look,
                    )
                }
            }
        }
    }
}

// --- Poses
/// A mesh of the catalogue, where it is and how much it glows.
#[derive(Clone, Copy)]
pub struct Prop {
    pub mesh: usize,
    pub at: Transform,
}

pub fn piece(who: Who, part: usize) -> usize {
    who.index() * BODY_PIECES + part
}

/// What somebody shows about Daniel, each from 0 to 1, and where he is: degrees to the left of where they face.
#[derive(Clone, Copy, Default)]
pub struct Manner {
    pub hush: f32,
    pub fright: f32,
    pub tell: f32,
    pub toward: f32,
}

impl Manner {
    pub fn is_calm(&self) -> bool {
        self.hush.max(self.fright).max(self.tell) <= 0.0
    }
}

/// How each part is turned, in degrees; positive x is forward for what hangs and backward for what stands.
#[derive(Clone, Copy)]
struct Joints {
    hip: f32,
    torso: Vec3,
    head: Vec3,
    /// Of the shoulder and of the elbow, on the left and on the right.
    arms: [(Vec3, Vec3); 2],
    thighs: [f32; 2],
    shins: [f32; 2],
}

impl Joints {
    fn toward(self, to: Joints, t: f32) -> Joints {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let arm = |i: usize| (self.arms[i].0.lerp(to.arms[i].0, t), self.arms[i].1.lerp(to.arms[i].1, t));
        Joints {
            hip: mix(self.hip, to.hip),
            torso: self.torso.lerp(to.torso, t),
            head: self.head.lerp(to.head, t),
            arms: [arm(0), arm(1)],
            thighs: [mix(self.thighs[0], to.thighs[0]), mix(self.thighs[1], to.thighs[1])],
            shins: [mix(self.shins[0], to.shins[0]), mix(self.shins[1], to.shins[1])],
        }
    }

    /// Small: on the keyboard whoever has one, with the hands over the head whoever does not.
    fn hushed(self, who: Who, seated: bool, tremble: Vec3) -> Joints {
        if seated && who == Who::Expenses {
            // Each hand strikes the keys at its own time.
            let arm = |x: f32, side: f32| (v3(60.0, 0.0, -5.0 * side), v3(50.0 + x * 9.0, 0.0, 0.0));
            let arms = [arm(tremble.x, -1.0), arm(tremble.z, 1.0)];
            return Joints { torso: v3(-20.0, 0.0, 0.0), head: v3(-16.0, tremble.y * 2.0, 0.0), arms, ..self };
        }
        let over = |side: f32| (v3(148.0, 0.0, -20.0 * side), v3(118.0, 0.0, -14.0 * side));
        // Michel does not let go of his coffee.
        let holds_mug = who == Who::Meeting && !seated;
        let arms = [over(-1.0), if holds_mug { (v3(62.0, 0.0, -10.0), v3(78.0, 0.0, -14.0)) } else { over(1.0) }];
        let small = Joints { torso: v3(-34.0, 0.0, 0.0), head: v3(-20.0, 0.0, 0.0).add(tremble), arms, ..self };
        if seated {
            return small;
        }
        Joints { hip: 0.52, thighs: [76.0, 70.0], shins: [-130.0, -124.0], ..small }
    }

    /// Stiff, away from him and with the hands up, looking at his face.
    fn frightened(self, toward: f32, tremble: Vec3) -> Joints {
        let look = toward.clamp(-78.0, 78.0);
        let away = if look > 0.0 { -1.0 } else { 1.0 };
        let up = |side: f32| (v3(52.0, 0.0, 8.0 * side).add(tremble), v3(100.0, 0.0, -8.0 * side).add(tremble));
        Joints {
            torso: v3(7.0, look * 0.15, 7.0 * -away).add(tremble.scale(0.4)),
            head: v3(16.0, look * 0.85, 0.0).add(tremble),
            arms: [up(-1.0), up(1.0)],
            ..self
        }
    }

    /// One arm to where he went, and the other hand beside the mouth.
    fn telling(self, toward: f32) -> Joints {
        let left = toward > 0.0;
        let point = (v3(84.0, toward.clamp(-125.0, 125.0), 0.0), v3(4.0, 0.0, 0.0));
        let hush = |side: f32| (v3(62.0, 0.0, -16.0 * side), v3(112.0, 0.0, -22.0 * side));
        Joints {
            torso: v3(-6.0, 0.0, 0.0),
            head: v3(-4.0, toward.clamp(-60.0, 60.0) * 0.5, 0.0),
            arms: if left { [point, hush(1.0)] } else { [hush(-1.0), point] },
            ..self
        }
    }

    fn with_manner(self, who: Who, seated: bool, m: Manner, tremble: Vec3) -> Joints {
        let mut low = self.toward(self.hushed(who, seated, tremble), m.hush);
        if m.hush > 0.0 && !seated {
            low.hip = low.height_of_legs()
        }
        low.toward(self.frightened(m.toward, tremble.scale(1.6)), m.fright).toward(self.telling(m.toward), m.tell)
    }

    /// How high the hips are for the feet to be on the floor, on the toes when the shins lean.
    fn height_of_legs(&self) -> f32 {
        let of = |i: usize| {
            let (thigh, shin) = (radians(self.thighs[i]), radians(self.thighs[i] + self.shins[i]));
            0.42 * thigh.cos() + 0.46 * shin.cos() + 0.19 * (-shin.sin()).max(0.0)
        };
        of(0).max(of(1))
    }

    fn put_arms(&self, who: Who, torso: Transform, holds_mug: bool, parts: &mut Vec<Prop>) {
        for (i, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let arm = torso.mul(placed(v3(0.28 * side, 0.5, 0.0), self.arms[i].0));
            parts.push(Prop { mesh: piece(who, B_ARM), at: arm });
            let forearm = if holds_mug && i == 1 { B_STUCK_ARM } else { B_FOREARM };
            parts.push(Prop { mesh: piece(who, forearm), at: arm.mul(placed(v3(0.0, -0.28, 0.0), self.arms[i].1)) })
        }
    }

    fn put_legs(&self, who: Who, root: Transform, parts: &mut Vec<Prop>) {
        for (i, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let leg = root.mul(placed(v3(0.11 * side, self.hip, 0.0), v3(self.thighs[i], 0.0, 0.0)));
            parts.push(Prop { mesh: piece(who, B_THIGH), at: leg });
            parts.push(Prop { mesh: piece(who, B_SHIN), at: leg.mul(placed(v3(0.0, -0.42, 0.0), v3(self.shins[i], 0.0, 0.0))) })
        }
    }
}

/// Eleven times a second, another tremble, so that it looks like the movement of a puppet.
fn tremble_of(who: Who, elapsed: f32) -> Rng {
    Rng::seeded((((elapsed * 11.0) as usize) * 4 + who.index()).try_into().unwrap())
}

/// On his feet.
pub fn standing_body(who: Who, pose: BodyPose, manner: Manner, elapsed: f32, parts: &mut Vec<Prop>) {
    let root = placed_yaw(pose.at, pose.yaw * 180.0 / PI);
    let beat = pose.stride * PI;
    let swing: f32 = if pose.moving { beat.sin() * 30.0 } else { 0.0 };
    let bounce: f32 = if pose.moving { beat.cos().abs() * 0.035 } else { 0.0 };
    let look: f32 = if pose.moving { (beat * 0.5).sin() * 14.0 } else { 0.0 };
    let arm = |step: f32| (v3(-step * 0.8, 0.0, 0.0), v3(12.0, 0.0, 0.0));
    let walking = Joints {
        hip: STAND_HIP,
        torso: Vec3::ZERO,
        head: v3(0.0, look, 0.0),
        arms: [arm(swing), arm(-swing)],
        thighs: [swing, -swing],
        shins: [swing.min(0.0) * 0.8, (-swing).min(0.0) * 0.8],
    };
    let joints = walking.with_manner(who, false, manner, jitter(&mut tremble_of(who, elapsed), 1.0));
    let torso = root.mul(placed(v3(0.0, joints.hip + bounce, 0.0), joints.torso));
    parts.extend([
        Prop { mesh: piece(who, B_TORSO), at: torso },
        Prop { mesh: piece(who, B_HEAD), at: torso.mul(placed(v3(0.0, 0.63, 0.0), joints.head)) },
    ]);
    joints.put_legs(who, root, parts);
    joints.put_arms(who, torso, false, parts)
}

/// Frozen in the middle of a gesture, barely trembling: eleven poses per second, now and then with a
/// stronger jolt. Out of it only because of Daniel.
pub fn stuck_body(who: Who, elapsed: f32, manner: Manner, parts: &mut Vec<Prop>) {
    let stand = coworker_stand(who);
    let root = stand.place();
    let mut rng = tremble_of(who, elapsed);
    let reach: f32 = if rng.below(50) == 0 { 3.5 } else { 0.7 };
    let shaken = jitter(&mut rng, reach * 0.4);
    let rest = match who {
        Who::Expenses => v3(-4.0, -52.0, 4.0),
        Who::Meeting => v3(6.0, -8.0, 0.0),
        Who::Contract => v3(-4.0, 0.0, -3.0),
        Who::Deploy => v3(-4.0, 12.0, 7.0),
    };
    let head = rest.add(jitter(&mut rng, reach));
    let still = Joints {
        hip: if who.is_seated() { SEAT_HIP } else { STAND_HIP },
        torso: shaken,
        head,
        arms: match who {
            Who::Expenses => [(v3(38.0, 0.0, 4.0), v3(40.0, 0.0, 0.0)), (v3(38.0, 0.0, -4.0), v3(56.0, 0.0, 0.0))],
            Who::Meeting => [(v3(-4.0, 0.0, -5.0), v3(14.0, 0.0, 0.0)), (v3(42.0, 0.0, -10.0), v3(82.0, 0.0, -14.0))],
            // Where the arms that are crossed begin to open.
            Who::Contract => [(v3(28.0, 0.0, 0.0), v3(80.0, 0.0, 30.0)), (v3(28.0, 0.0, 0.0), v3(80.0, 0.0, -30.0))],
            Who::Deploy => [(v3(40.0, 0.0, 6.0), v3(46.0, 0.0, 0.0)), (v3(96.0, 0.0, 24.0), v3(104.0, 0.0, 20.0))],
        },
        thighs: [0.0; 2],
        shins: [0.0; 2],
    };
    let joints = still.with_manner(who, who.is_seated(), manner, jitter(&mut rng, 1.0));
    let torso = root.mul(placed(v3(0.0, joints.hip, 0.0), joints.torso));
    let is_still = manner.is_calm();
    if is_still || who.is_seated() {
        parts.push(Prop { mesh: piece(who, B_STUCK_LEGS), at: root })
    } else {
        joints.put_legs(who, root, parts)
    }
    parts.extend([
        Prop { mesh: piece(who, if is_still { B_STUCK_TORSO } else { B_TORSO }), at: torso },
        Prop { mesh: piece(who, B_HEAD), at: torso.mul(placed(v3(0.0, 0.63, 0.0), joints.head)) },
    ]);
    if who == Who::Contract && is_still {
        for side in [-1.0_f32, 1.0] {
            parts.push(Prop {
                mesh: piece(who, B_STUCK_ARM),
                at: torso.mul(placed(v3(0.3 * side, 0.51, 0.0), v3(28.0, 0.0, 0.0))),
            })
        }
        return;
    }
    joints.put_arms(who, torso, who == Who::Meeting, parts)
}

pub fn jitter(rng: &mut Rng, reach: f32) -> Vec3 {
    v3(rng.range_f32(-reach, reach), rng.range_f32(-reach, reach), rng.range_f32(-reach, reach))
}
