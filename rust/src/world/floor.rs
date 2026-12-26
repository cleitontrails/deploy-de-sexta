//! The approved plan of the floor, in the numbers of `docs/mapa-aprovado.json`: what each part is, the
//! banks of desks and the doors. x grows to the east and z to the south.

use crate::prelude::*;

pub const L_IT: u32 = 4;
pub const L_LEGAL: u32 = 8;
pub const L_STORAGE: u32 = 16;
pub const L_HR: u32 = 32;
pub const L_HALL: u32 = 64;
pub const L_WOMEN: u32 = 1 << 10;
pub const L_MEN: u32 = 1 << 11;

/// A part of the floor with a name.
pub struct Zone {
    pub name: &'static str,
    pub area: Area,
    pub ground: Look,
    /// Which lights fall on it.
    pub layers: u32,
    /// Walls all around, and doors to get in.
    pub is_room: bool,
}

#[allow(clippy::too_many_arguments)]
const fn zone(
    name: &'static str,
    x: f32,
    z: f32,
    width: f32,
    depth: f32,
    ground: Look,
    layers: u32,
    is_room: bool,
) -> Zone {
    Zone { name, area: Area { x, z, width, depth }, ground, layers, is_room }
}

/// Each name is only here once: it is how the game tells the player where something is. The approved
/// plan only says "Corredor", "Área de trabalho" and "Sala de vidro" for several of them.
/// The servers come before the reception, which goes around them.
pub const ZONES: [Zone; 25] = [
    zone("MESAS LESTE", -12.0, -48.0, 18.0, 48.0, CARPET, L_OPEN, false),
    zone("MESAS OESTE", -33.0, -48.0, 18.0, 24.5, CARPET, L_OPEN, false),
    zone("CORREDOR PRINCIPAL", 6.0, -95.0, 3.0, 95.0, PLANKS, L_OPEN, false),
    zone("CORREDOR DAS MESAS", -15.0, -48.0, 3.0, 48.0, PLANKS, L_OPEN, false),
    zone("CORREDOR DO MEIO", -32.0, -68.0, 38.0, 3.0, PLANKS, L_OPEN, false),
    zone("CORREDOR DAS SALAS", -17.0, -95.0, 3.0, 27.0, PLANKS, L_OPEN, false),
    zone("SALA DA TI", -33.0, -23.5, 18.0, 14.0, CARPET, L_IT, false),
    zone("JURÍDICO", -33.0, -9.5, 18.0, 9.0, DARK_PARQUET, L_LEGAL, true),
    zone("DEPÓSITO", 9.0, -41.0, 7.0, 7.5, CONCRETE, L_STORAGE, true),
    zone("RH", 9.0, -33.5, 7.0, 9.0, CARPET, L_HR, true),
    zone("HALL DO ELEVADOR", 9.0, -24.5, 7.0, 8.5, PLANKS, L_HALL, true),
    zone("BANHEIRO FEMININO", 9.0, -16.0, 7.0, 8.0, TILES, L_WOMEN, true),
    zone("BANHEIRO MASCULINO", 9.0, -8.0, 7.0, 8.0, TILES, L_MEN, true),
    zone("SERVIDORES", -15.0, -65.0, 12.5, 6.5, TILES, L_SERVERS, true),
    zone("RECEPÇÃO", -15.0, -65.0, 21.0, 17.0, PARQUET, L_OPEN, false),
    zone("COPA", -32.0, -110.5, 34.5, 15.5, TILES, L_OPEN, false),
    zone("COZINHA", 2.5, -110.5, 6.5, 15.5, TILES, L_OPEN, false),
    zone("TREINAMENTO", -32.0, -95.0, 15.0, 13.5, CARPET, L_OPEN, true),
    zone("REUNIÃO GRANDE", -32.0, -81.5, 15.0, 13.5, CARPET, L_OPEN, true),
    zone("SALA 1", -14.0, -95.0, 10.0, 9.0, CARPET, L_OPEN, true),
    zone("SALA 2", -4.0, -95.0, 10.0, 9.0, CARPET, L_OPEN, true),
    zone("SALA 3", -14.0, -86.0, 10.0, 9.0, CARPET, L_OPEN, true),
    zone("SALA 4", -4.0, -86.0, 10.0, 9.0, CARPET, L_OPEN, true),
    zone("SALA 5", -14.0, -77.0, 10.0, 9.0, CARPET, L_OPEN, true),
    zone("SALA 6", -4.0, -77.0, 10.0, 9.0, CARPET, L_OPEN, true),
];

// The places of `ZONES` that the code calls by name.
pub const Z_EAST_DESKS: usize = 0;
pub const Z_WEST_DESKS: usize = 1;
pub const Z_MAIN_CORRIDOR: usize = 2;
pub const Z_DESKS_CORRIDOR: usize = 3;
pub const Z_MIDDLE_CORRIDOR: usize = 4;
pub const Z_ROOMS_CORRIDOR: usize = 5;
pub const Z_IT: usize = 6;
pub const Z_LEGAL: usize = 7;
pub const Z_STORAGE: usize = 8;
pub const Z_HR: usize = 9;
pub const Z_HALL: usize = 10;
pub const Z_WOMEN: usize = 11;
pub const Z_MEN: usize = 12;
pub const Z_SERVERS: usize = 13;
pub const Z_RECEPTION: usize = 14;
pub const Z_CANTEEN: usize = 15;
pub const Z_KITCHEN: usize = 16;
pub const Z_TRAINING: usize = 17;
pub const Z_MEETING: usize = 18;
pub const Z_ROOM_1: usize = 19;
pub const Z_ROOM_2: usize = 20;
pub const Z_ROOM_3: usize = 21;
pub const Z_ROOM_4: usize = 22;
pub const Z_ROOM_5: usize = 23;
pub const Z_ROOM_6: usize = 24;

/// Of `ZONES`: the small glass rooms are from this one on.
pub const SMALL_ROOMS: usize = Z_ROOM_1;

pub fn zone_of(at: Vec3) -> Option<usize> {
    ZONES.iter().position(|z| z.area.holds(at))
}

/// Which lights fall on a zone.
pub fn layers_of(zone: usize) -> u32 {
    ZONES[zone].layers
}

const SHORT_WORDS: [&str; 5] = ["DA", "DAS", "DE", "DO", "E"];

/// The name of a zone as it is written in a sentence.
pub fn place_name(zone: usize) -> String {
    let word = |w: &str| match w {
        "TI" | "RH" => w.to_string(),
        _ if SHORT_WORDS.contains(&w) => w.to_lowercase(),
        _ => capital(&w.to_lowercase()),
    };
    ZONES[zone].name.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

/// Where somebody is. Outside of the zones there are only the stairs and the elevator.
pub fn where_is(at: Vec3) -> String {
    match zone_of(at) {
        Some(zone) => place_name(zone),
        None if flat_distance(at, ELEVATOR_AT) < flat_distance(at, EXIT_AT) => "Elevador".to_string(),
        None => "Escada".to_string(),
    }
}

const fn inside(zone: usize) -> Area {
    let a = ZONES[zone].area;
    Area { x: a.x + 0.1, z: a.z + 0.1, width: a.width - 0.2, depth: a.depth - 0.2 }
}

// What is left of the rooms inside their walls.
pub const STORAGE: Area = inside(Z_STORAGE);
pub const HR: Area = inside(Z_HR);
pub const HALL: Area = inside(Z_HALL);
pub const WOMEN: Area = inside(Z_WOMEN);
pub const MEN: Area = inside(Z_MEN);
pub const SERVERS: Area = inside(Z_SERVERS);
pub const STAIRS: Area = Area { x: -18.2, z: -54.9, width: 3.0, depth: 2.8 };
pub const CABIN: Area = Area { x: 16.2, z: -21.0, width: 2.0, depth: 2.0 };

pub const START_AT: Vec3 = Vec3 { x: -3.0, y: 0.0, z: -27.0 };
/// The door to the stairs, in the west wall of the reception; its front is the inside of the building.
pub const EXIT: Stand = Stand { at: Vec3 { x: -15.1, y: 0.0, z: -53.5 }, yaw: 90.0 };
pub const EXIT_AT: Vec3 = EXIT.at;
/// In the east wall of its hall.
pub const ELEVATOR: Stand = Stand { at: Vec3 { x: 16.05, y: 0.0, z: -20.0 }, yaw: -90.0 };
pub const ELEVATOR_AT: Vec3 = ELEVATOR.at;
pub const MANAGER_ENTRY: Vec3 = Vec3 { x: 17.15, y: 0.0, z: -20.0 };
/// Coming out of the elevator, to the west.
pub const MANAGER_YAW: f32 = std::f32::consts::FRAC_PI_2;

// --- Desks
pub const BANK_LENGTH: f32 = 6.5;
/// Desks on each side of a bank; what is left of its length is a planter.
pub const DESKS_PER_SIDE: usize = 4;

/// The north-west corner of each bank: the open floor to the east, the one to the west, the IT room and
/// the legal department.
pub const BANKS: [(f32, f32); 32] = [
    (-10.5, -42.5),
    (-2.0, -42.5),
    (-10.5, -38.0),
    (-2.0, -38.0),
    (-10.5, -34.0),
    (-2.0, -34.0),
    (-10.5, -30.0),
    (-2.0, -30.0),
    (-10.5, -26.0),
    (-2.0, -26.0),
    (-10.5, -22.0),
    (-2.0, -22.0),
    (-10.5, -18.0),
    (-2.0, -18.0),
    (-10.5, -14.0),
    (-2.0, -14.0),
    (-10.5, -5.0),
    (-2.0, -5.0),
    (-31.5, -42.5),
    (-22.9, -42.5),
    (-31.5, -38.0),
    (-22.9, -38.0),
    (-31.5, -34.0),
    (-22.9, -34.0),
    (-31.5, -30.0),
    (-22.9, -30.0),
    (-31.5, -20.5),
    (-22.9, -20.5),
    (-31.5, -14.0),
    (-22.9, -14.0),
    (-31.5, -6.0),
    (-22.9, -6.0),
];

/// A place at a desk, counted from the west; side 1 has the chair to the south, side -1 to the north.
#[derive(Clone, Copy, PartialEq)]
pub struct Slot {
    pub bank: usize,
    pub desk: usize,
    pub side: i32,
}

pub const fn slot(bank: usize, desk: usize, side: i32) -> Slot {
    Slot { bank, desk, side }
}

/// The light in which the desks of a bank stand.
pub fn bank_layer(bank: usize) -> u32 {
    match bank {
        0..26 => L_OPEN,
        26..30 => L_IT,
        _ => L_LEGAL,
    }
}

/// Where the first desk begins: the planters are at the outer ends of each pair.
pub fn first_desk_x(bank: usize) -> f32 {
    let x = BANKS[bank].0;
    if x == -10.5 || x == -22.9 { x + BANK_LENGTH - DESK_WIDTH * DESKS_PER_SIDE as f32 } else { x }
}

pub fn slot_place(s: Slot) -> Transform {
    let side = s.side as f32;
    placed_yaw(
        v3(first_desk_x(s.bank) + DESK_WIDTH * ((s.desk as f32) + 0.5), 0.0, BANKS[s.bank].1 + 1.0 + side * DESK_DEPTH * 0.5),
        if s.side > 0 { 0.0 } else { 180.0 },
    )
}

// --- Doors
// Of `DOORS`.
pub const D_STORAGE: usize = 0;
pub const D_STORAGE_HR: usize = 1;
pub const D_HR: usize = 2;
pub const D_HR_HALL: usize = 3;
pub const D_HALL: usize = 4;
pub const D_RECEPTION: usize = 5;
pub const D_LEGAL: usize = 6;
pub const D_SERVERS: usize = 7;
pub const D_WOMEN: usize = 8;
pub const D_MEN: usize = 9;
pub const D_ROOM_6: usize = 10;
pub const D_ROOM_4: usize = 11;
pub const D_ROOM_2: usize = 12;
pub const D_ROOM_5: usize = 13;
pub const D_ROOM_3: usize = 14;
pub const D_ROOM_1: usize = 15;
pub const D_MEETING: usize = 16;
pub const D_TRAINING: usize = 17;

/// Where it is, whether its wall runs along Z, the side to which it opens and whether it starts open.
pub const DOORS: [(f32, f32, bool, f32, bool); 18] = [
    (9.0, -37.5, true, 1.0, false),
    (13.5, -33.5, false, 1.0, true),
    (9.0, -29.0, true, 1.0, false),
    (14.5, -24.5, false, 1.0, true),
    (9.0, -20.0, true, 1.0, false),
    (-13.5, -48.5, false, -1.0, false),
    (-15.0, -4.5, true, -1.0, false),
    (-5.5, -58.5, false, -1.0, false),
    (9.0, -12.0, true, 1.0, false),
    (9.0, -4.0, true, 1.0, false),
    (6.0, -72.5, true, -1.0, false),
    (6.0, -81.5, true, -1.0, false),
    (6.0, -90.5, true, -1.0, false),
    (-14.0, -72.5, true, 1.0, false),
    (-14.0, -81.5, true, 1.0, false),
    (-14.0, -90.5, true, 1.0, false),
    (-17.0, -74.5, true, -1.0, false),
    (-17.0, -88.5, true, -1.0, false),
];

/// The way into the IT room, which the plan draws without a door.
pub const IT_OPENING: Gap = opening(-12.0, 2.4);

/// The doors in a wall, in order.
fn doors_in(vertical: bool, line: f32, from: f32, to: f32) -> Vec<Gap> {
    let mut all: Vec<Gap> = Vec::new();
    for (i, d) in DOORS.iter().enumerate() {
        let (across, along) = if d.2 { (d.0, d.1) } else { (d.1, d.0) };
        if d.2 == vertical && across == line && along > from && along < to {
            all.push(door(along, i))
        }
    }
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    all
}

impl Plan {
    /// Floors, ceilings, walls and glass.
    pub fn shell(&mut self) {
        for (i, z) in ZONES.iter().enumerate() {
            // The reception without the servers.
            if i == Z_RECEPTION {
                self.floor(Area { x: -15.0, z: -58.5, width: 21.0, depth: 10.5 }, z.ground, z.layers);
                self.floor(Area { x: -2.5, z: -65.0, width: 8.5, depth: 6.5 }, z.ground, z.layers)
            } else if i != Z_STORAGE && i != Z_HR && i != Z_HALL && i != Z_WOMEN && i != Z_MEN {
                // The rooms with walls of their own lay their floors with them.
                self.floor(z.area, z.ground, z.layers)
            }
        }
        self.outer_walls();
        self.inner_walls();
        self.glass_walls();
        // The rooms with walls of their own.
        let gap_of = |side: Side, i: usize| {
            let along = if DOORS[i].2 { DOORS[i].1 } else { DOORS[i].0 };
            Hole { side, middle: along, width: DOOR_WIDTH }
        };
        self.room(STORAGE, L_STORAGE, CONCRETE, CONCRETE, &[gap_of(Side::West, D_STORAGE), gap_of(Side::South, D_STORAGE_HR)]);
        self.room(HR, L_HR, WALL_OFFICE, CARPET, &[gap_of(Side::West, D_HR), gap_of(Side::North, D_STORAGE_HR), gap_of(Side::South, D_HR_HALL)]);
        let elevator = Hole { side: Side::East, middle: ELEVATOR_AT.z, width: 1.4 };
        self.room(HALL, L_HALL, WALL_WHITE, PLANKS, &[gap_of(Side::West, D_HALL), gap_of(Side::North, D_HR_HALL), elevator]);
        self.room(WOMEN, L_WOMEN, TILE_WALL, TILES, &[gap_of(Side::West, D_WOMEN)]);
        self.room(MEN, L_MEN, TILE_WALL, TILES, &[gap_of(Side::West, D_MEN)]);
        let out = Hole { side: Side::East, middle: EXIT_AT.z, width: DOOR_WIDTH };
        self.room(STAIRS, L_STAIRS, CONCRETE, CONCRETE, &[out]);
        self.room(CABIN, L_CABIN, METAL, METAL, &[Hole { side: Side::West, ..elevator }]);
        for (at, yaw, half, layers) in [(EXIT_AT, EXIT.yaw, 60, L_STAIRS), (ELEVATOR_AT, ELEVATOR.yaw, 70, L_HALL | L_CABIN)] {
            self.thing("batente de aço", half, placed_yaw(at, yaw), layers | L_OPEN, Mesh::steel_frame)
        }
        let way_in = placed_yaw(v3(-15.0, 0.0, -12.0), 90.0);
        self.thing("batente de aço", 120, way_in, L_OPEN | L_IT, Mesh::steel_frame);
        for (x, z, vertical, to, starts_open) in DOORS {
            let place = placed_yaw(v3(x, 0.0, z), if vertical { 90.0 } else { 0.0 });
            let layers = [0.6, -0.6].map(|off| zone_of(place.transform_point3(v3(0.0, 0.0, off))).map_or(L_OPEN, layers_of));
            let is_glass = self.glass_doors.contains(&self.doors.len());
            self.thing("batente", u64::from(is_glass), place, layers[0] | layers[1], Mesh::door_frame);
            self.doors.push(DoorSpot {
                at: v3(x, 0.0, z),
                yaw: if vertical { 90.0 } else { 0.0 },
                open_degrees: -96.0 * to,
                starts_open,
                is_glass,
            })
        }
    }

    /// A floor and its ceiling, in pieces, because each chunk has a limit of lights.
    fn floor(&mut self, area: Area, ground: Look, layers: u32) {
        let columns = (area.width / 9.0).ceil();
        let rows = (area.depth / 9.0).ceil();
        for row in 0..rows as usize {
            for column in 0..columns as usize {
                let piece = Area {
                    x: area.x + area.width / columns * column as f32,
                    z: area.z + area.depth / rows * row as f32,
                    width: area.width / columns,
                    depth: area.depth / rows,
                };
                self.slab(piece, 0.0, ground, layers, false);
                self.slab(piece, HEIGHT, CEILING, layers, true)
            }
        }
    }

    fn outer_walls(&mut self) {
        let mut wall = |vertical, line, from, to, look, layers| {
            self.wall(WallRun { vertical, line, from, to, bottom: 0.0, top: HEIGHT }, look, layers)
        };
        // West, from the south to the north.
        wall(true, -33.05, -9.4, -0.5, NIGHT_WINDOW, L_LEGAL);
        wall(true, -33.05, -23.5, -9.4, NIGHT_WINDOW, L_IT);
        wall(true, -33.05, -48.0, -23.5, NIGHT_WINDOW, L_OPEN);
        wall(false, -48.05, -33.0, -15.0, WALL_WHITE, L_OPEN);
        wall(false, -64.95, -32.0, -15.0, WALL_WHITE, L_OPEN);
        wall(true, -32.05, -95.0, -65.0, WALL_WHITE, L_OPEN);
        wall(true, -32.05, -110.5, -95.0, NIGHT_WINDOW, L_OPEN);
        wall(false, -110.55, -32.0, 2.5, NIGHT_WINDOW, L_OPEN);
        wall(false, -110.55, 2.5, 9.0, TILE_WALL, L_OPEN);
        wall(false, -0.45, -33.0, -15.0, PANELLING, L_LEGAL);
        wall(false, 0.05, -15.0, 9.0, WALL_WHITE, L_OPEN);
        wall(true, 8.95, -110.5, -95.0, TILE_WALL, L_OPEN);
        let exit = [Gap { from: EXIT_AT.z - DOOR_WIDTH * 0.5, to: EXIT_AT.z + DOOR_WIDTH * 0.5, door: None }];
        self.pierced(true, -15.05, -65.0, -48.0, &exit, WALL_WHITE, L_OPEN)
    }

    /// Each side of a wall is a leaf of its own, in the light of its room.
    fn inner_walls(&mut self) {
        let east = doors_in(true, 9.0, -48.0, 0.0);
        self.pierced(true, 8.95, -95.0, 0.0, &east, WALL_WHITE, L_OPEN);
        self.hide(true, 9.0, -110.5, 0.0, east);
        for i in [D_STORAGE_HR, D_HR_HALL] {
            let (x, z) = (DOORS[i].0, DOORS[i].1);
            self.hide(false, z, 9.0, 16.0, vec![door(x, i)])
        }
        for z in [-16.0, -8.0] {
            self.hide(false, z, 9.0, 16.0, vec![])
        }
        // The servers, seen from around them.
        let south = doors_in(false, -58.5, -15.0, -2.5);
        self.pierced(false, -65.05, -15.0, -2.4, &[], WALL_WHITE, L_OPEN);
        self.pierced(false, -58.45, -15.0, -2.4, &south, WALL_WHITE, L_OPEN);
        self.pierced(true, -2.45, -65.1, -58.4, &[], WALL_WHITE, L_OPEN);
        self.pierced(false, -64.95, -14.9, -2.6, &[], CONCRETE, L_SERVERS);
        self.pierced(false, -58.55, -14.9, -2.6, &south, CONCRETE, L_SERVERS);
        self.pierced(true, -2.55, -65.0, -58.5, &[], CONCRETE, L_SERVERS);
        self.pierced(true, -14.95, -65.0, -58.5, &[], CONCRETE, L_SERVERS);
        self.hide(false, -65.0, -32.0, -2.5, vec![]);
        self.hide(false, -58.5, -15.0, -2.5, south);
        self.hide(true, -2.5, -65.0, -58.5, vec![]);
        // The IT room and the legal department.
        self.pierced(false, -23.55, -33.0, -14.95, &[], WALL_WHITE, L_OPEN);
        self.pierced(false, -23.45, -33.0, -14.95, &[], WALL_MEETING, L_IT);
        self.hide(false, -23.5, -33.0, -15.0, vec![]);
        // In the middle of the wall: along its face, it would hide the wall itself from who is in the room.
        self.hide(false, -48.05, -33.0, -15.0, vec![]);
        self.pierced(true, -14.95, -14.5, -9.5, &[IT_OPENING], WALL_WHITE, L_OPEN);
        self.pierced(true, -15.05, -14.5, -9.5, &[IT_OPENING], WALL_MEETING, L_IT);
        self.pierced(true, -14.95, -3.0, 0.0, &[], WALL_WHITE, L_OPEN);
        self.pierced(true, -15.05, -3.0, -0.5, &[], PANELLING, L_LEGAL);
    }

    fn glass_walls(&mut self) {
        let mut pane = |vertical, line, from, to, layers| {
            let gaps = doors_in(vertical, line, from, to);
            self.glass_doors.extend(gaps.iter().filter_map(|gap| gap.door));
            self.pierced(vertical, line, from, to, &gaps, GLASS, layers)
        };
        // The three rows of small rooms.
        for x in [-14.0, -4.0, 6.0] {
            pane(true, x, -95.0, -68.0, L_OPEN)
        }
        for z in [-95.0, -86.0, -77.0, -68.0] {
            pane(false, z, -14.0, 6.0, L_OPEN)
        }
        // The two large ones.
        pane(true, -17.0, -95.0, -68.0, L_OPEN);
        for z in [-95.0, -81.5, -68.0] {
            pane(false, z, -32.0, -17.0, L_OPEN)
        }
        pane(false, -48.5, -15.0, 6.0, L_OPEN);
        pane(true, -15.0, -23.4, -14.5, L_IT);
        pane(false, -9.5, -33.0, -15.0, L_IT | L_LEGAL);
        pane(true, -15.0, -9.5, -3.0, L_LEGAL)
    }
}
