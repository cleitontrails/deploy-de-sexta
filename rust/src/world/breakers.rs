//! The breakers: each one puts out the lights of its part of the floor for a while. In that dark
//! Daniel sees about half as far, unless the flashlight is on.

use crate::prelude::*;

pub struct Sector {
    pub name: &'static str,
    pub area: Area,
    pub breaker: Stand,
}

const fn sector(name: &'static str, area: Area, x: f32, z: f32, yaw: f32) -> Sector {
    Sector { name, area, breaker: Stand { at: Vec3 { x, y: 0.0, z }, yaw } }
}

const fn area(west: f32, north: f32, east: f32, south: f32) -> Area {
    Area { x: west, z: north, width: east - west, depth: south - north }
}

/// The first one that holds a point counts.
pub const SECTORS: [Sector; 11] = [
    sector("MESAS, SUL", area(-15.0, -35.0, 9.0, 0.1), 5.11, -23.0, -90.0),
    sector("MESAS, NORTE", area(-15.0, -68.0, 9.0, -35.0), 5.11, -43.0, -90.0),
    sector("MESAS, OESTE", area(-30.1, -68.0, -15.0, -23.0), -29.99, -43.0, 90.0),
    sector("TI E JURÍDICO", area(-30.1, -23.0, -15.0, 0.1), -29.99, -16.0, 90.0),
    sector("SALAS A LESTE", area(9.0, -30.5, 16.1, 0.1), 8.89, -9.0, -90.0),
    sector("MESAS, LESTE", area(9.0, -68.0, 27.1, -30.5), 18.0, -30.61, 180.0),
    sector("RECEPÇÃO", area(-19.1, -85.0, 9.0, -68.0), -10.5, -80.39, 0.0),
    sector("AUDITÓRIO", area(9.0, -85.0, 27.1, -68.0), 11.8, -84.89, 0.0),
    sector("BANHEIROS", area(9.0, -103.0, 27.1, -85.0), 9.11, -92.0, 90.0),
    sector("SALAS DE VIDRO", area(-30.1, -133.0, 9.0, -85.0), 8.89, -90.0, -90.0),
    sector("COPA E COZINHA", area(-71.6, -153.1, 9.1, -124.0), -40.0, -152.99, 0.0),
];

pub fn sector_of(at: Vec3) -> Option<usize> {
    SECTORS.iter().position(|s| s.area.holds(at))
}

#[derive(Clone, Copy, Default)]
pub struct Breaker {
    pub dark_left: f32,
    /// Until it can be used again.
    pub rest_left: f32,
    /// With a new fuse: all its lights, and a shorter rest between two uses.
    pub is_powered: bool,
}

impl Plan {
    pub fn breakers(&mut self) {
        for s in SECTORS {
            let layers = zone_of(s.breaker.point(v3(0.0, 0.0, 0.5))).map_or(L_OPEN, layers_of);
            let place = s.breaker.place();
            self.thing("disjuntor", 0, place, layers, Mesh::breaker_box);
        }
    }
}

impl Office {
    /// Without light because of a breaker or of the main board, not only because it is night.
    pub fn is_dark_at(&self, at: Vec3) -> bool {
        self.sabotage.is_done(Job::Power) || sector_of(at).is_some_and(|i| self.breakers[i].dark_left > 0.0)
    }

    /// Whether the light keeps on without the breakers: the servers have batteries, the stairs and the
    /// exit are for emergencies, and the elevator brings its own.
    pub fn is_light_out(&self, light: &Light) -> bool {
        light.layers & (L_SERVERS | L_STAIRS | L_CABIN) == 0
            && flat_distance(light.at, EXIT_AT) > 2.0
            && self.is_dark_at(light.at)
    }

    /// Whether a new fuse is giving light there.
    pub fn is_powered_at(&self, at: Vec3) -> bool {
        self.breakers.iter().any(|b| b.is_powered)
            && sector_of(at).is_some_and(|i| self.breakers[i].is_powered && self.breakers[i].dark_left <= 0.0)
    }

    pub fn takes_fuse(&self, i: usize) -> bool {
        self.held() == Some(Thing::Fuse) && !self.breakers[i].is_powered
    }

    pub fn use_breaker(&mut self, i: usize) {
        let s = &SECTORS[i];
        let at = s.breaker.point(v3(0.0, 1.4, 0.0));
        if self.takes_fuse(i) {
            self.spend_held();
            self.breakers[i] = Breaker { is_powered: true, ..Breaker::default() };
            self.sound(S_SWITCH, at, 4.0);
            self.make_noise(s.breaker.at, self.tuning.breaker_noise);
            return;
        }
        let b = self.breakers[i];
        if b.dark_left > 0.0 || b.rest_left > 0.0 {
            self.sound(S_DENIED_NEAR, at, -4.0);
            return;
        }
        let t = self.tuning;
        let rest_left = if b.is_powered { t.fused_breaker_rest } else { t.breaker_rest };
        self.breakers[i] = Breaker { dark_left: t.breaker_seconds, rest_left, ..b };
        self.sound(S_SWITCH, at, 4.0);
        self.make_noise(s.breaker.at, t.breaker_noise);
        self.on_blackout(i)
    }

    pub fn tick_breakers(&mut self, delta: f32) {
        for i in 0..self.breakers.len() {
            let b = &mut self.breakers[i];
            if b.dark_left > 0.0 {
                b.dark_left -= delta;
                if b.dark_left <= 0.0 {
                    b.dark_left = 0.0;
                    self.sound(S_SWITCH, SECTORS[i].breaker.point(v3(0.0, 1.4, 0.0)), 0.0)
                }
            } else {
                b.rest_left = (b.rest_left - delta).max(0.0);
            }
        }
        self.player.dark = self.is_dark_at(self.player.at);
    }
}

impl Mesh {
    /// The small lamp of a breaker, from the place of its box.
    pub fn pilot_light(&mut self, at: Transform, color: Vec3) {
        self.block(at, v3(0.08, 0.05, 0.03), v3(0.0, 1.68, 0.09), color, BULB, Vec3::ZERO)
    }
}
