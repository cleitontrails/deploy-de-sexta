//! The floor as built from the approved plan: meshes, solids, lights and everything there is to use.
//! What each part is and where it goes is in `floor.rs` and `furniture.rs`. North is -Z.

use crate::prelude::*;

pub const HEIGHT: f32 = 4.2;
pub const WALL: f32 = 0.1;
/// The middle of the main corridor.
pub const CHUNK: f32 = 8.0;

/// Layers of light, so that lamps do not leak through solid walls. What is behind glass also
/// receives the light of the open floor. The things that move receive all of them.
pub const L_ALL: u32 = 0xFFFFF;
pub const L_OPEN: u32 = 2;
pub const L_STAIRS: u32 = 128;
pub const L_CABIN: u32 = 256;
pub const L_SERVERS: u32 = 512;
/// Part of the masks of lights that also reach what moves.
pub const L_MOVING: u32 = 1;

/// When a chunk is drawn.
#[derive(Clone, Copy, PartialEq)]
pub enum Reach {
    Always,
    /// The floor and the ceiling: nothing is behind them for their shadow to fall on.
    Slab,
    Glass,
    /// Shines from afar and casts no shadow.
    Guide,
}

#[derive(Clone)]
pub struct Chunk {
    pub layers: u32,
    pub cell_x: i32,
    pub cell_z: i32,
    pub reach: Reach,
    pub mesh: Mesh,
}

impl Chunk {
    pub fn is_for(&self, layers: u32, cell_x: i32, cell_z: i32, reach: Reach) -> bool {
        self.layers == layers && self.cell_x == cell_x && self.cell_z == cell_z && self.reach == reach
    }
}

/// Colour is linear and already multiplied by the energy.
#[derive(Clone, Copy)]
pub struct Light {
    pub at: Vec3,
    pub color: Vec3,
    pub reach: f32,
    pub layers: u32,
    pub decay: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Condition {
    Steady,
    Faulty,
    Dead,
}

#[derive(Clone, Copy)]
pub struct LampSpot {
    pub at: Vec3,
    pub strip: bool,
    pub condition: Condition,
    pub energy: f32,
    pub layers: u32,
}

#[derive(Clone, Copy)]
pub struct DoorSpot {
    pub at: Vec3,
    pub yaw: f32,
    pub open_degrees: f32,
    pub starts_open: bool,
    /// As the wall around it: his eyes and the player's go through, and nothing else.
    pub is_glass: bool,
}

impl DoorSpot {
    /// Where its leaf is solid while it is shut.
    pub fn shut_layer(&self) -> u32 {
        if self.is_glass { ON_GLASS_DOORS } else { ON_DOORS }
    }
}

#[derive(Clone, Copy)]
pub struct HidingPlace {
    pub at: Vec3,
    pub yaw: f32,
    /// A desk: there is nothing to open.
    pub low: bool,
    /// Any desk: there is no panel in front, so he sees who is there when he passes close by.
    pub open: bool,
    pub view: Vec3,
    pub entrance: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Batteries,
}

#[derive(Clone, Copy)]
pub struct ItemSpot {
    pub item: Item,
    pub at: Vec3,
    pub yaw: f32,
}

#[derive(Clone)]
pub struct Plan {
    pub font: Font,
    pub chunks: Vec<Chunk>,
    /// The furniture: what there is, and where each one stands.
    pub models: Vec<Model>,
    pub pieces: Vec<Fixture>,
    /// The leaves of the walls, until all of them are known.
    leaves: Vec<Leaf>,
    pub solids: Vec<Solid>,
    pub lights: Vec<Light>,
    pub lamps: Vec<LampSpot>,
    pub doors: Vec<DoorSpot>,
    /// Of `DOORS`, the ones in a wall of glass.
    pub glass_doors: Vec<usize>,
    pub places: Vec<HidingPlace>,
    pub items: Vec<ItemSpot>,
    pub balloons: Vec<Balloons>,
    /// Lying under the desks nobody uses, where whoever crouches fits.
    pub covers: Vec<Stand>,
    pub barriers: Vec<Barrier>,
    /// Mugs and staplers to throw.
    pub loose: Vec<LooseSpot>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub x: f32,
    pub z: f32,
    pub width: f32,
    pub depth: f32,
}

/// Where the Manager walks when nothing calls him.
pub const PATROL: [(f32, f32); 66] = [
    // The corridors.
    (7.5, -3.0),
    (7.5, -13.0),
    (7.5, -23.0),
    (7.5, -32.0),
    (7.5, -42.0),
    (7.5, -50.0),
    (7.5, -58.0),
    (7.5, -66.5),
    (7.5, -76.0),
    (7.5, -86.0),
    (7.5, -94.0),
    (-13.5, -3.0),
    (-13.5, -12.0),
    (-13.5, -22.0),
    (-13.5, -33.0),
    (-13.5, -44.0),
    (-2.0, -66.5),
    (-12.0, -66.5),
    (-22.0, -66.5),
    (-30.5, -66.5),
    (-15.5, -73.0),
    (-15.5, -82.0),
    (-15.5, -92.0),
    // Between the desks.
    (0.0, -8.5),
    (-7.0, -8.5),
    (2.0, -15.0),
    (-8.0, -15.0),
    (-3.2, -19.0),
    (-9.0, -23.0),
    (1.0, -23.0),
    (-3.2, -27.0),
    (2.0, -31.0),
    (-8.0, -31.0),
    (-3.2, -35.0),
    (-9.0, -39.2),
    (1.0, -39.2),
    (-3.2, -45.6),
    (0.0, -1.5),
    (-24.0, -45.6),
    (-30.0, -39.2),
    (-20.0, -35.0),
    (-28.0, -31.0),
    (-20.0, -26.0),
    (-31.0, -26.0),
    // The rooms.
    (-19.0, -16.4),
    (-30.0, -16.4),
    (-24.0, -11.0),
    (-24.0, -7.6),
    (-20.0, -2.2),
    (11.0, -37.4),
    (11.5, -28.9),
    (12.5, -19.6),
    (11.0, -12.4),
    (11.0, -4.4),
    (-10.0, -53.2),
    (-2.0, -53.0),
    (4.2, -57.0),
    (0.4, -62.4),
    (-6.0, -60.4),
    (-20.0, -84.0),
    (-19.6, -71.0),
    (-12.6, -88.2),
    (4.6, -79.2),
    (-24.0, -97.6),
    (-13.0, -102.0),
    (6.0, -103.5),
];

pub fn patrol_points() -> Vec<Vec3> {
    PATROL.iter().map(|p| v3(p.0, 0.0, p.1)).collect::<Vec<_>>()
}

impl Plan {
    pub fn build(font: Font) -> Plan {
        let mut p = Plan {
            font,
            chunks: Vec::new(),
            models: Vec::new(),
            pieces: Vec::new(),
            leaves: Vec::new(),
            solids: Vec::new(),
            lights: Vec::new(),
            lamps: Vec::new(),
            doors: Vec::new(),
            glass_doors: Vec::new(),
            places: Vec::new(),
            items: Vec::new(),
            balloons: Vec::new(),
            covers: Vec::new(),
            barriers: Vec::new(),
            loose: Vec::new(),
        };
        p.shell();
        p.raise_walls();
        p.furniture();
        p.clutter();
        p.fixtures();
        p.breakers();
        p.shade();
        p.loose_things();
        p.useful_things();
        p.texts();
        p
    }

    /// The navigation covers the whole floor, the elevator and the stairs behind the exit: a corner of
    /// them out of his reach would be a place to shoot him from.
    pub fn navigation(&self) -> NavGrid {
        let mut grid = NavGrid::bake(&self.solids, v3(-33.4, 0.0, -110.8), v3(18.6, 0.0, 0.4), 0);
        // Between the walls that do not touch each other there is only the outside of the building.
        for cell in 0..grid.open.len() {
            let at = grid.center(cell);
            if grid.open[cell] && !STAIRS.holds(at) && !CABIN.holds(at) && !is_near_floor(at) {
                grid.open[cell] = false;
            }
        }
        grid
    }

    // --- Helpers
    /// The chunk that holds what stands at a point, seen in the same light and at the same distance.
    pub fn chunk(&mut self, layers: u32, at: Vec3, reach: Reach) -> usize {
        let cell_x = (at.x / CHUNK).floor() as i32;
        let cell_z = (at.z / CHUNK).floor() as i32;
        for i in 0..self.chunks.len() {
            if self.chunks[i].is_for(layers, cell_x, cell_z, reach) {
                return i;
            }
        }
        self.chunks.push(Chunk { layers, cell_x, cell_z, reach, mesh: Mesh::default() });
        self.chunks.len() - 1
    }

    /// One more of a kind of furniture, which is only built once.
    pub fn thing(&mut self, name: &'static str, variant: u64, at: Transform, layers: u32, build: fn(&mut Mesh, u64)) {
        let known = self.models.iter().position(|m| m.name == name && m.variant == variant);
        let model = known.unwrap_or_else(|| {
            self.models.push(Model { name, variant, build });
            self.models.len() - 1
        });
        self.pieces.push(Fixture { model, at, layers })
    }

    /// The shadows of the furniture on the floor and on the walls.
    fn shade(&mut self) {
        let nearby = Nearby::new(&self.solids);
        for c in self.chunks.iter_mut().filter(|c| matches!(c.reach, Reach::Always | Reach::Slab)) {
            nearby.shade(&mut c.mesh)
        }
    }

    pub fn solid(&mut self, center: Vec3, size: Vec3) {
        self.solids.push(Solid::centered(center, size, ON_WORLD))
    }

    pub fn case(&mut self, size: Vec3, center: Vec3, look: Look, layers: u32) {
        let i = self.chunk(layers, center, Reach::Always);
        self.chunks[i].mesh.box_of(HERE, size, center, look)
    }

    pub fn panel(&mut self, width: f32, height: f32, center: Vec3, look: Look, yaw: f32, layers: u32) {
        let i = self.chunk(layers, center, if look.finish == Finish::Beacon { Reach::Guide } else { Reach::Always });
        self.chunks[i].mesh.face_with(placed_yaw(center, yaw), width, height, look)
    }

    pub fn light(&mut self, at: Vec3, color: Vec3, energy: f32, reach: f32, layers: u32) {
        self.lights.push(Light { at, color: to_linear(color).scale(energy), reach, layers: layers | L_MOVING, decay: 1.0 })
    }

    pub fn lamp(&mut self, at: Vec3, condition: Condition, energy: f32, layers: u32, strip: bool) {
        self.thing("luminária", u64::from(strip), placed_yaw(at, 0.0), layers, Mesh::lamp_frame);
        self.lamps.push(LampSpot { at, strip, condition, energy, layers: layers | L_MOVING })
    }

    /// Flat floor or ceiling, cut finely enough for the shadows of the furniture.
    pub fn slab(&mut self, area: Area, y: f32, look: Look, layers: u32, down: bool) {
        let i = self.chunk(layers, v3(area.x + area.width * 0.5, y, area.z + area.depth * 0.5), Reach::Slab);
        let cell = if down { 0.95 } else { 0.5 };
        let (columns, rows) = (even_cuts(area.width, cell), even_cuts(area.depth, cell));
        let (width, depth) = (Vec3::X.scale(area.width), Vec3::Z.scale(area.depth));
        let corner = v3(area.x, y, area.z);
        let mesh = &mut self.chunks[i].mesh;
        if down {
            mesh.flat(corner, width, depth, &columns, &rows, look)
        } else {
            mesh.flat(corner.add(depth), width, depth.scale(-1.0), &columns, &rows, look)
        }
    }
}

/// From 0 to 1 in equal parts, none longer than `cell`.
fn even_cuts(length: f32, cell: f32) -> Vec<f32> {
    let count = (length / cell).ceil().max(1.0) as usize;
    (0..=count).map(|i| i as f32 / count as f32).collect()
}

/// A piece of a wall that waits for its neighbours: only the sides that somebody can see are built.
#[derive(Clone, Copy)]
struct Leaf {
    vertical: bool,
    center: Vec3,
    length: f32,
    height: f32,
    look: Look,
    layers: u32,
}

impl Leaf {
    fn holds(&self, p: Vec3) -> bool {
        let to = p.sub(self.center);
        let (along, across) = if self.vertical { (to.z, to.x) } else { (to.x, to.z) };
        along.abs() < self.length * 0.5 + 0.001 && across.abs() < WALL * 0.5 && to.y.abs() < self.height * 0.5
    }
}

/// Whether somebody may be there, or see it.
fn is_indoors(p: Vec3) -> bool {
    zone_of(p).is_some() || STAIRS.holds(p) || CABIN.holds(p)
}

#[derive(Clone, Copy)]
pub struct WallRun {
    pub vertical: bool,
    pub line: f32,
    pub from: f32,
    pub to: f32,
    pub bottom: f32,
    pub top: f32,
}

impl Plan {
    /// Long walls come in pieces, because each chunk has a limit of lights.
    pub fn wall(&mut self, w: WallRun, look: Look, layers: u32) {
        let pieces = ((w.to - w.from) / CHUNK).ceil().max(1.0) as usize;
        let length = (w.to - w.from) / (pieces as f32);
        if length <= 0.001 {
            return;
        }
        let height = w.top - w.bottom;
        for i in 0..pieces {
            let along = w.from + length * ((i as f32) + 0.5);
            let y = (w.bottom + w.top) * 0.5;
            let center = if w.vertical { v3(w.line, y, along) } else { v3(along, y, w.line) };
            let size = if w.vertical { v3(WALL, height, length) } else { v3(length, height, WALL) };
            if look.finish == Finish::Glass {
                self.glass(center, length, height, w.vertical, layers);
                self.solids.push(Solid::centered(center, size, ON_GLASS))
            } else {
                self.leaves.push(Leaf { vertical: w.vertical, center, length, height, look, layers });
                self.solid(center, size)
            }
        }
    }

    fn raise_walls(&mut self) {
        let leaves = std::mem::take(&mut self.leaves);
        let shows = |p: Vec3| is_indoors(p) && !leaves.iter().any(|l| l.holds(p));
        for l in &leaves {
            let along = if l.vertical { Vec3::Z } else { Vec3::X };
            let bottom = l.center.y - l.height * 0.5;
            // The shadows of the floor and of the ceiling need narrower rows.
            let rows: &[f32] = if l.height > 2.0 { &[0.0, 0.05, 0.13, 0.24, 0.5, 0.78, 0.92, 1.0] } else { &[0.0, 0.6, 1.0] };
            let chunk = self.chunk(l.layers, l.center, Reach::Always);
            let mesh = &mut self.chunks[chunk].mesh;
            for side in [1.0, -1.0] {
                // What the normal of `flat` asks for: across x up.
                let across = along.scale(side);
                let out = across.cross(Vec3::Y);
                let is_seen = (0..9).any(|i| {
                    let part = (i as f32 / 8.0 - 0.5) * (l.length - 0.02);
                    shows(l.center.add(across.scale(part)).add(out.scale(WALL * 0.5 + 0.03)))
                });
                if is_seen {
                    let mut corner = l.center.sub(across.scale(l.length * 0.5)).add(out.scale(WALL * 0.5));
                    corner.y = bottom;
                    mesh.flat(corner, across.scale(l.length), Vec3::Y.scale(l.height), &even_cuts(l.length, 0.9), rows, l.look)
                }
                if shows(l.center.add(across.scale(l.length * 0.5 + 0.03))) {
                    let mut corner = l.center.add(across.scale(l.length * 0.5)).add(out.scale(WALL * 0.5));
                    corner.y = bottom;
                    mesh.flat(corner, out.scale(-WALL), Vec3::Y.scale(l.height), &[0.0, 1.0], rows, l.look)
                }
            }
        }
    }

    /// A pane with dark metal profiles.
    pub fn glass(&mut self, center: Vec3, length: f32, height: f32, vertical: bool, layers: u32) {
        let place = placed_yaw(center, if vertical { 90.0 } else { 0.0 });
        let pane = self.chunk(layers | L_OPEN, center, Reach::Glass);
        self.chunks[pane].mesh.box_of(place, v3(length, height, 0.02), Vec3::ZERO, GLASS);
        let frame = self.chunk(layers | L_OPEN, center, Reach::Always);
        let frame = &mut self.chunks[frame].mesh;
        for side in [-1.0_f32, 1.0] {
            frame.box_of(place, v3(length, 0.06, 0.07), v3(0.0, side * (height * 0.5 - 0.03), 0.0), IRON)
        }
        let posts = (length / 1.7).round().max(1.0) as usize;
        for i in 0..=posts {
            let x = -length * 0.5 + 0.025 + (length - 0.05) * (i as f32) / (posts as f32);
            frame.box_of(place, v3(0.05, height, 0.07), v3(x, 0.0, 0.0), IRON)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    West,
    East,
    North,
    South,
}

#[derive(Clone, Copy)]
pub struct Hole {
    pub side: Side,
    pub middle: f32,
    pub width: f32,
}

impl Plan {
    pub fn room(&mut self, area: Area, layers: u32, wall: Look, ground: Look, holes: &[Hole]) {
        self.slab(area, 0.0, ground, layers, false);
        self.slab(area, HEIGHT, CEILING, layers, true);
        let sides: [Side; 4] = [Side::West, Side::East, Side::North, Side::South];
        for side in sides {
            let vertical = side == Side::West || side == Side::East;
            let from = if vertical { area.z } else { area.x };
            let to = if vertical { area.z + area.depth } else { area.x + area.width };
            let line = match side {
                Side::West => area.x - WALL * 0.5,
                Side::East => area.x + area.width + WALL * 0.5,
                Side::North => area.z - WALL * 0.5,
                Side::South => area.z + area.depth + WALL * 0.5,
            };
            let mut cursor = from;
            for hole in holes {
                if hole.side != side {
                    continue;
                }
                let start = hole.middle - hole.width * 0.5;
                let end = hole.middle + hole.width * 0.5;
                self.wall(WallRun { vertical, line, from: cursor, to: start, bottom: 0.0, top: HEIGHT }, wall, layers);
                self.wall(WallRun { vertical, line, from: start, to: end, bottom: DOOR_HEIGHT, top: HEIGHT }, wall, layers);
                // The sill covers the thickness of both half walls.
                let sill = if vertical {
                    Area { x: line - 0.13, z: start, width: 0.26, depth: hole.width }
                } else {
                    Area { x: start, z: line - 0.13, width: hole.width, depth: 0.26 }
                };
                self.slab(sill, 0.004, WOOD_DARK, layers | L_OPEN, false);
                cursor = end;
            }
            self.wall(WallRun { vertical, line, from: cursor, to, bottom: 0.0, top: HEIGHT }, wall, layers)
        }
    }

    pub fn hiding_desk(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        self.thing("esconderijo", 0, place, layers, Mesh::bare_desk);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, DESK_HEIGHT * 0.5, 0.0),
            v3(DESK_WIDTH, DESK_HEIGHT, 0.72),
            ON_WORLD,
        ));
        self.places.push(HidingPlace {
            at,
            yaw,
            low: true,
            open: false,
            view: place.transform_point3(v3(0.0, 0.5, -0.12)),
            entrance: place.transform_point3(v3(0.0, 0.0, 0.95)),
        })
    }

    pub fn locker(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        self.thing("armário", 0, place, layers, Mesh::locker);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, LOCKER_HEIGHT * 0.5, 0.0),
            v3(LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH),
            ON_WORLD,
        ));
        self.places.push(HidingPlace {
            at,
            yaw,
            low: false,
            open: false,
            view: place.transform_point3(v3(0.0, 1.48, -0.08)),
            entrance: place.transform_point3(v3(0.0, 0.0, LOCKER_DEPTH * 0.5 + 0.55)),
        })
    }

    // --- Furniture
    pub fn chair(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let variant = ((at.x * 7.0 + at.z * 13.0).abs() as u64) % 5;
        // Only the last one is torn.
        self.thing("cadeira", variant.saturating_sub(2), placed_yaw(at, yaw), layers, Mesh::chair);
        self.solid(at.add(v3(0.0, 0.475, 0.0)), v3(0.4, 0.95, 0.4))
    }

    pub fn plant(&mut self, x: f32, z: f32, tall: f32, layers: u32) {
        let at = v3(x, 0.0, z);
        let turn = (x * 77.0 + z * 31.0).rem_euclid(360.0);
        self.thing("planta", (tall * 10.0).round() as u64, placed_yaw(at, turn), layers, Mesh::potted_plant);
        self.solid(at.add(v3(0.0, 0.21 + tall * 0.4, 0.0)), v3(0.42, 0.42 + tall * 0.8, 0.42))
    }

    pub fn flower(&mut self, at: Vec3, layers: u32) {
        self.thing("flor", 0, placed_yaw(at, 0.0), layers, Mesh::poinsettia)
    }
}

/// On the floor, or in the doorway to the stairs or to the elevator.
fn is_near_floor(at: Vec3) -> bool {
    zone_of(at).is_some() || at.sub(EXIT_AT).length() < 0.7 || at.sub(ELEVATOR_AT).length() < 0.8
}

// --- Lettering
/// `at` is the top left corner of the text, or its middle when centred. `limit` in metres.
#[derive(Clone, Copy)]
pub struct Lettering {
    pub at: Vec3,
    pub yaw: f32,
    pub pixel: f32,
    pub color: Vec3,
    pub centered: bool,
    pub limit: f32,
    pub layers: u32,
}

impl Plan {
    pub fn write(&mut self, text: &str, how: Lettering) {
        let i = self.chunk(how.layers, how.at, Reach::Always);
        self.chunks[i].mesh.write(&self.font, text, how)
    }
}

impl Mesh {
    pub fn write(&mut self, font: &Font, text: &str, how: Lettering) {
        let layout = font.layout(text, how.limit / how.pixel, how.centered);
        let place = placed_yaw(how.at, how.yaw);
        let left: f32 = if how.centered { layout.width * -0.5 } else { 0.0 };
        let top: f32 = if how.centered { layout.height * 0.5 } else { 0.0 };
        for l in layout.letters {
            let g = l.glyph;
            let center = v3((left + l.x + g.width * 0.5) * how.pixel, (top - l.y - g.height * 0.5) * how.pixel, 0.0);
            self.picture(
                place.mul(placed_yaw(center, 0.0)),
                g.width * how.pixel,
                g.height * how.pixel,
                Vec2::new(g.x / FONT_WIDTH, g.y / FONT_HEIGHT),
                Vec2::new((g.x + g.width) / FONT_WIDTH, (g.y + g.height) / FONT_HEIGHT),
                how.color,
                INK,
            )
        }
    }
}

/// The desks where the computer is still on, in the order of their texts.
pub const LIT_SLOTS: [Slot; 12] = [
    slot(6, 3, 1),
    slot(11, 1, -1),
    slot(12, 1, 1),
    slot(7, 2, -1),
    slot(16, 1, 1),
    slot(1, 2, 1),
    slot(18, 2, -1),
    slot(24, 1, -1),
    slot(23, 2, 1),
    slot(27, 0, 1),
    slot(28, 1, -1),
    slot(30, 2, 1),
];

impl Plan {
    /// Few and short: they have to be read at 320x240.
    pub fn texts(&mut self) {
        let red = v3(1.0, 0.42, 0.36);
        let pale = v3(0.75, 0.92, 1.0);
        let ink = v3(0.1, 0.12, 0.2);
        let n = names();
        let plain = Lettering { at: Vec3::ZERO, yaw: 0.0, pixel: 0.0095, color: ink, centered: true, limit: 0.0, layers: L_OPEN };
        // On the screens of two of the glass rooms.
        self.write(
            &format!("{} 500", n.deploy_system),
            Lettering {
                at: ROOM_TV.point(v3(-0.74, 1.88, 0.0)),
                yaw: ROOM_TV.yaw,
                pixel: 0.0142,
                color: red,
                centered: false,
                ..plain
            },
        );
        self.write(
            &format!("{}\nMarco 1: atrasado\nMarco 2: atrasado\nMarco 3: sexta", n.projects),
            Lettering { at: v3(-4.14, 1.9, -73.24), yaw: -90.0, pixel: 0.0142, color: pale, centered: false, ..plain },
        );
        // Posters.
        for (text, x, z, layers) in [
            (format!("{}:\ntudo no prazo", n.projects), 8.86, -31.2, L_OPEN),
            (format!("{}:\nstatus?", n.projects), 8.86, -7.6, L_OPEN),
            (format!("{}:\ndizer não é opção", n.meetings), 8.86, -75.0, L_OPEN),
            ("Férias:\nsó em sexta\nsem deploy".to_string(), 15.86, -26.6, L_HR),
            ("Leia antes\nde assinar".to_string(), -15.14, -1.8, L_LEGAL),
        ] {
            self.write(&text, Lettering { at: v3(x, 1.5, z), yaw: -90.0, pixel: 0.016, layers, ..plain })
        }
        self.signs();
        self.write(
            "EM CASO DE\nREUNIÃO",
            Lettering {
                at: GUN_CASE.point(v3(0.0, 2.05, 0.04)),
                yaw: GUN_CASE.yaw,
                pixel: 0.022,
                color: v3(0.95, 0.35, 0.3),
                ..plain
            },
        );
        self.write(&n.company, Lettering { at: v3(-10.6, 1.65, -58.32), pixel: 0.13, color: v3(0.07, 0.12, 0.36), ..plain });
        self.write(
            &format!("{}:\n0 dias sem deploy\nna sexta", n.deploy_system),
            Lettering { at: v3(0.6, 1.5, -0.02), yaw: 180.0, pixel: 0.03, color: v3(0.55, 0.3, 0.26), ..plain },
        );
        self.write(
            "MERCADINHO",
            Lettering { at: v3(-9.0, DOOR_HEIGHT + 0.5, -95.1), yaw: 180.0, pixel: 0.03, color: pale, ..plain },
        );
        self.write(
            "Pague aqui\nR$ 7,00",
            Lettering { at: MARKET_TOTEM.add(v3(0.0, 1.36, -0.012)), yaw: 180.0, color: v3(0.6, 1.0, 0.8), ..plain },
        );
        // Lit monitors; an empty text is a screen of code, and only some give light.
        let monitors: [(String, bool); 14] = [
            (format!("{}\nATRASADO\nsem dono", n.projects), true),
            ("rolling".to_string(), true),
            (format!("{}\nERRO 500", n.deploy_system), true),
            (format!("{}\n1 pendência", n.projects), false),
            ("".to_string(), true),
            (format!("{}\natrasado", n.projects), false),
            ("".to_string(), true),
            (format!("{}\n9 não lidas", n.meetings), true),
            (format!("{}\nvencido", n.projects), false),
            ("".to_string(), true),
            ("Atendimento\n212 na fila".to_string(), true),
            ("".to_string(), true),
            (format!("{}\n47 alertas", n.access), false),
            ("Contrato\nminuta 38".to_string(), true),
        ];
        for (slot, (text, gives_light)) in LIT_SLOTS.into_iter().zip(monitors) {
            let place = slot_place(slot);
            let yaw: f32 = if slot.side > 0 { 0.0 } else { 180.0 };
            let layers = bank_layer(slot.bank);
            self.panel(
                0.55,
                0.32,
                place.transform_point3(v3(0.0, 1.07, -0.112)),
                if text.is_empty() { SCREEN } else { SCREEN_BLANK },
                yaw,
                layers,
            );
            if gives_light {
                self.light(place.transform_point3(v3(0.0, 1.1, 0.3)), v3(0.45, 0.8, 0.75), 0.9, 2.8, layers)
            }
            self.write(
                &text,
                Lettering {
                    at: place.transform_point3(v3(0.0, 1.07, -0.105)),
                    yaw,
                    pixel: 0.0066,
                    color: pale,
                    limit: 0.52,
                    layers,
                    ..plain
                },
            )
        }
    }

    /// The name of each room over its door.
    fn signs(&mut self) {
        let signs: [(&str, f32, f32, f32, u32); 18] = [
            ("DEPÓSITO", 8.88, -37.5, -90.0, L_OPEN),
            ("RH", 8.88, -29.0, -90.0, L_OPEN),
            ("ELEVADOR", 8.88, -20.0, -90.0, L_OPEN),
            ("BANHEIRO FEMININO", 8.88, -12.0, -90.0, L_OPEN),
            ("BANHEIRO MASCULINO", 8.88, -4.0, -90.0, L_OPEN),
            ("RH", 13.5, -33.62, 180.0, L_STORAGE),
            ("DEPÓSITO", 13.5, -33.38, 0.0, L_HR),
            ("ELEVADOR", 14.5, -24.62, 180.0, L_HR),
            ("RH", 14.5, -24.38, 0.0, L_HALL),
            ("TI", -14.88, -12.0, 90.0, L_OPEN),
            ("JURÍDICO", -14.96, -4.5, 90.0, L_OPEN),
            ("SERVIDORES", -5.5, -58.38, 0.0, L_OPEN),
            ("RECEPÇÃO", -13.5, -48.46, 0.0, L_OPEN),
            ("COZINHA", 7.5, -95.0, 0.0, L_OPEN),
            ("COPA", -15.5, -95.0, 0.0, L_OPEN),
            ("SALA 6", 6.04, -72.5, 90.0, L_OPEN),
            ("REUNIÃO GRANDE", -16.96, -74.5, 90.0, L_OPEN),
            ("TREINAMENTO", -16.96, -88.5, 90.0, L_OPEN),
        ];
        for (text, x, z, yaw, layers) in signs {
            self.write(
                text,
                Lettering {
                    at: v3(x, HEIGHT - 0.45, z),
                    yaw,
                    pixel: 0.02,
                    color: v3(0.5, 0.62, 0.8),
                    centered: true,
                    limit: 0.0,
                    layers,
                },
            )
        }
    }
}

/// The screen of a glass room where the systems complain, by its face.
pub const ROOM_TV: Stand = Stand { at: Vec3 { x: -3.86, y: 0.0, z: -90.5 }, yaw: 90.0 };

impl Area {
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.x && p.x <= self.x + self.width && p.z >= self.z && p.z <= self.z + self.depth
    }
}
