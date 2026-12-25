//! What stands in each part of the floor: the desks, the furniture that tells one room from the other,
//! the hiding places, the lamps and the batteries.

use crate::prelude::*;

/// Closed desks to hide under.
pub const HIDING_SLOTS: [Slot; 7] =
    [slot(9, 1, -1), slot(5, 3, 1), slot(14, 2, 1), slot(17, 1, -1), slot(20, 1, 1), slot(26, 1, 1), slot(31, 2, -1)];

/// Where the lockers are: x, z, yaw and the light around them.
const LOCKERS: [(f32, f32, f32, u32); 22] = [
    (-14.43, -77.0, -90.0, L_OPEN),
    (8.57, -44.5, -90.0, L_OPEN),
    (8.57, -62.0, -90.0, L_OPEN),
    (8.57, -85.5, -90.0, L_OPEN),
    (-14.57, -1.2, 90.0, L_OPEN),
    (-20.0, -65.33, 180.0, L_OPEN),
    (-14.67, -50.2, 90.0, L_OPEN),
    (-32.67, -28.0, 90.0, L_OPEN),
    (9.43, -40.2, 90.0, L_STORAGE),
    (9.43, -25.6, 90.0, L_HR),
    (9.43, -17.0, 90.0, L_HALL),
    (10.2, -8.43, 180.0, L_WOMEN),
    (10.2, -0.43, 180.0, L_MEN),
    (-32.67, -16.2, 90.0, L_IT),
    (-32.67, -8.4, 90.0, L_LEGAL),
    (-3.2, -58.93, 180.0, L_SERVERS),
    (-31.67, -108.0, 90.0, L_OPEN),
    (-2.6, -110.17, 0.0, L_OPEN),
    (8.57, -99.4, -90.0, L_OPEN),
    (-31.67, -82.4, 90.0, L_OPEN),
    (-31.67, -68.9, 90.0, L_OPEN),
    (-4.55, -85.4, -90.0, L_OPEN),
];

/// Where each rack with its small lamps is, and its yaw.
pub const RACKS: [(f32, f32, f32); 5] =
    [(-12.6, -64.45, 0.0), (-11.85, -64.45, 0.0), (-11.1, -64.45, 0.0), (-9.4, -62.0, 0.0), (-8.65, -62.0, 0.0)];

/// The ones that are off.
const DEAD_RACKS: [(f32, f32, f32); 6] = [
    (-10.35, -64.45, 0.0),
    (-9.6, -64.45, 0.0),
    (-7.9, -62.0, 0.0),
    (-12.6, -62.0, 0.0),
    (-11.85, -62.0, 0.0),
    (-11.1, -62.0, 0.0),
];

const CARDBOARD: Vec3 = Vec3 { x: 0.52, y: 0.38, z: 0.23 };
const CERAMIC: Vec3 = Vec3 { x: 0.86, y: 0.88, z: 0.88 };

impl Plan {
    pub fn furniture(&mut self) {
        self.desk_banks();
        self.lamps_and_signs();
        self.open_floor_props();
        self.corridor_props();
        self.reception_props();
        self.server_props();
        self.it_props();
        self.legal_props();
        self.storage_props();
        self.hr_props();
        self.hall_props();
        self.bathroom_props();
        self.canteen_props();
        self.kitchen_props();
        self.large_room_props();
        self.small_room_props();
        for (x, z, yaw, layers) in LOCKERS {
            self.locker(v3(x, 0.0, z), yaw, layers)
        }
        for (x, y, z) in [
            (9.7, 0.91, -34.4),
            (13.0, 0.88, -15.6),
            (-29.4, 1.29, -0.95),
            (8.5, 0.96, -103.4),
            (-30.3, 0.77, -91.6),
            (-9.6, 0.77, -80.2),
        ] {
            self.items.push(ItemSpot { item: Item::Batteries, at: v3(x, y, z), yaw: x * 40.0 })
        }
    }

    // --- Desks
    fn desk_banks(&mut self) {
        let mut rng = Rng::seeded(1312);
        for (bank, (x, z)) in BANKS.into_iter().enumerate() {
            let layers = bank_layer(bank);
            let middle = v3(x + BANK_LENGTH * 0.5, 0.0, z + 1.0);
            self.solid(middle.add(v3(0.0, DESK_HEIGHT * 0.5, 0.0)), v3(BANK_LENGTH, DESK_HEIGHT, DESK_DEPTH * 2.0));
            self.solids.push(Solid::centered(middle.add(v3(0.0, 0.625, 0.0)), v3(BANK_LENGTH, 1.25, 0.12), ON_COVER));
            let desks = DESK_WIDTH * DESKS_PER_SIDE as f32;
            let first = first_desk_x(bank);
            let planter = if first > x { x + (BANK_LENGTH - desks) * 0.5 } else { x + (BANK_LENGTH + desks) * 0.5 };
            self.planter(v3(planter, 0.0, z + 1.0), BANK_LENGTH - desks, layers);
            for desk in 0..DESKS_PER_SIDE {
                for side in [1_i32, -1] {
                    self.desk_slot(Slot { bank, desk, side }, &mut rng)
                }
            }
        }
    }

    /// At the end of a bank, as deep as its two desks.
    fn planter(&mut self, at: Vec3, width: f32, layers: u32) {
        let i = self.chunk(layers, at, Reach::Always);
        self.chunks[i].mesh.paint(
            placed_yaw(at, 0.0),
            v3(width - 0.06, DESK_HEIGHT, DESK_DEPTH * 2.0 - 0.06),
            v3(0.0, DESK_HEIGHT * 0.5, 0.0),
            v3(0.86, 0.85, 0.82),
        );
        for z in [-0.42_f32, 0.02, 0.45] {
            self.chunks[i].mesh.plant(placed_yaw(at.add(v3(0.0, DESK_HEIGHT, z)), 0.0), 0.0, 0.8, (z * 100.0 + 200.0) as usize)
        }
        self.solids.push(Solid::centered(at.add(v3(0.0, 0.725, 0.0)), v3(width - 0.2, 1.45, 1.3), ON_COVER))
    }

    fn desk_slot(&mut self, slot: Slot, rng: &mut Rng) {
        let place = slot_place(slot);
        let at = place.translation;
        let layers = bank_layer(slot.bank);
        if HIDING_SLOTS.contains(&slot) {
            self.hiding_desk(at, if slot.side > 0 { 0.0 } else { 180.0 }, layers);
            return;
        }
        let near = self.chunk(layers, at, Reach::Near);
        self.chunks[near].mesh.desk(place, true);
        let far = self.chunk(layers, at, Reach::Far);
        self.chunks[far].mesh.simple_desk(place);
        if rng.unit_f32() < 0.16 {
            self.chunks[near].mesh.poinsettia(place.mul(placed_yaw(v3(-0.5, 0.76, -0.05), rng.range_f32(0.0, 360.0))))
        }
        if slot == OWN_SLOT {
            return;
        }
        let mut turn = rng.range_f32(-0.5, 0.5) * 180.0 / PI;
        let mut back = rng.range_f32(0.6, 0.76);
        if let Some(seated) = seat_turn(slot) {
            turn = seated;
            back = 0.72;
        } else {
            // Lying along it, hips against the drawers.
            self.covers
                .push(Stand { at: place.transform_point3(v3(0.16, 0.0, -0.05)), yaw: if slot.side > 0 { 90.0 } else { 270.0 } })
        }
        let pushed = place.mul(placed_yaw(v3(-0.06, 0.0, back), turn));
        self.chunks[near].mesh.chair(pushed);
        self.chunks[far].mesh.simple_chair(pushed);
        self.solid(pushed.translation.add(v3(0.0, 0.475, 0.0)), v3(0.4, 0.95, 0.4))
    }

    // --- Lamps and the way out
    fn lamps_and_signs(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        let strips: [(f32, f32, Condition, f32); 17] = [
            (7.5, -4.0, Faulty, 0.6),
            (7.5, -14.0, Dead, 0.8),
            (7.5, -24.0, Steady, 0.45),
            (7.5, -36.0, Dead, 0.8),
            (7.5, -47.0, Faulty, 0.6),
            (7.5, -58.0, Dead, 0.8),
            (7.5, -70.0, Steady, 0.4),
            (7.5, -81.5, Dead, 0.8),
            (7.5, -92.0, Faulty, 0.7),
            (-13.5, -8.0, Dead, 0.8),
            (-13.5, -20.0, Faulty, 0.6),
            (-13.5, -33.0, Dead, 0.8),
            (-13.5, -45.0, Steady, 0.4),
            (-26.0, -66.5, Faulty, 0.6),
            (-6.0, -66.5, Dead, 0.8),
            (-15.5, -75.0, Dead, 0.8),
            (-15.5, -88.0, Faulty, 0.6),
        ];
        for (x, z, condition, energy) in strips {
            self.lamp(v3(x, HEIGHT, z), condition, energy, L_OPEN, true)
        }
        let panels: [(f32, f32, Condition, f32, u32); 22] = [
            (-7.0, -39.2, Steady, 0.5, L_OPEN),
            (1.4, -35.0, Dead, 0.8, L_OPEN),
            (1.4, -27.0, Faulty, 0.5, L_OPEN),
            (-7.0, -19.0, Dead, 0.8, L_OPEN),
            (1.4, -9.0, Faulty, 0.6, L_OPEN),
            (-28.0, -39.2, Faulty, 0.6, L_OPEN),
            (-20.0, -31.0, Dead, 0.8, L_OPEN),
            (-24.0, -16.2, Steady, 0.45, L_IT),
            (-24.0, -7.7, Faulty, 0.5, L_LEGAL),
            (11.0, -36.0, Faulty, 0.6, L_STORAGE),
            (12.5, -29.0, Dead, 0.8, L_HR),
            (12.5, -20.0, Faulty, 0.7, L_HALL),
            (11.4, -12.0, Faulty, 0.6, L_WOMEN),
            (11.4, -4.0, Dead, 0.8, L_MEN),
            (-7.0, -60.2, Dead, 0.7, L_SERVERS),
            (-7.0, -53.0, Dead, 0.8, L_OPEN),
            (-25.0, -103.0, Dead, 0.8, L_OPEN),
            (-9.0, -103.0, Faulty, 0.6, L_OPEN),
            (5.8, -102.0, Faulty, 0.7, L_OPEN),
            (-24.5, -88.0, Dead, 0.8, L_OPEN),
            (-9.0, -90.5, Faulty, 0.5, L_OPEN),
            (1.0, -81.5, Dead, 0.8, L_OPEN),
        ];
        for (x, z, condition, energy, layers) in panels {
            self.lamp(v3(x, HEIGHT, z), condition, energy, layers, false)
        }
        // The ones that do not work any more, in rows over the desks.
        for (from, rows) in [(-9.0_f32, 10), (-29.5, 6)] {
            for row in 0..rows {
                for column in 0..2 {
                    let at = v3(from + 8.4 * column as f32, HEIGHT, -45.4 + 4.0 * row as f32);
                    self.painted(v3(1.24, 0.05, 0.64), at.sub(v3(0.0, 0.025, 0.0)), v3(0.8, 0.8, 0.78), L_OPEN);
                    self.painted(v3(1.12, 0.03, 0.52), at.sub(v3(0.0, 0.055, 0.0)), v3(0.5, 0.54, 0.54), L_OPEN)
                }
            }
        }
        // The way out, hanging over the corridors: across Z, then across X.
        for (x, z) in [(7.5, -8.0), (7.5, -28.0), (7.5, -46.0), (7.5, -69.5), (7.5, -93.0), (-13.5, -24.0), (-13.5, -46.6)] {
            self.exit_sign(v3(x, 2.28, z), 0.0)
        }
        for (x, z) in [(4.4, -66.5), (-17.6, -66.5), (4.6, -52.0)] {
            self.exit_sign(v3(x, 2.28, z), 90.0)
        }
    }

    fn exit_sign(&mut self, at: Vec3, yaw: f32) {
        let place = placed_yaw(at, yaw);
        let i = self.chunk(L_OPEN, at, Reach::Always);
        for x in [-0.3_f32, 0.3] {
            self.chunks[i].mesh.paint(place, v3(0.03, 0.2, 0.03), v3(x, 0.32, 0.0), DARK_METAL)
        }
        self.chunks[i].mesh.paint(place, v3(1.24, 0.5, 0.05), Vec3::ZERO, DARK_METAL);
        self.panel(1.18, 0.46, place.transform_point3(v3(0.0, 0.0, 0.03)), EXIT_SIGN, yaw, L_OPEN);
        self.panel(1.18, 0.46, place.transform_point3(v3(0.0, 0.0, -0.03)), EXIT_SIGN, yaw + 180.0, L_OPEN)
    }

    // --- The open parts
    fn open_floor_props(&mut self) {
        for z in PILLARS {
            self.solid_box(v3(0.56, HEIGHT, 0.56), v3(PILLAR_X, HEIGHT * 0.5, z), WALL_WHITE, L_OPEN)
        }
        let plants: [(f32, f32, f32); 14] = [
            (5.3, -39.2, 1.0),
            (5.3, -19.0, 1.3),
            (5.3, -0.5, 1.0),
            (-11.4, -47.6, 1.3),
            (5.4, -47.6, 1.0),
            (-32.5, -47.5, 1.3),
            (-15.5, -47.5, 1.0),
            (-32.5, -24.1, 1.3),
            (-15.6, -24.1, 1.0),
            (-14.5, -6.6, 1.0),
            (8.5, -0.5, 1.0),
            (-31.5, -67.5, 1.0),
            (-14.5, -57.9, 1.0),
            (5.5, -60.5, 1.3),
        ];
        for (x, z, tall) in plants {
            self.plant(x, z, tall, L_OPEN)
        }
        let balloons: [(f32, f32); 10] = [
            (-6.9, -35.2),
            (1.6, -31.1),
            (-1.4, -23.0),
            (-9.2, -19.2),
            (3.0, -9.4),
            (-24.6, -39.3),
            (-19.0, -31.2),
            (-6.2, -52.4),
            (-10.0, -100.3),
            (-24.0, -85.0),
        ];
        for (i, (x, z)) in balloons.into_iter().enumerate() {
            // Every third one moves by itself.
            self.balloons.push(Balloons {
                at: v3(x, HEIGHT, z),
                seed: ((z * -10.0) as usize),
                idle: if i % 3 == 0 { 6.0 } else { 0.0 },
                turn: (i as f32) * 1.7,
                disturbance: 0.0,
                clock: 0.0,
                tilt_x: 0.0,
                tilt_z: 0.0,
            })
        }
        for (x, color) in [(-27.0_f32, v3(0.9, 0.1, 0.1)), (-25.0, v3(0.1, 0.25, 0.85))] {
            let at = v3(x, 1.5, -47.96);
            let i = self.chunk(L_OPEN, at, Reach::Always);
            self.chunks[i].mesh.lathe(
                placed(at, v3(90.0, 0.0, 0.0)),
                &[(0.75, -0.03), (0.75, 0.03), (0.0, 0.03)],
                16,
                color,
                PAINT,
            )
        }
    }

    fn corridor_props(&mut self) {
        // Water cooler and printer.
        self.case(v3(0.34, 0.95, 0.36), v3(8.7, 0.475, -14.4), PLASTIC_LIGHT, L_OPEN);
        self.case(v3(0.27, 0.38, 0.27), v3(8.7, 1.14, -14.4), WATER, L_OPEN);
        self.solid(v3(8.7, 0.65, -14.4), v3(0.34, 1.3, 0.36));
        self.case(v3(0.5, 0.85, 0.7), v3(8.62, 0.425, -39.8), PLASTIC_LIGHT, L_OPEN);
        self.case(v3(0.46, 0.1, 0.66), v3(8.62, 0.92, -39.8), PLASTIC_DARK, L_OPEN);
        self.case(v3(0.3, 0.02, 0.22), v3(8.3, 0.6, -39.7), PAPER, L_OPEN);
        self.solid(v3(8.62, 0.5, -39.8), v3(0.5, 1.0, 0.7));
        for z in [-31.2_f32, -7.6, -75.0] {
            self.panel(1.1, 1.1, v3(8.88, 1.55, z), POSTER, -90.0, L_OPEN)
        }
        let i = self.chunk(L_OPEN, GUN_CASE.at, Reach::Always);
        self.chunks[i].mesh.gun_case(GUN_CASE.place());
        // Around the exit: the sign, the reader and their lights.
        self.panel(1.16, 0.46, EXIT.point(v3(0.0, 2.45, 0.115)), EXIT_SIGN, EXIT.yaw, L_OPEN);
        self.light(EXIT.point(v3(0.0, 2.2, 0.6)), v3(1.0, 0.2, 0.14), 0.9, 4.5, L_OPEN);
        let i = self.chunk(L_OPEN, EXIT_AT, Reach::Always);
        self.chunks[i].mesh.box_of(EXIT.place(), v3(0.16, 0.24, 0.06), v3(0.9, 1.2, 0.13), READER);
        self.light(EXIT.point(v3(0.0, 2.2, -1.7)), v3(0.6, 1.0, 0.75), 1.4, 5.0, L_STAIRS)
    }

    /// The counter and one more table; the sofa faces the wall with the company's name.
    fn reception_props(&mut self) {
        self.case(v3(7.6, HEIGHT, 0.06), v3(-10.6, HEIGHT * 0.5, -58.37), PANELLING, L_OPEN);
        self.painted(v3(2.0, 0.42, 0.75), v3(-10.6, 0.21, -55.9), NAVY, L_OPEN);
        self.painted(v3(2.0, 0.42, 0.18), v3(-10.6, 0.6, -55.6), NAVY, L_OPEN);
        self.solid(v3(-10.6, 0.4, -55.9), v3(2.0, 0.8, 0.78));
        self.solid_box(v3(0.9, 0.4, 0.5), v3(-10.6, 0.2, -57.2), WOOD, L_OPEN);
        self.flower(v3(-10.6, 0.4, -57.2), L_OPEN);
        self.light(v3(-10.6, 2.2, -56.9), v3(1.0, 0.92, 0.8), 1.1, 4.6, L_OPEN);
        self.solid_box(v3(0.6, 1.1, 5.0), v3(0.3, 0.55, -56.5), WOOD, L_OPEN);
        self.case(v3(0.7, 0.05, 5.1), v3(0.3, 1.12, -56.5), PLASTIC_LIGHT, L_OPEN);
        self.solid_box(v3(0.7, 0.76, 2.4), v3(0.95, 0.38, -56.5), WOOD, L_OPEN);
        self.case(v3(0.06, 0.34, 0.55), v3(0.85, 0.98, -56.2), PLASTIC_DARK, L_OPEN);
        self.chair(v3(1.8, 0.0, -56.4), 80.0, L_OPEN);
        self.flower(v3(0.3, 1.14, -54.6), L_OPEN);
        self.solid_box(v3(1.6, 0.76, 0.8), v3(-4.4, 0.38, -51.4), WOOD, L_OPEN);
        self.chair(v3(-4.4, 0.0, -50.5), 10.0, L_OPEN);
        self.case(v3(3.2, 0.012, 2.4), v3(-4.4, 0.006, -51.2), FABRIC_DARK, L_OPEN);
        let i = self.chunk(L_OPEN, v3(-9.0, 1.65, -58.3), Reach::Near);
        self.chunks[i].mesh.wreath(placed_yaw(v3(-9.0, 1.65, -58.33), 0.0));
        let tree = TREE_AT;
        let i = self.chunk(L_OPEN, tree, Reach::Always);
        self.chunks[i].mesh.christmas_tree(placed_yaw(tree, 0.0));
        self.solid(tree.add(v3(0.0, 1.0, 0.0)), v3(1.0, 2.0, 1.0));
        self.painted(v3(0.4, 0.3, 0.35), tree.add(v3(-0.9, 0.15, 0.5)), v3(0.8, 0.12, 0.12), L_OPEN);
        self.painted(v3(0.06, 0.31, 0.36), tree.add(v3(-0.9, 0.156, 0.5)), v3(0.95, 0.85, 0.5), L_OPEN);
        self.solid(tree.add(v3(-0.9, 0.15, 0.5)), v3(0.4, 0.3, 0.36))
    }

    // --- The closed rooms
    fn server_props(&mut self) {
        for (x, z, yaw) in RACKS.into_iter().chain(DEAD_RACKS) {
            let at = v3(x, 0.0, z);
            let c = self.chunk(L_SERVERS, at, Reach::Always);
            self.chunks[c].mesh.rack(placed_yaw(at, yaw));
            self.solid(at.add(v3(0.0, 1.0, 0.0)), v3(0.75, 2.0, 0.7))
        }
        for z in [-64.0_f32, -61.4] {
            self.case(v3(9.6, 0.06, 0.3), v3(-9.4, 2.45, z), METAL, L_SERVERS)
        }
        self.solid_box(v3(0.8, 1.2, 0.8), v3(-4.0, 0.6, -64.3), METAL, L_SERVERS)
    }

    fn it_props(&mut self) {
        self.panel(2.4, 1.1, v3(-27.6, 1.5, -23.38), WHITEBOARD, 0.0, L_IT);
        self.shelf(v3(-22.0, 0.0, -23.1), 0.0, 3.0, 41, L_IT);
        let rack = v3(-32.5, 0.0, -22.6);
        let i = self.chunk(L_IT, rack, Reach::Always);
        self.chunks[i].mesh.rack(placed_yaw(rack, 90.0));
        self.solid(rack.add(v3(0.0, 1.0, 0.0)), v3(0.7, 2.0, 0.7));
        // Old machines waiting for somebody.
        self.solid_box(v3(1.8, 0.76, 0.7), v3(-29.0, 0.38, -10.1), WOOD, L_IT);
        for x in [-29.6_f32, -29.1, -28.5] {
            self.case(v3(0.2, 0.42, 0.42), v3(x, 0.97, -10.1), PLASTIC_DARK, L_IT)
        }
        self.plant(-32.4, -10.3, 1.3, L_IT);
        self.plant(-15.6, -23.0, 1.0, L_IT)
    }

    /// Binders up to the ceiling.
    fn legal_props(&mut self) {
        for (i, x) in [-31.0_f32, -26.6, -22.2].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -0.8), 0.0, 3.4, 60 + i as u64, L_LEGAL)
        }
        self.cabinet(v3(-28.8, 0.0, -0.9), 180.0, L_LEGAL);
        self.cabinet(v3(-24.4, 0.0, -0.9), 180.0, L_LEGAL);
        for x in [-19.4_f32, -18.7, -18.0] {
            self.cabinet(v3(x, 0.0, -0.9), 180.0, L_LEGAL)
        }
        self.panel(1.1, 1.1, v3(-15.12, 1.55, -1.8), POSTER, -90.0, L_LEGAL);
        self.plant(-15.6, -0.95, 1.3, L_LEGAL)
    }

    fn storage_props(&mut self) {
        self.shelf(v3(15.6, 0.0, -38.9), 90.0, 3.6, 77, L_STORAGE);
        self.shelf(v3(12.6, 0.0, -39.2), 90.0, 3.0, 78, L_STORAGE);
        let boxes: [(f32, f32, f32, f32, f32); 4] = [
            (9.7, -34.4, 0.7, 0.9, 0.6),
            (15.4, -35.4, 0.8, 0.6, 0.8),
            (15.4, -34.4, 0.7, 1.0, 0.8),
            (11.0, -40.4, 0.8, 0.7, 0.7),
        ];
        for (i, (x, z, width, tall, depth)) in boxes.into_iter().enumerate() {
            let shade = 0.8 + 0.12 * i as f32;
            self.painted(v3(width, tall, depth), v3(x, tall * 0.5, z), CARDBOARD.scale(shade), L_STORAGE);
            self.solid(v3(x, tall * 0.5, z), v3(width, tall, depth))
        }
    }

    fn hr_props(&mut self) {
        self.hiding_desk(v3(11.9, 0.0, -31.9), 0.0, L_HR);
        self.office_desk(v3(12.2, 0.0, -26.4), 180.0, L_HR);
        for z in [-30.4_f32, -29.7, -29.0, -28.3] {
            self.cabinet(v3(15.6, 0.0, z), -90.0, L_HR)
        }
        self.panel(1.1, 1.1, v3(15.88, 1.6, -26.6), POSTER, -90.0, L_HR);
        self.panel(1.6, 0.9, v3(10.8, 1.55, -33.38), WHITEBOARD, 0.0, L_HR);
        self.plant(15.6, -32.9, 1.3, L_HR);
        self.flower(v3(12.7, 0.76, -26.3), L_HR)
    }

    fn hall_props(&mut self) {
        self.painted(v3(1.8, 0.42, 0.75), v3(12.4, 0.21, -16.6), CHAIR_BLACK, L_HALL);
        self.painted(v3(1.8, 0.42, 0.18), v3(12.4, 0.6, -16.25), CHAIR_BLACK, L_HALL);
        self.solid(v3(12.4, 0.4, -16.6), v3(1.8, 0.8, 0.78));
        self.plant(15.5, -16.6, 1.3, L_HALL);
        self.plant(15.5, -23.4, 1.0, L_HALL);
        self.plant(9.6, -23.9, 1.3, L_HALL)
    }

    /// Sinks under a mirror by the entrance and stalls on the other side.
    fn bathroom_props(&mut self) {
        for (area, layers) in [(WOMEN, L_WOMEN), (MEN, L_MEN)] {
            let north = area.z;
            self.solid_box(v3(3.6, 0.85, 0.55), v3(11.7, 0.425, north + 0.3), PLASTIC_LIGHT, layers);
            for x in [10.6_f32, 11.7, 12.8] {
                self.painted(v3(0.5, 0.03, 0.36), v3(x, 0.86, north + 0.32), DARK_METAL, layers);
                self.painted(v3(0.04, 0.16, 0.12), v3(x, 0.94, north + 0.12), CERAMIC, layers)
            }
            self.panel(3.4, 0.9, v3(11.7, 1.55, north + 0.02), METAL, 0.0, layers);
            for i in 0..4 {
                let z = north + 1.9 + 1.5 * i as f32;
                self.solid_box(v3(1.6, 1.9, 0.05), v3(15.1, 1.0, z), LOCKER, layers);
                if i == 3 {
                    continue;
                }
                let bowl = v3(15.45, 0.0, z + 0.75);
                self.painted(v3(0.5, 0.42, 0.38), bowl.add(v3(0.0, 0.21, 0.0)), CERAMIC, layers);
                self.painted(v3(0.2, 0.75, 0.42), bowl.add(v3(0.33, 0.4, 0.0)), CERAMIC, layers);
                self.solid(bowl.add(v3(0.1, 0.4, 0.0)), v3(0.7, 0.8, 0.42))
            }
        }
        for x in [11.6_f32, 12.5, 13.4] {
            self.painted(v3(0.4, 0.6, 0.3), v3(x, 0.75, -0.25), CERAMIC, L_MEN);
            self.solid(v3(x, 0.6, -0.25), v3(0.4, 1.0, 0.3))
        }
    }

    // --- Food
    /// Tables, the coffee and a small market that sells to whoever pays at its totem.
    fn canteen_props(&mut self) {
        for (i, (x, z)) in [
            (-28.0, -106.4),
            (-28.0, -99.8),
            (-22.6, -103.2),
            (-17.6, -106.6),
            (-10.0, -104.6),
            (-4.8, -106.6),
            (-3.4, -101.2),
            (-19.6, -99.4),
        ]
        .into_iter()
        .enumerate()
        {
            self.solid_box(v3(1.3, 0.05, 1.3), v3(x, 0.74, z), WOOD, L_OPEN);
            self.solid_box(v3(0.12, 0.72, 0.12), v3(x, 0.36, z), METAL, L_OPEN);
            let turn = i as f32 * 13.0;
            self.chair(v3(x - 1.0, 0.0, z + 0.1), -90.0 + turn, L_OPEN);
            self.chair(v3(x + 1.0, 0.0, z - 0.1), 90.0 - turn, L_OPEN);
            if i % 2 == 0 {
                self.chair(v3(x + 0.1, 0.0, z + 1.0), turn, L_OPEN)
            }
        }
        self.solid_box(v3(5.0, 0.92, 0.6), v3(-11.5, 0.46, -110.15), WOOD_DARK, L_OPEN);
        self.case(v3(5.04, 0.04, 0.64), v3(-11.5, 0.94, -110.15), PLASTIC_LIGHT, L_OPEN);
        self.coffee_machine(v3(-12.6, 0.96, -110.2));
        self.coffee_machine(v3(-10.4, 0.96, -110.2));
        // The market, with its back to the glass.
        for (i, x) in [-12.0_f32, -9.2].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -95.5), 0.0, 2.6, 90 + i as u64, L_OPEN)
        }
        self.solid_box(v3(1.0, 2.0, 0.76), v3(-6.6, 1.0, -95.6), VENDING, L_OPEN);
        self.light(v3(-6.6, 1.2, -96.6), v3(1.0, 0.55, 0.4), 1.0, 4.5, L_OPEN);
        let till = Stand { at: MARKET_TOTEM, yaw: 180.0 };
        let i = self.chunk(L_OPEN, till.at, Reach::Always);
        self.chunks[i].mesh.totem(till.place());
        self.solid(till.at.add(v3(0.0, 0.75, 0.0)), v3(0.6, 1.5, 0.3));
        self.light(till.point(v3(0.0, 1.4, 0.5)), v3(0.5, 0.9, 1.0), 0.7, 2.6, L_OPEN);
        self.plant(-31.4, -95.7, 1.3, L_OPEN);
        self.plant(1.4, -95.7, 1.0, L_OPEN);
        self.plant(-31.4, -110.0, 1.0, L_OPEN)
    }

    fn coffee_machine(&mut self, at: Vec3) {
        self.case(v3(0.36, 0.42, 0.36), at.add(v3(0.0, 0.21, 0.0)), PLASTIC_DARK, L_OPEN);
        self.painted(v3(0.12, 0.1, 0.12), at.add(v3(0.36, 0.05, 0.1)), CERAMIC, L_OPEN)
    }

    fn kitchen_props(&mut self) {
        // The counter towards the canteen, with a way around each end.
        self.solid_box(v3(0.6, 1.05, 8.6), v3(2.8, 0.525, -103.0), WOOD_DARK, L_OPEN);
        self.case(v3(0.7, 0.05, 8.7), v3(2.8, 1.07, -103.0), PLASTIC_LIGHT, L_OPEN);
        // Bread, fruit and cutlery on it.
        for (z, color) in [(-106.3_f32, v3(0.72, 0.48, 0.22)), (-106.0, v3(0.8, 0.55, 0.26)), (-105.7, v3(0.68, 0.44, 0.2))] {
            self.painted(v3(0.3, 0.12, 0.16), v3(2.8, 1.16, z), color, L_OPEN)
        }
        self.painted(v3(0.4, 0.06, 0.5), v3(2.8, 1.12, -104.4), WOOD_BOWL, L_OPEN);
        for (x, z, color) in [
            (2.72, -104.5, v3(0.85, 0.12, 0.1)),
            (2.88, -104.4, v3(0.95, 0.6, 0.1)),
            (2.75, -104.28, v3(0.95, 0.85, 0.2)),
            (2.86, -104.56, v3(0.4, 0.7, 0.2)),
        ] {
            self.painted(v3(0.1, 0.1, 0.1), v3(x, 1.19, z), color, L_OPEN)
        }
        self.painted(v3(0.34, 0.14, 0.4), v3(2.8, 1.16, -101.4), v3(0.55, 0.57, 0.6), L_OPEN);
        // The sink, under the cupboards.
        self.solid_box(v3(5.2, 0.92, 0.6), v3(5.9, 0.46, -110.15), WOOD_DARK, L_OPEN);
        self.case(v3(5.24, 0.04, 0.64), v3(5.9, 0.94, -110.15), PLASTIC_LIGHT, L_OPEN);
        self.painted(v3(0.8, 0.03, 0.42), v3(5.4, 0.965, -110.12), DARK_METAL, L_OPEN);
        self.painted(v3(0.05, 0.28, 0.05), v3(5.4, 1.08, -110.36), v3(0.75, 0.78, 0.8), L_OPEN);
        self.case(v3(5.2, 0.6, 0.36), v3(5.9, 1.95, -110.3), WOOD_DARK, L_OPEN);
        // Microwaves, sandwich makers and coffee.
        self.solid_box(v3(0.6, 0.92, 6.4), v3(8.6, 0.46, -105.6), WOOD_DARK, L_OPEN);
        self.case(v3(0.64, 0.04, 6.44), v3(8.59, 0.94, -105.6), PLASTIC_LIGHT, L_OPEN);
        for z in [-108.2_f32, -107.4] {
            self.case(v3(0.38, 0.3, 0.52), v3(8.65, 1.11, z), PLASTIC_DARK, L_OPEN);
            self.painted(v3(0.01, 0.2, 0.32), v3(8.45, 1.11, z - 0.05), v3(0.3, 0.32, 0.34), L_OPEN)
        }
        for z in [-106.4_f32, -105.8] {
            self.case(v3(0.34, 0.1, 0.34), v3(8.62, 1.01, z), METAL, L_OPEN);
            self.case(v3(0.34, 0.06, 0.34), v3(8.62, 1.1, z), PLASTIC_DARK, L_OPEN)
        }
        self.coffee_machine(v3(8.62, 0.96, -104.8));
        // The fridge.
        self.solid_box(v3(0.7, 1.8, 0.7), v3(8.52, 0.9, -101.5), PLASTIC_LIGHT, L_OPEN)
    }

    // --- The glass rooms
    fn large_room_props(&mut self) {
        // To the north, a training room: a board and rows of chairs.
        self.panel(2.4, 1.1, v3(-31.98, 1.5, -88.2), WHITEBOARD, 90.0, L_OPEN);
        self.solid_box(v3(0.8, 0.76, 1.6), v3(-30.3, 0.38, -91.2), WOOD, L_OPEN);
        for (row, x) in [-27.0_f32, -25.2, -23.4].into_iter().enumerate() {
            for i in 0..5 {
                if (row * 5 + i) % 4 != 1 {
                    self.chair(v3(x, 0.0, -91.0 + 1.3 * i as f32), 90.0 + ((row + i) % 3) as f32 * 11.0 - 11.0, L_OPEN)
                }
            }
        }
        self.plant(-17.6, -94.4, 1.3, L_OPEN);
        self.plant(-17.6, -82.1, 1.0, L_OPEN);
        // To the south, the big screen of the endless meeting and a long table facing it.
        let place = WALL_SCREEN.place();
        let i = self.chunk(L_OPEN, WALL_SCREEN.at, Reach::Always);
        self.chunks[i].mesh.paint(place, v3(5.8, 2.2, 0.05), v3(0.0, 1.45, 0.03), CHAIR_BLACK);
        for x in [-1.5_f32, 1.5] {
            self.chunks[i].mesh.paint(place, v3(0.05, 0.3, 0.05), v3(x, HEIGHT - 0.15, 4.2), DARK_METAL);
            self.chunks[i].mesh.paint(place, v3(0.42, 0.15, 0.32), v3(x, HEIGHT - 0.36, 4.2), v3(0.9, 0.9, 0.88))
        }
        for x in [-2.4_f32, -1.7, -1.0, -0.3, 2.9] {
            self.chair(WALL_SCREEN.point(v3(x, 0.0, 3.4)), WALL_SCREEN.yaw - x * 9.0, L_OPEN)
        }
        self.solid_box(v3(1.5, 0.76, 6.4), v3(-23.6, 0.38, -75.0), WOOD_DARK, L_OPEN);
        for z in [-77.4_f32, -75.8, -74.2, -72.6] {
            self.chair(v3(-24.7, 0.0, z), -80.0 + z, L_OPEN);
            self.chair(v3(-22.4, 0.0, z - 0.2), 90.0 + (z + 75.0) * 9.0, L_OPEN)
        }
        self.plant(-17.6, -80.9, 1.3, L_OPEN);
        self.plant(-17.6, -68.6, 1.3, L_OPEN)
    }

    /// Six times a large table; between each two of them, a screen on each side of the glass.
    fn small_room_props(&mut self) {
        for (i, zone) in ZONES[SMALL_ROOMS..].iter().enumerate() {
            let (x, z) = (zone.area.x + 5.0, zone.area.z + 4.5);
            self.solid_box(v3(3.0, 0.76, 5.0), v3(x, 0.38, z), if i % 2 == 0 { WOOD } else { WOOD_DARK }, L_OPEN);
            for (k, along) in [-1.6_f32, 0.0, 1.6].into_iter().enumerate() {
                let turn = ((i + k) % 3) as f32 * 14.0 - 14.0;
                self.chair(v3(x - 1.95, 0.0, z + along), -90.0 + turn, L_OPEN);
                self.chair(v3(x + 1.95, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
            }
            let side = if zone.area.x < -5.0 { -1.0 } else { 1.0 };
            self.case(v3(0.06, 1.0, 1.7), v3(-4.0 + side * 0.09, 1.5, z), PLASTIC_DARK, L_OPEN);
            self.panel(1.6, 0.9, v3(-4.0 + side * 0.13, 1.5, z), SCREEN_BLANK, side * 90.0, L_OPEN)
        }
        for z in [-90.5_f32, -72.5] {
            self.light(v3(-5.0, 1.5, z), v3(0.5, 0.75, 0.85), 0.9, 4.5, L_OPEN)
        }
        self.plant(5.4, -94.4, 1.0, L_OPEN);
        self.plant(-13.4, -76.4, 1.0, L_OPEN);
        self.plant(-13.4, -68.6, 1.3, L_OPEN)
    }

    // --- Pieces
    fn office_desk(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        let i = self.chunk(layers, at, Reach::Always);
        self.chunks[i].mesh.desk(place, true);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, DESK_HEIGHT * 0.5, 0.0),
            v3(DESK_WIDTH, DESK_HEIGHT, 0.75),
            ON_WORLD,
        ));
        self.chair(place.transform_point3(v3(0.0, 0.0, 0.75)), yaw + 15.0, layers)
    }

    /// Metal shelves from the floor to over his head.
    fn shelf(&mut self, at: Vec3, yaw: f32, length: f32, seed: u64, layers: u32) {
        let i = self.chunk(layers, at, Reach::Always);
        self.chunks[i].mesh.shelf(placed_yaw(at, yaw), length, seed);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 1.05, 0.0), v3(length, 2.1, 0.5), ON_WORLD))
    }

    fn cabinet(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let i = self.chunk(layers, at, Reach::Always);
        self.chunks[i].mesh.cabinet(placed_yaw(at, yaw));
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 0.64, 0.0), v3(0.7, 1.28, 0.6), ON_WORLD))
    }
}

const WOOD_BOWL: Vec3 = Vec3 { x: 0.4, y: 0.26, z: 0.14 };
/// Along the corridor, beside the ends of the desks so that nobody gets stuck.
pub const PILLAR_X: f32 = 5.3;
const PILLARS: [f32; 5] = [-41.5, -33.0, -25.0, -17.0, -4.0];
pub const MARKET_TOTEM: Vec3 = Vec3 { x: -5.2, y: 0.0, z: -95.4 };

impl Mesh {
    /// Metal shelves `length` metres long, along X, with boxes on them.
    pub fn shelf(&mut self, at: Transform, length: f32, seed: u64) {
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
    pub fn cabinet(&mut self, at: Transform) {
        self.paint(at, v3(0.68, 1.28, 0.58), v3(0.0, 0.64, 0.0), DRAWER_GREY);
        for i in 0..4 {
            let y = 0.17 + 0.31 * i as f32;
            self.paint(at, v3(0.62, 0.28, 0.02), v3(0.0, y, 0.295), DRAWER_GREY.scale(1.25));
            self.paint(at, v3(0.16, 0.03, 0.03), v3(0.0, y + 0.06, 0.315), DARK_METAL)
        }
    }
}
