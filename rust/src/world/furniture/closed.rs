//! What closes the floor on top of the approved plan, so that nobody sees far: the tall screens and the
//! rows of filing cabinets of the work areas.

use super::*;

/// Over the eyes of whoever stands and over the camera that follows the player.
pub const TALL: f32 = 3.0;
/// Of a screen, which stands where the backs of two desks meet.
const SCREEN_THICK: f32 = 0.12;
/// Of a row of cabinets, back to back.
const FILES_THICK: f32 = 0.6;
/// The longest piece of a screen.
const PART: f32 = 4.8;
/// Of each half of a zigzag across a street, which is 3.5 m from desk to desk.
const ZIG: f32 = 1.9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tall {
    Screen,
    Files,
}

/// The zigzags across the streets between islands: the middle of the street and where the north half
/// ends to the east. Together the two halves leave no line of sight along the street, and between them
/// there is a way through.
const ZIGZAGS: [(f32, f32); 8] =
    [(-5.5, -3.0), (-15.5, -3.0), (-35.5, -5.6), (-45.5, -3.0), (-55.5, -2.2), (-40.5, 15.0), (-50.5, 17.0), (-60.5, 15.6)];
/// The screens that go across the islands, by the line where the backs of their desks meet.
const CENTRE_SCREENS: [f32; 6] = [-8.0, -18.0, -28.0, -38.0, -48.0, -58.0];
const EAST_SCREENS: [f32; 3] = [-38.0, -48.0, -58.0];
const WEST_SCREENS: [f32; 4] = [-28.0, -38.0, -48.0, -58.0];

/// Everything tall in the work areas, as it stands on the floor.
pub fn dividers() -> Vec<(Tall, Area)> {
    let mut all = Vec::new();
    let mut screen = |x: f32, z: f32, width: f32, depth: f32| all.push((Tall::Screen, Area { x, z, width, depth }));
    let half = SCREEN_THICK * 0.5;
    // Each reaches into the corridor beside it, which is the way around: the aisle along the desks would
    // be one long line of sight.
    for &z in &CENTRE_SCREENS {
        screen(-12.4, z - half, 18.4, SCREEN_THICK)
    }
    // To the east and to the west there is a window wall on the far side: only every other one reaches
    // it, so that no street is left with a single way out.
    for (i, &z) in EAST_SCREENS.iter().enumerate() {
        screen(9.0, z - half, if i == 1 { 18.0 } else { 16.4 }, SCREEN_THICK)
    }
    for (i, &z) in WEST_SCREENS.iter().enumerate() {
        let (from, width) = if i % 2 == 1 { (-30.0, 6.4) } else { (-28.4, 4.8) };
        screen(from, z - half, width, SCREEN_THICK);
        screen(-21.4, z - half, 7.0, SCREEN_THICK)
    }
    // Across the screens, between two desks of each island: nobody looks over the whole row.
    for island in ISLANDS.iter().take(IT_ISLANDS).filter(|i| i.rows == 2) {
        let x = island.x + DESK_SPAN * (island.desks / 2) as f32;
        let z = island.middle();
        // In two parts where a screen already stands.
        let crossed =
            [&CENTRE_SCREENS[..], &EAST_SCREENS, &WEST_SCREENS].concat().contains(&z) && (island.desks > 2 || island.x < -15.0);
        let parts: &[(f32, f32)] = if crossed { &[(-1.0, 0.94), (0.06, 0.94)] } else { &[(-1.0, 2.0)] };
        for &(from, depth) in parts {
            screen(x - half, z + from, SCREEN_THICK, depth)
        }
    }
    let mut files = |x: f32, z: f32, width: f32, depth: f32| all.push((Tall::Files, Area { x, z, width, depth }));
    for (middle, x) in ZIGZAGS {
        files(x - FILES_THICK, middle - 1.75, FILES_THICK, ZIG);
        files(x + 1.4, middle + 1.75 - ZIG, FILES_THICK, ZIG)
    }
    // The aisle between the two columns of the west desks, in the line of each screen.
    for z in WEST_SCREENS {
        files(-24.05, z - FILES_THICK * 0.5, 1.8, FILES_THICK);
        files(-22.75, z + 1.5, 1.8, FILES_THICK)
    }
    all
}

/// Whether a chair drawn out there would be in the way of a zigzag or of a row of cabinets.
pub(super) fn crowds(tall: &[(Tall, Area)], at: Vec3) -> bool {
    tall.iter().filter(|(kind, _)| *kind == Tall::Files).any(|(_, a)| {
        let gap = (at.x - at.x.clamp(a.x, a.x + a.width)).hypot(at.z - at.z.clamp(a.z, a.z + a.depth));
        gap < 0.9
    })
}

impl Plan {
    pub(super) fn close_the_work_areas(&mut self) {
        for (kind, a) in dividers() {
            let along_x = a.width > a.depth;
            let long = a.width.max(a.depth);
            let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
            self.solid(middle.add(v3(0.0, TALL * 0.5, 0.0)), v3(a.width, TALL, a.depth));
            // In parts of one size or nearly, so that few models do for all of them.
            let parts = (long / PART).ceil().max(1.0);
            let part = long / parts;
            let along = if along_x { Vec3::X } else { Vec3::Z };
            let length = (part * 10.0).round() as u64;
            for i in 0..parts as usize {
                let at = middle.add(along.scale((i as f32 + 0.5) * part - long * 0.5));
                let place = placed_yaw(at, if along_x { 0.0 } else { 90.0 });
                match kind {
                    Tall::Screen => self.thing("biombo alto", length, place, L_OPEN, Mesh::tall_screen),
                    Tall::Files => self.thing("arquivo alto", length, place, L_OPEN, Mesh::tall_files),
                }
            }
        }
    }
}

impl Mesh {
    /// A cloth screen on iron posts, along X; `variant` is the length in decimetres.
    pub fn tall_screen(&mut self, variant: u64) {
        let length = variant as f32 * 0.1;
        let cloth = if variant % 2 == 0 { WEAVE } else { FABRIC_DARK };
        let parts = (length / 1.6).ceil().max(1.0) as usize;
        let part = length / parts as f32;
        for i in 0..parts {
            let x = (i as f32 + 0.5) * part - length * 0.5;
            self.box_of(HERE, v3(part - 0.04, TALL - 0.2, 0.08), v3(x, TALL * 0.5 + 0.06, 0.0), cloth);
        }
        for i in 0..=parts {
            let x = (i as f32 * part - length * 0.5).clamp(0.025 - length * 0.5, length * 0.5 - 0.025);
            self.box_of(HERE, v3(0.05, TALL, 0.12), v3(x, TALL * 0.5, 0.0), IRON)
        }
        self.box_of(HERE, v3(length, 0.05, 0.11), v3(0.0, TALL - 0.025, 0.0), IRON)
    }

    /// Steel filing cabinets piled two high, with drawers on both faces and boxes on top, along X.
    pub fn tall_files(&mut self, variant: u64) {
        let length = variant as f32 * 0.1;
        let mut rng = Rng::seeded(variant);
        let columns = (length / 0.6).round().max(1.0) as usize;
        let column = length / columns as f32;
        for i in 0..columns {
            let x = (i as f32 + 0.5) * column - length * 0.5;
            self.box_of(HERE, v3(column - 0.02, 2.4, FILES_THICK - 0.04), v3(x, 1.2, 0.0), DRAWERS);
            for row in 0..6 {
                let y = 0.22 + 0.39 * row as f32;
                // Some were left half open.
                let out = if rng.unit_f32() < 0.06 { 0.07 } else { 0.0 };
                for side in [-1.0_f32, 1.0] {
                    let z = side * (FILES_THICK * 0.5 - 0.02 + out * 0.5);
                    let front = Look { tint: DRAWERS.tint.scale(1.1), ..DRAWERS };
                    self.box_of(HERE, v3(column - 0.1, 0.34, 0.03 + out), v3(x, y, z), front);
                    self.box_of(HERE, v3(0.12, 0.035, 0.012), v3(x, y + 0.07, z + side * (0.02 + out * 0.5)), IRON)
                }
            }
            let tall = rng.range_f32(0.4, TALL - 2.4);
            self.box_of(HERE, v3(column - 0.08, tall, FILES_THICK - 0.1), v3(x, 2.4 + tall * 0.5, 0.0), CARDBOARD)
        }
    }
}
