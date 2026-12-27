//! The canteen in three parts again, games, counters and tables, with two ways through each division.

use super::*;

/// Of each tall shelf, from its west face to the east one.
pub const SHELF_THICK: f32 = 0.6;

/// The two divisions: where the west face of each is and the north and south ends of its shelves. Between
/// them are the passages, two in each, out of line with the ones of the other.
pub const DIVISIONS: [(f32, [(f32, f32); 3]); 2] = [
    (-51.9, [(-153.0, -149.5), (-146.5, -140.0), (-137.0, -133.0)]),
    (-30.4, [(-153.0, -147.5), (-144.5, -138.5), (-135.5, -133.0)]),
];

impl Plan {
    pub(super) fn divide_the_canteen(&mut self) {
        for (x, shelves) in DIVISIONS {
            for (north, south) in shelves {
                let middle = v3(x + SHELF_THICK * 0.5, 0.0, (north + south) * 0.5);
                self.solid(middle.add(v3(0.0, TALL_SHELF * 0.5, 0.0)), v3(SHELF_THICK, TALL_SHELF, south - north));
                self.tall_shelf(middle, south - north)
            }
        }
    }

    /// Wood, open to both sides but for the board in the middle, full of what nobody took home. Along Z,
    /// and built as the walls are, in pieces that the lights can take.
    fn tall_shelf(&mut self, middle: Vec3, long: f32) {
        let parts = (long / 1.4).ceil().max(1.0) as usize;
        let part = long / parts as f32;
        let mut rng = Rng::seeded((middle.x.abs() * 10.0 + middle.z.abs()) as u64);
        for i in 0..parts {
            let at = middle.add(v3(0.0, 0.0, (i as f32 + 0.5) * part - long * 0.5));
            self.case(v3(0.05, TALL_SHELF - 0.1, part), at.add(v3(0.0, TALL_SHELF * 0.5, 0.0)), WOOD_DARK, L_OPEN);
            for level in 0..5 {
                let y = 0.06 + 0.66 * level as f32;
                self.case(v3(SHELF_THICK, 0.05, part), at.add(v3(0.0, y, 0.0)), WOOD, L_OPEN);
                if level == 4 {
                    continue;
                }
                for side in [-1.0_f32, 1.0] {
                    if rng.unit_f32() < 0.3 {
                        continue;
                    }
                    let size = v3(0.22, rng.range_f32(0.2, 0.55), rng.range_f32(0.3, part - 0.2));
                    let off = rng.range_f32(-0.5, 0.5) * (part - 0.1 - size.z);
                    let look = [CARDBOARD, CARDBOARD, DRAWERS, PLASTIC_DARK][rng.below(4)];
                    self.case(size, at.add(v3(side * 0.15, y + 0.025 + size.y * 0.5, off)), look, L_OPEN)
                }
            }
            // Dead pots on top, one piece yes, one no.
            if i % 2 == 0 {
                let top = at.add(v3(0.0, TALL_SHELF - 0.2, 0.0));
                let chunk = self.chunk(L_OPEN, top, Reach::Always);
                self.chunks[chunk].mesh.dry_plant(top, 0.45, &mut rng)
            }
        }
        for end in [-1.0_f32, 1.0] {
            for side in [-1.0_f32, 1.0] {
                let at = middle.add(v3(side * (SHELF_THICK * 0.5 - 0.03), TALL_SHELF * 0.5, end * (long * 0.5 - 0.03)));
                self.case(v3(0.06, TALL_SHELF, 0.06), at, IRON, L_OPEN)
            }
        }
    }
}

const TALL_SHELF: f32 = super::closed::TALL;
