//! The east wing, as large as the rest of the floor: six sectors between corridors that go around
//! them, joined to the old floor by two passages and by the rooms in the middle.

use crate::prelude::*;

pub const L_WING: u32 = 1 << 10;
pub const L_BOARD: u32 = 1 << 11;
pub const L_STORAGE: u32 = 1 << 12;
pub const L_FINANCE: u32 = 1 << 13;
pub const L_LOUNGE: u32 = 1 << 14;
pub const L_SUPPORT: u32 = 1 << 15;
pub const L_ARCHIVE: u32 = 1 << 16;

pub const WING: Area = Area { x: 16.4, z: -48.0, width: 27.6, depth: 48.0 };
pub const NORTH_PASS: Area = Area { x: 9.2, z: -43.5, width: 7.0, depth: 2.3 };
pub const SOUTH_PASS: Area = Area { x: 9.2, z: -2.4, width: 7.0, depth: 2.4 };
pub const BOARD: Area = Area { x: 19.3, z: -45.4, width: 11.8, depth: 11.7 };
pub const STORAGE: Area = Area { x: 31.3, z: -45.4, width: 9.8, depth: 11.7 };
pub const FINANCE: Area = Area { x: 19.3, z: -30.9, width: 13.2, depth: 15.0 };
pub const LOUNGE: Area = Area { x: 32.7, z: -30.9, width: 8.4, depth: 15.0 };
pub const SUPPORT: Area = Area { x: 19.3, z: -13.1, width: 11.8, depth: 10.5 };
pub const ARCHIVE: Area = Area { x: 31.3, z: -13.1, width: 9.8, depth: 10.5 };

/// The first of the rows of `ROWS` that belongs to the wing, and the first of the support.
pub const WING_ROWS: usize = 8;
const SUPPORT_ROWS: usize = 11;

/// The light in which the desks of a row stand.
pub fn row_layer(row: usize) -> u32 {
    if row < WING_ROWS {
        L_OPEN
    } else if row < SUPPORT_ROWS {
        L_FINANCE
    } else {
        L_SUPPORT
    }
}

/// Where the Manager also walks.
pub const WING_PATROL: [(f32, f32); 31] = [
    (12.5, -42.3),
    (12.5, -1.2),
    (17.9, -44.5),
    (17.9, -35.0),
    (17.9, -24.5),
    (17.9, -10.0),
    (17.9, -1.4),
    (42.4, -45.0),
    (42.4, -33.0),
    (42.4, -20.0),
    (42.4, -8.0),
    (24.0, -46.8),
    (36.0, -46.8),
    (24.0, -1.2),
    (37.0, -1.2),
    (24.5, -32.3),
    (36.0, -32.3),
    (26.0, -14.5),
    (37.0, -14.5),
    (22.0, -41.5),
    (28.5, -35.2),
    (34.4, -40.0),
    (39.0, -34.5),
    (25.2, -21.1),
    (22.0, -29.2),
    (28.0, -17.0),
    (36.0, -20.0),
    (37.4, -28.8),
    (25.6, -8.0),
    (22.0, -3.8),
    (36.0, -9.0),
];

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

/// One side of a sector that faces a corridor, and the doors in it.
struct Face {
    side: Side,
    gaps: Vec<Gap>,
}

const fn door(middle: f32, door: usize) -> Gap {
    Gap { from: middle - 0.6, to: middle + 0.6, door: Some(door) }
}

const fn opening(middle: f32, width: f32) -> Gap {
    Gap { from: middle - width * 0.5, to: middle + width * 0.5, door: None }
}

fn holes_of(faces: &[Face]) -> Vec<Hole> {
    faces
        .iter()
        .flat_map(|f| f.gaps.iter().map(|g| Hole { side: f.side, middle: (g.from + g.to) * 0.5, width: g.to - g.from }))
        .collect()
}

/// The line between two sectors, where each one has its own half of the wall.
const WALL_NORTH: f32 = 31.2;
const WALL_MIDDLE: f32 = 32.6;
const WALL_SOUTH: f32 = 31.2;

impl Plan {
    pub fn wing(&mut self) {
        self.wing_shell();
        self.wing_sectors();
        self.desk_rows(WING_ROWS..ROWS.len(), 2612);
        self.wing_lamps();
        self.board_props();
        self.storage_props();
        self.finance_props();
        self.lounge_props();
        self.support_props();
        self.archive_props();
        self.wing_signs();
        self.wing_doors()
    }

    /// The passages, the corridors around the sectors and the outer walls.
    fn wing_shell(&mut self) {
        let ends = |west: f32, east: f32, width: f32| {
            [Hole { side: Side::West, middle: west, width }, Hole { side: Side::East, middle: east, width }]
        };
        self.room(NORTH_PASS, L_WING, WALL_WHITE, PLANKS, None, &ends(-42.2, -42.35, 1.7));
        self.room(SOUTH_PASS, L_WING, WALL_WHITE, PLANKS, None, &ends(-1.35, -1.25, 1.7));
        let strips = [
            Area { x: 16.4, z: -48.0, width: 2.8, depth: 48.0 },
            Area { x: 41.2, z: -48.0, width: 2.8, depth: 48.0 },
            Area { x: 19.2, z: -48.0, width: 22.0, depth: 2.5 },
            Area { x: 19.2, z: -33.6, width: 22.0, depth: 2.6 },
            Area { x: 19.2, z: -15.8, width: 22.0, depth: 2.6 },
            Area { x: 19.2, z: -2.5, width: 22.0, depth: 2.5 },
        ];
        for s in strips {
            // In pieces, because each chunk has a limit of lights.
            let long = s.depth > s.width;
            let pieces = ((if long { s.depth } else { s.width }) / CHUNK).ceil();
            for i in 0..(pieces as usize) {
                let k = i as f32;
                let piece = if long {
                    Area { z: s.z + s.depth / pieces * k, depth: s.depth / pieces, ..s }
                } else {
                    Area { x: s.x + s.width / pieces * k, width: s.width / pieces, ..s }
                };
                self.slab(piece, 0.0, PLANKS, L_WING, false);
                self.slab(piece, HEIGHT, CEILING, L_WING, true)
            }
        }
        // West: the back of the rooms in the middle, with their doors and the two passages.
        let west = [opening(-42.35, 1.7), door(-35.6, 8), door(-20.2, 9), door(-15.1, 10), opening(-1.25, 1.7)];
        self.pierced(true, 16.35, -48.0, 0.0, &west, WALL_WHITE, L_WING);
        self.barriers.push(Barrier { vertical: true, line: 16.3, from: -48.0, to: 0.0, gaps: west.to_vec() });
        // Between the old floor and the rooms: what is glass shows everything.
        let glass = |from: f32, to: f32| Gap { from, to, door: None };
        let middle = vec![
            opening(-42.2, 1.7),
            door(-37.3, 0),
            glass(-33.4, -24.42),
            glass(-24.18, -16.22),
            glass(-15.98, -9.0),
            door(-3.6, 7),
            opening(-1.35, 1.7),
        ];
        self.barriers.push(Barrier { vertical: true, line: 9.1, from: -48.0, to: 0.0, gaps: middle });
        self.wall(WallRun { vertical: true, line: 44.05, from: -48.0, to: 0.0, bottom: 0.0, top: HEIGHT }, NIGHT_WINDOW, L_WING);
        for line in [-48.05_f32, 0.05] {
            self.wall(WallRun { vertical: false, line, from: 16.4, to: 44.0, bottom: 0.0, top: HEIGHT }, WALL_WHITE, L_WING)
        }
    }

    /// A wall with gaps as high as a door.
    #[allow(clippy::too_many_arguments)]
    fn pierced(&mut self, vertical: bool, line: f32, from: f32, to: f32, gaps: &[Gap], look: Look, layers: u32) {
        let mut cursor = from;
        for g in gaps {
            self.wall(WallRun { vertical, line, from: cursor, to: g.from, bottom: 0.0, top: HEIGHT }, look, layers);
            self.wall(WallRun { vertical, line, from: g.from, to: g.to, bottom: DOOR_HEIGHT, top: HEIGHT }, look, layers);
            cursor = g.to;
        }
        self.wall(WallRun { vertical, line, from: cursor, to, bottom: 0.0, top: HEIGHT }, look, layers)
    }

    /// A room of the wing; its faces to the corridors get their other half here.
    fn sector(&mut self, area: Area, layers: u32, wall: Look, ground: Look, faces: &[Face], inner: &Face) {
        let mut holes = holes_of(faces);
        holes.extend(holes_of(std::slice::from_ref(inner)));
        self.room(area, layers, wall, ground, None, &holes);
        for f in faces {
            let vertical = f.side == Side::West || f.side == Side::East;
            let (from, to) = if vertical { (area.z, area.z + area.depth) } else { (area.x, area.x + area.width) };
            let inside = match f.side {
                Side::West => area.x,
                Side::East => area.x + area.width,
                Side::North => area.z,
                Side::South => area.z + area.depth,
            };
            let out = if f.side == Side::West || f.side == Side::North { -1.0 } else { 1.0 };
            // Up to the corner of the sector, where the other wall begins.
            self.pierced(vertical, inside + out * 0.15, from - 0.2, to + 0.2, &f.gaps, WALL_WHITE, L_WING);
            self.barriers.push(Barrier {
                vertical,
                line: inside + out * 0.1,
                from: from - 0.1,
                to: to + 0.1,
                gaps: f.gaps.clone(),
            })
        }
    }

    fn wing_sectors(&mut self) {
        const BOARD_IN: &[Gap] = &[door(-42.0, 13)];
        const MIDDLE_IN: &[Gap] = &[opening(-23.0, 2.4)];
        const SOUTH_IN: &[Gap] = &[door(-8.0, 22)];
        self.sector(
            BOARD,
            L_BOARD,
            WALL_OFFICE,
            CARPET,
            &[
                Face { side: Side::West, gaps: vec![door(-36.5, 11)] },
                Face { side: Side::South, gaps: vec![door(27.5, 12)] },
                Face { side: Side::North, gaps: vec![] },
            ],
            &Face { side: Side::East, gaps: BOARD_IN.to_vec() },
        );
        self.sector(
            STORAGE,
            L_STORAGE,
            CONCRETE,
            CONCRETE,
            &[
                Face { side: Side::South, gaps: vec![door(38.8, 14)] },
                Face { side: Side::East, gaps: vec![door(-43.0, 15)] },
                Face { side: Side::North, gaps: vec![] },
            ],
            &Face { side: Side::West, gaps: BOARD_IN.to_vec() },
        );
        self.sector(
            FINANCE,
            L_FINANCE,
            WALL_MEETING,
            CARPET,
            &[
                Face { side: Side::West, gaps: vec![door(-28.5, 16)] },
                Face { side: Side::North, gaps: vec![door(24.0, 17)] },
                Face { side: Side::South, gaps: vec![door(30.8, 18)] },
            ],
            &Face { side: Side::East, gaps: MIDDLE_IN.to_vec() },
        );
        self.sector(
            LOUNGE,
            L_LOUNGE,
            PANELLING,
            WOOD,
            &[
                Face { side: Side::East, gaps: vec![door(-18.0, 19)] },
                Face { side: Side::North, gaps: vec![opening(36.0, 2.0)] },
                Face { side: Side::South, gaps: vec![] },
            ],
            &Face { side: Side::West, gaps: MIDDLE_IN.to_vec() },
        );
        self.sector(
            SUPPORT,
            L_SUPPORT,
            WALL_MEETING,
            CARPET,
            &[
                Face { side: Side::North, gaps: vec![door(22.0, 20)] },
                Face { side: Side::West, gaps: vec![door(-5.0, 21)] },
                Face { side: Side::South, gaps: vec![] },
            ],
            &Face { side: Side::East, gaps: SOUTH_IN.to_vec() },
        );
        self.sector(
            ARCHIVE,
            L_ARCHIVE,
            CONCRETE,
            TILES,
            &[
                Face { side: Side::North, gaps: vec![door(38.0, 23)] },
                Face { side: Side::South, gaps: vec![door(34.0, 24)] },
                Face { side: Side::East, gaps: vec![] },
            ],
            &Face { side: Side::West, gaps: SOUTH_IN.to_vec() },
        );
        for (line, area, gaps) in
            [(WALL_NORTH, BOARD, BOARD_IN), (WALL_MIDDLE, FINANCE, MIDDLE_IN), (WALL_SOUTH, SUPPORT, SOUTH_IN)]
        {
            let (from, to) = (area.z - 0.1, area.z + area.depth + 0.1);
            self.barriers.push(Barrier { vertical: true, line, from, to, gaps: gaps.to_vec() })
        }
    }

    /// Few of them work: the wing was closed for the night.
    fn wing_lamps(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        let strips: [(f32, f32, Condition, f32); 8] = [
            (17.8, -40.0, Faulty, 0.7),
            (17.8, -28.0, Dead, 0.8),
            (17.8, -17.0, Steady, 0.35),
            (17.8, -6.0, Dead, 0.8),
            (42.6, -40.0, Dead, 0.8),
            (42.6, -30.0, Faulty, 0.7),
            (42.6, -18.0, Dead, 0.8),
            (42.6, -6.0, Steady, 0.35),
        ];
        for s in strips {
            self.lamp(v3(s.0, HEIGHT, s.1), s.2, s.3, L_WING, true)
        }
        let panels: [(f32, f32, Condition, f32, u32); 10] = [
            (30.2, -32.3, Faulty, 0.6, L_WING),
            (30.2, -14.5, Dead, 0.8, L_WING),
            (25.2, -38.0, Dead, 0.8, L_BOARD),
            (36.6, -34.6, Faulty, 0.6, L_STORAGE),
            (25.2, -25.3, Faulty, 0.6, L_FINANCE),
            (25.2, -17.4, Dead, 0.8, L_FINANCE),
            (36.8, -28.6, Dead, 0.8, L_LOUNGE),
            (25.2, -8.0, Faulty, 0.6, L_SUPPORT),
            (36.4, -11.8, Dead, 0.8, L_ARCHIVE),
            (36.4, -3.7, Faulty, 0.5, L_ARCHIVE),
        ];
        for p in panels {
            self.lamp(v3(p.0, HEIGHT, p.1), p.2, p.3, p.4, false)
        }
        self.locker(v3(16.75, 0.0, -30.2), 90.0, L_WING);
        self.locker(v3(43.65, 0.0, -25.0), -90.0, L_WING);
        self.plant(43.6, -47.6, 1.3, L_WING);
        self.plant(43.6, -0.4, 1.3, L_WING);
        self.plant(16.8, -47.6, 1.0, L_WING);
        self.plant(19.6, -47.6, 1.0, L_WING)
    }

    /// The big screen of the endless meeting, a long table and the chairs left facing it.
    fn board_props(&mut self) {
        let place = WALL_SCREEN.place();
        let i = self.chunk(L_BOARD, WALL_SCREEN.at, Reach::Always);
        self.chunks[i].mesh.paint(place, v3(5.8, 2.2, 0.05), v3(0.0, 1.45, 0.03), CHAIR_BLACK);
        for x in [-1.5_f32, 1.5] {
            self.chunks[i].mesh.paint(place, v3(0.05, 0.3, 0.05), v3(x, HEIGHT - 0.15, 4.2), DARK_METAL);
            self.chunks[i].mesh.paint(place, v3(0.42, 0.15, 0.32), v3(x, HEIGHT - 0.36, 4.2), v3(0.9, 0.9, 0.88))
        }
        for x in [-2.4_f32, -1.7, -1.0, -0.3, 2.9] {
            self.chair(WALL_SCREEN.point(v3(x, 0.0, 3.4)), -x * 9.0, L_BOARD)
        }
        self.solid_box(v3(6.4, 0.76, 1.5), v3(25.2, 0.38, -37.4), WOOD_DARK, L_BOARD);
        for x in [22.7_f32, 24.4, 26.1, 27.8] {
            self.chair(v3(x, 0.0, -38.5), 170.0 + x, L_BOARD);
            self.chair(v3(x - 0.2, 0.0, -36.3), x * 3.0 - 80.0, L_BOARD)
        }
        self.locker(v3(30.75, 0.0, -38.6), -90.0, L_BOARD);
        self.plant(19.75, -34.2, 1.3, L_BOARD);
        self.plant(30.6, -34.2, 1.3, L_BOARD)
    }

    /// Four rows of shelves, higher than he is.
    fn storage_props(&mut self) {
        let mut seed = 77;
        for x in [33.3_f32, 35.5, 37.7, 39.9] {
            for z in [-42.4_f32, -37.3] {
                let at = v3(x, 0.0, z);
                let i = self.chunk(L_STORAGE, at, Reach::Always);
                self.chunks[i].mesh.shelf(placed_yaw(at, 90.0), 3.6, seed);
                self.solid(at.add(v3(0.0, 1.05, 0.0)), v3(0.5, 2.1, 3.6));
                seed += 1;
            }
        }
        self.locker(v3(36.6, 0.0, -45.05), 0.0, L_STORAGE);
        self.painted(v3(0.7, 0.5, 0.6), v3(31.75, 0.25, -34.2), v3(0.55, 0.4, 0.24), L_STORAGE);
        self.painted(v3(0.5, 0.4, 0.5), v3(31.8, 0.7, -34.2), v3(0.5, 0.36, 0.2), L_STORAGE);
        self.solid(v3(31.75, 0.45, -34.2), v3(0.7, 0.9, 0.6));
        self.items.push(ItemSpot { item: Item::Batteries, at: v3(31.8, 0.9, -34.2), yaw: 0.0 })
    }

    fn finance_props(&mut self) {
        // The safe, and the cabinets with every invoice there ever was.
        self.solid_box(v3(1.0, 1.5, 0.8), v3(20.0, 0.75, -16.5), METAL, L_FINANCE);
        self.painted(v3(0.3, 0.3, 0.05), v3(20.0, 0.9, -16.93), DARK_METAL, L_FINANCE);
        for x in [26.8_f32, 27.5, 28.2, 28.9] {
            self.cabinet(v3(x, 0.0, -30.55), 0.0, L_FINANCE)
        }
        self.locker(v3(23.4, 0.0, -16.25), 180.0, L_FINANCE);
        self.plant(32.0, -30.4, 1.3, L_FINANCE);
        self.plant(32.0, -16.4, 1.0, L_FINANCE)
    }

    /// Sofas, a ping-pong table and a machine that is never off.
    fn lounge_props(&mut self) {
        self.solid_box(v3(1.5, 0.05, 2.7), v3(38.4, 0.74, -23.6), v3_look(v3(0.12, 0.3, 0.22)), L_LOUNGE);
        self.painted(v3(1.5, 0.12, 0.03), v3(38.4, 0.83, -23.6), CLOTH_WHITE, L_LOUNGE);
        for z in [-24.5_f32, -22.7] {
            self.solid_box(v3(1.1, 0.7, 0.08), v3(38.4, 0.36, z), DARK_LEGS, L_LOUNGE)
        }
        for (x, z) in [(34.2_f32, -27.0_f32), (34.2, -19.4)] {
            self.painted(v3(0.8, 0.42, 2.2), v3(x, 0.21, z), NAVY, L_LOUNGE);
            self.painted(v3(0.2, 0.42, 2.2), v3(x - 0.32, 0.6, z), NAVY, L_LOUNGE);
            self.solid(v3(x, 0.4, z), v3(0.84, 0.8, 2.2))
        }
        self.solid_box(v3(0.6, 0.4, 1.2), v3(36.3, 0.2, -27.0), WOOD_DARK, L_LOUNGE);
        self.solid_box(v3(1.0, 2.0, 0.76), v3(40.0, 1.0, -30.5), VENDING, L_LOUNGE);
        self.light(v3(40.0, 1.2, -29.6), v3(1.0, 0.55, 0.4), 0.8, 4.0, L_LOUNGE);
        self.locker(v3(35.0, 0.0, -16.25), 180.0, L_LOUNGE);
        self.plant(40.7, -16.4, 1.3, L_LOUNGE);
        self.plant(33.1, -30.4, 1.3, L_LOUNGE);
        self.flower(v3(36.3, 0.4, -27.4), L_LOUNGE);
        self.items.push(ItemSpot { item: Item::Batteries, at: v3(38.7, 0.77, -24.4), yaw: 40.0 })
    }

    fn support_props(&mut self) {
        self.locker(v3(26.0, 0.0, -2.95), 180.0, L_SUPPORT);
        self.panel(2.4, 1.1, v3(29.3, 1.5, -13.08), WHITEBOARD, 0.0, L_SUPPORT);
        self.plant(19.75, -12.7, 1.0, L_SUPPORT);
        self.plant(30.7, -3.0, 1.3, L_SUPPORT);
        self.items.push(ItemSpot {
            item: Item::Batteries,
            at: slot_place(SUPPORT_BATTERIES).transform_point3(v3(-0.5, 0.77, 0.1)),
            yaw: 0.0,
        })
    }

    /// Cabinets up to the chest: they hide whoever crouches.
    fn archive_props(&mut self) {
        let rows: [(f32, f32, usize); 6] =
            [(33.1, -10.4, 5), (37.6, -10.4, 3), (32.5, -7.6, 4), (36.7, -7.6, 5), (33.1, -5.0, 5), (37.6, -5.0, 3)];
        for (x, z, count) in rows {
            for i in 0..count {
                self.cabinet(v3(x + 0.35 + 0.7 * i as f32, 0.0, z), if i % 2 == 0 { 0.0 } else { 180.0 }, L_ARCHIVE)
            }
        }
        self.locker(v3(40.75, 0.0, -11.6), -90.0, L_ARCHIVE);
        self.items.push(ItemSpot { item: Item::Batteries, at: v3(38.3, 1.3, -5.0), yaw: 0.0 })
    }

    fn cabinet(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let i = self.chunk(layers, at, Reach::Always);
        self.chunks[i].mesh.cabinet(placed_yaw(at, yaw));
        self.solid(at.add(v3(0.0, 0.64, 0.0)), v3(0.7, 1.28, 0.6))
    }

    /// The name of each sector over its doors, lit like the letters of the screens.
    fn wing_signs(&mut self) {
        let signs: [(&str, f32, f32, f32, u32); 19] = [
            ("REUNIÃO GRANDE", 19.09, -36.5, -90.0, L_WING),
            ("REUNIÃO GRANDE", 27.5, -33.49, 0.0, L_WING),
            ("DEPÓSITO", 38.8, -33.49, 0.0, L_WING),
            ("DEPÓSITO", 41.31, -43.0, 90.0, L_WING),
            ("DEPÓSITO", 31.09, -42.0, -90.0, L_BOARD),
            ("FINANCEIRO", 19.09, -28.5, -90.0, L_WING),
            ("FINANCEIRO", 24.0, -31.11, 180.0, L_WING),
            ("FINANCEIRO", 30.8, -15.69, 0.0, L_WING),
            ("DESCOMPRESSÃO", 41.31, -18.0, 90.0, L_WING),
            ("DESCOMPRESSÃO", 36.0, -31.11, 180.0, L_WING),
            ("ATENDIMENTO", 22.0, -13.31, 180.0, L_WING),
            ("ATENDIMENTO", 19.09, -5.0, -90.0, L_WING),
            ("ARQUIVO", 38.0, -13.31, 180.0, L_WING),
            ("ARQUIVO", 34.0, -2.39, 0.0, L_WING),
            ("ARQUIVO", 31.09, -8.0, -90.0, L_SUPPORT),
            ("COPA", 16.41, -35.6, 90.0, L_WING),
            ("COPA", 8.98, -37.3, -90.0, L_OPEN),
            ("ALA LESTE", 8.98, -42.2, -90.0, L_OPEN),
            ("ALA LESTE", 8.98, -1.35, -90.0, L_OPEN),
        ];
        for (text, x, z, yaw, layers) in signs {
            self.write(
                text,
                Lettering { at: v3(x, 2.46, z), yaw, pixel: 0.02, color: v3(0.5, 0.62, 0.8), centered: true, limit: 0.0, layers },
            )
        }
        // The way out, seen from the wing.
        for z in [-39.4_f32, -3.6] {
            self.painted(v3(1.24, 0.5, 0.05), v3(17.8, 2.28, z), DARK_METAL, L_WING);
            self.panel(1.18, 0.46, v3(17.8, 2.28, z + 0.03), EXIT_SIGN, 0.0, L_WING);
            self.panel(1.18, 0.46, v3(17.8, 2.28, z - 0.03), EXIT_SIGN, 180.0, L_WING)
        }
        self.write(
            &format!("{}:\n0 dias sem deploy\nna sexta", names().deploy_system),
            Lettering {
                at: v3(0.6, 1.5, -0.02),
                yaw: 180.0,
                pixel: 0.03,
                color: v3(0.55, 0.3, 0.26),
                centered: true,
                limit: 0.0,
                layers: L_OPEN,
            },
        )
    }

    /// In the order of the numbers in the gaps, after the eight of the old floor.
    fn wing_doors(&mut self) {
        // Position, whether the wall runs along Z, and the side to which it opens.
        let doors: [(f32, f32, bool, f32, bool); 17] = [
            (16.3, -35.6, true, 1.0, false),
            (16.3, -20.2, true, 1.0, false),
            (16.3, -15.1, true, 1.0, false),
            (19.2, -36.5, true, 1.0, false),
            (27.5, -33.6, false, -1.0, true),
            (31.2, -42.0, true, 1.0, false),
            (38.8, -33.6, false, -1.0, false),
            (41.2, -43.0, true, -1.0, true),
            (19.2, -28.5, true, 1.0, true),
            (24.0, -31.0, false, 1.0, false),
            (30.8, -15.8, false, -1.0, false),
            (41.2, -18.0, true, -1.0, false),
            (22.0, -13.2, false, 1.0, false),
            (19.2, -5.0, true, 1.0, true),
            (31.2, -8.0, true, 1.0, false),
            (38.0, -13.2, false, 1.0, true),
            (34.0, -2.5, false, -1.0, false),
        ];
        for (x, z, vertical, to, starts_open) in doors {
            self.doors.push(DoorSpot {
                at: v3(x, 0.0, z),
                yaw: if vertical { 90.0 } else { 0.0 },
                open_degrees: -96.0 * to,
                starts_open,
                needs_badge: false,
            })
        }
    }
}

const DARK_LEGS: Look = Look { tint: DARK_METAL, ..PAINT };

/// A plain colour.
const fn v3_look(tint: Vec3) -> Look {
    Look { tint, ..PAINT }
}

const SUPPORT_BATTERIES: Slot = Slot { row: 11, bank: 1, desk: 2, side: 1 };

impl Mesh {
    /// Metal shelves `length` metres long, along X, with boxes on them.
    fn shelf(&mut self, at: Transform, length: f32, seed: u64) {
        let mut rng = Rng::seeded(seed);
        for x in [-0.5_f32, 0.5] {
            for z in [-0.22_f32, 0.22] {
                self.paint(at, v3(0.05, 2.1, 0.05), v3(x * (length - 0.05), 1.05, z), DARK_METAL)
            }
        }
        // Closed at the back: the boxes of both sides touch it.
        self.box_of(at, v3(length, 2.0, 0.02), v3(0.0, 1.05, 0.0), METAL);
        for level in 0..4 {
            let y = 0.12 + 0.62 * level as f32;
            self.box_of(at, v3(length, 0.04, 0.48), v3(0.0, y, 0.0), METAL);
            if level == 3 {
                continue;
            }
            let mut x = -length * 0.5 + 0.1;
            loop {
                let width = rng.range_f32(0.35, 0.75);
                if x + width > length * 0.5 - 0.05 {
                    break;
                }
                let tall = rng.range_f32(0.25, 0.5);
                if rng.unit_f32() < 0.75 {
                    let shade = rng.range_f32(0.7, 1.15);
                    let center = v3(x + width * 0.5, y + 0.02 + tall * 0.5, 0.0);
                    self.paint(at, v3(width - 0.05, tall, 0.42), center, v3(0.52, 0.38, 0.23).scale(shade))
                }
                x += width;
            }
        }
    }

    /// Four drawers; the front is +Z.
    fn cabinet(&mut self, at: Transform) {
        self.paint(at, v3(0.68, 1.28, 0.58), v3(0.0, 0.64, 0.0), DRAWER_GREY);
        for i in 0..4 {
            let y = 0.17 + 0.31 * i as f32;
            self.paint(at, v3(0.62, 0.28, 0.02), v3(0.0, y, 0.295), DRAWER_GREY.scale(1.25));
            self.paint(at, v3(0.16, 0.03, 0.03), v3(0.0, y + 0.06, 0.315), DARK_METAL)
        }
    }
}
