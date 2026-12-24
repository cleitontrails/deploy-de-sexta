//! The four colleagues as meshes: stuck in a gesture, and on their feet. Same measures as
//! `tools/people_kit.gd`. Origin at the feet, facing -Z.

use crate::prelude::*;

pub const TROUSERS: [Vec3; 4] = [
    Vec3 { x: 0.2, y: 0.25, z: 0.36 },
    Vec3 { x: 0.2, y: 0.25, z: 0.36 },
    Vec3 { x: 0.17, y: 0.17, z: 0.2 },
    Vec3 { x: 0.26, y: 0.26, z: 0.3 },
];

pub const SHOES: [Vec3; 4] = [BLACK, BLACK, BLACK, CLOTH_WHITE];
pub const SLEEVES: [Vec3; 4] = [WHITE, NAVY, Vec3 { x: 0.11, y: 0.11, z: 0.12 }, ROYAL];
pub const FOREARMS: [Vec3; 4] = [WHITE, NAVY, FLESH, FLESH];
pub const ROYAL: Vec3 = Vec3 { x: 0.14, y: 0.3, z: 0.95 };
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
pub fn build_people() -> Vec<Mesh> {
    let mut all: Vec<Mesh> = Vec::new();
    for who in [Who::Expenses, Who::Meeting, Who::Contract, Who::Deploy] {
        let i = who.index();
        let cloth = if who == Who::Expenses { PLAID } else { PAINT };
        let mut thigh = Mesh::default();
        thigh.paint(HERE, v3(0.16, 0.44, 0.18), v3(0.0, -0.2, 0.0), TROUSERS[i]);
        all.push(thigh);
        let mut shin = Mesh::default();
        shin.paint(HERE, v3(0.14, 0.42, 0.15), v3(0.0, -0.19, 0.0), TROUSERS[i]);
        shin.paint(HERE, v3(0.14, 0.08, 0.28), v3(0.0, -0.42, -0.05), SHOES[i]);
        all.push(shin);
        let mut torso = Mesh::default();
        torso.torso_of(who, false);
        all.push(torso);
        let mut head = Mesh::default();
        head.head_of(who);
        all.push(head);
        let mut arm = Mesh::default();
        arm.block(HERE, v3(0.13, 0.32, 0.14), v3(0.0, -0.13, 0.0), SLEEVES[i], cloth, NO_TURN);
        all.push(arm);
        let mut forearm = Mesh::default();
        forearm.forearm_of(who);
        all.push(forearm);
        let mut legs = Mesh::default();
        legs.stuck_legs(who);
        all.push(legs);
        let mut stuck = Mesh::default();
        stuck.torso_of(who, true);
        all.push(stuck);
        let mut held = Mesh::default();
        if who == Who::Contract {
            held.paint(HERE, v3(0.15, 0.17, 0.16), v3(0.0, -0.05, 0.0), SLEEVES[i]);
            held.paint(HERE, v3(0.11, 0.2, 0.12), v3(0.0, -0.21, 0.0), FLESH)
        } else {
            held.forearm_of(who);
            held.paint(HERE, v3(0.09, 0.09, 0.1), v3(0.0, -0.35, -0.09), v3(0.85, 0.2, 0.16))
        }
        all.push(held)
    }
    all
}

pub const HERE: Transform = Transform::IDENTITY;
pub const NO_TURN: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

impl Mesh {
    pub fn forearm_of(&mut self, who: Who) {
        let i = who.index();
        let bare = who == Who::Contract || who == Who::Deploy;
        let cloth = if who == Who::Expenses { PLAID } else { PAINT };
        self.block(
            HERE,
            if bare { v3(0.09, 0.28, 0.1) } else { v3(0.115, 0.28, 0.12) },
            v3(0.0, -0.13, 0.0),
            FOREARMS[i],
            cloth,
            NO_TURN,
        );
        self.paint(HERE, v3(0.08, 0.12, 0.09), v3(0.0, -0.32, 0.0), FLESH)
    }

    pub fn stuck_legs(&mut self, who: Who) {
        let trouser = TROUSERS[who.index()];
        for side in [-0.11_f32, 0.11] {
            if who.is_seated() {
                self.paint(HERE, v3(0.16, 0.16, 0.46), v3(side, SEAT_HIP, -0.2), trouser);
                self.paint(HERE, v3(0.14, 0.44, 0.15), v3(side, 0.28, -0.38), trouser);
                self.paint(HERE, v3(0.13, 0.08, 0.27), v3(side, 0.04, -0.43), BLACK)
            } else {
                self.paint(HERE, v3(0.16, 0.82, 0.18), v3(side, 0.47, 0.0), trouser);
                self.paint(HERE, v3(0.14, 0.08, 0.28), v3(side, 0.04, -0.05), BLACK)
            }
        }
    }

    /// A ribbon from the neck down to the badge.
    pub fn ribbon(&mut self, top: f32, bottom: f32, front: f32, color: Vec3, card: Option<Vec3>) {
        let run = top - bottom;
        for side in [-1.0_f32, 1.0] {
            let tilt = (0.09_f32).atan2(run) * 180.0 / PI;
            self.block(
                HERE,
                v3(0.024, (run * run + 0.0081).sqrt(), 0.012),
                v3(0.045 * side, (top + bottom) * 0.5, front),
                color,
                PAINT,
                v3(0.0, 0.0, -tilt * side),
            )
        }
        if let Some(paint) = card {
            self.paint(HERE, v3(0.1, 0.13, 0.014), v3(0.0, bottom - 0.065, front), paint);
            self.paint(HERE, v3(0.05, 0.05, 0.014), v3(0.0, bottom - 0.05, front - 0.003), FLESH);
            return;
        }
        self.paint(HERE, v3(0.1, 0.13, 0.012), v3(0.0, bottom - 0.065, front), CLOTH_WHITE);
        self.panel(placed_yaw(v3(0.0, bottom - 0.065, front - 0.008), 180.0), 0.1, 0.13, BADGE)
    }

    pub fn plain_torso(&mut self, cloth: Vec3, look: Look) {
        self.block(HERE, v3(0.43, 0.58, 0.25), v3(0.0, 0.27, 0.0), cloth, look, NO_TURN);
        self.block(HERE, v3(0.5, 0.1, 0.25), v3(0.0, 0.51, 0.0), cloth, look, NO_TURN);
        self.paint(HERE, v3(0.12, 0.1, 0.12), v3(0.0, 0.6, 0.0), FLESH)
    }

    pub fn torso_of(&mut self, who: Who, stuck: bool) {
        match who {
            Who::Expenses => {
                self.plain_torso(WHITE, PLAID);
                self.block(HERE, v3(0.3, 0.14, 0.03), v3(0.0, 0.12, -0.13), WHITE, PLAID, NO_TURN);
                self.block(HERE, v3(0.36, 0.12, 0.32), v3(0.0, 0.6, 0.02), WHITE, PLAID, NO_TURN);
                self.ribbon(0.55, 0.3, -0.14, LANYARD, None)
            }
            Who::Meeting => {
                self.plain_torso(CLOTH_WHITE, PAINT);
                // The raglan seam: the sleeve's colour climbs diagonally to the collar.
                for side in [-1.0_f32, 1.0] {
                    self.block(HERE, v3(0.13, 0.27, 0.262), v3(0.185 * side, 0.45, 0.0), NAVY, PAINT, v3(0.0, 0.0, 24.0 * side))
                }
                self.paint(HERE, v3(0.17, 0.03, 0.26), v3(0.0, 0.555, 0.0), NAVY);
                for side in [-0.045_f32, 0.045] {
                    self.paint(HERE, v3(0.075, 0.05, 0.03), v3(side, 0.45, -0.15), BLACK)
                }
                self.paint(HERE, v3(0.18, 0.014, 0.03), v3(0.0, 0.478, -0.15), BLACK);
                self.ribbon(0.55, 0.26, -0.138, LANYARD, None)
            }
            Who::Contract => {
                let leather = v3(0.21, 0.19, 0.19);
                self.paint(HERE, v3(0.48, 0.6, 0.27), v3(0.0, 0.27, 0.0), leather);
                self.paint(HERE, v3(0.52, 0.08, 0.26), v3(0.0, 0.53, 0.0), leather);
                self.panel(placed_yaw(v3(0.0, 0.27, -0.14), 180.0), 0.48, 0.6, VEST);
                self.paint(HERE, v3(0.13, 0.1, 0.13), v3(0.0, 0.6, 0.0), FLESH);
                // Patches on the back too: he is often seen from behind.
                self.paint(HERE, v3(0.3, 0.07, 0.01), v3(0.0, 0.46, 0.138), CLOTH_WHITE);
                self.paint(HERE, v3(0.2, 0.16, 0.01), v3(0.0, 0.3, 0.138), CLOTH_WHITE);
                self.paint(HERE, v3(0.3, 0.06, 0.01), v3(0.0, 0.13, 0.138), CLOTH_WHITE);
                if stuck {
                    // Forearms one over the other.
                    self.block(HERE, v3(0.4, 0.095, 0.1), v3(-0.02, 0.21, -0.22), FLESH, PAINT, v3(0.0, 0.0, 9.0));
                    self.block(HERE, v3(0.36, 0.095, 0.1), v3(0.03, 0.25, -0.27), FLESH, PAINT, v3(0.0, 0.0, -10.0));
                    self.paint(HERE, v3(0.09, 0.09, 0.08), v3(-0.19, 0.29, -0.27), FLESH)
                }
                self.ribbon(0.55, 0.12, -0.152, LANYARD, None)
            }
            Who::Deploy => {
                self.plain_torso(ROYAL, PAINT);
                self.ribbon(0.55, 0.28, -0.14, v3(0.1, 0.1, 0.12), Some(v3(0.62, 1.0, 0.62)))
            }
        }
    }

    pub fn plain_head(&mut self, scale: f32, face: u32) {
        self.box_of(HERE, v3(0.24, 0.29, 0.24).scale(scale), v3(0.0, 0.145 * scale, 0.0), SKIN);
        self.panel(
            placed_yaw(v3(0.0, 0.145, -0.124).scale(scale), 180.0),
            0.24 * scale,
            0.29 * scale,
            Look { tile: face, ..COLLEAGUE_FACE },
        )
    }

    pub fn head_of(&mut self, who: Who) {
        match who {
            Who::Expenses => {
                let grey = v3(0.6, 0.6, 0.62);
                let beard = v3(0.24, 0.16, 0.12);
                self.plain_head(1.0, T_FACE_HOODED);
                self.paint(HERE, v3(0.22, 0.12, 0.05), v3(0.0, 0.02, -0.13), beard);
                self.paint(HERE, v3(0.15, 0.07, 0.05), v3(0.0, -0.05, -0.12), beard);
                self.block(HERE, v3(0.36, 0.07, 0.36), v3(0.0, 0.335, 0.01), WHITE, PLAID, NO_TURN);
                self.block(HERE, v3(0.24, 0.05, 0.26), v3(0.0, 0.385, 0.04), WHITE, PLAID, NO_TURN);
                self.block(HERE, v3(0.36, 0.4, 0.06), v3(0.0, 0.15, 0.16), WHITE, PLAID, NO_TURN);
                self.paint(HERE, v3(0.3, 0.03, 0.04), v3(0.0, 0.292, -0.165), grey);
                for side in [-1.0_f32, 1.0] {
                    self.block(HERE, v3(0.055, 0.4, 0.34), v3(0.155 * side, 0.13, 0.01), WHITE, PLAID, NO_TURN);
                    self.paint(HERE, v3(0.03, 0.34, 0.04), v3(0.137 * side, 0.13, -0.165), grey)
                }
            }
            Who::Meeting => {
                let dark = v3(0.15, 0.12, 0.11);
                self.plain_head(1.0, T_FACE_STUBBLE);
                self.paint(HERE, v3(0.255, 0.06, 0.25), v3(0.0, 0.3, 0.005), dark);
                self.paint(HERE, v3(0.255, 0.18, 0.05), v3(0.0, 0.22, 0.11), dark);
                for side in [-0.125_f32, 0.125] {
                    self.paint(HERE, v3(0.012, 0.13, 0.16), v3(side, 0.24, 0.03), dark)
                }
                self.block(HERE, v3(0.23, 0.11, 0.07), v3(0.0, 0.355, -0.085), dark, PAINT, v3(14.0, 0.0, 0.0));
                self.paint(HERE, v3(0.21, 0.07, 0.1), v3(0.0, 0.345, 0.0), dark)
            }
            Who::Contract => {
                let brown = v3(0.66, 0.46, 0.29);
                self.plain_head(1.0, T_FACE_LONGBEARD);
                self.paint(HERE, v3(0.26, 0.06, 0.26), v3(0.0, 0.3, 0.006), brown);
                self.paint(HERE, v3(0.26, 0.24, 0.05), v3(0.0, 0.19, 0.12), brown);
                for side in [-0.127_f32, 0.127] {
                    self.paint(HERE, v3(0.015, 0.2, 0.18), v3(side, 0.21, 0.04), brown)
                }
                self.paint(HERE, v3(0.1, 0.09, 0.09), v3(0.0, 0.2, 0.18), brown);
                self.paint(HERE, v3(0.09, 0.34, 0.06), v3(0.0, 0.0, 0.19), brown);
                self.paint(HERE, v3(0.26, 0.15, 0.1), v3(0.0, 0.03, -0.12), brown);
                self.paint(HERE, v3(0.23, 0.14, 0.1), v3(0.0, -0.1, -0.14), brown.scale(0.92));
                self.paint(HERE, v3(0.16, 0.13, 0.08), v3(0.0, -0.22, -0.15), brown.scale(0.84))
            }
            Who::Deploy => self.curly_head(),
        }
    }

    /// A cap of short curls around the skull, leaving the face clear.
    pub fn curly_head(&mut self) {
        let scale: f32 = 0.96;
        self.plain_head(scale, T_FACE_YOUNG);
        let mut rng = Rng::seeded(21);
        for x in 0..5 {
            for y in 0..4 {
                for z in 0..5 {
                    let at = v3(-0.12 + 0.06 * (x as f32), 0.17 + 0.055 * (y as f32), -0.11 + 0.06 * (z as f32));
                    let outside = at.x.abs() > 0.1 || at.y > 0.29 || at.z > 0.1;
                    if !outside || (at.z < -0.08 && at.y < 0.29) || (at.z < -0.02 && at.y < 0.2) {
                        continue;
                    }
                    let size = rng.range_f32(0.055, 0.08) * scale;
                    let shade = rng.range_f32(0.8, 1.2);
                    let turn = v3(rng.range_f32(0.0, 45.0), rng.range_f32(0.0, 45.0), 0.0);
                    self.block(HERE, v3(size, size, size), at.scale(scale), v3(0.5, 0.33, 0.2).scale(shade), PAINT, turn)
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

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// On his feet: walks, bends over and curls up under a desk.
pub fn standing_body(who: Who, pose: BodyPose, parts: &mut Vec<Prop>) {
    let root = placed_yaw(pose.at, pose.yaw * 180.0 / PI);
    let bent: f32 = if pose.low { 1.0 } else { 0.0 };
    let hip = mix(if pose.low { 0.52 } else { STAND_HIP }, 0.17, pose.tuck);
    let thigh = mix(68.0 * bent, 88.0, pose.tuck);
    let shin = mix(-112.0 * bent, -150.0, pose.tuck);
    let beat = pose.stride * PI;
    let swing: f32 = if pose.moving { beat.sin() * 30.0 * (if pose.low { 0.6 } else { 1.0 }) } else { 0.0 };
    let bounce: f32 = if pose.moving { beat.cos().abs() * 0.035 } else { 0.0 };
    let torso = root.mul(placed(v3(0.0, hip + bounce, 0.0), v3(-mix(34.0 * bent, 66.0, pose.tuck), 0.0, 0.0)));
    let look: f32 = if pose.moving { (beat * 0.5).sin() * 14.0 } else { 0.0 };
    parts.extend([
        Prop { mesh: piece(who, B_TORSO), at: torso },
        Prop {
            mesh: piece(who, B_HEAD),
            at: torso.mul(placed(v3(0.0, 0.63, 0.0), v3(mix(26.0 * bent, 50.0, pose.tuck), look, 0.0))),
        },
    ]);
    for side in [-1.0_f32, 1.0] {
        let step = -swing * side;
        let leg = root.mul(placed(v3(0.11 * side, hip, 0.0), v3(thigh + step, 0.0, 0.0)));
        parts.push(Prop { mesh: piece(who, B_THIGH), at: leg });
        parts.push(Prop {
            mesh: piece(who, B_SHIN),
            at: leg.mul(placed(v3(0.0, -0.42, 0.0), v3(shin - step.min(0.0).abs() * 0.8, 0.0, 0.0))),
        });
        let arm = torso.mul(placed(v3(0.28 * side, 0.5, 0.0), v3(mix(22.0 * bent, 95.0, pose.tuck) - step * 0.8, 0.0, 0.0)));
        parts.push(Prop { mesh: piece(who, B_ARM), at: arm });
        parts.push(Prop { mesh: piece(who, B_FOREARM), at: arm.mul(placed(v3(0.0, -0.28, 0.0), v3(12.0, 0.0, 0.0))) })
    }
}

/// Frozen in the middle of a gesture, barely trembling: eleven poses per second, now and then with a
/// stronger jolt.
pub fn stuck_body(who: Who, elapsed: f32, parts: &mut Vec<Prop>) {
    let stand = coworker_stand(who);
    let root = stand.place();
    let mut rng = Rng::seeded((((elapsed * 11.0) as usize) * 4 + who.index()).try_into().unwrap());
    let reach: f32 = if rng.below(50) == 0 { 3.5 } else { 0.7 };
    let hip = if who.is_seated() { SEAT_HIP } else { STAND_HIP };
    let torso = root.mul(placed(v3(0.0, hip, 0.0), jitter(&mut rng, reach * 0.4)));
    let rest = match who {
        Who::Expenses => v3(-4.0, -52.0, 4.0),
        Who::Meeting => v3(6.0, -8.0, 0.0),
        Who::Contract => v3(-4.0, 0.0, -3.0),
        Who::Deploy => v3(-4.0, 12.0, 7.0),
    };
    parts.extend([
        Prop { mesh: piece(who, B_STUCK_LEGS), at: root },
        Prop { mesh: piece(who, B_STUCK_TORSO), at: torso },
        Prop { mesh: piece(who, B_HEAD), at: torso.mul(placed(v3(0.0, 0.63, 0.0), rest.add(jitter(&mut rng, reach)))) },
    ]);
    for side in [-1.0_f32, 1.0] {
        if who == Who::Contract {
            parts.push(Prop {
                mesh: piece(who, B_STUCK_ARM),
                at: torso.mul(placed(v3(0.3 * side, 0.51, 0.0), v3(28.0, 0.0, 0.0))),
            });
            continue;
        }
        let left = side < 0.0;
        // Of the shoulder and of the elbow; positive x is forward.
        let turns: (Vec3, Vec3) = match who {
            Who::Expenses => (v3(38.0, 0.0, -4.0 * side), v3(48.0 + 8.0 * side, 0.0, 0.0)),
            Who::Meeting => {
                if left {
                    (v3(-4.0, 0.0, -5.0), v3(14.0, 0.0, 0.0))
                } else {
                    (v3(42.0, 0.0, -10.0), v3(82.0, 0.0, -14.0))
                }
            }
            _ => {
                if left {
                    (v3(40.0, 0.0, 6.0), v3(46.0, 0.0, 0.0))
                } else {
                    (v3(96.0, 0.0, 24.0), v3(104.0, 0.0, 20.0))
                }
            }
        };
        let arm = torso.mul(placed(v3(0.28 * side, 0.5, 0.0), turns.0));
        parts.push(Prop { mesh: piece(who, B_ARM), at: arm });
        let forearm = if who == Who::Meeting && !left { B_STUCK_ARM } else { B_FOREARM };
        parts.push(Prop { mesh: piece(who, forearm), at: arm.mul(placed(v3(0.0, -0.28, 0.0), turns.1)) })
    }
}

pub fn jitter(rng: &mut Rng, reach: f32) -> Vec3 {
    v3(rng.range_f32(-reach, reach), rng.range_f32(-reach, reach), rng.range_f32(-reach, reach))
}
