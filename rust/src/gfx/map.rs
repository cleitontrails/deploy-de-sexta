//! The plan of the floor on the phone: only what has already been visited, with north up.

use super::interface::{Anchor, Interface, ink};
use crate::prelude::*;

/// Pixels of each metre.
const SCALE: f32 = 2.0;
const NORTH_WEST: (f32, f32) = (-71.5, -153.0);
const SOUTH: f32 = 3.5;
const EAST: f32 = 29.0;
/// The strip of the screen of the phone where the plan is: it follows the player north and south.
pub const MAP_TOP: f32 = 36.0;
pub const MAP_BOTTOM: f32 = 150.0;
const NAME_HEIGHT: f32 = 12.0;
/// How many places are named under the plan.
pub const NAMED: usize = 3;
/// The line of the floor at the top of the strip.
fn north_edge(player: Vec3) -> f32 {
    let tall = (MAP_BOTTOM - MAP_TOP) / SCALE;
    (player.z - tall * 0.5).clamp(NORTH_WEST.1, SOUTH - tall)
}

/// The line of the floor at the left of the screen: the floor is wider than it too.
fn west_edge(player: Vec3) -> f32 {
    let wide = PHONE_SCREEN.0 / SCALE;
    (player.x - wide * 0.5).clamp(NORTH_WEST.0, EAST - wide)
}

/// In the screen of the phone, with the player where they are.
pub fn on_map(at: Vec3, player: Vec3) -> (f32, f32) {
    (((at.x - west_edge(player)) * SCALE).round(), ((at.z - north_edge(player)) * SCALE).round() + MAP_TOP)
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

/// The places named under the plan: where the fire closes the way, and then the nearest ones.
pub fn named_zones(o: &Office) -> Vec<usize> {
    let closed = closed_piece(o).map(|p| p.zone);
    let here = zone_of(o.player.at);
    let at = o.player.at;
    let gap = |zone: usize| {
        let a = ZONES[zone].area;
        flat_distance(at, v3(at.x.clamp(a.x, a.x + a.width), 0.0, at.z.clamp(a.z, a.z + a.depth)))
    };
    let mut all: Vec<_> = known_zones(o).into_iter().filter(|zone| here != Some(*zone) || closed == Some(*zone)).collect();
    all.sort_by(|a, b| (closed != Some(*a), gap(*a)).partial_cmp(&(closed != Some(*b), gap(*b))).unwrap());
    all.truncate(NAMED);
    all
}

/// As short as the phone needs.
pub fn name_on_map(zone: usize) -> String {
    format!(
        "{} {}",
        zone_number(zone),
        place_name(zone)
            .replace("Corredor", "Corr.")
            .replace("Banheiro", "Banh.")
            .replace("Feminino", "Fem.")
            .replace("Masculino", "Masc.")
    )
}

fn color_of(zone: usize) -> (f32, f32, f32) {
    match zone {
        Z_CENTRE_DESKS..=Z_EAST_DESKS => (0.24, 0.28, 0.26),
        Z_MAIN_CORRIDOR..=Z_MIDDLE_CORRIDOR | Z_NORTH_WEST_CORRIDOR | Z_FOYER => (0.38, 0.38, 0.35),
        Z_RECEPTION | Z_CANTEEN | Z_KITCHEN => (0.36, 0.29, 0.2),
        Z_HALL_1.. => (0.17, 0.32, 0.38),
        _ => (0.3, 0.25, 0.36),
    }
}

impl Interface {
    fn area(&self, player: Vec3, a: Area, inset: f32, color: (f32, f32, f32)) {
        let (x, y) = on_map(v3(a.x, 0.0, a.z), player);
        let (width, height) = (a.width * SCALE, a.depth * SCALE);
        self.fill(x + inset, y + inset, width - inset * 2.0, height - inset * 2.0, ink(color.0, color.1, color.2, 1.0))
    }

    pub fn paint_map(&self, o: &Office) {
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let pale_of_fire = (1.0, 0.92, 0.6);
        let known = known_zones(o);
        let at = o.player.at;
        // The first ones are inside the last ones.
        for zone in (0..ZONES.len()).rev() {
            if o.visited[zone] {
                self.area(at, ZONES[zone].area, 0.0, (0.62, 0.64, 0.6));
                self.area(at, ZONES[zone].area, 1.0, color_of(zone))
            } else if zone == Z_SERVERS && o.visited[Z_RECEPTION] {
                self.area(at, ZONES[zone].area, 1.0, (0.04, 0.04, 0.04))
            }
        }
        if let Some(fire) = &o.fire {
            if let Some(p) = closed_piece(o) {
                self.area(at, p.area, -1.0, pale_of_fire)
            }
            for (i, p) in fire.pieces.iter().enumerate() {
                if fire.strength(i) > 0.0 && (o.visited[p.zone] || fire.blocked == Some(i)) {
                    self.area(at, p.area, 1.0, (0.95, 0.35 + 0.15 * (o.elapsed * 9.0 + i as f32).sin(), 0.08))
                }
            }
        }
        for d in &o.doors {
            let near = |side: f32| placed_yaw(d.spot.at, d.spot.yaw).transform_point3(v3(0.0, 0.0, side * 0.6));
            if [near(-1.0), near(1.0)].into_iter().filter_map(zone_of).any(|zone| o.visited[zone]) {
                let (x, y) = on_map(d.spot.at, at);
                self.fill(x - 1.0, y - 1.0, 2.0, 2.0, ink(0.85, 0.5, 0.2, 1.0))
            }
        }
        if o.visited[Z_RECEPTION] {
            let (x, y) = on_map(EXIT_AT, at);
            self.fill(x - 4.0, y - 2.0, 5.0, 5.0, ink(0.2, 0.9, 0.4, 1.0))
        }
        for zone in known.iter().copied() {
            // Of a zone never visited there is only the piece on fire.
            let a = closed_piece(o).filter(|_| !o.visited[zone]).map_or(ZONES[zone].area, |p| p.area);
            // The middle of the reception is beside the elevator.
            let middle = if zone == Z_RECEPTION && o.visited[zone] {
                v3(-2.0, 0.0, -74.0)
            } else {
                v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
            };
            let (x, y) = on_map(middle, at);
            self.text(&zone_number(zone).to_string(), x, y - 6.0, 0.0, Anchor::Middle, 1.0, pale);
        }
        self.draw_marks_on_map(o);
        self.draw_player_on_map(o);
        // Over what of the plan goes past the strip.
        let (width, height) = PHONE_SCREEN;
        let back = ink(0.06, 0.08, 0.1, 1.0);
        self.fill(0.0, 0.0, width, MAP_TOP, back);
        self.fill(0.0, MAP_BOTTOM, width, height - MAP_BOTTOM, back);
        self.text(&where_is(at), 3.0, 12.0, width - 6.0, Anchor::Left, 1.0, ink(1.0, 0.92, 0.4, 1.0));
        let closed = closed_piece(o).map(|p| p.zone);
        for (i, zone) in named_zones(o).into_iter().enumerate() {
            let color = if closed == Some(zone) { ink(1.0, 0.55, 0.15, 1.0) } else { pale };
            self.text(&name_on_map(zone), 1.0, MAP_BOTTOM + 1.0 + NAME_HEIGHT * i as f32, 0.0, Anchor::Left, 1.0, color);
        }
    }

    /// Onde procurar os papéis pedidos: o contorno da sala ou do círculo, piscando. Fora da tela, um
    /// ponto na beirada do lado em que fica.
    fn draw_marks_on_map(&self, o: &Office) {
        let at = o.player.at;
        let bright = 0.7 + 0.3 * (o.elapsed * 4.0).sin();
        let gold = ink(1.0, 0.75, 0.2, bright.clamp(0.0, 1.0));
        for (_, region) in o.marks() {
            let (x, y) = on_map(region.center, at);
            let inside = (0.0..PHONE_SCREEN.0).contains(&x) && (MAP_TOP..MAP_BOTTOM).contains(&y);
            if !inside {
                let (x, y) = (x.clamp(3.0, PHONE_SCREEN.0 - 4.0), y.clamp(MAP_TOP + 3.0, MAP_BOTTOM - 4.0));
                self.fill(x - 3.0, y - 3.0, 7.0, 7.0, ink(0.0, 0.0, 0.0, 1.0));
                self.fill(x - 2.0, y - 2.0, 5.0, 5.0, gold);
                continue;
            }
            if region.round {
                let radius = region.area.width * 0.5 * SCALE;
                for k in 0..24 {
                    let turn = k as f32 * TAU / 24.0;
                    self.fill((x + radius * turn.cos()).floor() - 1.0, (y + radius * turn.sin()).floor() - 1.0, 2.0, 2.0, gold)
                }
            } else {
                let (left, top) = on_map(v3(region.area.x, 0.0, region.area.z), at);
                let (width, height) = (region.area.width * SCALE, region.area.depth * SCALE);
                for (bx, by, bw, bh) in [
                    (left, top, width, 2.0),
                    (left, top + height - 2.0, width, 2.0),
                    (left, top, 2.0, height),
                    (left + width - 2.0, top, 2.0, height),
                ] {
                    self.fill(bx, by, bw, bh, gold)
                }
            }
            // Acima do número da sala.
            self.text("?", x, y - 17.0, 0.0, Anchor::Middle, 1.0, gold);
        }
    }

    /// An arrow that points to where the player looks.
    fn draw_player_on_map(&self, o: &Office) {
        let (x, y) = on_map(o.player.at, o.player.at);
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
