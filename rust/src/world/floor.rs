//! The approved plan of the floor, in the numbers of `docs/mapa-aprovado.json`: what each part is, the
//! islands of desks, the doors and the walls. x grows to the east and z to the south.

use crate::prelude::*;

pub const L_IT: u32 = 4;
pub const L_LEGAL: u32 = 8;
pub const L_STORAGE: u32 = 16;
pub const L_HR: u32 = 32;
pub const L_ACCESSIBLE: u32 = 64;
pub const L_WOMEN: u32 = 1 << 10;
pub const L_MEN: u32 = 1 << 11;
pub const L_AUDITORIUM: u32 = 1 << 12;

/// A part of the floor with a name.
pub struct Zone {
    pub name: &'static str,
    pub area: Area,
    pub ground: Look,
    /// Which lights fall on it.
    pub layers: u32,
    /// How its solid walls look from inside.
    pub wall: Look,
    /// Walls all around, and doors to get in.
    /// Read by the Bevy version, for the transition of the doors.
    #[allow(dead_code)]
    pub is_room: bool,
}

const fn zone(
    name: &'static str,
    (x, z, width, depth): (f32, f32, f32, f32),
    ground: Look,
    layers: u32,
    wall: Look,
    is_room: bool,
) -> Zone {
    Zone { name, area: Area { x, z, width, depth }, ground, layers, wall, is_room }
}

/// Each name is only here once: it is how the game tells the player where something is, on the phone and
/// in the objectives. None of them is written anywhere on the floor.
/// The ones inside another come before it: the servers and the elevator before the reception, the stage
/// before the auditorium.
pub const ZONES: [Zone; 41] = [
    zone("MESAS DO CENTRO", (-12.0, -68.0, 18.0, 68.0), CARPET, L_OPEN, WALL_WHITE, false),
    zone("MESAS OESTE", (-30.0, -68.0, 15.0, 45.0), CARPET, L_OPEN, WALL_WHITE, false),
    zone("MESAS LESTE", (9.0, -68.0, 18.0, 37.5), CARPET, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR PRINCIPAL", (6.0, -133.0, 3.0, 133.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR OESTE", (-15.0, -68.0, 3.0, 68.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR DO MEIO", (-12.0, -97.0, 18.0, 3.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("SALA DA TI", (-30.0, -23.0, 15.0, 13.5), CARPET, L_IT, WALL_MEETING, false),
    zone("JURÍDICO", (-30.0, -9.5, 15.0, 9.5), DARK_PARQUET, L_LEGAL, PANELLING, true),
    zone("DEPÓSITO", (9.0, -30.5, 7.0, 4.5), CONCRETE, L_STORAGE, CONCRETE, true),
    zone("RH", (9.0, -26.0, 7.0, 11.0), CARPET, L_HR, WALL_OFFICE, true),
    zone("ARMÁRIOS DO MEIO", (9.0, -15.0, 7.0, 2.0), CONCRETE, L_OPEN, WALL_WHITE, false),
    zone("BANHEIRO FEMININO", (9.0, -13.0, 7.0, 5.5), TILES, L_WOMEN, TILE_WALL, true),
    zone("BANHEIRO MASCULINO", (9.0, -7.5, 7.0, 5.5), TILES, L_MEN, TILE_WALL, true),
    zone("ARMÁRIOS DO SUL", (9.0, -2.0, 7.0, 2.0), CONCRETE, L_OPEN, WALL_WHITE, false),
    zone("SERVIDORES", (-12.0, -85.0, 9.5, 4.5), TILES, L_SERVERS, CONCRETE, true),
    zone("ELEVADOR", (-12.0, -78.0, 3.5, 4.0), METAL, L_CABIN, METAL, false),
    zone("RECEPÇÃO", (-15.0, -85.0, 21.0, 17.0), PARQUET, L_OPEN, WALL_WHITE, false),
    zone("ESCADA", (-19.0, -78.0, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, false),
    zone("PALANQUE", (12.0, -84.0, 12.0, 3.5), DARK_PARQUET, L_AUDITORIUM, WALL_MEETING, false),
    zone("AUDITÓRIO", (9.0, -85.0, 18.0, 17.0), CARPET, L_AUDITORIUM, WALL_MEETING, true),
    zone("ÁREA ABERTA", (9.0, -103.0, 3.0, 18.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("BANHEIRO FEMININO NORTE", (12.0, -91.5, 15.0, 6.5), TILES, L_WOMEN, TILE_WALL, true),
    zone("BANHEIRO MASCULINO NORTE", (12.0, -98.0, 15.0, 6.5), TILES, L_MEN, TILE_WALL, true),
    zone("BANHEIRO ACESSÍVEL", (12.0, -103.0, 15.0, 5.0), TILES, L_ACCESSIBLE, TILE_WALL, true),
    zone("COPA", (-71.5, -153.0, 66.5, 20.0), TILES, L_OPEN, WALL_WHITE, false),
    zone("COZINHA", (-5.0, -153.0, 14.0, 20.0), TILES, L_OPEN, TILE_WALL, false),
    zone("DESPENSA", (-51.0, -133.0, 21.0, 9.0), CONCRETE, L_STORAGE, CONCRETE, true),
    zone("SALA GRANDE 1", (-30.0, -107.0, 14.0, 13.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA GRANDE 2", (-30.0, -120.0, 14.0, 13.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA GRANDE 3", (-30.0, -133.0, 14.0, 13.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 1", (-15.0, -94.0, 10.5, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 2", (-4.5, -94.0, 10.5, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 3", (-12.0, -106.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 4", (-3.0, -106.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 5", (-12.0, -115.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 6", (-3.0, -115.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 7", (-12.0, -124.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 8", (-3.0, -124.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 9", (-12.0, -133.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 10", (-3.0, -133.0, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("CORREDOR NOROESTE", (-16.0, -133.0, 4.0, 39.0), PLANKS, L_OPEN, WALL_WHITE, false),
];

// The places of `ZONES` that the code calls by name.
/// The zones by their numbers. The small rooms come first, so that room 6 is number 6.
pub const ORDER: [usize; ZONES.len()] = [
    30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 27, 28, 29, 6, 7, 8, 9, 14, 16, 17, 15, 19, 18, 20, 21, 22, 23, 24, 25, 26, 0, 1, 2,
    3, 4, 5, 10, 11, 12, 13, 40,
];

/// The number of each zone, on the map of the phone and painted by the doors of the glass rooms.
pub fn zone_number(zone: usize) -> usize {
    ORDER.iter().position(|z| *z == zone).unwrap_or(0) + 1
}

pub const Z_CENTRE_DESKS: usize = 0;
pub const Z_WEST_DESKS: usize = 1;
pub const Z_EAST_DESKS: usize = 2;
pub const Z_MAIN_CORRIDOR: usize = 3;
pub const Z_WEST_CORRIDOR: usize = 4;
pub const Z_MIDDLE_CORRIDOR: usize = 5;
/// The west corridor north of the glass rooms, wider than the one to the south.
pub const Z_NORTH_WEST_CORRIDOR: usize = 40;
pub const Z_IT: usize = 6;
pub const Z_LEGAL: usize = 7;
#[allow(dead_code)]
pub const Z_STORAGE: usize = 8;
pub const Z_HR: usize = 9;
pub const Z_LOCKERS_NORTH: usize = 10;
pub const Z_WOMEN: usize = 11;
pub const Z_MEN: usize = 12;
pub const Z_LOCKERS_SOUTH: usize = 13;
pub const Z_SERVERS: usize = 14;
pub const Z_ELEVATOR: usize = 15;
pub const Z_RECEPTION: usize = 16;
pub const Z_STAIRS: usize = 17;
pub const Z_STAGE: usize = 18;
pub const Z_AUDITORIUM: usize = 19;
pub const Z_FOYER: usize = 20;
pub const Z_WOMEN_NORTH: usize = 21;
pub const Z_MEN_NORTH: usize = 22;
#[allow(dead_code)]
pub const Z_ACCESSIBLE: usize = 23;
pub const Z_CANTEEN: usize = 24;
pub const Z_KITCHEN: usize = 25;
#[allow(dead_code)]
pub const Z_PANTRY: usize = 26;
pub const Z_HALL_1: usize = 27;
#[allow(dead_code)]
pub const Z_HALL_2: usize = 28;
#[allow(dead_code)]
pub const Z_HALL_3: usize = 29;
pub const Z_ROOM_1: usize = 30;
#[allow(dead_code)]
pub const Z_ROOM_2: usize = 31;
#[allow(dead_code)]
pub const Z_ROOM_3: usize = 32;
#[allow(dead_code)]
pub const Z_ROOM_4: usize = 33;
#[allow(dead_code)]
pub const Z_ROOM_5: usize = 34;
#[allow(dead_code)]
pub const Z_ROOM_6: usize = 35;
#[allow(dead_code)]
pub const Z_ROOM_7: usize = 36;
#[allow(dead_code)]
pub const Z_ROOM_8: usize = 37;
#[allow(dead_code)]
pub const Z_ROOM_9: usize = 38;
#[allow(dead_code)]
pub const Z_ROOM_10: usize = 39;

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

/// The name of a zone as it is written in a sentence. The glass rooms go by the number at their doors.
pub fn place_name(zone: usize) -> String {
    if (Z_HALL_1..Z_ROOM_1 + 10).contains(&zone) {
        return format!("Sala {}", zone_number(zone));
    }
    let word = |w: &str| match w {
        "TI" | "RH" => w.to_string(),
        _ if SHORT_WORDS.contains(&w) => w.to_lowercase(),
        _ => capital(&w.to_lowercase()),
    };
    ZONES[zone].name.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

/// Where somebody is; outside of the zones there is only a doorway.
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
pub const WOMEN: Area = inside(Z_WOMEN);
pub const MEN: Area = inside(Z_MEN);
pub const SERVERS: Area = inside(Z_SERVERS);

/// The corridor beside the mark of the start, which falls on the chairs.
pub const START_AT: Vec3 = Vec3 { x: -3.0, y: 0.0, z: -25.5 };
/// The door to the stairs, west of the reception; its front is the inside of the building.
pub const EXIT: Stand = Stand { at: Vec3 { x: -15.0, y: 0.0, z: -74.5 }, yaw: 90.0 };
pub const EXIT_AT: Vec3 = EXIT.at;
/// In the east face of its block, facing the reception.
pub const ELEVATOR: Stand = Stand { at: Vec3 { x: -8.5, y: 0.0, z: -76.0 }, yaw: 90.0 };
pub const ELEVATOR_AT: Vec3 = ELEVATOR.at;
pub const MANAGER_ENTRY: Vec3 = Vec3 { x: -9.9, y: 0.0, z: -76.0 };
/// Coming out of the elevator, to the east.
pub const MANAGER_YAW: f32 = -std::f32::consts::FRAC_PI_2;
/// The height of the stage: only drawn, and under the feet of whoever walks on it.
pub const STAGE_HEIGHT: f32 = 0.18;

/// How much higher than the floor whoever stands there shows.
pub fn step_at(at: Vec3) -> f32 {
    if ZONES[Z_STAGE].area.holds(at) { STAGE_HEIGHT } else { 0.0 }
}

// --- Desks
/// What each desk of an island takes along it; what is left of it has a chest of drawers.
pub const DESK_SPAN: f32 = 2.5;
/// Of an island with two rows, from its north edge to where their backs meet.
const BACKS: f32 = 1.5;

/// A group of desks: its north-west corner as drawn, how many along it and in how many rows. With one
/// row, the chairs are to the south.
pub struct Island {
    pub x: f32,
    pub z: f32,
    pub desks: usize,
    pub rows: usize,
}

const fn island(x: f32, z: f32, desks: usize, rows: usize) -> Island {
    Island { x, z, desks, rows }
}

impl Island {
    /// The line between the backs of the two rows.
    pub fn middle(&self) -> f32 {
        self.z + if self.rows == 2 { BACKS } else { DESK_DEPTH * 0.5 }
    }

    pub fn length(&self) -> f32 {
        DESK_SPAN * self.desks as f32
    }

    pub fn sides(&self) -> &'static [i32] {
        if self.rows == 2 { &[1, -1] } else { &[1] }
    }
}

/// The open floor in the middle, to the east and to the west, the IT room and the legal department.
pub const ISLANDS: [Island; 41] = [
    island(-10.5, -4.5, 6, 2),
    island(-10.5, -9.5, 6, 2),
    island(-10.5, -14.5, 6, 2),
    island(-10.5, -19.5, 6, 2),
    island(-10.5, -24.5, 6, 2),
    island(-10.5, -29.5, 6, 2),
    island(-10.5, -34.5, 6, 2),
    island(-10.5, -39.5, 6, 2),
    island(-10.5, -44.5, 6, 2),
    island(-10.5, -49.5, 6, 2),
    island(-10.5, -54.5, 6, 2),
    island(-10.5, -59.5, 6, 2),
    island(-10.5, -64.5, 6, 2),
    island(10.5, -34.5, 6, 2),
    island(10.5, -39.5, 6, 2),
    island(10.5, -44.5, 6, 2),
    island(10.5, -49.5, 6, 2),
    island(10.5, -54.5, 6, 2),
    island(10.5, -59.5, 6, 2),
    island(10.5, -64.5, 6, 2),
    island(-28.5, -29.5, 2, 2),
    island(-21.5, -29.5, 2, 2),
    island(-28.5, -34.5, 2, 2),
    island(-21.5, -34.5, 2, 2),
    island(-28.5, -39.5, 2, 2),
    island(-21.5, -39.5, 2, 2),
    island(-28.5, -44.5, 2, 2),
    island(-21.5, -44.5, 2, 2),
    island(-28.5, -49.5, 2, 2),
    island(-21.5, -49.5, 2, 2),
    island(-28.5, -54.5, 2, 2),
    island(-21.5, -54.5, 2, 2),
    island(-28.5, -59.5, 2, 2),
    island(-21.5, -59.5, 2, 2),
    island(-28.5, -64.5, 2, 2),
    island(-21.5, -64.5, 2, 2),
    island(-27.5, -14.5, 4, 2),
    island(-28.5, -19.5, 3, 2),
    island(-19.0, -19.5, 1, 1),
    island(-28.5, -6.5, 2, 2),
    island(-21.5, -6.5, 2, 2),
];
/// Of `ISLANDS`: where the ones of the IT room and of the legal department begin.
pub const IT_ISLANDS: usize = 36;
pub const LEGAL_ISLANDS: usize = 39;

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

/// The light in which the desks of an island stand.
pub fn bank_layer(bank: usize) -> u32 {
    match bank {
        0..IT_ISLANDS => L_OPEN,
        IT_ISLANDS..LEGAL_ISLANDS => L_IT,
        _ => L_LEGAL,
    }
}

pub fn slot_place(s: Slot) -> Transform {
    let side = s.side as f32;
    let island = &ISLANDS[s.bank];
    placed_yaw(
        v3(island.x + DESK_SPAN * ((s.desk as f32) + 0.5), 0.0, island.middle() + side * DESK_DEPTH * 0.5),
        if s.side > 0 { 0.0 } else { 180.0 },
    )
}

// --- Doors
// Of `DOORS`.
#[allow(dead_code)]
pub const D_LEGAL: usize = 0;
#[allow(dead_code)]
pub const D_STORAGE: usize = 1;
#[allow(dead_code)]
pub const D_HR: usize = 2;
#[allow(dead_code)]
pub const D_WOMEN: usize = 3;
#[allow(dead_code)]
pub const D_MEN: usize = 4;
#[allow(dead_code)]
pub const D_SERVERS: usize = 5;
#[allow(dead_code)]
pub const D_RECEPTION: usize = 6;
#[allow(dead_code)]
pub const D_AUDITORIUM: usize = 7;
#[allow(dead_code)]
pub const D_WOMEN_NORTH: usize = 8;
#[allow(dead_code)]
pub const D_MEN_NORTH: usize = 9;
#[allow(dead_code)]
pub const D_ACCESSIBLE: usize = 10;
#[allow(dead_code)]
pub const D_ROOM_1: usize = 11;
#[allow(dead_code)]
pub const D_ROOM_2: usize = 12;
#[allow(dead_code)]
pub const D_ROOM_3: usize = 13;
#[allow(dead_code)]
pub const D_ROOM_4: usize = 14;
#[allow(dead_code)]
pub const D_ROOM_5: usize = 15;
#[allow(dead_code)]
pub const D_ROOM_6: usize = 16;
#[allow(dead_code)]
pub const D_ROOM_7: usize = 17;
#[allow(dead_code)]
pub const D_ROOM_8: usize = 18;
#[allow(dead_code)]
pub const D_ROOM_9: usize = 19;
#[allow(dead_code)]
pub const D_ROOM_10: usize = 20;
#[allow(dead_code)]
pub const D_HALL_1: usize = 21;
#[allow(dead_code)]
pub const D_HALL_2: usize = 22;
#[allow(dead_code)]
pub const D_HALL_3: usize = 23;
#[allow(dead_code)]
pub const D_PANTRY: usize = 24;

/// Where it is, whether its wall runs along Z, the side to which it opens and whether it starts open.
/// The doors of the stairs and of the elevator have rules of their own.
pub const DOORS: [(f32, f32, bool, f32, bool); 63] = [
    (-15.0, -2.5, true, -1.0, false),
    (9.0, -29.0, true, 1.0, false),
    (9.0, -20.5, true, 1.0, false),
    (10.5, -13.0, false, 1.0, false),
    (10.5, -2.0, false, -1.0, false),
    (-5.5, -80.5, false, -1.0, false),
    (-10.5, -68.0, false, -1.0, false),
    (9.0, -83.0, true, 1.0, false),
    (12.0, -88.0, true, 1.0, false),
    (12.0, -94.5, true, 1.0, false),
    (12.0, -100.5, true, 1.0, false),
    (-7.5, -94.0, false, 1.0, false),
    (1.5, -94.0, false, 1.0, false),
    (-12.0, -101.5, true, 1.0, false),
    (6.0, -101.5, true, -1.0, false),
    (-12.0, -110.5, true, 1.0, false),
    (6.0, -110.5, true, -1.0, false),
    (-12.0, -119.5, true, 1.0, false),
    (6.0, -119.5, true, -1.0, false),
    (-12.0, -128.5, true, 1.0, false),
    (6.0, -128.5, true, -1.0, false),
    (-16.0, -100.5, true, -1.0, false),
    (-16.0, -113.5, true, -1.0, false),
    (-16.0, -126.5, true, -1.0, false),
    (-32.5, -133.0, false, 1.0, false),
    // The fire doors that cut the long corridors, shut and never locked: see `FIRE_DOORS`.
    (7.5, -30.5, false, 1.0, false),
    (7.5, -68.0, false, 1.0, false),
    (7.5, -104.0, false, 1.0, false),
    (-13.5, -20.0, false, 1.0, false),
    (-14.0, -115.0, false, 1.0, false),
    // Of the work rooms, open or shut as the night draws them: see `ROOM_DOORS`.
    (6.0, -5.5, true, -1.0, false),
    (6.0, -15.5, true, -1.0, false),
    (6.0, -25.5, true, -1.0, false),
    (6.0, -35.5, true, -1.0, false),
    (6.0, -45.5, true, -1.0, false),
    (6.0, -60.5, true, -1.0, false),
    (-12.0, -5.5, true, 1.0, false),
    (-12.0, -15.5, true, 1.0, false),
    (-12.0, -24.0, true, 1.0, false),
    (-12.0, -35.5, true, 1.0, false),
    (-12.0, -50.5, true, 1.0, false),
    (-12.0, -60.5, true, 1.0, false),
    (9.0, -35.5, true, 1.0, false),
    (9.0, -45.5, true, 1.0, false),
    (9.0, -60.5, true, 1.0, false),
    (26.2, -40.5, false, 1.0, false),
    (9.75, -55.5, false, 1.0, false),
    (-15.0, -21.5, true, -1.0, false),
    (-15.0, -24.0, true, -1.0, false),
    (-15.0, -40.5, true, -1.0, false),
    (-15.0, -50.5, true, -1.0, false),
    (-15.0, -60.5, true, -1.0, false),
    (-17.0, -23.0, false, 1.0, false),
    (-29.25, -35.5, false, 1.0, false),
    (-15.75, -45.5, false, 1.0, false),
    (-22.5, -55.5, false, 1.0, false),
    // Between the legal department and IT.
    (-17.0, -9.5, false, 1.0, false),
    // Across the corridors, between the rooms.
    (7.5, -11.0, false, 1.0, false),
    (7.5, -49.0, false, 1.0, false),
    (-13.5, -37.5, false, 1.0, false),
    (-13.5, -52.5, false, 1.0, false),
    (7.5, -86.0, false, 1.0, false),
    (7.5, -118.5, false, 1.0, false),
];

/// Of `DOORS`, the first of the fire doors; they go to the end.
pub const FIRE_DOORS: usize = 25;
/// Of `DOORS`, the ones of the work rooms, after the fire doors.
pub const ROOM_DOORS: std::ops::Range<usize> = 30..57;

// --- Walls
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Wall,
    /// Towards the night outside.
    Window,
    Glass,
    /// Glass with the blinds shut: it hides as a wall does.
    Blind,
    /// Frosted glass: it hides as a wall does, and the room behind it is gone into through the dark.
    Frosted,
    /// Of bare concrete, across a corridor, around a fire door.
    Fire,
    /// Of the office: solid, with a band of frosted glass at the height of the head.
    Partition,
}

/// Whether it runs along Z, on which line, from where to where and what it is made of.
pub const WALLS: [(bool, f32, f32, f32, Kind); 109] = [
    (true, -71.5, -153.0, -133.0, Kind::Window),
    (false, -153.0, -71.5, -5.0, Kind::Window),
    (false, -153.0, -5.0, 9.0, Kind::Wall),
    (true, 9.0, -153.0, -133.0, Kind::Wall),
    (false, -133.0, -71.5, -30.0, Kind::Wall),
    (false, -133.0, -30.0, -16.0, Kind::Glass),
    (false, -133.0, -12.0, -3.0, Kind::Glass),
    (false, -133.0, -3.0, 6.0, Kind::Frosted),
    (true, -51.0, -133.0, -124.0, Kind::Wall),
    (false, -124.0, -51.0, -30.0, Kind::Wall),
    (true, -30.0, -133.0, -124.0, Kind::Wall),
    (true, -30.0, -124.0, -94.0, Kind::Window),
    (false, -94.0, -30.0, -16.0, Kind::Wall),
    (false, -120.0, -30.0, -16.0, Kind::Frosted),
    (false, -107.0, -30.0, -16.0, Kind::Frosted),
    (true, -16.0, -133.0, -120.0, Kind::Glass),
    (true, -16.0, -120.0, -107.0, Kind::Frosted),
    (true, -16.0, -107.0, -94.0, Kind::Glass),
    (true, -15.0, -94.0, -68.0, Kind::Wall),
    (false, -78.0, -19.0, -15.0, Kind::Wall),
    (false, -71.0, -19.0, -15.0, Kind::Wall),
    (true, -19.0, -78.0, -71.0, Kind::Wall),
    (false, -68.0, -30.0, -15.0, Kind::Wall),
    (true, -30.0, -68.0, -23.0, Kind::Window),
    (true, -30.0, -23.0, 0.0, Kind::Wall),
    (false, -9.5, -30.0, -15.0, Kind::Frosted),
    (true, -15.0, -20.0, 0.0, Kind::Glass),
    (false, 0.0, -30.0, 16.0, Kind::Wall),
    (true, -12.0, -133.0, -124.0, Kind::Glass),
    (true, -12.0, -124.0, -115.0, Kind::Frosted),
    (true, -12.0, -115.0, -106.0, Kind::Glass),
    (true, -12.0, -106.0, -97.0, Kind::Frosted),
    (false, -94.0, -16.0, -15.0, Kind::Wall),
    (true, -12.0, -85.0, -80.5, Kind::Wall),
    (true, -12.0, -78.0, -74.0, Kind::Wall),
    (true, 6.0, -133.0, -124.0, Kind::Frosted),
    (true, 6.0, -124.0, -115.0, Kind::Glass),
    (true, 6.0, -115.0, -106.0, Kind::Frosted),
    (true, 6.0, -106.0, -97.0, Kind::Glass),
    (true, 6.0, -94.0, -85.0, Kind::Frosted),
    (true, 6.0, -80.5, -73.5, Kind::Wall),
    (true, -3.0, -133.0, -97.0, Kind::Frosted),
    (true, -4.5, -94.0, -85.0, Kind::Frosted),
    (false, -124.0, -12.0, 6.0, Kind::Frosted),
    (false, -115.0, -12.0, 6.0, Kind::Frosted),
    (false, -106.0, -12.0, 6.0, Kind::Frosted),
    (false, -97.0, -12.0, -3.0, Kind::Frosted),
    (false, -97.0, -3.0, 6.0, Kind::Glass),
    (false, -94.0, -15.0, -4.5, Kind::Glass),
    (false, -94.0, -4.5, 6.0, Kind::Frosted),
    (false, -85.0, -15.0, -12.0, Kind::Glass),
    (false, -85.0, -12.0, -2.5, Kind::Wall),
    (false, -85.0, -2.5, 6.0, Kind::Frosted),
    (false, -85.0, 9.0, 27.0, Kind::Wall),
    (false, -80.5, -12.0, -2.5, Kind::Wall),
    (true, -2.5, -85.0, -80.5, Kind::Wall),
    (false, -78.0, -12.0, -8.5, Kind::Wall),
    (false, -74.0, -12.0, -8.5, Kind::Wall),
    (true, -8.5, -78.0, -74.0, Kind::Wall),
    (false, -68.0, -12.0, 6.0, Kind::Glass),
    // The end of the west corridor.
    (false, -68.0, -15.0, -12.0, Kind::Wall),
    (true, 9.0, -133.0, -103.0, Kind::Wall),
    (true, 9.0, -103.0, -87.0, Kind::Wall),
    (true, 9.0, -85.0, -68.0, Kind::Glass),
    (true, 9.0, -30.5, -26.0, Kind::Wall),
    (true, 9.0, -26.0, -15.0, Kind::Blind),
    (true, 9.0, -13.0, -2.0, Kind::Wall),
    (false, -103.0, 9.0, 27.0, Kind::Wall),
    (true, 12.0, -103.0, -85.0, Kind::Wall),
    (true, 27.0, -103.0, -85.0, Kind::Wall),
    (false, -98.0, 12.0, 27.0, Kind::Wall),
    (false, -91.5, 12.0, 27.0, Kind::Wall),
    (false, -68.0, 9.0, 27.0, Kind::Frosted),
    (true, 27.0, -85.0, -68.0, Kind::Glass),
    (true, 27.0, -68.0, -30.5, Kind::Window),
    (false, -30.5, 9.0, 16.0, Kind::Wall),
    (false, -30.5, 16.0, 27.0, Kind::Window),
    (true, 16.0, -30.5, 0.0, Kind::Wall),
    (false, -26.0, 9.0, 16.0, Kind::Wall),
    (false, -15.0, 9.0, 16.0, Kind::Wall),
    (false, -13.0, 9.0, 16.0, Kind::Wall),
    (false, -7.5, 9.0, 16.0, Kind::Wall),
    (false, -2.0, 9.0, 16.0, Kind::Wall),
    (false, -30.5, 6.0, 9.0, Kind::Fire),
    (false, -68.0, 6.0, 9.0, Kind::Fire),
    (false, -104.0, 6.0, 9.0, Kind::Fire),
    (false, -20.0, -15.0, -12.0, Kind::Fire),
    (false, -115.0, -16.0, -12.0, Kind::Fire),
    // The work areas cut into rooms, and both sides of the corridors beside them.
    (true, 6.0, -68.0, 0.0, Kind::Partition),
    (true, 9.0, -68.0, -30.5, Kind::Partition),
    (true, -12.0, -68.0, 0.0, Kind::Partition),
    (true, -15.0, -68.0, -20.0, Kind::Partition),
    (false, -10.5, -12.0, 6.0, Kind::Partition),
    (false, -20.5, -12.0, 6.0, Kind::Partition),
    (false, -30.5, -12.0, 6.0, Kind::Partition),
    (false, -40.5, -12.0, 6.0, Kind::Partition),
    (false, -55.5, -12.0, 6.0, Kind::Partition),
    (false, -40.5, 9.0, 27.0, Kind::Partition),
    (false, -55.5, 9.0, 27.0, Kind::Partition),
    (false, -23.0, -30.0, -15.0, Kind::Partition),
    (false, -35.5, -30.0, -15.0, Kind::Partition),
    (false, -45.5, -30.0, -15.0, Kind::Partition),
    (false, -55.5, -30.0, -15.0, Kind::Partition),
    (false, -11.0, 6.0, 9.0, Kind::Wall),
    (false, -49.0, 6.0, 9.0, Kind::Wall),
    (false, -37.5, -15.0, -12.0, Kind::Wall),
    (false, -52.5, -15.0, -12.0, Kind::Wall),
    (false, -86.0, 6.0, 9.0, Kind::Wall),
    (false, -118.5, 6.0, 9.0, Kind::Wall),
];

/// Whether some side of the place is a wall of glass: from outside one already sees what is in it. The
/// shut blinds of the RH do not count.
#[allow(dead_code)] // Read by the Bevy version, for the transition of the doors.
pub fn has_glass(zone: usize) -> bool {
    let a = ZONES[zone].area;
    WALLS.iter().any(|&(vertical, line, from, to, kind)| {
        let (sides, low, high) =
            if vertical { ([a.x, a.x + a.width], a.z, a.z + a.depth) } else { ([a.z, a.z + a.depth], a.x, a.x + a.width) };
        matches!(kind, Kind::Glass) && sides.iter().any(|side| (side - line).abs() < 0.01) && to.min(high) - from.max(low) > 0.1
    })
}

/// The line cut where the zones beside it change.
fn cuts(vertical: bool, line: f32, from: f32, to: f32) -> Vec<f32> {
    let mut all = vec![from, to];
    for z in &ZONES {
        let a = z.area;
        // Only the ones beside this line.
        let (low, high) = if vertical { (a.x, a.x + a.width) } else { (a.z, a.z + a.depth) };
        if line < low - 0.3 || line > high + 0.3 {
            continue;
        }
        let ends = if vertical { [a.z, a.z + a.depth] } else { [a.x, a.x + a.width] };
        all.extend(ends.into_iter().filter(|at| *at > from && *at < to));
    }
    all.sort_by(f32::total_cmp);
    all.dedup();
    all
}

/// The doors and the other ways through a wall, in order.
pub(crate) fn gaps_in(vertical: bool, line: f32, from: f32, to: f32) -> Vec<Gap> {
    let mut all: Vec<Gap> = Vec::new();
    for (i, d) in DOORS.iter().enumerate() {
        let (across, along) = if d.2 { (d.0, d.1) } else { (d.1, d.0) };
        if d.2 == vertical && across == line && along > from && along < to {
            all.push(door(along, i))
        }
    }
    for (at, width) in [(EXIT_AT, DOOR_WIDTH), (ELEVATOR_AT, ELEVATOR_WIDTH)] {
        if vertical && at.x == line && at.z > from && at.z < to {
            all.push(opening(at.z, width))
        }
    }
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    all
}

pub const ELEVATOR_WIDTH: f32 = 1.4;

impl Plan {
    /// Floors, ceilings, walls and glass.
    pub fn shell(&mut self) {
        for (i, z) in ZONES.iter().enumerate() {
            for piece in ground_of(i) {
                self.floor(piece, z.ground, z.layers)
            }
        }
        for (vertical, line, from, to, kind) in WALLS {
            self.raise(vertical, line, from, to, kind)
        }
        for (at, yaw, half, layers) in [(EXIT_AT, EXIT.yaw, 60, L_STAIRS), (ELEVATOR_AT, ELEVATOR.yaw, 70, L_CABIN)] {
            self.thing("batente de aço", half, placed_yaw(at, yaw), layers | L_OPEN, Mesh::steel_frame)
        }
        for &(x, z, vertical, _, _) in &DOORS[FIRE_DOORS..ROOM_DOORS.start] {
            self.fire_frame(v3(x, 0.0, z), if vertical { 90.0 } else { 0.0 })
        }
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

    /// The red jambs and lintel on both faces of a fire door, so that it is told from the others.
    fn fire_frame(&mut self, at: Vec3, yaw: f32) {
        let place = placed_yaw(at, yaw);
        for face in [-0.165_f32, 0.165] {
            let off = place.transform_point3(v3(0.0, 0.0, face)).sub(at);
            let layers = zone_of(at.add(off.scale(3.0))).map_or(L_OPEN, layers_of);
            let top = v3(DOOR_WIDTH + 0.34, 0.16, 0.03);
            let jamb = v3(0.16, DOOR_HEIGHT, 0.03);
            let parts = [(top, v3(0.0, DOOR_HEIGHT + 0.08, face))]
                .into_iter()
                .chain([-1.0_f32, 1.0].map(|side| (jamb, v3(side * (DOOR_WIDTH * 0.5 + 0.09), DOOR_HEIGHT * 0.5, face))));
            for (size, center) in parts {
                let i = self.chunk(layers, at, Reach::Always);
                self.chunks[i].mesh.box_of(place, size, center, FIRE_RED)
            }
        }
    }

    /// A wall with its doors. Each side of a solid one is a leaf of its own, in the light of its zone.
    fn raise(&mut self, vertical: bool, line: f32, from: f32, to: f32, kind: Kind) {
        let gaps = gaps_in(vertical, line, from, to);
        let cuts = cuts(vertical, line, from, to);
        for piece in cuts.windows(2) {
            let (from, to) = (piece[0], piece[1]);
            let inside: Vec<Gap> = gaps.iter().filter(|g| g.from >= from && g.to <= to).copied().collect();
            let middle = (from + to) * 0.5;
            let beside = |off: f32| zone_of(if vertical { v3(line + off, 0.0, middle) } else { v3(middle, 0.0, line + off) });
            let sides = [beside(-0.2), beside(0.2)];
            let lit = sides.iter().flatten().fold(0, |all, z| all | layers_of(*z));
            if kind == Kind::Glass {
                self.glass_doors.extend(inside.iter().filter_map(|gap| gap.door));
                self.pierced(vertical, line, from, to, &inside, GLASS, lit);
                continue;
            }
            // The middle of the wall: what culls what is behind it.
            let mut middle_line = line;
            for (side, off) in [(0, -WALL * 0.5), (1, WALL * 0.5)] {
                // With nothing on one side, the only leaf is on that side, outside.
                let Some(zone) = sides[side].or(sides[1 - side]) else { continue };
                if sides[side].is_some() && sides[1 - side].is_none() {
                    continue;
                }
                let look = match kind {
                    Kind::Window if sides.contains(&None) => NIGHT_WINDOW,
                    Kind::Blind => BLINDS,
                    Kind::Fire => CONCRETE,
                    Kind::Frosted => FROSTED,
                    _ => ZONES[zone].wall,
                };
                if sides[side].is_none() {
                    middle_line = line + off
                }
                self.pierced(vertical, line + off, from, to, &inside, look, layers_of(zone))
            }
            self.hide(vertical, middle_line, from, to, inside.clone());
            if kind == Kind::Partition {
                let mut cursor = from;
                for (start, end) in inside.iter().map(|g| (g.from, g.to)).chain([(to, to)]) {
                    self.band(vertical, line, cursor, start, lit);
                    cursor = end;
                }
            }
            if kind == Kind::Frosted {
                let mut cursor = from;
                for (start, end) in inside.iter().map(|g| (g.from, g.to)).chain([(to, to)]) {
                    self.profiles(vertical, line, cursor, start, lit);
                    cursor = end;
                }
            }
            // The threshold covers the thickness of both leaves.
            for g in inside {
                let sill = if vertical {
                    Area { x: line - 0.13, z: g.from, width: 0.26, depth: g.to - g.from }
                } else {
                    Area { x: g.from, z: line - 0.13, width: g.to - g.from, depth: 0.26 }
                };
                self.slab(sill, 0.004, WOOD_DARK, lit | L_OPEN, false)
            }
        }
    }

    /// The band of frosted glass of a partition, and its two rails, on both of its faces.
    fn band(&mut self, vertical: bool, line: f32, from: f32, to: f32, layers: u32) {
        // Short of the frames of the doors.
        let (from, to) = (from + 0.12, to - 0.12);
        if to <= from {
            return;
        }
        let pieces = ((to - from) / CHUNK).ceil().max(1.0);
        let length = (to - from) / pieces;
        for i in 0..pieces as usize {
            let along = from + length * (i as f32 + 0.5);
            let at = if vertical { v3(line, 0.0, along) } else { v3(along, 0.0, line) };
            let place = placed_yaw(at, if vertical { 90.0 } else { 0.0 });
            for face in [-WALL - 0.006, WALL + 0.006] {
                let chunk = self.chunk(layers, at, Reach::Always);
                let mesh = &mut self.chunks[chunk].mesh;
                mesh.box_of(place, v3(length, 0.8, 0.012), v3(0.0, 1.75, face), FROSTED);
                for y in [1.33, 2.17] {
                    mesh.box_of(place, v3(length, 0.05, 0.03), v3(0.0, y, face), FRAME)
                }
            }
        }
    }

    /// The profiles of a run of frosted glass, in the pieces in which its wall was built.
    fn profiles(&mut self, vertical: bool, line: f32, from: f32, to: f32, layers: u32) {
        let pieces = ((to - from) / CHUNK).ceil().max(1.0);
        let length = (to - from) / pieces;
        for i in 0..pieces as usize {
            let along = from + length * (i as f32 + 0.5);
            let center = if vertical { v3(line, HEIGHT * 0.5, along) } else { v3(along, HEIGHT * 0.5, line) };
            self.glass_frame(center, length, HEIGHT, vertical, layers, 2.0 * WALL + 0.04)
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
}

/// The floor of a zone without what another one inside it covers.
fn ground_of(zone: usize) -> Vec<Area> {
    let part = |x: f32, z: f32, width: f32, depth: f32| Area { x, z, width, depth };
    match zone {
        // Without the servers and the elevator.
        Z_RECEPTION => {
            vec![
                part(-15.0, -85.0, 3.0, 17.0),
                part(-2.5, -85.0, 8.5, 4.5),
                part(-12.0, -80.5, 18.0, 2.5),
                part(-8.5, -78.0, 14.5, 4.0),
                part(-12.0, -74.0, 18.0, 6.0),
            ]
        }
        // Without the stage.
        Z_AUDITORIUM => {
            vec![
                part(9.0, -85.0, 18.0, 1.0),
                part(9.0, -84.0, 3.0, 3.5),
                part(24.0, -84.0, 3.0, 3.5),
                part(9.0, -80.5, 18.0, 12.5),
            ]
        }
        _ => vec![ZONES[zone].area],
    }
}
