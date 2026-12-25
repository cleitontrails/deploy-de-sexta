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
pub const SECTORS: [Sector; 8] = [
    sector("MESAS, SUL", area(-15.0, -24.0, 9.0, 0.1), 5.59, -17.0, 90.0),
    sector("MESAS, NORTE", area(-15.0, -48.5, 9.0, -24.0), 5.59, -33.0, 90.0),
    sector("MESAS, OESTE", area(-33.1, -48.5, -15.0, -23.5), -29.0, -23.61, 180.0),
    sector("TI E JURÍDICO", area(-33.1, -23.5, -15.0, 0.1), -18.6, -23.39, 0.0),
    sector("SALAS A LESTE", area(9.0, -41.1, 18.5, 0.1), 8.89, -26.4, -90.0),
    sector("RECEPÇÃO", area(-15.0, -65.0, 9.0, -48.5), 8.89, -55.0, -90.0),
    sector("SALAS DE VIDRO", area(-32.1, -95.0, 9.0, -65.0), 8.89, -78.5, -90.0),
    sector("COPA E COZINHA", area(-32.1, -110.6, 9.0, -95.0), 8.89, -96.4, -90.0),
];

pub fn sector_of(at: Vec3) -> Option<usize> {
    SECTORS.iter().position(|s| s.area.holds(at))
}

#[derive(Clone, Copy, Default)]
pub struct Breaker {
    pub dark_left: f32,
    /// Until it can be used again.
    pub rest_left: f32,
}

impl Plan {
    pub fn breakers(&mut self) {
        for s in SECTORS {
            let layers = zone_of(s.breaker.point(v3(0.0, 0.0, 0.5))).map_or(L_OPEN, |zone| if zone == 6 { L_IT } else { L_OPEN });
            let place = s.breaker.place();
            let i = self.chunk(layers, s.breaker.at, Reach::Always);
            let mesh = &mut self.chunks[i].mesh;
            mesh.paint(place, v3(0.42, 0.6, 0.08), v3(0.0, 1.45, 0.04), v3(0.5, 0.5, 0.48));
            mesh.paint(place, v3(0.34, 0.4, 0.02), v3(0.0, 1.4, 0.085), DARK_METAL);
            mesh.paint(place, v3(0.07, 0.2, 0.06), v3(0.0, 1.4, 0.11), v3(0.85, 0.16, 0.1));
            mesh.paint(place, v3(0.44, 0.06, 0.01), v3(0.0, 1.1, 0.03), v3(0.85, 0.7, 0.1));
            self.write(
                "DISJUNTOR",
                Lettering {
                    at: s.breaker.point(v3(0.0, 1.84, 0.02)),
                    yaw: s.breaker.yaw,
                    pixel: 0.0095,
                    color: v3(0.8, 0.65, 0.2),
                    centered: true,
                    limit: 0.0,
                    layers,
                },
            )
        }
    }
}

impl Office {
    /// Without light because of a breaker, not only because it is night.
    pub fn is_dark_at(&self, at: Vec3) -> bool {
        sector_of(at).is_some_and(|i| self.breakers[i].dark_left > 0.0)
    }

    /// Whether the light keeps on without the breakers: the servers have batteries, the stairs and the
    /// exit are for emergencies, and the elevator brings its own.
    pub fn is_light_out(&self, light: &Light) -> bool {
        light.layers & (L_SERVERS | L_STAIRS | L_CABIN) == 0
            && flat_distance(light.at, EXIT_AT) > 2.0
            && self.is_dark_at(light.at)
    }

    pub fn use_breaker(&mut self, i: usize) {
        let s = &SECTORS[i];
        let at = s.breaker.point(v3(0.0, 1.4, 0.0));
        let b = self.breakers[i];
        if b.dark_left > 0.0 || b.rest_left > 0.0 {
            self.sound(S_DENIED_NEAR, at, -4.0);
            let left = (b.dark_left + b.rest_left).ceil() as usize;
            self.notice(&format!("Disjuntor quente. Espere {left} s."));
            return;
        }
        let t = self.tuning;
        self.breakers[i] = Breaker { dark_left: t.breaker_seconds, rest_left: t.breaker_rest };
        self.sound(S_SWITCH, at, 4.0);
        self.notice(&format!(
            "{}: sem luz por {} s. Com a lanterna apagada, ele enxerga metade.",
            s.name, t.breaker_seconds as usize
        ));
        self.make_noise(s.breaker.at, t.breaker_noise)
    }

    pub fn tick_breakers(&mut self, delta: f32) {
        for i in 0..self.breakers.len() {
            let b = &mut self.breakers[i];
            if b.dark_left > 0.0 {
                b.dark_left -= delta;
                if b.dark_left <= 0.0 {
                    b.dark_left = 0.0;
                    self.sound(S_SWITCH, SECTORS[i].breaker.point(v3(0.0, 1.4, 0.0)), 0.0);
                    if SECTORS[i].area.holds(self.player.at) {
                        self.notice("A luz voltou.")
                    }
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
