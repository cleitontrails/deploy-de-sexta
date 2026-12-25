//! The plan of the floor that Tab opens over the game, which goes on underneath: only what has already
//! been visited, with north up.

use super::interface::{Anchor, Interface, ink};
use crate::prelude::*;

/// Pixels of each metre.
const SCALE: f32 = 2.0;
const LEFT: f32 = 208.0;
const TOP: f32 = 14.0;
const NORTH_WEST: (f32, f32) = (-33.0, -110.5);
const NAMES_LEFT: f32 = 10.0;
const NAMES_TOP: f32 = 42.0;
const NAME_HEIGHT: f32 = 11.0;
/// The zones by their numbers. The small rooms come first, so that room 6 is number 6; then the other
/// short names, and in a column of their own the long ones.
const ORDER: [usize; ZONES.len()] = [
    19, 20, 21, 22, 23, 24, 6, 7, 8, 9, 13, 14, 15, 16, 17, // the first column
    0, 1, 2, 3, 4, 5, 10, 11, 12, 18,
];
const FIRST_COLUMN: usize = 15;
/// Where the long names begin.
pub const LONG_NAMES_LEFT: f32 = 88.0;
#[cfg(test)]
pub const NAMES_RIGHT: f32 = LEFT - 2.0;

pub fn on_map(at: Vec3) -> (f32, f32) {
    ((at.x - NORTH_WEST.0) * SCALE + LEFT, (at.z - NORTH_WEST.1) * SCALE + TOP)
}

/// The number of each zone.
pub fn zone_number(zone: usize) -> usize {
    ORDER.iter().position(|z| *z == zone).unwrap_or(0) + 1
}

/// The piece of the floor whose flames close the way out.
pub fn closed_piece(o: &Office) -> Option<&Piece> {
    let fire = o.fire.as_ref()?;
    Some(&fire.pieces[fire.blocked?])
}

/// The zones with a name on the map, in the order of their numbers: what was visited, and where the fire
/// closes the way, which whoever has to go around it needs to know.
pub fn known_zones(o: &Office) -> Vec<usize> {
    let closed = closed_piece(o).map(|p| p.zone);
    ORDER.into_iter().filter(|zone| o.visited[*zone] || closed == Some(*zone)).collect()
}

/// A zone as it is in the list, and where: the left and the top.
pub fn name_on_map(zone: usize, known: &[usize]) -> (String, f32, f32) {
    let number = zone_number(zone);
    let is_long = |zone: usize| zone_number(zone) > FIRST_COLUMN;
    let above = known.iter().filter(|z| is_long(**z) == is_long(zone) && zone_number(**z) < number).count();
    let left = if is_long(zone) { LONG_NAMES_LEFT } else { NAMES_LEFT };
    (format!("{number} {}", place_name(zone)), left, NAMES_TOP + NAME_HEIGHT * above as f32)
}

fn color_of(zone: usize) -> (f32, f32, f32) {
    match zone {
        0 | 1 => (0.24, 0.28, 0.26),
        2..=5 => (0.38, 0.38, 0.35),
        14..=16 => (0.36, 0.29, 0.2),
        17.. => (0.17, 0.32, 0.38),
        _ => (0.3, 0.25, 0.36),
    }
}

impl Interface {
    fn area(&self, a: Area, inset: f32, color: (f32, f32, f32)) {
        let (x, y) = on_map(v3(a.x, 0.0, a.z));
        let (width, height) = (a.width * SCALE, a.depth * SCALE);
        self.fill(x + inset, y + inset, width - inset * 2.0, height - inset * 2.0, ink(color.0, color.1, color.2, 1.0))
    }

    pub fn draw_map(&self, o: &Office) {
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let pale_of_fire = (1.0, 0.92, 0.6);
        let known = known_zones(o);
        self.fill(0.0, 0.0, 320.0, 240.0, ink(0.0, 0.0, 0.0, 0.78));
        // The first ones are inside the last ones.
        for zone in (0..ZONES.len()).rev() {
            if o.visited[zone] {
                self.area(ZONES[zone].area, 0.0, (0.62, 0.64, 0.6));
                self.area(ZONES[zone].area, 1.0, color_of(zone))
            } else if zone == 13 && o.visited[14] {
                self.area(ZONES[zone].area, 1.0, (0.04, 0.04, 0.04))
            }
        }
        if let Some(fire) = &o.fire {
            if let Some(p) = closed_piece(o) {
                self.area(p.area, -1.0, pale_of_fire)
            }
            for (i, p) in fire.pieces.iter().enumerate() {
                if fire.strength(i) > 0.0 && (o.visited[p.zone] || fire.blocked == Some(i)) {
                    self.area(p.area, 1.0, (0.95, 0.35 + 0.15 * (o.elapsed * 9.0 + i as f32).sin(), 0.08))
                }
            }
        }
        for d in &o.doors {
            let near = |side: f32| placed_yaw(d.spot.at, d.spot.yaw).transform_point3(v3(0.0, 0.0, side * 0.6));
            if [near(-1.0), near(1.0)].into_iter().filter_map(zone_of).any(|zone| o.visited[zone]) {
                let (x, y) = on_map(d.spot.at);
                self.fill(x - 1.0, y - 1.0, 2.0, 2.0, ink(0.85, 0.5, 0.2, 1.0))
            }
        }
        if o.visited[14] {
            let (x, y) = on_map(EXIT_AT);
            self.fill(x - 4.0, y - 2.0, 5.0, 5.0, ink(0.2, 0.9, 0.4, 1.0))
        }
        for zone in known.iter().copied() {
            // Of a zone never visited there is only the piece on fire.
            let a = closed_piece(o).filter(|_| !o.visited[zone]).map_or(ZONES[zone].area, |p| p.area);
            // The middle of the reception is behind the servers' door.
            let middle = if zone == 14 && o.visited[zone] {
                v3(-4.0, 0.0, -53.0)
            } else {
                v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
            };
            let (x, y) = on_map(middle);
            self.text(&zone_number(zone).to_string(), x, y - 6.0, 0.0, Anchor::Middle, 1.0, pale);
        }
        self.draw_player_on_map(o);
        let here = where_is(o.player.at);
        self.text("Você está aqui:", NAMES_LEFT, 16.0, 0.0, Anchor::Left, 1.0, ink(1.0, 0.92, 0.4, 1.0));
        self.text(&here, NAMES_LEFT, 27.0, 0.0, Anchor::Left, 1.0, ink(1.0, 0.92, 0.4, 1.0));
        let closed = closed_piece(o).map(|p| p.zone);
        for zone in known.iter().copied() {
            let (name, x, y) = name_on_map(zone, &known);
            let color = if closed == Some(zone) { ink(1.0, 0.55, 0.15, 1.0) } else { pale };
            self.text(&name, x, y, 0.0, Anchor::Left, 1.0, color);
        }
        self.text("Tab fecha", 136.0, 16.0, 0.0, Anchor::Left, 1.0, ink(0.6, 0.6, 0.56, 1.0));
    }

    /// An arrow that points to where the player looks.
    fn draw_player_on_map(&self, o: &Office) {
        let (x, y) = on_map(o.player.at);
        let ahead = forward_of(o.player.yaw);
        let color = ink(1.0, 0.92, 0.25, 1.0);
        for (size, shade) in [(2.0, ink(0.0, 0.0, 0.0, 1.0)), (0.0, color)] {
            self.fill((x - 1.0 - size * 0.5).floor(), (y - 1.0 - size * 0.5).floor(), 3.0 + size, 3.0 + size, shade);
            for step in 3..=8 {
                let (tip_x, tip_y) = (x + ahead.x * step as f32, y + ahead.z * step as f32);
                self.fill((tip_x - size * 0.5).floor(), (tip_y - size * 0.5).floor(), 1.0 + size, 1.0 + size, shade)
            }
        }
    }
}
