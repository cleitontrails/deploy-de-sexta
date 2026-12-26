//! What was left across the corridors: carts, boxes and a tipped desk that leave a way through which
//! only one gets at a time, and no way around them inside the corridor.

use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choke {
    Cart,
    Cartons,
    Desk,
}

/// What it is and where it stands, against one of the walls of its corridor.
pub const CHOKES: [(Choke, Area); 5] = [
    // The main corridor, between the glass rooms, by the foyer and by the reception.
    (Choke::Cart, Area { x: 7.1, z: -113.6, width: 1.9, depth: 1.2 }),
    (Choke::Desk, Area { x: 7.1, z: -93.1, width: 1.9, depth: 1.2 }),
    (Choke::Cartons, Area { x: 7.1, z: -77.6, width: 1.9, depth: 1.2 }),
    // The north-west corridor and the middle one.
    (Choke::Cartons, Area { x: -16.0, z: -124.1, width: 2.9, depth: 1.2 }),
    (Choke::Cart, Area { x: -5.6, z: -97.0, width: 1.2, depth: 1.9 }),
];

/// Of each box that stops whoever walks.
const HIGH: f32 = 1.3;

impl Plan {
    pub(super) fn choke_the_corridors(&mut self) {
        for (kind, a) in CHOKES {
            let along_x = a.width > a.depth;
            let long = (a.width.max(a.depth) * 10.0).round() as u64;
            let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
            self.solid(middle.add(v3(0.0, HIGH * 0.5, 0.0)), v3(a.width, HIGH, a.depth));
            let place = placed_yaw(middle, if along_x { 0.0 } else { 90.0 });
            let (name, build): (&'static str, fn(&mut Mesh, u64)) = match kind {
                Choke::Cart => ("carrinho", Mesh::mail_carts),
                Choke::Cartons => ("caixas", Mesh::carton_pile),
                Choke::Desk => ("mesa tombada", Mesh::tipped_desk),
            };
            let layers = zone_of(middle).map_or(L_OPEN, layers_of);
            self.thing(name, long, place, layers, build)
        }
    }
}

impl Mesh {
    /// A cardboard box standing on what is at `y`, a little askew.
    fn carton(&mut self, x: f32, y: f32, z: f32, size: Vec3, turn: f32) {
        let at = placed_yaw(v3(x, y, z), turn);
        self.box_of(at, size, v3(0.0, size.y * 0.5, 0.0), CARDBOARD);
        self.box_of(at, v3(0.09, 0.004, size.z + 0.004), v3(0.0, size.y, 0.0), SHEET)
    }

    /// Mail carts end to end with what they carried; `variant` is the length of it all in decimetres.
    pub fn mail_carts(&mut self, variant: u64) {
        let length = variant as f32 * 0.1;
        let mut rng = Rng::seeded(variant);
        let count = (length / 0.95).floor().max(1.0) as usize;
        let each = length / count as f32;
        for i in 0..count {
            let x = (i as f32 + 0.5) * each - length * 0.5;
            let width = each - 0.1;
            for y in [0.22_f32, 0.72] {
                self.box_of(HERE, v3(width, 0.04, 0.7), v3(x, y, 0.0), METAL)
            }
            for side in [-1.0_f32, 1.0] {
                for end in [-1.0_f32, 1.0] {
                    let post = v3(x + side * (width * 0.5 - 0.02), 0.55, end * 0.33);
                    self.box_of(HERE, v3(0.035, 0.92, 0.035), post, IRON);
                    self.box_of(HERE, v3(0.05, 0.12, 0.12), v3(post.x, 0.06, post.z), PLASTIC_DARK)
                }
                self.box_of(HERE, v3(0.035, 0.035, 0.7), v3(x + side * (width * 0.5 - 0.02), 1.0, 0.0), IRON)
            }
            for y in [0.24_f32, 0.74] {
                let size = v3(width * rng.range_f32(0.5, 0.8), rng.range_f32(0.25, 0.42), rng.range_f32(0.4, 0.55));
                self.carton(x, y, 0.0, size, rng.range_f32(-14.0, 14.0))
            }
        }
    }

    /// Removal boxes piled without care, with the gaps between columns that make them look left there.
    pub fn carton_pile(&mut self, variant: u64) {
        let length = variant as f32 * 0.1;
        let mut rng = Rng::seeded(variant);
        let columns = (length / 0.6).round().max(1.0) as usize;
        let column = length / columns as f32;
        for i in 0..columns {
            let x = (i as f32 + 0.5) * column - length * 0.5;
            for z in [-0.29_f32, 0.29] {
                let mut y = 0.0;
                for _ in 0..rng.range(2, 4) {
                    let size = v3(column - 0.07, rng.range_f32(0.36, 0.52), 0.5);
                    self.carton(x, y, z, size, rng.range_f32(-5.0, 5.0));
                    y += size.y
                }
            }
        }
    }

    /// A long desk on its side, with what was on it on the floor and a chair's worth of iron behind.
    pub fn tipped_desk(&mut self, variant: u64) {
        let length = variant as f32 * 0.1;
        // The top, standing on its long edge.
        self.soft(HERE, v3(length, 1.0, 0.06), v3(0.0, 0.5, 0.2), 0.02, LAMINATE);
        self.box_of(HERE, v3(length - 0.1, 0.9, 0.02), v3(0.0, 0.5, 0.155), WOOD_DARK);
        for x in [-1.0_f32, 1.0] {
            for y in [0.1_f32, 0.9] {
                self.box_of(HERE, v3(0.06, 0.06, 0.7), v3(x * (length * 0.5 - 0.1), y, -0.18), IRON)
            }
        }
        let mut rng = Rng::seeded(variant);
        for i in 0..7 {
            let x = (i as f32 / 6.0 - 0.5) * (length - 0.5);
            let sheet = placed_yaw(v3(x, 0.004 + 0.001 * i as f32, rng.range_f32(-0.4, 0.0)), rng.range_f32(0.0, 180.0));
            self.box_of(sheet, v3(0.21, 0.004, 0.3), Vec3::ZERO, SHEET)
        }
        self.carton(length * 0.2, 0.0, -0.3, v3(0.45, 0.35, 0.4), 24.0)
    }
}
