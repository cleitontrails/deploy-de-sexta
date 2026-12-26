//! Each place of the floor, as the notes of the approved plan ask: what stands there, its lamps, where to
//! hide and the spare batteries. Coordinates are the ones of the plan.

use super::*;

/// The pillar with the gun case, at the east edge of the main corridor.
const PILLARS: [(f32, f32); 6] = [(5.4, -8.0), (5.4, -23.0), (5.4, -43.0), (5.4, -58.0), (9.28, -33.0), (5.4, -66.0)];

impl Plan {
    fn zone_layers(at: Vec3) -> u32 {
        zone_of(at).map_or(L_OPEN, layers_of)
    }

    pub(super) fn lamps_and_signs(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        let strips: [(f32, f32, Condition, f32); 22] = [
            (7.5, -4.0, Dead, 0.6),
            (7.5, -18.0, Steady, 0.45),
            (7.5, -36.0, Dead, 0.8),
            (7.5, -52.0, Dead, 0.6),
            (7.5, -70.0, Steady, 0.4),
            (7.5, -86.0, Dead, 0.8),
            (7.5, -103.0, Faulty, 0.6),
            (7.5, -121.0, Dead, 0.7),
            (-13.5, -8.0, Dead, 0.8),
            (-13.5, -28.0, Faulty, 0.6),
            (-13.5, -46.0, Dead, 0.8),
            (-13.5, -62.0, Dead, 0.4),
            (-13.5, -80.0, Steady, 0.35),
            (-14.0, -100.0, Dead, 0.6),
            (-14.0, -118.0, Faulty, 0.6),
            (-7.0, -95.5, Dead, 0.8),
            (2.0, -95.5, Faulty, 0.5),
            (-12.0, -66.0, Dead, 0.8),
            (1.0, -66.0, Faulty, 0.6),
            (-22.0, -66.0, Dead, 0.6),
            (16.0, -66.0, Dead, 0.8),
            (10.5, -94.0, Faulty, 0.5),
        ];
        for (x, z, condition, energy) in strips {
            let at = v3(x, HEIGHT, z);
            self.lamp(at, condition, energy, Plan::zone_layers(at), true)
        }
        let panels: [(f32, f32, Condition, f32); 33] = [
            (-7.0, -12.0, Dead, 0.8),
            (1.0, -27.0, Dead, 0.5),
            (-7.0, -42.0, Faulty, 0.6),
            (1.0, -57.0, Dead, 0.8),
            (14.0, -37.0, Dead, 0.6),
            (22.0, -57.0, Faulty, 0.6),
            (-24.0, -32.0, Faulty, 0.6),
            (-20.0, -52.0, Dead, 0.8),
            (-24.0, -16.2, Dead, 0.45),
            (-22.0, -5.0, Faulty, 0.5),
            (12.5, -28.2, Faulty, 0.6),
            (12.5, -20.5, Dead, 0.8),
            (12.0, -10.0, Faulty, 0.6),
            (12.0, -4.5, Dead, 0.8),
            (-6.0, -83.0, Dead, 0.7),
            (-3.0, -72.0, Faulty, 0.6),
            (18.0, -73.0, Dead, 0.6),
            (18.0, -88.0, Dead, 0.8),
            (18.0, -95.0, Faulty, 0.5),
            (18.0, -100.5, Dead, 0.8),
            (-23.0, -100.5, Dead, 0.8),
            (-23.0, -113.5, Faulty, 0.6),
            (-23.0, -126.5, Dead, 0.6),
            (-7.5, -89.5, Dead, 0.5),
            (1.5, -101.5, Dead, 0.8),
            (-7.5, -119.5, Faulty, 0.5),
            (1.5, -128.5, Dead, 0.8),
            (-61.0, -143.0, Faulty, 0.7),
            (-42.0, -143.0, Dead, 0.6),
            (-18.0, -144.0, Faulty, 0.7),
            (2.0, -141.0, Dead, 0.8),
            (-40.0, -128.0, Faulty, 0.5),
            (-10.0, -137.0, Dead, 0.8),
        ];
        for (x, z, condition, energy) in panels {
            let at = v3(x, HEIGHT, z);
            self.lamp(at, condition, energy, Plan::zone_layers(at), false)
        }
        // The ones that do not work any more, in rows over the desks.
        for (from, rows) in [(-9.0_f32, 15), (-26.5, 9), (12.0, 7)] {
            for row in 0..rows {
                for column in 0..2 {
                    let z = if from > 0.0 {
                        -34.0
                    } else if from < -20.0 {
                        -24.0
                    } else {
                        -3.5
                    } - 4.4 * row as f32;
                    let at = v3(from + 8.4 * column as f32, HEIGHT, z);
                    let hangs = [1, 6, 13].contains(&(row * 2 + column));
                    self.thing("luminária morta", u64::from(hangs), placed_yaw(at, 0.0), L_OPEN, Mesh::dead_lamp)
                }
            }
        }
        // The way out, hanging over the corridors: across Z, then across X.
        for (x, z) in [
            (7.5, -12.0),
            (7.5, -29.0),
            (7.5, -46.0),
            (7.5, -62.0),
            (7.5, -80.0),
            (7.5, -99.0),
            (7.5, -117.0),
            (-13.5, -18.0),
            (-13.5, -40.0),
            (-13.5, -58.0),
            (-14.0, -96.0),
            (-14.0, -112.0),
        ] {
            self.exit_sign(v3(x, HEIGHT - 0.4, z), 0.0)
        }
        for (x, z) in [(-8.0, -95.5), (2.0, -95.5), (-12.0, -74.5), (-5.0, -145.0), (20.0, -83.0)] {
            self.exit_sign(v3(x, HEIGHT - 0.4, z), 90.0)
        }
    }

    // --- The open parts
    pub(super) fn open_floor_props(&mut self) {
        for (x, z) in PILLARS {
            self.solid(v3(x, HEIGHT * 0.5, z), v3(0.56, HEIGHT, 0.56));
            self.thing("pilar", 0, placed_yaw(v3(x, 0.0, z), 0.0), L_OPEN, Mesh::pillar)
        }
        for (x, z, tall) in [
            (-11.4, -67.4, 1.3),
            (5.4, -0.5, 1.0),
            (-11.4, -0.5, 1.3),
            (-29.5, -67.5, 1.0),
            (-15.6, -67.5, 1.3),
            (26.4, -31.1, 1.0),
            (26.4, -67.3, 1.3),
            (-29.5, -24.0, 1.0),
            (-15.6, -0.6, 1.0),
            (5.4, -131.0, 1.0),
            (11.4, -102.3, 1.3),
            (-14.4, -68.7, 1.0),
        ] {
            self.plant(x, z, tall, L_OPEN)
        }
        for (i, (x, z)) in [
            (-6.9, -37.0),
            (1.6, -22.0),
            (-1.4, -52.0),
            (15.0, -47.0),
            (22.0, -62.0),
            (-24.6, -42.0),
            (-19.0, -57.0),
            (-6.2, -72.0),
            (-20.0, -137.5),
            (-58.0, -143.0),
        ]
        .into_iter()
        .enumerate()
        {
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
        // Water cooler and printer in the main corridor.
        self.thing("bebedouro", 0, placed_yaw(v3(8.7, 0.0, -56.0), -90.0), L_OPEN, Mesh::cooler);
        self.solid(v3(8.7, 0.65, -56.0), v3(0.34, 1.3, 0.36));
        self.thing("impressora", 0, placed_yaw(v3(8.6, 0.0, -97.5), -90.0), L_OPEN, Mesh::printer);
        self.solid(v3(8.6, 0.5, -97.5), v3(0.5, 1.0, 0.7));
        for (x, z) in [(8.88, -27.3), (8.88, -10.0), (8.88, -96.0)] {
            self.panel(1.1, 1.1, v3(x, 1.55, z), POSTER, -90.0, L_OPEN)
        }
        self.thing("caixa da arma", 0, GUN_CASE.place(), L_OPEN, Mesh::gun_case);
        // Around the exit: the sign, the reader and their lights.
        self.panel(1.16, 0.46, EXIT.point(v3(0.0, DOOR_HEIGHT + 0.27, 0.115)), EXIT_SIGN, EXIT.yaw, L_OPEN);
        self.light(EXIT.point(v3(0.0, 2.2, 0.6)), v3(1.0, 0.2, 0.14), 0.9, 4.5, L_OPEN);
        self.thing("leitor", 0, EXIT.place(), L_OPEN, Mesh::badge_reader);
        self.light(EXIT.point(v3(0.0, 2.2, -1.7)), v3(0.6, 1.0, 0.75), 1.4, 5.0, L_STAIRS)
    }

    /// The long counter of the reception, the sofa, the tree and the coffee tables.
    pub(super) fn reception_props(&mut self) {
        // The counter drawn by the entrance, with its screen and chair behind.
        self.solid(v3(2.0, 0.55, -74.5), v3(1.2, 1.1, 6.8));
        self.show_bulk(v3(1.2, 1.14, 6.8), v3(2.0, 0.0, -74.5), Bulk::Counter, L_OPEN);
        self.thing("tela", 0, placed_yaw(v3(2.0, 1.14, -73.0), 90.0), L_OPEN, Mesh::lone_screen);
        self.chair(v3(3.5, 0.0, -73.2), 80.0, L_OPEN);
        self.chair(v3(3.4, 0.0, -76.0), 100.0, L_OPEN);
        self.flower(v3(2.0, 1.14, -76.4), L_OPEN);
        self.sofa(v3(-5.0, 0.0, -69.0), 180.0, 2.4, Bulk::Sofa, L_OPEN);
        self.solid(v3(-5.0, 0.4, -69.0), v3(2.4, 0.8, 0.78));
        self.bulk(v3(0.9, 0.4, 0.5), v3(-5.0, 0.0, -70.4), Bulk::Table, L_OPEN);
        self.flower(v3(-5.0, 0.4, -70.4), L_OPEN);
        self.case(v3(3.2, 0.012, 2.4), v3(-5.0, 0.006, -70.0), FABRIC_DARK, L_OPEN);
        self.light(v3(-4.0, 2.2, -71.0), v3(1.0, 0.92, 0.8), 1.1, 5.0, L_OPEN);
        self.thing("guirlanda", 0, placed_yaw(v3(-10.3, 1.65, -78.16), 180.0), L_OPEN, Mesh::wreath);
        self.thing("árvore", 0, placed_yaw(TREE_AT, 0.0), L_OPEN, Mesh::christmas_tree);
        self.solid(TREE_AT.add(v3(0.0, 1.0, 0.0)), v3(1.0, 2.0, 1.0));
        self.solid(TREE_AT.add(v3(-0.9, 0.15, 0.5)), v3(0.4, 0.3, 0.36))
    }

    /// The counter of the coffee, with the glass behind: two machines, the water and the cupboards under it.
    pub(super) fn coffee_corner(&mut self) {
        self.solid(v3(0.5, 0.48, -81.25), v3(6.0, 0.96, 0.9));
        self.show_bulk(v3(6.0, 0.96, 0.9), v3(0.5, 0.0, -81.25), Bulk::Counter, L_OPEN);
        for x in [-1.6_f32, -0.4] {
            self.thing("cafeteira", 0, placed_yaw(v3(x, 0.96, -81.4), 0.0), L_OPEN, Mesh::coffee_maker)
        }
        self.thing("bebedouro", 0, placed_yaw(v3(4.1, 0.0, -81.3), 0.0), L_OPEN, Mesh::cooler);
        self.solid(v3(4.1, 0.65, -81.3), v3(0.34, 1.3, 0.36));
        self.light(v3(0.0, 2.0, -79.8), v3(1.0, 0.75, 0.45), 0.8, 4.0, L_OPEN)
    }

    pub(super) fn server_props(&mut self) {
        let dead: [(f32, f32, f32); 6] = [
            (-11.4, -84.45, 0.0),
            (-10.65, -84.45, 0.0),
            (-9.9, -84.45, 0.0),
            (-6.75, -84.45, 0.0),
            (-7.5, -81.9, 180.0),
            (-6.75, -81.9, 180.0),
        ];
        for (x, z, yaw) in RACKS.into_iter().chain(dead) {
            let at = v3(x, 0.0, z);
            self.thing("servidor", 0, placed_yaw(at, yaw), L_SERVERS, Mesh::rack);
            self.solid(at.add(v3(0.0, 1.0, 0.0)), v3(0.75, 2.0, 0.7))
        }
        self.case(v3(5.6, 0.06, 0.3), v3(-8.8, HEIGHT - 0.3, -83.2), METAL, L_SERVERS);
        self.bulk(v3(0.7, 1.1, 0.7), v3(-3.1, 0.0, -81.2), Bulk::Crate, L_SERVERS)
    }

    /// A small library on the north side, with four screens beside it: two on top of two.
    pub(super) fn it_props(&mut self) {
        // The top of the room is open: what stands there has a partition behind it.
        self.case(v3(9.6, 2.3, 0.1), v3(-25.2, 1.15, -22.7), PANELLING, L_IT);
        self.solid(v3(-25.2, 1.15, -22.7), v3(9.6, 2.3, 0.1));
        self.shelf(v3(-27.5, 0.0, -22.25), 0.0, 4.0, 41, L_IT);
        self.bulk(v3(3.4, 0.62, 1.1), v3(-22.5, 0.0, -22.1), Bulk::DarkTable, L_IT);
        for x in [-23.25_f32, -21.75] {
            self.solid(v3(x, 0.31, -22.2), v3(1.1, 0.62, 1.0));
        }
        for (x, y) in [(-23.25_f32, 1.1), (-21.75, 1.1), (-23.25, 2.0), (-21.75, 2.0)] {
            self.thing("televisão", 1, placed_yaw(v3(x, y, -22.6), 0.0), L_IT, Mesh::small_television);
            self.panel(1.3, 0.72, v3(x, y, -22.562), SCREEN_BLANK, 0.0, L_IT)
        }
        self.light(v3(-22.5, 1.6, -21.6), v3(0.5, 0.75, 0.9), 0.8, 3.6, L_IT);
        let rack = v3(-29.5, 0.0, -13.0);
        self.thing("servidor", 0, placed_yaw(rack, 90.0), L_IT, Mesh::rack);
        self.solid(rack.add(v3(0.0, 1.0, 0.0)), v3(0.7, 2.0, 0.7));
        // Old machines waiting for somebody.
        self.bulk(v3(1.8, 0.76, 0.7), v3(-19.5, 0.0, -10.2), Bulk::Table, L_IT);
        for x in [-20.1_f32, -19.6, -19.0] {
            self.thing("computador", 0, placed_yaw(v3(x, 0.76, -10.2), 180.0 + x * 40.0 % 9.0), L_IT, Mesh::old_computer)
        }
        self.plant(-29.5, -10.0, 1.3, L_IT);
        self.plant(-15.6, -22.2, 1.0, L_IT)
    }

    /// Binders up to the ceiling.
    pub(super) fn legal_props(&mut self) {
        for (i, x) in [-26.6_f32, -22.2, -17.6].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -0.4), 0.0, 3.4, 60 + i as u64, L_LEGAL)
        }
        self.cabinet(v3(-24.4, 0.0, -0.5), 180.0, L_LEGAL);
        self.cabinet(v3(-20.0, 0.0, -0.5), 180.0, L_LEGAL);
        self.panel(1.1, 1.1, v3(-29.88, 1.55, -3.0), POSTER, 90.0, L_LEGAL);
        self.plant(-15.6, -8.8, 1.3, L_LEGAL)
    }

    pub(super) fn storage_props(&mut self) {
        self.shelf(v3(12.4, 0.0, -30.05), 0.0, 4.0, 77, L_STORAGE);
        self.shelf(v3(12.4, 0.0, -26.45), 0.0, 4.0, 78, L_STORAGE);
        for (x, z, tall, turn) in [(15.4_f32, -27.0, 0.9, 2.0), (15.4, -28.2, 0.6, -3.0), (10.0, -30.0, 0.8, 4.0)] {
            let size = v3(0.7, tall, 0.7);
            self.thing("caixote", size_code(size, Bulk::Carton as u64), placed_yaw(v3(x, 0.0, z), turn), L_STORAGE, Mesh::bulk);
            self.solid(v3(x, tall * 0.5, z), size)
        }
    }

    /// Glass to the corridor, with the blinds shut.
    pub(super) fn hr_props(&mut self) {
        // The slats, on both faces.
        for x in [8.88_f32, 9.12] {
            for i in 0..11 {
                let y = 0.12 + 0.2 * i as f32;
                for (from, to) in [(-25.9_f32, -21.2), (-19.8, -15.1)] {
                    let layers = if x < 9.0 { L_OPEN } else { L_HR };
                    self.case(v3(0.02, 0.14, to - from), v3(x, y, (from + to) * 0.5), BLINDS, layers)
                }
            }
        }
        self.office_desk(v3(12.4, 0.0, -23.2), 180.0, L_HR);
        self.office_desk(v3(12.4, 0.0, -18.4), 0.0, L_HR);
        for z in [-24.6_f32, -23.9, -23.2, -22.5] {
            self.cabinet(v3(15.65, 0.0, z), -90.0, L_HR)
        }
        self.panel(1.1, 1.1, v3(15.95, 1.6, -18.0), POSTER, -90.0, L_HR);
        self.panel(1.6, 0.9, v3(12.5, 1.55, -25.88), WHITEBOARD, 0.0, L_HR);
        self.plant(15.5, -25.4, 1.3, L_HR);
        self.plant(9.6, -15.6, 1.0, L_HR);
        self.flower(v3(12.9, 0.76, -23.1), L_HR)
    }

    /// The lockers for helmets and riding clothes: each one is a place to hide.
    pub(super) fn locker_areas(&mut self) {
        for x in [11.9_f32, 12.65, 13.4, 14.15, 14.9] {
            self.locker(v3(x, 0.0, -14.7), 0.0, L_OPEN);
            self.locker(v3(x, 0.0, -0.4), 180.0, L_OPEN)
        }
        // Closes the nook between the last one and the wall.
        self.cabinet(v3(15.62, 0.0, -14.65), 0.0, L_OPEN)
    }

    /// Stalls, sinks under a mirror and, for the men, urinals.
    pub(super) fn bathroom_props(&mut self) {
        // The two small ones: stalls against the far wall from the door, sinks on the west.
        for (area, layers, far, facing) in [(WOMEN, L_WOMEN, WOMEN.z + WOMEN.depth, 180.0), (MEN, L_MEN, MEN.z, 0.0)] {
            let toward = if facing == 0.0 { 1.0 } else { -1.0 };
            for i in 0..4 {
                let x = 10.9 + 1.2 * i as f32;
                self.partition(v3(x, 0.0, far + toward * 0.8), 1.5, false, layers);
                if i < 3 {
                    let bowl = v3(x + 0.6, 0.0, far + toward * 0.45);
                    self.thing("vaso", 0, placed_yaw(bowl, facing), layers, Mesh::toilet);
                    self.solid(bowl.add(v3(0.0, 0.4, 0.0)), v3(0.42, 0.8, 0.7))
                }
            }
            let middle = area.z + area.depth * 0.5;
            self.sinks(v3(area.x + 0.3, 0.0, middle), 90.0, 3.0, layers)
        }
        for z in [-6.6_f32, -5.6, -4.6] {
            self.thing("mictório", 0, placed_yaw(v3(15.9, 0.0, z), -90.0), L_MEN, Mesh::urinal);
            self.solid(v3(15.75, 0.6, z), v3(0.3, 1.0, 0.4))
        }
        // The two on the north: a row of stalls and a row of sinks.
        for (zone, layers) in [(Z_WOMEN_NORTH, L_WOMEN), (Z_MEN_NORTH, L_MEN)] {
            let a = ZONES[zone].area;
            for i in 0..6 {
                let x = 17.0 + 1.35 * i as f32;
                self.partition(v3(x, 0.0, a.z + 0.95), 1.5, false, layers);
                if i < 5 {
                    let bowl = v3(x + 0.68, 0.0, a.z + 0.5);
                    self.thing("vaso", 0, placed_yaw(bowl, 0.0), layers, Mesh::toilet);
                    self.solid(bowl.add(v3(0.0, 0.4, 0.0)), v3(0.42, 0.8, 0.7))
                }
            }
            self.sinks(v3(16.0, 0.0, a.z + a.depth - 0.4), 180.0, 4.0, layers)
        }
        for z in [-97.0_f32, -96.0, -95.0, -94.0] {
            self.thing("mictório", 0, placed_yaw(v3(26.85, 0.0, z), -90.0), L_MEN, Mesh::urinal);
            self.solid(v3(26.7, 0.6, z), v3(0.3, 1.0, 0.4))
        }
        // The accessible one: wide, with bars by the bowl.
        let bowl = v3(25.6, 0.0, -102.4);
        self.thing("vaso", 0, placed_yaw(bowl, 0.0), L_ACCESSIBLE, Mesh::toilet);
        self.solid(bowl.add(v3(0.0, 0.4, 0.0)), v3(0.42, 0.8, 0.7));
        for x in [25.05_f32, 26.15] {
            self.case(v3(0.06, 0.06, 1.1), v3(x, 0.8, -102.3), METAL, L_ACCESSIBLE)
        }
        self.sinks(v3(20.0, 0.0, -102.55), 0.0, 1.4, L_ACCESSIBLE)
    }

    /// The wall of a stall, from the floor: along Z, or along X.
    fn partition(&mut self, at: Vec3, length: f32, along_x: bool, layers: u32) {
        let yaw = if along_x { 0.0 } else { 90.0 };
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 1.0, 0.0), v3(length, 1.9, 0.05), ON_WORLD));
        let size = v3(length, 1.95, 0.05);
        self.thing("volume", size_code(size, Bulk::Stall as u64), placed_yaw(at, yaw), layers, Mesh::bulk)
    }

    /// A counter with its basins and the mirror behind it; `yaw` is where it faces.
    fn sinks(&mut self, at: Vec3, yaw: f32, length: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        let size = v3(length, 0.85, 0.55);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, 0.425, 0.0), size, ON_WORLD));
        self.thing("volume", size_code(size, Bulk::Sinks as u64), place, layers, Mesh::bulk);
        let count = (length / 1.1).floor().max(1.0) as usize;
        for i in 0..count {
            let x = (i as f32 + 0.5) * length / count as f32 - length * 0.5;
            self.thing("cuba", 0, placed_yaw(place.transform_point3(v3(x, 0.85, 0.0)), yaw), layers, Mesh::basin)
        }
        self.panel(length - 0.2, 0.9, place.transform_point3(v3(0.0, 1.55, -0.27)), MIRROR, yaw, layers)
    }

    /// Rows of tables facing a raised stage and the screen.
    pub(super) fn auditorium_props(&mut self) {
        let stage = ZONES[Z_STAGE].area;
        let middle = v3(stage.x + stage.width * 0.5, STAGE_HEIGHT * 0.5, stage.z + stage.depth * 0.5);
        self.case(v3(stage.width, STAGE_HEIGHT, stage.depth), middle, WOOD_DARK, L_AUDITORIUM);
        self.thing("telão", 0, WALL_SCREEN.place(), L_AUDITORIUM, Mesh::big_frame);
        // The lectern on the stage.
        self.bulk(v3(0.7, 1.1, 0.5), v3(17.0, 0.0, -83.0), Bulk::DarkTable, L_AUDITORIUM);
        for (row, z) in [-75.6_f32, -73.6, -71.6, -69.6].into_iter().enumerate() {
            for (side, x) in [14.0_f32, 22.0].into_iter().enumerate() {
                self.bulk(v3(6.0, 0.76, 0.55), v3(x, 0.0, z), Bulk::Table, L_AUDITORIUM);
                for i in 0..5 {
                    // Behind the last row only the glass.
                    if row < 3 && (row * 7 + side * 3 + i) % 6 != 1 {
                        let turn = ((row + i) % 3) as f32 * 11.0 - 11.0;
                        self.chair(v3(x - 2.4 + 1.2 * i as f32, 0.0, z + 0.65), turn, L_AUDITORIUM)
                    }
                }
            }
        }
        self.plant(25.8, -83.8, 1.0, L_AUDITORIUM)
    }

    /// The glass rooms: a table in each one with chairs around, and a screen on the wall between two.
    pub(super) fn glass_room_props(&mut self) {
        for i in 0..10 {
            let a = ZONES[Z_ROOM_1 + i].area;
            let west = a.x < -5.0;
            let (x, z) = (a.x + if a.width > 10.0 { 5.0 } else { 4.5 }, a.z + 4.5);
            let kind = if i % 3 == 0 { Bulk::Table } else { Bulk::DarkTable };
            self.bulk(v3(2.0, 0.76, 4.4), v3(x, 0.0, z), kind, L_OPEN);
            for (k, along) in [-1.4_f32, 0.0, 1.4].into_iter().enumerate() {
                let turn = ((i + k) % 3) as f32 * 14.0 - 14.0;
                self.chair(v3(x - 1.65, 0.0, z + along), -90.0 + turn, L_OPEN);
                self.chair(v3(x + 1.65, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
            }
            if i % 2 == 0 {
                let side = if west { -1.0 } else { 1.0 };
                // The wall between the two rooms of the row.
                let between = ZONES[Z_ROOM_1 + i + 1].area.x;
                self.thing("televisão", 0, placed_yaw(v3(between + side * 0.09, 1.5, z), side * 90.0), L_OPEN, Mesh::television);
                self.panel(1.6, 0.9, v3(between + side * 0.13, 1.5, z), SCREEN_BLANK, side * 90.0, L_OPEN)
            }
        }
        for i in 0..3 {
            let a = ZONES[Z_HALL_1 + i].area;
            let (x, z) = (a.x + 7.0, a.z + 6.5);
            // Two long tables and the aisle between them: nothing left in the middle is out of an arm's reach.
            for side in [-1.0_f32, 1.0] {
                self.bulk(v3(1.6, 0.76, 5.6), v3(x + side * 1.4, 0.0, z), Bulk::DarkTable, L_OPEN);
            }
            for (k, along) in [-2.1_f32, -0.7, 0.7, 2.1].into_iter().enumerate() {
                let turn = ((i + k) % 3) as f32 * 12.0 - 12.0;
                self.chair(v3(x - 2.65, 0.0, z + along), -90.0 + turn, L_OPEN);
                self.chair(v3(x + 2.65, 0.0, z + along + 0.2), 90.0 - turn, L_OPEN)
            }
            self.panel(2.4, 1.1, v3(a.x + 0.02, 1.5, z - 2.0), WHITEBOARD, 90.0, L_OPEN);
            self.plant(a.x + 0.6, a.z + 0.6, 1.3, L_OPEN);
            self.plant(a.x + 0.6, a.z + a.depth - 0.6, 1.0, L_OPEN)
        }
        for z in [-89.5_f32, -119.5] {
            self.light(v3(-2.0, 1.5, z), v3(0.5, 0.75, 0.85), 0.9, 4.5, L_OPEN)
        }
    }

    /// Three parts, each with its own light and colour: games and sofas to the west, the counters in the
    /// middle and the tables to the east. Planters as dividers hide whoever crouches.
    pub(super) fn canteen_props(&mut self) {
        // The only divider, between the canteen and the kitchen.
        self.thing("divisória", 160, placed_yaw(v3(-5.0, 0.0, -145.0), 90.0), L_OPEN, Mesh::planter_wall);
        self.solid(v3(-5.0, 0.7, -145.0), v3(0.34, 1.4, 16.0));
        // Games and sofas.
        for (z, yaw) in [(-150.25_f32, 0.0), (-136.25, 180.0)] {
            self.sofa(v3(-66.0, 0.0, z), yaw, 5.6, Bulk::BlackSofa, L_OPEN);
            self.solid(v3(-66.0, 0.4, z), v3(5.6, 0.8, 0.9))
        }
        self.thing("sinuca", 0, placed_yaw(v3(-61.25, 0.0, -144.75), 0.0), L_OPEN, Mesh::pool_table);
        self.solid(v3(-61.25, 0.43, -144.75), v3(3.6, 0.86, 2.0));
        for (i, (x, z)) in
            [(-55.25_f32, -149.25_f32), (-53.25, -149.25), (-55.25, -136.25), (-53.25, -136.25)].into_iter().enumerate()
        {
            self.thing("puff", i as u64 % 2, placed_yaw(v3(x, 0.0, z), 30.0 * i as f32), L_OPEN, Mesh::beanbag);
            self.solid(v3(x, 0.3, z), v3(1.2, 0.6, 1.2))
        }
        self.light(v3(-61.0, 2.6, -143.0), v3(1.0, 0.55, 0.25), 2.4, 10.0, L_OPEN);
        // The counters.
        for (size, at) in [(v3(15.6, 0.96, 0.9), v3(-42.9, 0.0, -139.5)), (v3(12.5, 0.96, 0.9), v3(-44.75, 0.0, -133.6))] {
            self.bulk(size, at, Bulk::Counter, L_OPEN)
        }
        self.bulk(v3(3.4, 0.96, 0.8), v3(-36.75, 0.0, -134.0), Bulk::Counter, L_OPEN);
        self.thing("cuba", 1, placed_yaw(v3(-36.75, 0.96, -134.0), 180.0), L_OPEN, Mesh::basin);
        for x in [-49.0_f32, -46.0] {
            self.thing("micro-ondas", 0, placed_yaw(v3(x, 0.96, -133.6), 180.0), L_OPEN, Mesh::microwave)
        }
        self.thing("talheres", 0, placed_yaw(v3(-40.0, 0.96, -139.5), 90.0), L_OPEN, Mesh::cutlery);
        self.light(v3(-42.0, 2.6, -141.0), v3(0.5, 1.0, 0.8), 2.1, 10.0, L_OPEN);
        // The tables.
        let mut i = 0;
        for x in [-26.0_f32, -20.0, -14.0, -8.0] {
            for z in [-150.0_f32, -146.5, -143.0, -139.5, -136.0] {
                // Drawn a little to the north in the two columns to the east of the last rows.
                if z == -136.0 && x > -12.0 {
                    continue;
                }
                self.lunch_table(v3(x, 0.0, z), i);
                i += 1
            }
        }
        self.light(v3(-18.0, 2.6, -144.0), v3(1.0, 0.82, 0.45), 2.2, 10.0, L_OPEN);
        self.plant(-70.9, -152.4, 1.3, L_OPEN);
        self.plant(-52.0, -133.7, 1.0, L_OPEN)
    }

    fn lunch_table(&mut self, at: Vec3, i: usize) {
        self.bulk(v3(2.8, 0.76, 1.0), at, Bulk::CafeTable, L_OPEN);
        let turn = (i % 3) as f32 * 9.0 - 9.0;
        for x in [-0.8_f32, 0.8] {
            if (i + usize::from(x > 0.0)) % 4 != 1 {
                self.chair(at.add(v3(x, 0.0, 0.85)), turn, L_OPEN)
            }
            if (i + usize::from(x > 0.0)) % 5 != 2 {
                self.chair(at.add(v3(x, 0.0, -0.85)), 180.0 - turn, L_OPEN)
            }
        }
    }

    /// Sink, counter, bread and fruit, coffee, microwaves and the little market that sells at its totem.
    pub(super) fn kitchen_props(&mut self) {
        for (i, (x, z)) in [(-2.0_f32, -151.0_f32), (3.5, -151.0), (-2.0, -147.0), (3.5, -147.0)].into_iter().enumerate() {
            self.lunch_table(v3(x, 0.0, z), i + 2)
        }
        // The long counter, the one of the sink, and the market with its back to the east wall.
        self.bulk(v3(1.0, 0.96, 9.4), v3(4.75, 0.0, -139.75), Bulk::Counter, L_OPEN);
        self.thing("comida", 0, placed_yaw(v3(4.75, 0.96, -137.2), 0.0), L_OPEN, Mesh::old_food);
        self.thing("talheres", 0, placed_yaw(v3(4.75, 0.96, -136.0), 0.0), L_OPEN, Mesh::cutlery);
        for z in [-143.0_f32, -141.0] {
            self.thing("cafeteira", 0, placed_yaw(v3(4.75, 0.96, z), -90.0), L_OPEN, Mesh::coffee_maker)
        }
        self.bulk(v3(0.8, 0.96, 4.4), v3(8.55, 0.0, -138.25), Bulk::Counter, L_OPEN);
        self.thing("cuba", 1, placed_yaw(v3(8.55, 0.96, -138.9), -90.0), L_OPEN, Mesh::basin);
        for z in [-137.6_f32, -136.8] {
            self.thing("micro-ondas", 0, placed_yaw(v3(8.6, 0.96, z), -90.0), L_OPEN, Mesh::microwave)
        }
        // Over the counter of the sink, against the east wall.
        self.thing("armário de parede", 0, placed_yaw(v3(8.95, 1.65, -138.25), -90.0), L_OPEN, Mesh::cupboards);
        self.thing("sanduicheira", 0, placed_yaw(v3(8.55, 0.96, -140.0), -90.0), L_OPEN, Mesh::sandwich_maker);
        self.shelf(v3(8.7, 0.0, -147.6), 90.0, 3.0, 90, L_OPEN);
        self.bulk(v3(1.0, 2.0, 0.76), v3(8.5, 0.0, -145.4), Bulk::Vending, L_OPEN);
        self.light(v3(7.4, 1.2, -145.4), v3(1.0, 0.55, 0.4), 1.0, 4.5, L_OPEN);
        self.thing("totem", 0, MARKET_TOTEM.place(), L_OPEN, Mesh::totem);
        self.solid(MARKET_TOTEM.at.add(v3(0.0, 0.75, 0.0)), v3(0.3, 1.5, 0.6));
        self.light(MARKET_TOTEM.point(v3(0.0, 1.4, 0.5)), v3(0.5, 0.9, 1.0), 0.7, 2.6, L_OPEN);
        self.bulk(v3(0.7, 1.8, 0.7), v3(8.55, 0.0, -134.0), Bulk::Fridge, L_OPEN);
        self.plant(-4.4, -133.6, 1.3, L_OPEN)
    }

    /// Shelves: a good place to hide.
    pub(super) fn pantry_props(&mut self) {
        for (i, x) in [-47.5_f32, -42.5, -37.5].into_iter().enumerate() {
            self.shelf(v3(x, 0.0, -128.25), 90.0, 5.4, 110 + i as u64, L_STORAGE)
        }
        for (x, z, tall) in [(-31.0_f32, -124.6, 0.9), (-50.5, -131.8, 1.0)] {
            let size = v3(0.8, tall, 0.8);
            self.bulk(size, v3(x, 0.0, z), Bulk::Carton, L_STORAGE)
        }
    }

    /// The places drawn to hide in.
    pub(super) fn hiding_marks(&mut self) {
        for (x, z, yaw) in [
            (-29.6_f32, -11.0_f32, 90.0_f32),
            (-29.6, -1.5, 90.0),
            (15.6, -29.9, -90.0),
            (15.6, -8.6, -90.0),
            (-3.0, -83.0, -90.0),
            (26.1, -69.7, -90.0),
            (16.5, -98.4, 180.0),
            (-29.6, -122.0, 90.0),
            (-29.6, -96.0, 90.0),
            (-11.0, -126.0, 90.0),
            (5.1, -108.0, -90.0),
            (-28.5, -134.0, 180.0),
            (-70.9, -134.5, 90.0),
            (-32.0, -152.0, 0.0),
            (-50.5, -126.0, 90.0),
        ] {
            let layers = Plan::zone_layers(v3(x, 0.0, z));
            self.locker(v3(x, 0.0, z), yaw, layers)
        }
        // The one of the RH is a desk.
        self.hiding_desk(v3(14.5, 0.0, -16.5), 0.0, L_HR)
    }

    pub(super) fn spare_batteries(&mut self) {
        for (x, y, z) in [
            (2.0, 1.15, -72.0),
            (-19.0, 0.77, -10.4),
            (-24.4, 1.29, -0.5),
            (-44.0, 0.97, -139.5),
            (-7.5, 0.77, -88.0),
            (-23.9, 0.77, -99.0),
            (14.0, 0.77, -75.6),
            (16.2, 0.87, -86.0),
            (-7.5, 0.77, -127.0),
            (4.75, 0.97, -135.6),
        ] {
            self.items.push(ItemSpot { item: Item::Batteries, at: v3(x, y, z), yaw: x * 40.0 })
        }
    }

    /// What fell, leaked or was left behind: nothing that anybody bumps into.
    pub fn clutter(&mut self) {
        let mut rng = Rng::seeded(2247);
        // Sheets on the floor, thicker along the corridors. They go with the floor: one mesh less for each.
        let strewn = [
            Z_CENTRE_DESKS,
            Z_WEST_DESKS,
            Z_EAST_DESKS,
            Z_MAIN_CORRIDOR,
            Z_WEST_CORRIDOR,
            Z_MIDDLE_CORRIDOR,
            Z_NORTH_WEST_CORRIDOR,
            Z_IT,
            Z_LEGAL,
            Z_HR,
            Z_RECEPTION,
            Z_CANTEEN,
            Z_HALL_1,
            Z_ROOM_1,
            Z_AUDITORIUM,
        ];
        for _ in 0..760 {
            let area = ZONES[strewn[rng.below(strewn.len())]].area;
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
        let fallen: [(f32, f32); 18] = [
            (-3.2, -22.4),
            (-8.8, -37.4),
            (2.8, -12.0),
            (7.2, -18.6),
            (7.8, -41.8),
            (7.3, -76.2),
            (-13.2, -27.4),
            (-13.8, -58.8),
            (-18.6, -36.6),
            (-24.6, -57.2),
            (15.8, -52.2),
            (-13.3, -80.0),
            (-7.8, -72.6),
            (-20.4, -137.0),
            (-58.2, -141.0),
            (7.6, -112.0),
            (-13.0, -121.0),
            (1.0, -95.4),
        ];
        for (i, (x, z)) in fallen.into_iter().enumerate() {
            let place = placed_yaw(v3(x, HEIGHT, z), [0.0, 90.0, 180.0, 270.0][i % 4]);
            self.thing("forro caído", i as u64 % 3, place, L_OPEN, Mesh::fallen_plate)
        }
        // Along the ceiling of the corridors, near the walls.
        for i in 0..16 {
            self.thing("cano", 0, placed_yaw(v3(6.35, HEIGHT - 0.2, -4.6 - 8.0 * i as f32), 90.0), L_OPEN, Mesh::pipe)
        }
        for i in 0..16 {
            self.thing("cano", 0, placed_yaw(v3(-14.6, HEIGHT - 0.2, -4.6 - 8.0 * i as f32), 90.0), L_OPEN, Mesh::pipe)
        }
    }
}
