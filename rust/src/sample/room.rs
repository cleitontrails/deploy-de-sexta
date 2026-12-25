//! The support room of the game with everything in the same place, in the new shapes.

use super::bake::*;
use super::forms::*;
use super::paint::*;
use crate::prelude::*;

/// The lamp that works, as in the plan.
pub const LAMP_AT: Vec3 = v3(25.2, HEIGHT, -8.0);
const LAMP_SIZE: (f32, f32) = (1.12, 0.52);

const TOP: Coat = stuff(A_LAMINATE, WHITE, 0.8);
const DARK: Coat = stuff(A_PLASTIC, v3(0.36, 0.36, 0.39), 1.6);
const PALE: Coat = stuff(A_PLASTIC, v3(1.1, 1.06, 0.92), 1.4);
const IRON: Coat = stuff(A_METAL, v3(0.62, 0.62, 0.64), 1.2);
const DRAWERS: Coat = stuff(A_METAL, v3(0.95, 0.92, 0.82), 1.1);
const CLOTH: Coat = stuff(A_WEAVE, v3(0.62, 0.62, 0.68), 1.6);
const FELT: Coat = stuff(A_WEAVE, v3(1.25, 1.2, 1.1), 0.9);
const FRAME: Coat = stuff(A_DOOR, v3(1.3, 1.25, 1.2), 0.5);
const DRY: Coat = stuff(A_LEAF, WHITE, 1.0);
const SHEET: Coat = stuff(A_PAPER, WHITE, 1.0);
const HOLE: Coat = stuff(A_VOID, WHITE, 1.0);

const LIT: [Slot; 2] = [Slot { row: 11, bank: 0, desk: 2, side: 1 }, Slot { row: 12, bank: 1, desk: 2, side: -1 }];

pub struct Room {
    pub pieces: Vec<Form>,
    /// What is too small to cast a shadow or to be seen from afar.
    pub details: Vec<Form>,
    pub tube: Form,
    pub blockers: Vec<Blocker>,
}

/// Dice that always fall the same for the same place.
fn dice(at: Vec3) -> Rng {
    Rng::seeded(((at.x * 100.0).round() as i64 * 7919 + (at.z * 100.0).round() as i64) as u64)
}

impl Room {
    /// `solids` are those of the game: the chairs stand where they stop who walks.
    pub fn build(solids: &[Solid]) -> Room {
        let mut r = Room { pieces: Vec::new(), details: Vec::new(), tube: Form::default(), blockers: Vec::new() };
        let mut glows = Vec::new();
        r.shell();
        r.door(placed_yaw(v3(22.0, 0.0, -13.2), 0.0));
        r.door(placed_yaw(v3(19.2, 0.0, -5.0), 90.0));
        r.door(placed_yaw(v3(31.2, 0.0, -8.0), -90.0));
        for row in 11..13 {
            for bank in 0..2 {
                let spec = if bank == 0 { ROWS[row].1 } else { ROWS[row].2 };
                for desk in 0..spec.1 {
                    if desk == spec.2 {
                        r.planter(v3(spec.0 + DESK_WIDTH * (desk as f32 + 0.5), 0.0, ROWS[row].0));
                        continue;
                    }
                    for side in [1, -1] {
                        let slot = Slot { row, bank, desk, side };
                        r.desk(slot, HIDING_SLOTS.contains(&slot));
                        if LIT.contains(&slot) {
                            glows.push(Glow {
                                at: slot_place(slot).transform_point3(v3(0.0, 1.07, 0.02)),
                                color: v3(0.3, 1.5, 1.15),
                                reach: 2.6,
                            })
                        }
                    }
                }
            }
        }
        let inside =
            |p: Vec3| p.x > SUPPORT.x && p.x < SUPPORT.x + SUPPORT.width && p.z > SUPPORT.z && p.z < SUPPORT.z + SUPPORT.depth;
        for s in solids {
            let (at, size) = (s.lo.add(s.hi).scale(0.5), s.hi.sub(s.lo));
            if inside(at) && size.distance(v3(0.4, 0.95, 0.4)) < 0.01 {
                r.chair(v3(at.x, 0.0, at.z))
            }
        }
        r.locker(placed_yaw(v3(26.0, 0.0, -2.95), 180.0));
        r.pot(v3(19.75, 0.0, -12.7), 0.34, 1.0);
        r.pot(v3(30.7, 0.0, -3.0), 0.34, 1.3);
        r.lamp();
        let blockers = &r.blockers;
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let mut all_pieces: Vec<&mut Form> = r.pieces.iter_mut().chain(&mut r.details).collect();
        let share = all_pieces.len().div_ceil(threads);
        std::thread::scope(|all| {
            for pieces in all_pieces.chunks_mut(share) {
                all.spawn(|| {
                    for piece in pieces {
                        bake_corners(piece, blockers, 1.1);
                        bake_lamp(piece, blockers, LAMP_AT.sub(v3(0.0, 0.09, 0.0)), LAMP_SIZE);
                        bake_glows(piece, blockers, &glows)
                    }
                });
            }
        });
        r
    }

    fn block(&mut self, place: Transform, center: Vec3, size: Vec3) {
        self.blockers.push(Blocker::of_box(place.mul(placed(center, Vec3::ZERO)), size))
    }

    fn shell(&mut self) {
        let a = SUPPORT;
        let (x0, x1, z0, z1) = (a.x, a.x + a.width, a.z, a.z + a.depth);
        // From the wall to the walls: thick blocks outside the room.
        for (center, size) in [
            (v3((x0 + x1) * 0.5, -0.5, (z0 + z1) * 0.5), v3(a.width + 2.0, 1.0, a.depth + 2.0)),
            (v3((x0 + x1) * 0.5, HEIGHT + 0.5, (z0 + z1) * 0.5), v3(a.width + 2.0, 1.0, a.depth + 2.0)),
            (v3(x0 - 0.5, 1.35, (z0 + z1) * 0.5), v3(1.0, 2.7, a.depth)),
            (v3(x1 + 0.5, 1.35, (z0 + z1) * 0.5), v3(1.0, 2.7, a.depth)),
            (v3((x0 + x1) * 0.5, 1.35, z0 - 0.5), v3(a.width, 2.7, 1.0)),
            (v3((x0 + x1) * 0.5, 1.35, z1 + 0.5), v3(a.width, 2.7, 1.0)),
        ] {
            self.block(Transform::IDENTITY, center, size)
        }
        let cuts = |length: f32, cell: f32| (length / cell).ceil().max(1.0) as usize;
        let mut ground = Form::default();
        let carpet = stuff(A_CARPET, WHITE, 0.5);
        ground.sheet(
            v3(x0, 0.0, z1),
            v3(a.width, 0.0, 0.0),
            v3(0.0, 0.0, -a.depth),
            (cuts(a.width, 0.27), cuts(a.depth, 0.27)),
            Vec2::new(x0 * 0.5, z1 * 0.5),
            Vec2::new(x1 * 0.5, z0 * 0.5),
            carpet,
        );
        self.pieces.push(ground);
        let mut above = Form::default();
        above.sheet(
            v3(x0, HEIGHT, z0),
            v3(a.width, 0.0, 0.0),
            v3(0.0, 0.0, a.depth),
            (cuts(a.width, 0.42), cuts(a.depth, 0.42)),
            Vec2::new(x0 * 0.4, z0 * 0.4),
            Vec2::new(x1 * 0.4, z1 * 0.4),
            stuff(A_CEILING, WHITE, 0.8),
        );
        // A plate that fell: the dark above, what is left of it hanging, and a loose cable.
        let hole = v3(23.75, HEIGHT - 0.006, -10.0);
        above.picture(placed(hole.add(v3(0.3125, 0.0, 0.3125)), v3(90.0, 0.0, 0.0)), 0.6, 0.6, HOLE);
        above.rounded(
            placed(hole.add(v3(0.12, -0.24, 0.31)), v3(0.0, 0.0, -66.0)),
            v3(0.56, 0.02, 0.58),
            0.008,
            stuff(A_CEILING, grey(0.85), 0.8),
        );
        let swing: Vec<_> = (0..9)
            .map(|i| {
                let t = i as f32 / 8.0;
                (hole.add(v3(0.42 + 0.09 * (t * 5.0).sin(), -0.95 * t, 0.35 + 0.05 * (t * 4.0).cos())), 0.012, 0.012)
            })
            .collect();
        above.limb(&swing, Vec3::X, round(5), 1.0, DARK);
        self.pieces.push(above);
        // Corner, direction along the wall with the room to its left, length, and the doors on it.
        let walls = [
            (v3(x0, 0.0, z0), Vec3::X, a.width, Some(22.0 - x0)),
            (v3(x1, 0.0, z0), Vec3::Z, a.depth, Some(-8.0 - z0)),
            (v3(x1, 0.0, z1), Vec3::X.scale(-1.0), a.width, None),
            (v3(x0, 0.0, z1), Vec3::Z.scale(-1.0), a.depth, Some(z1 + 5.0)),
        ];
        for (corner, along, length, door) in walls {
            let mut wall = Form::default();
            let mut run = |from: f32, to: f32, bottom: f32, skirt: bool| {
                let tall = HEIGHT - bottom;
                wall.sheet(
                    corner.add(along.scale(from)).add(v3(0.0, bottom, 0.0)),
                    along.scale(to - from),
                    v3(0.0, tall, 0.0),
                    (cuts(to - from, 0.45), cuts(tall, 0.34)),
                    Vec2::new(from / HEIGHT, 0.999 * tall / HEIGHT),
                    Vec2::new(to / HEIGHT, 0.0),
                    stuff(A_WALL, WHITE, 1.0),
                );
                if skirt {
                    let middle = corner.add(along.scale((from + to) * 0.5)).add(v3(0.0, 0.055, 0.0));
                    let place = Transform { x: along, y: Vec3::Y, z: along.cross(Vec3::Y), translation: middle };
                    wall.rounded(place, v3(to - from, 0.11, 0.03), 0.01, stuff(A_DOOR, grey(0.4), 0.5))
                }
            };
            match door {
                Some(at) => {
                    run(0.0, at - 0.6, 0.0, true);
                    run(at - 0.6, at + 0.6, DOOR_HEIGHT, false);
                    run(at + 0.6, length, 0.0, true)
                }
                None => run(0.0, length, 0.0, true),
            }
            self.pieces.push(wall)
        }
        let mut board = Form::default();
        let at = placed_yaw(v3(29.3, 1.5, z0 + 0.03), 0.0);
        board.rounded(at, v3(2.46, 1.16, 0.04), 0.015, IRON);
        board.picture(at.mul(placed(v3(0.0, 0.0, 0.022), Vec3::ZERO)), 2.36, 1.06, stuff(A_WHITEBOARD, WHITE, 1.0));
        // A pipe under the ceiling, with its joints.
        let pipe: Vec<_> = (0..=20).map(|i| (v3(x0 + a.width * i as f32 / 20.0, 2.5, z0 + 0.12), 0.045, 0.045)).collect();
        board.limb(&pipe, Vec3::Z, round(8), 1.0, stuff(A_METAL, v3(0.8, 0.75, 0.7), 0.8));
        for x in [20.6, 23.4, 26.2, 29.0] {
            board.turned(placed(v3(x, 2.5, z0 + 0.12), v3(0.0, 0.0, 90.0)), &[(0.06, -0.05), (0.066, 0.0), (0.06, 0.05)], 8, IRON)
        }
        // Paper all over the floor of the aisles.
        for (x, z, turn) in [
            (25.2, -6.6, 20.0),
            (25.9, -8.3, 75.0),
            (24.6, -8.8, 130.0),
            (23.3, -11.6, 10.0),
            (25.5, -11.1, 50.0),
            (21.6, -12.2, 95.0),
            (27.9, -7.9, 160.0),
        ] {
            board.picture(placed(v3(x, 0.012, z), v3(-90.0, turn, 0.0)), 0.21, 0.297, SHEET)
        }
        self.pieces.push(board)
    }

    /// Closed, seen from the +Z of its place.
    fn door(&mut self, at: Transform) {
        let mut f = Form::default();
        for side in [-1.0, 1.0] {
            f.rounded(at.mul(placed(v3(side * 0.63, 1.12, 0.09), Vec3::ZERO)), v3(0.11, 2.26, 0.2), 0.02, FRAME)
        }
        f.rounded(at.mul(placed(v3(0.0, 2.25, 0.09), Vec3::ZERO)), v3(1.37, 0.11, 0.2), 0.02, FRAME);
        let corner = at.transform_point3(v3(-0.59, 0.01, 0.03));
        let leaf = stuff(A_DOOR, v3(1.7, 1.55, 1.4), 1.0);
        f.sheet(corner, at.x.scale(1.18), v3(0.0, 2.19, 0.0), (4, 7), Vec2::new(0.0, 0.999), Vec2::new(0.999, 0.0), leaf);
        // Plate, neck and lever.
        f.rounded(at.mul(placed(v3(0.48, 1.05, 0.036), Vec3::ZERO)), v3(0.05, 0.2, 0.014), 0.006, IRON);
        let lever = [(0.48, 1.08, 0.04), (0.48, 1.08, 0.08), (0.45, 1.08, 0.095), (0.4, 1.075, 0.095), (0.35, 1.065, 0.09)];
        let lever = lever.map(|(x, y, z)| (at.transform_point3(v3(x, y, z)), 0.012, 0.012));
        f.limb(&lever, Vec3::Y, round(6), 1.0, stuff(A_METAL, v3(1.3, 1.2, 1.0), 2.0));
        self.pieces.push(f)
    }

    fn desk(&mut self, slot: Slot, bare: bool) {
        let at = slot_place(slot);
        let mut rng = dice(at.translation);
        let mut f = Form::default();
        let mut fine = Form::default();
        let put = |x: f32, y: f32, z: f32| at.mul(placed(v3(x, y, z), Vec3::ZERO));
        let back = -DESK_DEPTH * 0.5;
        f.rounded(put(0.0, 0.74, 0.0), v3(DESK_WIDTH - 0.012, 0.045, DESK_DEPTH), 0.018, TOP);
        f.rounded(put(0.0, 0.9, back + 0.013), v3(DESK_WIDTH - 0.02, 0.3, 0.025), 0.012, FELT);
        self.block(at, v3(0.0, 0.74, 0.0), v3(DESK_WIDTH, 0.045, DESK_DEPTH));
        self.block(at, v3(0.0, 0.9, back + 0.013), v3(DESK_WIDTH, 0.3, 0.025));
        for x in [-0.66, 0.66] {
            for z in [back + 0.07, -back - 0.07] {
                f.turned(at.mul(placed(v3(x, 0.0, z), Vec3::ZERO)), &[(0.028, 0.0), (0.022, 0.04), (0.022, 0.72)], 6, IRON)
            }
        }
        if bare {
            f.rounded(put(0.0, 0.39, back + 0.05), v3(DESK_WIDTH - 0.1, 0.62, 0.025), 0.01, PALE);
            self.block(at, v3(0.0, 0.39, back + 0.05), v3(DESK_WIDTH, 0.62, 0.025));
            self.pieces.push(f);
            return;
        }
        f.rounded(put(0.44, 0.32, -0.04), v3(0.38, 0.56, 0.52), 0.025, DRAWERS);
        self.block(at, v3(0.44, 0.32, -0.04), v3(0.38, 0.56, 0.52));
        for i in 0..3 {
            // One was left open.
            let out = if i == 2 && rng.unit_f32() < 0.4 { 0.13 } else { 0.0 };
            let y = 0.14 + 0.18 * i as f32;
            f.rounded(put(0.44, y, 0.225 + out * 0.5), v3(0.345, 0.16, 0.022 + out), 0.01, DRAWERS);
            let handle = [(-0.06, 0.0), (-0.045, 0.02), (0.045, 0.02), (0.06, 0.0)]
                .map(|(x, z)| (at.transform_point3(v3(0.44 + x, y + 0.03, 0.238 + out + z)), 0.006, 0.006));
            fine.limb(&handle, Vec3::Y, round(5), 1.0, IRON)
        }
        // The screen, never quite straight.
        let turn = rng.range_f32(-13.0, 13.0);
        let stand = put(0.0, 0.763, -0.16).mul(placed_yaw(Vec3::ZERO, turn));
        fine.turned(stand, &[(0.12, 0.0), (0.125, 0.008), (0.1, 0.018), (0.03, 0.026)], 12, DARK);
        let neck = [(0.02, -0.02), (0.12, -0.035), (0.24, -0.035), (0.31, -0.015)]
            .map(|(y, z)| (stand.transform_point3(v3(0.0, y, z)), 0.026, 0.016));
        fine.limb(&neck, at.x, round(6), 1.0, DARK);
        let head = stand.mul(placed(v3(0.0, 0.31, 0.02), v3(rng.range_f32(-7.0, 3.0), 0.0, rng.range_f32(-2.5, 2.5))));
        f.rounded(head, v3(0.6, 0.37, 0.04), 0.018, DARK);
        fine.ball(head.mul(placed(v3(0.0, 0.0, -0.02), Vec3::ZERO)), v3(0.22, 0.13, 0.035), 10, DARK);
        let lit = LIT.contains(&slot);
        let glass = Coat { glow: if lit { 1.7 } else { 0.0 }, ..stuff(if lit { A_SCREEN } else { A_SCREEN_OFF }, WHITE, 1.0) };
        f.picture(head.mul(placed(v3(0.0, 0.005, 0.0205), Vec3::ZERO)), 0.55, 0.315, glass);
        self.blockers.push(Blocker::of_box(head, v3(0.6, 0.37, 0.04)));
        // Its cable falls behind the desk.
        let cable = [(0.1, 0.95, -0.2), (0.16, 0.8, -0.27), (0.2, 0.768, -0.3), (0.3, 0.768, -0.31), (0.34, 0.765, -0.2)]
            .map(|(x, y, z)| (at.transform_point3(v3(x, y, z)), 0.006, 0.006));
        fine.limb(&cable, Vec3::Y, round(4), 1.0, DARK);
        let board = put(-0.04, 0.773, 0.12).mul(placed(Vec3::ZERO, v3(3.0, rng.range_f32(-9.0, 9.0), 0.0)));
        f.rounded(board, v3(0.44, 0.02, 0.15), 0.008, DARK);
        f.picture(board.mul(placed(v3(0.0, 0.0115, 0.0), v3(-90.0, 0.0, 0.0))), 0.42, 0.13, stuff(A_KEYS, WHITE, 1.0));
        let mouse = put(0.28, 0.775, 0.14).mul(placed_yaw(Vec3::ZERO, rng.range_f32(-30.0, 30.0)));
        fine.ball(mouse, v3(0.03, 0.02, 0.052), 8, DARK);
        for i in 0..rng.range(0, 4) {
            let place = v3(rng.range_f32(-0.58, -0.36), 0.766 + 0.003 * i as f32, rng.range_f32(-0.12, 0.2));
            f.picture(at.mul(placed(place, v3(-90.0, rng.range_f32(-40.0, 40.0), 0.0))), 0.21, 0.297, SHEET)
        }
        if rng.unit_f32() < 0.55 {
            let mug = put(rng.range_f32(0.38, 0.58), 0.763, rng.range_f32(-0.1, 0.22));
            let shell = [(0.034, 0.0), (0.038, 0.01), (0.04, 0.095), (0.034, 0.095), (0.032, 0.03)];
            fine.turned(mug, &shell, 9, stuff(A_PLASTIC, v3(1.5, 1.42, 1.25), 3.0));
            let ear = [(0.036, 0.075), (0.066, 0.07), (0.068, 0.035), (0.036, 0.025)]
                .map(|(x, y)| (mug.transform_point3(v3(x, y, 0.0)), 0.006, 0.006));
            fine.limb(&ear, at.z, round(5), 1.0, stuff(A_PLASTIC, v3(1.5, 1.42, 1.25), 3.0))
        }
        if rng.unit_f32() < 0.5 {
            // A pile of folders about to fall.
            for i in 0..5 {
                let place = v3(-0.5 + rng.range_f32(-0.02, 0.03), 0.777 + 0.026 * i as f32, -0.17 + rng.range_f32(-0.02, 0.02));
                let folder = at.mul(placed(place, v3(0.0, rng.range_f32(-14.0, 14.0), 0.0)));
                let tint = [v3(0.6, 0.42, 0.26), v3(0.75, 0.7, 0.58), v3(0.34, 0.4, 0.42)][rng.below(3)];
                f.rounded(folder, v3(0.24, 0.024, 0.32), 0.008, stuff(A_PAPER, tint, 2.0))
            }
        }
        self.pieces.push(f);
        self.details.push(fine)
    }

    fn chair(&mut self, at: Vec3) {
        let mut rng = dice(at);
        // It faces its desk: the row it stands south of, or the one north.
        let row = if (at.z - ROWS[11].0).abs() < (at.z - ROWS[12].0).abs() { ROWS[11].0 } else { ROWS[12].0 };
        let yaw = if at.z > row { 0.0 } else { 180.0 } + rng.range_f32(-32.0, 32.0);
        let at = placed_yaw(at, yaw);
        let mut f = Form::default();
        let mut fine = Form::default();
        f.rounded(at.mul(placed(v3(0.0, 0.47, 0.0), v3(-2.0, 0.0, 0.0))), v3(0.49, 0.1, 0.47), 0.045, CLOTH);
        let back = [
            (0.58, 0.215, 0.15, 0.025),
            (0.62, 0.225, 0.2, 0.034),
            (0.76, 0.255, 0.226, 0.036),
            (0.92, 0.262, 0.22, 0.034),
            (1.03, 0.24, 0.185, 0.03),
            (1.07, 0.225, 0.13, 0.018),
        ]
        .map(|(y, z, w, d)| (at.transform_point3(v3(0.0, y, z)), w, d));
        f.limb(&back, at.x, Wrap { square: 0.7, ..round(12) }, 1.0, CLOTH);
        let spine = [(0.42, 0.12), (0.43, 0.26), (0.52, 0.3), (0.75, 0.29)]
            .map(|(y, z)| (at.transform_point3(v3(0.0, y, z)), 0.028, 0.012));
        fine.limb(&spine, at.x, round(6), 1.0, DARK);
        for side in [-1.0, 1.0] {
            let arm = [(0.2, 0.43, 0.08), (0.27, 0.5, 0.08), (0.28, 0.64, 0.08), (0.27, 0.68, 0.02), (0.27, 0.68, -0.14)]
                .map(|(x, y, z)| (at.transform_point3(v3(x * side, y, z)), 0.022, 0.015));
            f.limb(&arm, at.z, round(6), 1.0, DARK)
        }
        f.turned(at, &[(0.05, 0.07), (0.045, 0.14), (0.024, 0.16), (0.024, 0.42)], 8, IRON);
        for i in 0..5 {
            let leg = at.mul(placed_yaw(Vec3::ZERO, 72.0 * i as f32 + 20.0));
            let arm =
                [(0.03, 0.12), (0.16, 0.1), (0.27, 0.075)].map(|(r, y)| (leg.transform_point3(v3(0.0, y, -r)), 0.022, 0.016));
            f.limb(&arm, leg.x, round(5), 1.0, DARK);
            fine.ball(leg.mul(placed(v3(0.0, 0.032, -0.27), Vec3::ZERO)), v3(0.022, 0.033, 0.033), 6, DARK)
        }
        self.block(at, v3(0.0, 0.47, 0.0), v3(0.46, 0.1, 0.44));
        self.block(at, v3(0.0, 0.83, 0.25), v3(0.4, 0.48, 0.06));
        self.block(at, v3(0.0, 0.1, 0.0), v3(0.3, 0.06, 0.3));
        self.pieces.push(f);
        self.details.push(fine)
    }

    fn locker(&mut self, at: Transform) {
        let mut f = Form::default();
        let size = v3(LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH);
        let middle = at.mul(placed(v3(0.0, LOCKER_HEIGHT * 0.5, 0.0), Vec3::ZERO));
        f.rounded(middle, size, 0.03, stuff(A_METAL, v3(0.66, 0.8, 0.82), 0.7));
        for side in [-1.0, 1.0] {
            let front = at.mul(placed(v3(side * 0.19, 0.98, 0.31), Vec3::ZERO));
            f.rounded(front, v3(0.36, 1.84, 0.025), 0.012, stuff(A_METAL, v3(0.75, 0.9, 0.92), 0.7));
            for i in 0..4 {
                f.rounded(
                    front.mul(placed(v3(0.0, 0.52 + 0.06 * i as f32, 0.014), v3(24.0, 0.0, 0.0))),
                    v3(0.24, 0.02, 0.012),
                    0.005,
                    IRON,
                )
            }
        }
        self.blockers.push(Blocker::of_box(middle, size));
        self.pieces.push(f)
    }

    /// The plants nobody has watered since.
    fn dry_plant(f: &mut Form, at: Vec3, tall: f32, rng: &mut Rng) {
        for i in 0..7 {
            let turn = i as f32 * 2.4 + rng.range_f32(-0.4, 0.4);
            let way = v3(turn.cos(), 0.0, turn.sin());
            let (high, far) = (tall * rng.range_f32(0.55, 1.0), rng.range_f32(0.18, 0.36));
            let bend = |t: f32| at.add(way.scale(far * t * t)).add(v3(0.0, high * (t - 0.42 * t * t * t), 0.0));
            let stem: Vec<_> = (0..=5).map(|k| (bend(k as f32 / 5.0), 0.007, 0.007)).collect();
            let side = way.cross(Vec3::Y);
            f.limb(&stem, side, round(4), 1.0, DRY);
            for k in 0..3 {
                let from = bend(0.55 + 0.22 * k as f32);
                let out = way.scale(0.8).add(side.scale([0.9, -0.9, 0.0][k])).normalize_or_zero();
                let blade: Vec<_> = [0.0_f32, 0.35, 0.7, 1.0]
                    .iter()
                    .map(|t| {
                        (
                            from.add(out.scale(0.17 * t)).sub(v3(0.0, 0.2 * t * t, 0.0)),
                            0.05 * (t * 2.6 + 0.35).sin().max(0.08),
                            0.004,
                        )
                    })
                    .collect();
                f.limb(&blade, out.cross(Vec3::Y), round(4), 1.0, DRY)
            }
        }
    }

    fn planter(&mut self, at: Vec3) {
        let mut f = Form::default();
        let place = placed_yaw(at.add(v3(0.0, 0.25, 0.0)), 0.0);
        f.rounded(place, v3(DESK_WIDTH - 0.1, 0.5, 0.7), 0.04, PALE);
        let earth = stuff(A_CARPET, v3(0.45, 0.34, 0.25), 1.0);
        f.rounded(place.mul(placed(v3(0.0, 0.245, 0.0), Vec3::ZERO)), v3(DESK_WIDTH - 0.2, 0.03, 0.6), 0.01, earth);
        let mut rng = dice(at);
        for x in [-0.42, 0.02, 0.45] {
            Room::dry_plant(&mut f, at.add(v3(x, 0.5, 0.0)), 0.75, &mut rng)
        }
        self.block(place, Vec3::ZERO, v3(DESK_WIDTH - 0.1, 0.5, 0.7));
        self.pieces.push(f)
    }

    fn pot(&mut self, at: Vec3, wide: f32, tall: f32) {
        let mut f = Form::default();
        let r = wide * 0.5;
        f.turned(
            placed_yaw(at, 0.0),
            &[(r * 0.7, 0.0), (r, 0.3), (r * 1.08, 0.31), (r * 1.08, 0.35), (r * 0.9, 0.35), (r * 0.88, 0.3)],
            12,
            PALE,
        );
        Room::dry_plant(&mut f, at.add(v3(0.0, 0.3, 0.0)), tall * 0.8, &mut dice(at));
        self.block(placed_yaw(at, 0.0), v3(0.0, 0.17, 0.0), v3(wide * 0.8, 0.34, wide * 0.8));
        self.pieces.push(f)
    }

    fn lamp(&mut self) {
        let mut f = Form::default();
        for z in [-1.0, 1.0] {
            f.rounded(placed(LAMP_AT.add(v3(0.0, -0.03, z * 0.29)), Vec3::ZERO), v3(1.24, 0.07, 0.05), 0.02, PALE);
            f.rounded(placed(LAMP_AT.add(v3(z * 0.59, -0.03, 0.0)), Vec3::ZERO), v3(0.05, 0.07, 0.6), 0.02, PALE)
        }
        self.pieces.push(f);
        let glass = Coat { glow: 3.0, ..stuff(A_DIFFUSER, WHITE, 1.0) };
        self.tube.picture(placed(LAMP_AT.sub(v3(0.0, 0.035, 0.0)), v3(90.0, 0.0, 0.0)), LAMP_SIZE.0, LAMP_SIZE.1, glass)
    }
}
