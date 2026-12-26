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

/// What the boxes that somebody bumps into are made of: see `Mesh::bulk`.
#[derive(Clone, Copy)]
enum Bulk {
    Table,
    DarkTable,
    Counter,
    Sinks,
    CafeTable,
    Sofa,
    BlackSofa,
    Carton,
    Crate,
    Stall,
    Fridge,
    Vending,
}

/// Up to 100 m by 100 m by 100 m, in centimetres.
fn size_code(size: Vec3, kind: u64) -> u64 {
    let cm = |l: f32| (l * 100.0 + 0.5) as u64;
    kind * 1_000_000_000_000 + cm(size.y) * 100_000_000 + cm(size.z) * 10_000 + cm(size.x)
}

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
            self.planter(v3(planter, 0.0, z + 1.0), BANK_LENGTH - desks, layers, bank as u64 % 4);
            for desk in 0..DESKS_PER_SIDE {
                for side in [1_i32, -1] {
                    self.desk_slot(Slot { bank, desk, side }, &mut rng)
                }
            }
        }
    }

    /// At the end of a bank, as deep as its two desks.
    fn planter(&mut self, at: Vec3, width: f32, layers: u32, variant: u64) {
        self.thing("jardineira", variant, placed_yaw(at, 0.0), layers, Mesh::planter);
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
        // Those with something on the screen have it straight.
        let is_lit = slot == OWN_SLOT || LIT_SLOTS.contains(&slot);
        let variant = if is_lit { 0 } else { (slot.bank * 8 + slot.desk * 2 + usize::from(slot.side > 0)) as u64 * 5 % 6 + 1 };
        self.thing("mesa", variant, place, layers, Mesh::desk);
        if rng.unit_f32() < 0.16 {
            let pot = place.mul(placed_yaw(v3(-0.5, 0.76, -0.05), rng.range_f32(0.0, 360.0)));
            self.thing("flor", 0, pot, layers, Mesh::poinsettia)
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
        let variant = (turn.abs() * 7.0) as u64 % 5;
        self.thing("cadeira", variant.saturating_sub(2), pushed, layers, Mesh::chair);
        self.solid(pushed.translation.add(v3(0.0, 0.475, 0.0)), v3(0.4, 0.95, 0.4))
    }

    // --- Lamps and the way out
    fn lamps_and_signs(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        let strips: [(f32, f32, Condition, f32); 17] = [
            (7.5, -4.0, Dead, 0.6),
            (7.5, -14.0, Dead, 0.8),
            (7.5, -24.0, Steady, 0.45),
            (7.5, -36.0, Dead, 0.8),
            (7.5, -47.0, Dead, 0.6),
            (7.5, -58.0, Dead, 0.8),
            (7.5, -70.0, Steady, 0.4),
            (7.5, -81.5, Dead, 0.8),
            (7.5, -92.0, Dead, 0.7),
            (-13.5, -8.0, Dead, 0.8),
            (-13.5, -20.0, Faulty, 0.6),
            (-13.5, -33.0, Dead, 0.8),
            (-13.5, -45.0, Dead, 0.4),
            (-26.0, -66.5, Faulty, 0.6),
            (-6.0, -66.5, Dead, 0.8),
            (-15.5, -75.0, Dead, 0.8),
            (-15.5, -88.0, Dead, 0.6),
        ];
        for (x, z, condition, energy) in strips {
            self.lamp(v3(x, HEIGHT, z), condition, energy, L_OPEN, true)
        }
        let panels: [(f32, f32, Condition, f32, u32); 22] = [
            (-7.0, -39.2, Dead, 0.5, L_OPEN),
            (1.4, -35.0, Dead, 0.8, L_OPEN),
            (1.4, -27.0, Dead, 0.5, L_OPEN),
            (-7.0, -19.0, Dead, 0.8, L_OPEN),
            (1.4, -9.0, Faulty, 0.6, L_OPEN),
            (-28.0, -39.2, Faulty, 0.6, L_OPEN),
            (-20.0, -31.0, Dead, 0.8, L_OPEN),
            (-24.0, -16.2, Dead, 0.45, L_IT),
            (-24.0, -7.7, Faulty, 0.5, L_LEGAL),
            (11.0, -36.0, Faulty, 0.6, L_STORAGE),
            (12.5, -29.0, Dead, 0.8, L_HR),
            (12.5, -20.0, Faulty, 0.7, L_HALL),
            (11.4, -12.0, Faulty, 0.6, L_WOMEN),
            (11.4, -4.0, Dead, 0.8, L_MEN),
            (-7.0, -60.2, Dead, 0.7, L_SERVERS),
            (-7.0, -53.0, Dead, 0.8, L_OPEN),
            (-25.0, -103.0, Dead, 0.8, L_OPEN),
            (-9.0, -103.0, Dead, 0.6, L_OPEN),
            (5.8, -102.0, Faulty, 0.7, L_OPEN),
            (-24.5, -88.0, Dead, 0.8, L_OPEN),
            (-9.0, -90.5, Dead, 0.5, L_OPEN),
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
                    let hangs = [1, 6, 13].contains(&(row * 2 + column));
                    self.thing("luminária morta", u64::from(hangs), placed_yaw(at, 0.0), L_OPEN, Mesh::dead_lamp)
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
        self.thing("placa", 0, place, L_OPEN, Mesh::sign_frame);
        self.panel(1.18, 0.46, place.transform_point3(v3(0.0, 0.0, 0.03)), EXIT_SIGN, yaw, L_OPEN);
        self.panel(1.18, 0.46, place.transform_point3(v3(0.0, 0.0, -0.03)), EXIT_SIGN, yaw + 180.0, L_OPEN)
    }

    // --- The open parts
    fn open_floor_props(&mut self) {
        for z in PILLARS {
            self.solid(v3(PILLAR_X, HEIGHT * 0.5, z), v3(0.56, HEIGHT, 0.56));
            self.thing("pilar", 0, placed_yaw(v3(PILLAR_X, 0.0, z), 0.0), L_OPEN, Mesh::pillar)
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
        for (i, x) in [-27.0_f32, -25.0].into_iter().enumerate() {
            self.thing("disco", i as u64, placed_yaw(v3(x, 1.5, -47.96), 0.0), L_OPEN, Mesh::wall_disk)
        }
    }

    fn corridor_props(&mut self) {
        // Water cooler and printer.
        self.thing("bebedouro", 0, placed_yaw(v3(8.7, 0.0, -14.4), -90.0), L_OPEN, Mesh::cooler);
        self.solid(v3(8.7, 0.65, -14.4), v3(0.34, 1.3, 0.36));
        self.thing("impressora", 0, placed_yaw(v3(8.62, 0.0, -39.8), -90.0), L_OPEN, Mesh::printer);
        self.solid(v3(8.62, 0.5, -39.8), v3(0.5, 1.0, 0.7));
        for z in [-31.2_f32, -7.6, -75.0] {
            self.panel(1.1, 1.1, v3(8.88, 1.55, z), POSTER, -90.0, L_OPEN)
        }
        self.thing("caixa da arma", 0, GUN_CASE.place(), L_OPEN, Mesh::gun_case);
        // Around the exit: the sign, the reader and their lights.
        self.panel(1.16, 0.46, EXIT.point(v3(0.0, 2.45, 0.115)), EXIT_SIGN, EXIT.yaw, L_OPEN);
        self.light(EXIT.point(v3(0.0, 2.2, 0.6)), v3(1.0, 0.2, 0.14), 0.9, 4.5, L_OPEN);
        self.thing("leitor", 0, EXIT.place(), L_OPEN, Mesh::badge_reader);
        self.light(EXIT.point(v3(0.0, 2.2, -1.7)), v3(0.6, 1.0, 0.75), 1.4, 5.0, L_STAIRS)
    }

    /// The counter and one more table; the sofa faces the wall with the company's name.
    fn reception_props(&mut self) {
        self.case(v3(7.6, HEIGHT, 0.06), v3(-10.6, HEIGHT * 0.5, -58.37), Look { offset: TOP, ..PANELLING }, L_OPEN);
        self.sofa(v3(-10.6, 0.0, -55.9), 180.0, 2.0, Bulk::Sofa, L_OPEN);
        self.solid(v3(-10.6, 0.4, -55.9), v3(2.0, 0.8, 0.78));
        self.bulk(v3(0.9, 0.4, 0.5), v3(-10.6, 0.0, -57.2), Bulk::Table, L_OPEN);
        self.flower(v3(-10.6, 0.4, -57.2), L_OPEN);
        self.light(v3(-10.6, 2.2, -56.9), v3(1.0, 0.92, 0.8), 1.1, 4.6, L_OPEN);
        self.solid(v3(0.3, 0.55, -56.5), v3(0.6, 1.1, 5.0));
        self.show_bulk(v3(0.6, 1.14, 5.0), v3(0.3, 0.0, -56.5), Bulk::Counter, L_OPEN);
        self.bulk(v3(0.7, 0.76, 2.4), v3(0.95, 0.0, -56.5), Bulk::Table, L_OPEN);
        self.thing("tela", 0, placed_yaw(v3(0.85, 0.76, -56.2), 90.0), L_OPEN, Mesh::lone_screen);
        self.chair(v3(1.8, 0.0, -56.4), 80.0, L_OPEN);
        self.flower(v3(0.3, 1.14, -54.6), L_OPEN);
        self.bulk(v3(1.6, 0.76, 0.8), v3(-4.4, 0.0, -51.4), Bulk::Table, L_OPEN);
        self.chair(v3(-4.4, 0.0, -50.5), 10.0, L_OPEN);
        self.case(v3(3.2, 0.012, 2.4), v3(-4.4, 0.006, -51.2), FABRIC_DARK, L_OPEN);
        self.thing("guirlanda", 0, placed_yaw(v3(-9.0, 1.65, -58.31), 0.0), L_OPEN, Mesh::wreath);
        let tree = TREE_AT;
        self.thing("árvore", 0, placed_yaw(tree, 0.0), L_OPEN, Mesh::christmas_tree);
        self.solid(tree.add(v3(0.0, 1.0, 0.0)), v3(1.0, 2.0, 1.0));
        self.solid(tree.add(v3(-0.9, 0.15, 0.5)), v3(0.4, 0.3, 0.36))
    }

    // --- The closed rooms
    fn server_props(&mut self) {
        for (x, z, yaw) in RACKS.into_iter().chain(DEAD_RACKS) {
            let at = v3(x, 0.0, z);
            self.thing("servidor", 0, placed_yaw(at, yaw), L_SERVERS, Mesh::rack);
            self.solid(at.add(v3(0.0, 1.0, 0.0)), v3(0.75, 2.0, 0.7))
        }
        for z in [-64.0_f32, -61.4] {
            self.case(v3(9.6, 0.06, 0.3), v3(-9.4, 2.45, z), METAL, L_SERVERS)
        }
        self.bulk(v3(0.8, 1.2, 0.8), v3(-4.0, 0.0, -64.3), Bulk::Crate, L_SERVERS)
    }

    fn it_props(&mut self) {
        self.panel(2.4, 1.1, v3(-27.6, 1.5, -23.38), WHITEBOARD, 0.0, L_IT);
        self.shelf(v3(-22.0, 0.0, -23.1), 0.0, 3.0, 41, L_IT);
        let rack = v3(-32.5, 0.0, -22.6);
        self.thing("servidor", 0, placed_yaw(rack, 90.0), L_IT, Mesh::rack);
        self.solid(rack.add(v3(0.0, 1.0, 0.0)), v3(0.7, 2.0, 0.7));
        // Old machines waiting for somebody.
        self.bulk(v3(1.8, 0.76, 0.7), v3(-29.0, 0.0, -10.1), Bulk::Table, L_IT);
        for x in [-29.6_f32, -29.1, -28.5] {
            self.thing("computador", 0, placed_yaw(v3(x, 0.76, -10.1), 180.0 + x * 40.0 % 9.0), L_IT, Mesh::old_computer)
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
            let turn = [2.0, -3.0, 1.5, 4.0][i];
            let size = v3(width, tall, depth);
            self.thing("caixote", size_code(size, Bulk::Carton as u64), placed_yaw(v3(x, 0.0, z), turn), L_STORAGE, Mesh::bulk);
            self.solid(v3(x, tall * 0.5, z), size)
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
        self.sofa(v3(12.4, 0.0, -16.6), 180.0, 1.8, Bulk::BlackSofa, L_HALL);
        self.solid(v3(12.4, 0.4, -16.6), v3(1.8, 0.8, 0.78));
        self.plant(15.5, -16.6, 1.3, L_HALL);
        self.plant(15.5, -23.4, 1.0, L_HALL);
        self.plant(9.6, -23.9, 1.3, L_HALL)
    }

    /// Sinks under a mirror by the entrance and stalls on the other side.
    fn bathroom_props(&mut self) {
        for (area, layers) in [(WOMEN, L_WOMEN), (MEN, L_MEN)] {
            let north = area.z;
            self.bulk(v3(3.6, 0.85, 0.55), v3(11.7, 0.0, north + 0.3), Bulk::Sinks, layers);
            for x in [10.6_f32, 11.7, 12.8] {
                self.thing("cuba", 0, placed_yaw(v3(x, 0.85, north + 0.3), 0.0), layers, Mesh::basin)
            }
            self.panel(3.4, 0.9, v3(11.7, 1.55, north + 0.02), MIRROR, 0.0, layers);
            for i in 0..4 {
                let z = north + 1.9 + 1.5 * i as f32;
                self.solid(v3(15.1, 1.0, z), v3(1.6, 1.9, 0.05));
                self.show_bulk(v3(1.6, 1.95, 0.05), v3(15.1, 0.0, z), Bulk::Stall, layers);
                if i == 3 {
                    continue;
                }
                let bowl = v3(15.45, 0.0, z + 0.75);
                self.thing("vaso", 0, placed_yaw(bowl, 90.0), layers, Mesh::toilet);
                self.solid(bowl.add(v3(0.1, 0.4, 0.0)), v3(0.7, 0.8, 0.42))
            }
        }
        for x in [11.6_f32, 12.5, 13.4] {
            self.thing("mictório", 0, placed_yaw(v3(x, 0.0, -0.1), 180.0), L_MEN, Mesh::urinal);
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
            self.solid(v3(x, 0.74, z), v3(1.3, 0.05, 1.3));
            self.solid(v3(x, 0.36, z), v3(0.12, 0.72, 0.12));
            self.show_bulk(v3(1.3, 0.765, 1.3), v3(x, 0.0, z), Bulk::CafeTable, L_OPEN);
            let turn = i as f32 * 13.0;
            self.chair(v3(x - 1.0, 0.0, z + 0.1), -90.0 + turn, L_OPEN);
            self.chair(v3(x + 1.0, 0.0, z - 0.1), 90.0 - turn, L_OPEN);
            if i % 2 == 0 {
                self.chair(v3(x + 0.1, 0.0, z + 1.0), turn, L_OPEN)
            }
        }
        self.solid(v3(-11.5, 0.46, -110.15), v3(5.0, 0.92, 0.6));
        self.show_bulk(v3(5.0, 0.96, 0.6), v3(-11.5, 0.0, -110.15), Bulk::Counter, L_OPEN);
        self.coffee_machine(v3(-12.6, 0.96, -110.2));
        self.coffee_machine(v3(-10.4, 0.96, -110.2));
        // The market, with its back to the glass.
        for (i, x) in [-12.0_f32, -9.2].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -95.5), 0.0, 2.6, 90 + i as u64, L_OPEN)
        }
        self.bulk(v3(1.0, 2.0, 0.76), v3(-6.6, 0.0, -95.6), Bulk::Vending, L_OPEN);
        self.light(v3(-6.6, 1.2, -96.6), v3(1.0, 0.55, 0.4), 1.0, 4.5, L_OPEN);
        let till = Stand { at: MARKET_TOTEM, yaw: 180.0 };
        self.thing("totem", 0, till.place(), L_OPEN, Mesh::totem);
        self.solid(till.at.add(v3(0.0, 0.75, 0.0)), v3(0.6, 1.5, 0.3));
        self.light(till.point(v3(0.0, 1.4, 0.5)), v3(0.5, 0.9, 1.0), 0.7, 2.6, L_OPEN);
        self.plant(-31.4, -95.7, 1.3, L_OPEN);
        self.plant(1.4, -95.7, 1.0, L_OPEN);
        self.plant(-31.4, -110.0, 1.0, L_OPEN)
    }

    /// On the counters along the walls to the north (yaw 0) and to the east (-90).
    fn coffee_machine(&mut self, at: Vec3) {
        let yaw = if at.x > 5.0 { -90.0 } else { 0.0 };
        self.thing("cafeteira", 0, placed_yaw(at, yaw), L_OPEN, Mesh::coffee_maker)
    }

    fn kitchen_props(&mut self) {
        // The counter towards the canteen, with a way around each end.
        self.solid(v3(2.8, 0.525, -103.0), v3(0.6, 1.05, 8.6));
        self.show_bulk(v3(0.6, 1.095, 8.6), v3(2.8, 0.0, -103.0), Bulk::Counter, L_OPEN);
        self.thing("comida", 0, placed_yaw(v3(2.8, 1.095, -104.4), 0.0), L_OPEN, Mesh::old_food);
        self.thing("talheres", 0, placed_yaw(v3(2.8, 1.095, -101.4), 0.0), L_OPEN, Mesh::cutlery);
        // The sink, under the cupboards.
        self.solid(v3(5.9, 0.46, -110.15), v3(5.2, 0.92, 0.6));
        self.show_bulk(v3(5.2, 0.96, 0.6), v3(5.9, 0.0, -110.15), Bulk::Counter, L_OPEN);
        self.thing("cuba", 1, placed_yaw(v3(5.4, 0.96, -110.15), 0.0), L_OPEN, Mesh::basin);
        self.thing("armário de parede", 0, placed_yaw(v3(5.9, 1.65, -110.3), 0.0), L_OPEN, Mesh::cupboards);
        // Microwaves, sandwich makers and coffee.
        self.solid(v3(8.6, 0.46, -105.6), v3(0.6, 0.92, 6.4));
        self.show_bulk(v3(0.6, 0.96, 6.4), v3(8.6, 0.0, -105.6), Bulk::Counter, L_OPEN);
        for z in [-108.2_f32, -107.4] {
            self.thing("micro-ondas", 0, placed_yaw(v3(8.65, 0.96, z), -90.0), L_OPEN, Mesh::microwave)
        }
        for z in [-106.4_f32, -105.8] {
            self.thing("sanduicheira", 0, placed_yaw(v3(8.62, 0.96, z), -90.0), L_OPEN, Mesh::sandwich_maker)
        }
        self.coffee_machine(v3(8.62, 0.96, -104.8));
        self.bulk(v3(0.7, 1.8, 0.7), v3(8.52, 0.0, -101.5), Bulk::Fridge, L_OPEN)
    }

    // --- The glass rooms
    fn large_room_props(&mut self) {
        // To the north, a training room: a board and rows of chairs.
        self.panel(2.4, 1.1, v3(-31.98, 1.5, -88.2), WHITEBOARD, 90.0, L_OPEN);
        self.bulk(v3(0.8, 0.76, 1.6), v3(-30.3, 0.0, -91.2), Bulk::Table, L_OPEN);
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
        self.thing("telão", 0, place, L_OPEN, Mesh::big_frame);
        for x in [-2.4_f32, -1.7, -1.0, -0.3, 2.9] {
            self.chair(WALL_SCREEN.point(v3(x, 0.0, 3.4)), WALL_SCREEN.yaw - x * 9.0, L_OPEN)
        }
        self.bulk(v3(1.5, 0.76, 6.4), v3(-23.6, 0.0, -75.0), Bulk::DarkTable, L_OPEN);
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
            self.bulk(v3(3.0, 0.76, 5.0), v3(x, 0.0, z), if i % 2 == 0 { Bulk::Table } else { Bulk::DarkTable }, L_OPEN);
            for (k, along) in [-1.6_f32, 0.0, 1.6].into_iter().enumerate() {
                let turn = ((i + k) % 3) as f32 * 14.0 - 14.0;
                self.chair(v3(x - 1.95, 0.0, z + along), -90.0 + turn, L_OPEN);
                self.chair(v3(x + 1.95, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
            }
            let side = if zone.area.x < -5.0 { -1.0 } else { 1.0 };
            self.thing("televisão", 0, placed_yaw(v3(-4.0 + side * 0.09, 1.5, z), side * 90.0), L_OPEN, Mesh::television);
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
        self.thing("mesa", 3, place, layers, Mesh::desk);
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
        let variant = seed * 100 + (length * 10.0).round() as u64;
        self.thing("estante", variant, placed_yaw(at, yaw), layers, Mesh::shelf);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 1.05, 0.0), v3(length, 2.1, 0.5), ON_WORLD))
    }

    fn cabinet(&mut self, at: Vec3, yaw: f32, layers: u32) {
        self.thing("arquivo", (at.x.abs() * 3.0 + at.z.abs() * 7.0) as u64 % 3, placed_yaw(at, yaw), layers, Mesh::cabinet);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 0.64, 0.0), v3(0.7, 1.28, 0.6), ON_WORLD))
    }

    /// Something with the size of a box, standing on the floor and in the way.
    fn bulk(&mut self, size: Vec3, at: Vec3, kind: Bulk, layers: u32) {
        self.show_bulk(size, at, kind, layers);
        self.solid(at.add(v3(0.0, size.y * 0.5, 0.0)), size)
    }

    fn show_bulk(&mut self, size: Vec3, at: Vec3, kind: Bulk, layers: u32) {
        // The front of the machine looks away from the glass behind it.
        let yaw = match kind {
            Bulk::Vending => 180.0,
            Bulk::Fridge => -90.0,
            _ => 0.0,
        };
        self.thing("volume", size_code(size, kind as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }

    /// The seat faces +Z of its yaw.
    fn sofa(&mut self, at: Vec3, yaw: f32, width: f32, kind: Bulk, layers: u32) {
        self.thing("sofá", size_code(v3(width, 0.8, 0.78), kind as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }

    /// What fell, leaked or was left behind: nothing that anybody bumps into.
    pub fn clutter(&mut self) {
        let mut rng = Rng::seeded(2247);
        // Sheets on the floor, thicker along the corridors. They go with the floor: one mesh less for each.
        for _ in 0..420 {
            let zone = &ZONES[[0, 1, 2, 3, 4, 5, 6, 7, 9, 14, 15, 17, 18][rng.below(13)]];
            let area = zone.area;
            let at = v3(
                area.x + rng.range_f32(0.3, area.width - 0.3),
                0.006 + rng.range_f32(0.0, 0.006),
                area.z + rng.range_f32(0.3, area.depth - 0.3),
            );
            let turn = rng.range_f32(0.0, 360.0);
            let Some(zone) = zone_of(at) else { continue };
            let layers = layers_of(zone);
            let i = self.chunk(layers, at, Reach::Always);
            let place = placed(at, v3(-90.0, turn, 0.0));
            self.chunks[i].mesh.panel(place, 0.21, 0.297, Look { tint: grey(rng.range_f32(0.5, 0.9)), ..SHEET })
        }
        // Plates of the ceiling that came down.
        let fallen: [(f32, f32); 15] = [
            (-3.2, -20.4),
            (-8.8, -36.4),
            (2.8, -12.0),
            (7.2, -18.6),
            (7.8, -41.8),
            (7.3, -76.2),
            (-13.2, -27.4),
            (-13.8, -38.8),
            (-22.6, -36.6),
            (-28.6, -27.2),
            (-19.8, -66.2),
            (-15.3, -81.4),
            (-7.8, -50.6),
            (-20.4, -102.0),
            (-22.2, -84.6),
        ];
        for (i, (x, z)) in fallen.into_iter().enumerate() {
            let place = placed_yaw(v3(x, HEIGHT, z), [0.0, 90.0, 180.0, 270.0][i % 4]);
            self.thing("forro caído", i as u64 % 3, place, L_OPEN, Mesh::fallen_plate)
        }
        // Along the ceiling of the corridors, near the walls.
        for i in 0..11 {
            self.thing("cano", 0, placed_yaw(v3(6.35, HEIGHT - 0.2, -4.6 - 8.0 * i as f32), 90.0), L_OPEN, Mesh::pipe)
        }
        for i in 0..5 {
            self.thing("cano", 0, placed_yaw(v3(-14.6, HEIGHT - 0.2, -4.6 - 8.0 * i as f32), 90.0), L_OPEN, Mesh::pipe)
        }
        for i in 0..4 {
            self.thing("cano", 0, placed_yaw(v3(-27.6 + 8.0 * i as f32, HEIGHT - 0.2, -65.4), 0.0), L_OPEN, Mesh::pipe)
        }
    }
}

/// Along the corridor, beside the ends of the desks so that nobody gets stuck.
pub const PILLAR_X: f32 = 5.3;
const PILLARS: [f32; 5] = [-41.5, -33.0, -25.0, -17.0, -4.0];
pub const MARKET_TOTEM: Vec3 = Vec3 { x: -5.2, y: 0.0, z: -95.4 };

/// Nobody shows in it any more.
const MIRROR: Look = Look { tile: T_SCREEN_OFF, tint: Vec3 { x: 1.9, y: 2.1, z: 2.1 }, ..PAINT };

impl Mesh {
    /// Metal shelves along X, with boxes on them; `variant` is a seed and the length in decimetres.
    pub fn shelf(&mut self, variant: u64) {
        let at = HERE;
        let length = (variant % 100) as f32 * 0.1;
        let mut rng = Rng::seeded(variant / 100);
        for x in [-0.5_f32, 0.5] {
            for z in [-0.22_f32, 0.22] {
                let post = v3(x * (length - 0.05), 1.05, z);
                self.box_of(at, v3(0.045, 2.1, 0.045), post, IRON);
                if self.is_rich() {
                    // The holes of the shelves, and the bolts in some of them.
                    let face = placed(v3(post.x, 1.05, z * 1.105), v3(0.0, if z > 0.0 { 0.0 } else { 180.0 }, 0.0));
                    for k in 0..20 {
                        self.face_with(at_point(face, 0.0, -0.95 + 0.1 * k as f32, 0.0006), 0.012, 0.03, HOLE)
                    }
                    self.screws(face, &[(0.0, -0.92), (0.0, -0.3), (0.0, 0.32), (0.0, 0.94)], 0.011)
                }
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
                    let look = Look { tint: grey(rng.range_f32(0.7, 1.05)), ..CARDBOARD };
                    let center = v3(x + width * 0.5, y + 0.02 + tall * 0.5, 0.0);
                    let turn = v3(0.0, rng.range_f32(-3.0, 3.0), 0.0);
                    self.block(at, v3(width - 0.05, tall, 0.42), center, WHITE, look, turn);
                    if self.is_rich() {
                        // The tape over the flaps, and the label.
                        let place = at.mul(placed(center, turn));
                        let tape = stuff(T_PLASTIC, v3(1.15, 0.95, 0.6), 2.0);
                        self.box_of(place, v3(width - 0.047, 0.003, 0.055), v3(0.0, tall * 0.5, 0.0), tape);
                        for side in [-1.0, 1.0] {
                            self.box_of(place, v3(0.055, tall * 0.35, 0.003), v3(0.0, tall * 0.325, side * 0.21), tape);
                            self.box_of(place, v3(0.1, 0.07, 0.003), v3(width * 0.2, -tall * 0.1, side * 0.21), SHEET)
                        }
                    }
                } else if rng.unit_f32() < 0.8 {
                    // Binders, some of them leaning.
                    let count = (width / 0.075) as usize;
                    for i in 0..count {
                        let tint =
                            [v3(0.36, 0.42, 0.62), v3(0.66, 0.2, 0.17), v3(0.3, 0.32, 0.3), v3(0.72, 0.66, 0.5)][rng.below(4)];
                        let lean = if i + 1 == count { 14.0 } else { rng.range_f32(-2.0, 2.0) };
                        let center = v3(x + 0.04 + 0.07 * i as f32, y + 0.175, 0.05);
                        self.block(at, v3(0.06, 0.31, 0.28), center, tint, PAINT, v3(0.0, 0.0, lean));
                        if self.is_rich() {
                            let spine = at.mul(placed(center, v3(0.0, 0.0, lean))).mul(placed(v3(0.0, 0.0, 0.1405), NONE));
                            self.box_of(spine, v3(0.036, 0.11, 0.002), v3(0.0, 0.05, 0.0), SHEET);
                            self.turned(
                                spine.mul(placed(v3(0.0, -0.1, 0.0), v3(90.0, 0.0, 0.0))),
                                &[(0.013, 0.0), (0.013, 0.003), (0.009, 0.003), (0.0085, 0.0005), (0.0005, 0.0005)],
                                7,
                                METAL,
                            )
                        }
                    }
                }
                x += width;
            }
        }
    }

    /// Four drawers; the front is +Z. One of them may be open.
    pub fn cabinet(&mut self, variant: u64) {
        self.soft(HERE, v3(0.68, 1.28, 0.58), v3(0.0, 0.64, 0.0), 0.015, DRAWERS);
        for i in 0..4 {
            let y = 0.17 + 0.31 * i as f32;
            let out = if variant == 1 && i == 2 { 0.22 } else { 0.0 };
            self.box_of(HERE, v3(0.62, 0.28, 0.02 + out), v3(0.0, y, 0.295 + out * 0.5), Look { tint: grey(1.1), ..DRAWERS });
            let z = 0.31 + out;
            if self.is_rich() {
                let face = at_point(HERE, 0.0, y, z - 0.005);
                self.border(face, (0.6, 0.26), 0.005, Look { tint: grey(1.1), ..DRAWERS });
                self.box_of(face, v3(0.11, 0.045, 0.003), v3(0.0, -0.03, 0.002), SHEET);
                self.border(at_point(face, 0.0, -0.03, 0.002), (0.115, 0.05), 0.0035, METAL);
                if i == 3 {
                    self.lock(at_point(face, 0.26, 0.09, 0.0), 0.011)
                }
            }
            self.wire(
                HERE,
                &[(-0.08, y + 0.06, z), (-0.07, y + 0.06, z + 0.025), (0.07, y + 0.06, z + 0.025), (0.08, y + 0.06, z)],
                0.009,
                5,
                IRON,
            );
            if out > 0.0 && self.is_rich() {
                // Folders, with their tabs.
                for k in 0..11 {
                    let deep = 0.32 + 0.0155 * k as f32;
                    let tint = [v3(0.75, 0.62, 0.36), v3(0.6, 0.66, 0.5), v3(0.7, 0.42, 0.32)][k % 3];
                    let lean = v3(-6.0 + (k as f32 * 2.7).sin() * 5.0, 0.0, 0.0);
                    self.block(HERE, v3(0.54, 0.2, 0.004), v3(0.0, y + 0.035, deep), tint, stuff(T_PAPER, WHITE, 1.5), lean);
                    self.block(
                        HERE,
                        v3(0.09, 0.03, 0.004),
                        v3(-0.2 + 0.1 * (k % 5) as f32, y + 0.148, deep),
                        tint,
                        stuff(T_PAPER, WHITE, 1.5),
                        lean,
                    )
                }
            } else if out > 0.0 {
                self.box_of(HERE, v3(0.5, 0.2, 0.17), v3(0.0, y + 0.03, 0.4), SHEET)
            }
        }
    }

    /// Whatever is a large box: its kind and its size come in the number.
    pub fn bulk(&mut self, code: u64) {
        let m = |digits: u64| (digits % 10_000) as f32 * 0.01;
        let (w, d, h) = (m(code), m(code / 10_000), m(code / 100_000_000));
        let kind = code / 1_000_000_000_000;
        let is = |other: Bulk| kind == other as u64;
        match () {
            () if is(Bulk::Table) || is(Bulk::DarkTable) => {
                let look = if is(Bulk::Table) { WOOD } else { WOOD_DARK };
                self.soft(HERE, v3(w, 0.05, d), v3(0.0, h - 0.025, 0.0), 0.02, look);
                self.box_of(
                    HERE,
                    v3(w - 0.24, h - 0.05, d - 0.24),
                    v3(0.0, (h - 0.05) * 0.5, 0.0),
                    Look { tint: look.tint.scale(0.8), ..look },
                );
                if self.is_rich() {
                    let dark = Look { tint: look.tint.scale(0.62), ..look };
                    for (turn, long, deep) in [(0.0, w, d), (90.0, d, w), (180.0, w, d), (270.0, d, w)] {
                        // A seam under the top, and the panels of the foot.
                        let face = placed(v3(0.0, 0.0, 0.0), v3(0.0, turn, 0.0));
                        self.wire(
                            face,
                            &[
                                (-long * 0.5 + 0.03, h - 0.056, deep * 0.5 - 0.03),
                                (long * 0.5 - 0.03, h - 0.056, deep * 0.5 - 0.03),
                            ],
                            0.009,
                            5,
                            dark,
                        );
                        let count = ((long - 0.24) / 0.8).ceil().max(1.0) as usize;
                        let each = (long - 0.24) / count as f32;
                        for i in 0..count {
                            let x = (i as f32 + 0.5) * each - (long - 0.24) * 0.5;
                            self.border(
                                at_point(face, x, (h - 0.05) * 0.5, deep * 0.5 - 0.12),
                                (each - 0.14, h - 0.22),
                                0.01,
                                dark,
                            )
                        }
                    }
                }
                self.leftovers(w, d, h, code)
            }
            () if is(Bulk::Counter) => {
                self.box_of(HERE, v3(w - 0.02, h - 0.14, d - 0.02), v3(0.0, (h - 0.14) * 0.5 + 0.1, 0.0), WOOD_DARK);
                self.box_of(HERE, v3(w - 0.1, 0.1, d - 0.1), v3(0.0, 0.05, 0.0), PLASTIC_DARK);
                self.soft(HERE, v3(w + 0.05, 0.045, d + 0.05), v3(0.0, h - 0.0225, 0.0), 0.018, PLASTIC_LIGHT);
                // The doors, along the longer side.
                let long = w.max(d);
                let count = (long / 0.65).round().max(1.0) as usize;
                for i in 0..count {
                    let along = (i as f32 + 0.5) / count as f32 * long - long * 0.5;
                    for turn in [0.0, 180.0] {
                        let place = placed_yaw(Vec3::ZERO, turn + if d > w { 90.0 } else { 0.0 });
                        let deep = w.min(d) * 0.5;
                        self.box_of(
                            place,
                            v3(long / count as f32 - 0.03, h - 0.24, 0.015),
                            v3(along, (h - 0.14) * 0.5 + 0.1, deep),
                            WOOD_DARK,
                        );
                        let door = at_point(place, along, (h - 0.14) * 0.5 + 0.1, deep + 0.0075);
                        self.border(door, (long / count as f32 - 0.15, h - 0.38), 0.009, WOOD_DARK);
                        for y in [-0.2, 0.2] {
                            self.hinge(at_point(door, 0.03 - long / count as f32 * 0.5, y, 0.0), 0.05, 0.006)
                        }
                        if self.is_fine() {
                            let (x, y) = (along + 0.2, h - 0.28);
                            self.wire(
                                place,
                                &[(x, y, deep), (x, y - 0.01, deep + 0.035), (x, y - 0.13, deep + 0.035), (x, y - 0.14, deep)],
                                0.007,
                                4,
                                METAL,
                            )
                        }
                    }
                }
            }
            () if is(Bulk::Sinks) => {
                self.soft(HERE, v3(w, 0.06, d), v3(0.0, h - 0.03, 0.0), 0.025, stuff(T_PLASTIC, v3(1.15, 1.12, 1.0), 1.0));
                self.box_of(HERE, v3(w - 0.06, h - 0.3, d - 0.1), v3(0.0, (h - 0.3) * 0.5 + 0.24, -0.02), PLASTIC_LIGHT);
                self.box_of(HERE, v3(w - 0.2, 0.24, d - 0.25), v3(0.0, 0.12, -0.04), PLASTIC_DARK)
            }
            () if is(Bulk::CafeTable) => {
                self.soft(HERE, v3(w, 0.04, d), v3(0.0, h - 0.02, 0.0), 0.018, LAMINATE);
                self.turned(
                    HERE,
                    &[(0.3, 0.0), (0.3, 0.02), (0.08, 0.05), (0.045, 0.1), (0.045, 0.66), (0.16, h - 0.04)],
                    12,
                    IRON,
                );
                self.leftovers(w, d, h, code)
            }
            () if is(Bulk::Sofa) || is(Bulk::BlackSofa) => {
                let look = if is(Bulk::Sofa) {
                    stuff(T_WEAVE, v3(0.55, 0.68, 1.15), 1.4)
                } else {
                    stuff(T_WEAVE, v3(0.5, 0.42, 0.4), 1.4)
                };
                self.soft(HERE, v3(w, 0.26, d - 0.06), v3(0.0, 0.19, 0.0), 0.04, look);
                let count = 2;
                for i in 0..count {
                    let wide = (w - 0.28) / count as f32;
                    let x = (i as f32 - 0.5) * wide;
                    let sunk = if i == 0 { 3.0 } else { -1.0 };
                    self.rounded(placed(v3(x, 0.38, 0.05), v3(sunk, 0.0, sunk)), v3(wide - 0.01, 0.15, d - 0.2), 0.06, look);
                    self.rounded(placed(v3(x, 0.6, -d * 0.5 + 0.2), v3(-12.0, 0.0, sunk)), v3(wide - 0.01, 0.4, 0.16), 0.07, look)
                }
                for side in [-1.0, 1.0] {
                    self.soft(HERE, v3(0.15, 0.56, d - 0.04), v3(side * (w * 0.5 - 0.075), 0.3, 0.0), 0.06, look);
                    for z in [-0.28, 0.28] {
                        self.box_of(HERE, v3(0.05, 0.07, 0.05), v3(side * (w * 0.5 - 0.1), 0.035, z), WOOD_DARK)
                    }
                }
                self.soft(HERE, v3(w - 0.1, 0.62, 0.12), v3(0.0, 0.42, -d * 0.5 + 0.08), 0.05, look);
                if self.is_rich() {
                    // The piping, the buttons of the back and the seam in front.
                    let seam = Look { tint: look.tint.scale(0.6), ..look };
                    for i in 0..count {
                        let wide = (w - 0.28) / count as f32;
                        let x = (i as f32 - 0.5) * wide;
                        self.border(
                            placed(v3(x, 0.4, 0.05 + (d - 0.2) * 0.5 - 0.012), Vec3::ZERO),
                            (wide - 0.07, 0.09),
                            0.006,
                            seam,
                        );
                        let back = placed(v3(x, 0.6, -d * 0.5 + 0.2), v3(-12.0, 0.0, if i == 0 { 3.0 } else { -1.0 }));
                        for (bx, by) in [(-0.2, 0.06), (0.2, 0.06), (0.0, -0.05)] {
                            self.ball(at_point(back, bx, by, 0.079), v3(0.016, 0.016, 0.009), 7, seam)
                        }
                        self.border(at_point(back, 0.0, 0.0, 0.066), (wide - 0.08, 0.33), 0.006, seam)
                    }
                    for side in [-1.0, 1.0] {
                        self.border(at_point(HERE, side * (w * 0.5 - 0.075), 0.3, d * 0.5 - 0.022), (0.09, 0.48), 0.005, seam)
                    }
                }
                // Somebody cut it.
                self.ball(
                    placed(v3(0.3, 0.45, 0.12), v3(0.0, 30.0, 0.0)),
                    v3(0.13, 0.022, 0.035),
                    8,
                    stuff(T_PLAIN, v3(0.72, 0.6, 0.38), 3.0),
                )
            }
            () if is(Bulk::Carton) => {
                self.soft(HERE, v3(w, h, d), v3(0.0, h * 0.5, 0.0), 0.02, CARDBOARD);
                // The flaps.
                for side in [-1.0, 1.0] {
                    let place = placed(v3(side * w * 0.5, h, 0.0), v3(0.0, 0.0, side * -38.0));
                    self.box_of(place, v3(0.22, 0.008, d - 0.03), v3(side * 0.11, 0.0, 0.0), CARDBOARD)
                }
            }
            () if is(Bulk::Stall) => {
                self.box_of(HERE, v3(w, h - 0.18, d), v3(0.0, (h + 0.18) * 0.5, 0.0), LOCKER);
                for side in [-1.0, 1.0] {
                    self.box_of(HERE, v3(0.05, h, d + 0.015), v3(side * (w * 0.5 - 0.025), h * 0.5, 0.0), IRON);
                    for turn in [0.0, 180.0] {
                        let face = placed(NONE, v3(0.0, turn, 0.0))
                            .mul(placed(v3(side * (w * 0.5 - 0.025), h * 0.5, d * 0.5 + 0.008), NONE));
                        self.screws(face, &[(0.0, -0.8), (0.0, -0.3), (0.0, 0.3), (0.0, 0.8)], 0.01)
                    }
                }
            }
            () if is(Bulk::Fridge) => {
                self.soft(HERE, v3(w, h, d - 0.05), v3(0.0, h * 0.5, -0.025), 0.03, PLASTIC_LIGHT);
                for (y, tall) in [(0.6, 1.12), (1.49, 0.58)] {
                    self.soft(HERE, v3(w - 0.01, tall, 0.05), v3(0.0, y, d * 0.5 - 0.025), 0.02, PLASTIC_LIGHT);
                    let (x, z) = (-w * 0.5 + 0.08, d * 0.5);
                    // The rubber around the door, and its hinges.
                    self.border(at_point(HERE, 0.0, y, d * 0.5 - 0.052), (w - 0.015, tall - 0.01), 0.008, PLASTIC_DARK);
                    self.hinge(at_point(HERE, w * 0.5 - 0.012, y + tall * 0.5 - 0.05, d * 0.5 - 0.02), 0.06, 0.012);
                    self.wire(
                        HERE,
                        &[(x, y - 0.13, z), (x, y - 0.12, z + 0.04), (x, y + 0.12, z + 0.04), (x, y + 0.13, z)],
                        0.011,
                        5,
                        METAL,
                    )
                }
                // Something leaks from it.
                self.face_with(
                    placed(v3(0.1, 0.12, d * 0.5 + 0.004), Vec3::ZERO),
                    0.2,
                    0.22,
                    stuff(T_BLOOD, v3(0.3, 0.12, 0.07), 1.0),
                );
                self.panel(placed(v3(0.1, 1.35, d * 0.5 + 0.004), v3(0.0, 0.0, 6.0)), 0.15, 0.2, SHEET)
            }
            () if is(Bulk::Vending) => {
                self.soft(HERE, v3(w, h, d - 0.03), v3(0.0, h * 0.5, -0.015), 0.03, stuff(T_METAL, v3(1.0, 0.36, 0.3), 0.9));
                let front = Look { tile: T_VENDING, glow: WHITE, energy: 0.55, ..PAINT };
                self.face_with(at_z(v3(0.0, h * 0.5, d * 0.5 - 0.02)), w - 0.06, h - 0.08, front);
                let face = at_z(v3(0.0, h * 0.5, d * 0.5 - 0.022));
                self.border(face, (w - 0.05, h - 0.07), 0.014, METAL);
                self.corner_screws(at_point(face, 0.0, 0.0, 0.012), (w - 0.05, h - 0.07), 0.0, 0.01)
            }
            () => {
                self.soft(HERE, v3(w, h, d), v3(0.0, h * 0.5, 0.0), 0.02, METAL);
                for turn in 0..4 {
                    let place = placed_yaw(Vec3::ZERO, turn as f32 * 90.0);
                    self.box_of(place, v3(w - 0.12, h - 0.16, 0.012), v3(0.0, h * 0.5, d * 0.5), IRON);
                    let face = at_point(place, 0.0, h * 0.5, d * 0.5 + 0.006);
                    self.border(face, (w - 0.13, h - 0.17), 0.009, METAL);
                    self.corner_screws(face, (w - 0.13, h - 0.17), 0.035, 0.011);
                    self.grip(at_point(face, 0.0, h * 0.25, 0.0), 0.16, 0.009, METAL)
                }
            }
        }
    }

    /// What was on a table when everybody left.
    fn leftovers(&mut self, w: f32, d: f32, h: f32, code: u64) {
        if self.detail == ROUGH {
            return;
        }
        let mut rng = Rng::seeded(code);
        for _ in 0..(w * d * 1.4).ceil() as usize {
            let at = v3(rng.range_f32(-0.4, 0.4) * w, h + 0.003, rng.range_f32(-0.42, 0.42) * d);
            self.panel(placed(at, v3(-90.0, rng.range_f32(0.0, 360.0), 0.0)), 0.21, 0.297, SHEET)
        }
        for _ in 0..(w * d * 0.35).ceil() as usize {
            let at = v3(rng.range_f32(-0.4, 0.4) * w, h, rng.range_f32(-0.4, 0.4) * d);
            let place = placed_yaw(at, rng.range_f32(0.0, 360.0));
            self.cup(place, stuff(T_PLASTIC, v3(1.5, 1.42, 1.25), 3.0))
        }
    }

    // --- Corridors and reception
    pub fn pillar(&mut self, _: u64) {
        self.soft(HERE, v3(0.56, HEIGHT, 0.56), v3(0.0, HEIGHT * 0.5, 0.0), 0.03, Look { offset: TOP, ..WALL_WHITE });
        self.box_of(HERE, v3(0.59, 0.1, 0.59), v3(0.0, 0.05, 0.0), PLASTIC_DARK);
        for turn in [0.0, 90.0, 180.0, 270.0] {
            if self.is_rich() {
                self.wire(placed(NONE, v3(0.0, turn, 0.0)), &[(-0.295, 0.1, 0.29), (0.295, 0.1, 0.29)], 0.008, 5, PLASTIC_DARK)
            }
        }
    }

    /// Red or blue, on the wall behind it.
    pub fn wall_disk(&mut self, variant: u64) {
        let tint = if variant == 0 { v3(0.85, 0.16, 0.14) } else { v3(0.16, 0.28, 0.8) };
        let place = placed(Vec3::ZERO, v3(90.0, 0.0, 0.0));
        self.turned(place, &[(0.75, -0.03), (0.75, 0.02), (0.72, 0.035), (0.01, 0.035)], 24, Look { tint, ..PAINT })
    }

    pub fn cooler(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.95, 0.34), v3(0.0, 0.475, 0.0), 0.03, PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.24, 0.2, 0.012), v3(0.0, 0.72, 0.17), PLASTIC_DARK);
        for x in [-0.06, 0.06] {
            self.box_of(HERE, v3(0.03, 0.04, 0.05), v3(x, 0.77, 0.19), if x < 0.0 { WATER } else { CERAMIC });
            if self.is_rich() {
                self.wire(HERE, &[(x, 0.755, 0.2), (x, 0.735, 0.2)], 0.009, 6, CERAMIC)
            }
        }
        self.border(at_point(HERE, 0.0, 0.72, 0.174), (0.25, 0.21), 0.008, PLASTIC_LIGHT);
        self.slits(placed(v3(0.0, 0.625, 0.19), v3(-90.0, 0.0, 0.0)), (0.2, 0.05), 5);
        self.border(at_point(HERE, 0.0, 0.3, 0.17), (0.27, 0.46), 0.005, PLASTIC_LIGHT);
        let bottle =
            [(0.06, 0.94), (0.07, 1.0), (0.135, 1.05), (0.14, 1.18), (0.132, 1.2), (0.14, 1.22), (0.135, 1.36), (0.05, 1.4)];
        self.turned(HERE, &bottle, 14, WATER)
    }

    pub fn printer(&mut self, _: u64) {
        self.soft(HERE, v3(0.68, 0.84, 0.48), v3(0.0, 0.42, 0.0), 0.025, PLASTIC_LIGHT);
        self.soft(HERE, v3(0.64, 0.1, 0.46), v3(0.0, 0.91, 0.0), 0.02, PLASTIC_DARK);
        for y in [0.16, 0.34] {
            self.box_of(HERE, v3(0.6, 0.15, 0.015), v3(0.0, y, 0.24), DRAWERS);
            self.grip(at_point(HERE, 0.0, y + 0.03, 0.247), 0.2, 0.007, PLASTIC_DARK);
            self.border(at_point(HERE, 0.0, y, 0.246), (0.58, 0.13), 0.004, DRAWERS)
        }
        self.slits(at_point(HERE, 0.22, 0.6, 0.241), (0.14, 0.1), 6);
        self.border(at_point(HERE, -0.04, 0.6, 0.243), (0.35, 0.06), 0.006, PLASTIC_DARK);
        self.keys(placed(v3(0.2, 0.9755, 0.14), v3(-90.0, 0.0, 0.0)), (0.14, 0.085), (6, 4), stuff(T_KEYS, grey(2.0), 1.0));
        self.box_of(HERE, v3(0.34, 0.05, 0.02), v3(-0.04, 0.6, 0.236), HOLE);
        // The last page never came out.
        self.block(HERE, v3(0.21, 0.004, 0.26), v3(-0.04, 0.59, 0.34), WHITE, SHEET, v3(22.0, 0.0, 0.0));
        self.box_of(HERE, v3(0.16, 0.02, 0.1), v3(0.2, 0.965, 0.14), stuff(T_KEYS, WHITE, 5.0))
    }

    pub fn badge_reader(&mut self, _: u64) {
        self.soft(HERE, v3(0.16, 0.24, 0.05), v3(0.9, 1.2, 0.125), 0.015, PLASTIC_DARK);
        self.box_of(HERE, v3(0.1, 0.012, 0.01), v3(0.9, 1.17, 0.152), HOLE);
        let face = at_point(HERE, 0.9, 1.2, 0.15);
        self.border(face, (0.13, 0.21), 0.005, IRON);
        self.border(at_point(face, 0.0, -0.03, 0.0), (0.11, 0.024), 0.004, METAL);
        self.corner_screws(face, (0.16, 0.24), 0.012, 0.005);
        self.wire(HERE, &[(0.9, 1.32, 0.11), (0.9, 1.9, 0.11), (0.9, 2.7, 0.11)], 0.013, 4, IRON)
    }

    pub fn lone_screen(&mut self, _: u64) {
        self.turned(HERE, &[(0.12, 0.0), (0.12, 0.01), (0.03, 0.02), (0.02, 0.16)], 10, PLASTIC_DARK);
        self.rounded(placed(v3(0.0, 0.28, 0.0), v3(-4.0, 0.0, 2.0)), v3(0.55, 0.34, 0.04), 0.015, PLASTIC_DARK);
        let glass = placed(v3(0.0, 0.28, 0.0), v3(-4.0, 0.0, 2.0)).mul(at_z(v3(0.0, 0.0, 0.021)));
        self.face_with(glass, 0.5, 0.29, stuff(T_SCREEN_OFF, WHITE, 1.0));
        self.screen_rim(glass, (0.5, 0.29))
    }

    /// The front is +Z.
    pub fn old_computer(&mut self, _: u64) {
        self.soft(HERE, v3(0.19, 0.42, 0.42), v3(0.0, 0.21, 0.0), 0.012, PLASTIC_LIGHT);
        for y in [0.36, 0.3] {
            self.box_of(HERE, v3(0.15, 0.045, 0.01), v3(0.0, y, 0.21), PLASTIC_LIGHT)
        }
        self.box_of(HERE, v3(0.12, 0.1, 0.006), v3(0.0, 0.1, 0.21), HOLE);
        self.slits(at_point(HERE, 0.0, 0.1, 0.213), (0.115, 0.095), 8);
        self.screws(at_point(HERE, 0.0, 0.22, 0.21), &[(-0.04, 0.0), (0.04, 0.0)], 0.009);
        for y in [0.36, 0.3] {
            self.box_of(HERE, v3(0.13, 0.004, 0.004), v3(0.0, y, 0.2155), HOLE);
            self.screws(at_point(HERE, 0.055, y - 0.013, 0.215), &[(0.0, 0.0)], 0.005)
        }
    }

    // --- Bathrooms
    /// 0 is of china and 1 of steel; both sunk in their counter, with the tap at the back.
    pub fn basin(&mut self, variant: u64) {
        let (look, w, d) = if variant == 0 { (CERAMIC, 0.25, 0.18) } else { (METAL, 0.38, 0.2) };
        if self.detail == ROUGH {
            self.box_of(HERE, v3(w * 1.9, 0.02, d * 1.9), v3(0.0, 0.01, 0.03), look);
            return;
        }
        let ring = |y: f32, k: f32| Ring { at: v3(0.0, y, 0.03), x: Vec3::X.scale(w * k), z: Vec3::Z.scale(d * k), shade: 1.0 };
        self.skin(&[ring(0.0, 1.04), ring(0.022, 1.0), ring(0.016, 0.9), ring(0.004, 0.6)], round(16), 1.0, look);
        self.face_with(placed(v3(0.0, 0.0068, 0.03), v3(-90.0, 0.0, 0.0)), 0.06, 0.06, HOLE);
        let tap = [(0.0, 0.0, -0.2), (0.0, 0.17, -0.2), (0.0, 0.21, -0.16), (0.0, 0.2, -0.08), (0.0, 0.17, -0.07)];
        self.wire(HERE, &tap, 0.014, 7, METAL);
        self.ball(placed(v3(0.07, 0.04, -0.2), Vec3::ZERO), v3(0.022, 0.03, 0.022), 7, METAL)
    }

    /// The tank against the wall is -Z.
    pub fn toilet(&mut self, _: u64) {
        let bowl = [
            (v3(0.0, 0.0, 0.0), 0.11, 0.17),
            (v3(0.0, 0.14, 0.01), 0.09, 0.15),
            (v3(0.0, 0.3, 0.04), 0.17, 0.22),
            (v3(0.0, 0.4, 0.05), 0.185, 0.245),
        ];
        self.limb(&bowl, Vec3::X, round(14), 1.0, CERAMIC);
        let seat: Vec<_> = (0..=14)
            .map(|i| {
                let turn = TAU * i as f32 / 14.0;
                (v3(turn.cos() * 0.15, 0.415, 0.05 + turn.sin() * 0.2), 0.035, 0.012)
            })
            .collect();
        self.limb(&seat, Vec3::X, round(6), 1.0, PLASTIC_LIGHT);
        self.ball(at_z(v3(0.0, 0.4, 0.05)), v3(0.12, 0.012, 0.17), 10, HOLE);
        self.soft(HERE, v3(0.4, 0.36, 0.17), v3(0.0, 0.58, -0.27), 0.03, CERAMIC);
        self.soft(HERE, v3(0.42, 0.035, 0.19), v3(0.0, 0.775, -0.27), 0.012, CERAMIC);
        // The lid stayed up.
        self.rounded(placed(v3(0.0, 0.6, -0.15), v3(-8.0, 0.0, 0.0)), v3(0.34, 0.4, 0.025), 0.012, PLASTIC_LIGHT)
    }

    pub fn urinal(&mut self, _: u64) {
        let cup = [
            (v3(0.0, 0.45, 0.12), 0.05, 0.04),
            (v3(0.0, 0.5, 0.14), 0.15, 0.13),
            (v3(0.0, 0.62, 0.13), 0.18, 0.15),
            (v3(0.0, 0.85, 0.08), 0.18, 0.09),
            (v3(0.0, 1.05, 0.06), 0.15, 0.06),
        ];
        self.limb(&cup, Vec3::X, round(12), 1.0, CERAMIC);
        self.ball(
            placed(v3(0.0, 0.72, 0.17), v3(-14.0, 0.0, 0.0)),
            v3(0.11, 0.16, 0.045),
            10,
            stuff(T_PLAIN, v3(0.3, 0.27, 0.18), 2.0),
        );
        self.wire(HERE, &[(0.0, 1.04, 0.05), (0.0, 1.35, 0.05)], 0.014, 6, METAL)
    }

    // --- Food
    pub fn coffee_maker(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.1, 0.34), v3(0.0, 0.05, 0.0), 0.02, PLASTIC_DARK);
        self.soft(HERE, v3(0.34, 0.42, 0.14), v3(0.0, 0.21, -0.1), 0.02, PLASTIC_DARK);
        self.soft(HERE, v3(0.34, 0.13, 0.32), v3(0.0, 0.36, 0.0), 0.025, PLASTIC_DARK);
        self.turned(
            at_z(v3(0.0, 0.1, 0.07)),
            &[(0.07, 0.0), (0.085, 0.05), (0.075, 0.13), (0.05, 0.16)],
            11,
            stuff(T_LEAF, v3(0.4, 0.3, 0.25), 3.0),
        );
        self.cup(placed_yaw(v3(0.3, 0.0, 0.05), 40.0), CERAMIC)
    }

    pub fn microwave(&mut self, _: u64) {
        self.soft(HERE, v3(0.52, 0.3, 0.38), v3(0.0, 0.15, 0.0), 0.02, PLASTIC_LIGHT);
        self.face_with(at_z(v3(-0.06, 0.15, 0.192)), 0.34, 0.22, stuff(T_SCREEN_OFF, WHITE, 1.0));
        let pad = at_z(v3(0.19, 0.12, 0.192));
        if self.is_rich() {
            self.face_with(pad, 0.1, 0.14, PLASTIC_DARK);
            self.keys(pad, (0.094, 0.132), (3, 5), stuff(T_KEYS, grey(2.0), 1.0));
            self.border(at_z(v3(-0.06, 0.15, 0.192)), (0.35, 0.23), 0.007, PLASTIC_DARK);
            self.slits(placed(v3(0.261, 0.17, 0.0), v3(0.0, 90.0, 0.0)), (0.2, 0.12), 7);
            // What time it stopped.
            self.box_of(HERE, v3(0.08, 0.03, 0.003), v3(0.19, 0.225, 0.191), HOLE)
        } else {
            self.face_with(pad, 0.1, 0.14, stuff(T_KEYS, WHITE, 1.0))
        }
        self.wire(HERE, &[(0.125, 0.05, 0.19), (0.125, 0.06, 0.215), (0.125, 0.24, 0.215), (0.125, 0.25, 0.19)], 0.008, 5, METAL)
    }

    pub fn sandwich_maker(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.08, 0.34), v3(0.0, 0.05, 0.0), 0.02, METAL);
        self.rounded(placed(v3(0.0, 0.17, -0.05), v3(-24.0, 0.0, 0.0)), v3(0.34, 0.06, 0.34), 0.02, PLASTIC_DARK);
        self.box_of(HERE, v3(0.28, 0.01, 0.28), v3(0.0, 0.094, 0.0), HOLE)
    }

    /// Bread and fruit that nobody threw away.
    pub fn old_food(&mut self, _: u64) {
        let crust = stuff(T_LEAF, v3(1.3, 0.95, 0.7), 2.0);
        for (z, turn) in [(-1.9, 4.0), (-1.62, -10.0), (-1.33, 13.0)] {
            self.ball(placed(v3(0.0, 0.06, z), v3(0.0, turn, 0.0)), v3(0.16, 0.065, 0.085), 10, crust)
        }
        let bowl = [(0.09, 0.0), (0.18, 0.05), (0.23, 0.11), (0.215, 0.11), (0.15, 0.05), (0.03, 0.03)];
        self.turned(HERE, &bowl, 14, WOOD);
        for (x, z, y, tint) in [
            (-0.08, -0.06, 0.1, v3(0.5, 0.14, 0.1)),
            (0.08, -0.03, 0.1, v3(0.62, 0.36, 0.12)),
            (-0.03, 0.09, 0.1, v3(0.4, 0.4, 0.16)),
            (0.04, 0.0, 0.16, v3(0.2, 0.17, 0.1)),
        ] {
            self.ball(at_z(v3(x, y, z)), v3(0.055, 0.05, 0.055), 8, stuff(T_PLAIN, tint, 3.0))
        }
    }

    pub fn cutlery(&mut self, _: u64) {
        self.soft(HERE, v3(0.34, 0.12, 0.4), v3(0.0, 0.06, 0.0), 0.015, METAL);
        self.box_of(HERE, v3(0.29, 0.01, 0.35), v3(0.0, 0.121, 0.0), HOLE);
        let mut rng = Rng::seeded(3);
        for i in 0..7 {
            let (x, z) = (-0.1 + 0.033 * i as f32, rng.range_f32(-0.1, 0.1));
            let tip = (x + rng.range_f32(-0.05, 0.05), 0.24, z + rng.range_f32(-0.07, 0.07));
            self.wire(HERE, &[(x, 0.08, z), tip], 0.007, 4, METAL)
        }
    }

    pub fn cupboards(&mut self, _: u64) {
        self.box_of(HERE, v3(5.2, 0.6, 0.34), v3(0.0, 0.3, 0.0), WOOD_DARK);
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 0.65;
            // One hangs from a hinge.
            let lean = if i == 5 { 7.0 } else { 0.0 };
            self.block(HERE, v3(0.62, 0.56, 0.02), v3(x, 0.3 - lean * 0.004, 0.18), WHITE, WOOD_DARK, v3(0.0, 0.0, lean));
            self.ball(at_z(v3(x + 0.25, 0.1, 0.2)), v3(0.014, 0.014, 0.014), 6, METAL);
            let door = placed(v3(x, 0.3 - lean * 0.004, 0.19), v3(0.0, 0.0, lean));
            self.border(door, (0.48, 0.42), 0.009, WOOD_DARK);
            for y in [-0.2, 0.2] {
                self.hinge(at_point(door, -0.3, y, 0.0), 0.05, 0.006)
            }
        }
    }

    // --- Glass rooms
    /// Around the big screen, with the two projectors in front of it.
    pub fn big_frame(&mut self, _: u64) {
        self.soft(HERE, v3(5.8, 2.2, 0.05), v3(0.0, 1.45, 0.03), 0.02, PLASTIC_DARK);
        for x in [-1.5_f32, 1.5] {
            self.wire(HERE, &[(x, HEIGHT, 4.2), (x, HEIGHT - 0.3, 4.2)], 0.022, 6, IRON);
            self.soft(HERE, v3(0.42, 0.15, 0.32), v3(x, HEIGHT - 0.36, 4.2), 0.03, PLASTIC_LIGHT);
            self.turned(
                placed(v3(x - 0.08, HEIGHT - 0.36, 4.05), v3(90.0, 0.0, 0.0)),
                &[(0.05, -0.03), (0.055, 0.01), (0.04, 0.01)],
                10,
                PLASTIC_DARK,
            )
        }
    }

    pub fn television(&mut self, _: u64) {
        self.soft(HERE, v3(1.7, 1.0, 0.06), Vec3::ZERO, 0.02, PLASTIC_DARK);
        self.border(at_z(v3(0.0, 0.0, 0.032)), (1.62, 0.92), 0.009, PLASTIC_DARK);
        self.wire(HERE, &[(0.5, -0.5, 0.0), (0.52, -0.9, 0.02), (0.46, -1.5, 0.0)], 0.009, 4, PLASTIC_DARK)
    }
}

fn at_z(at: Vec3) -> Transform {
    placed_yaw(at, 0.0)
}
