//! Rounded low-poly shapes: bevelled boxes, tubes and skins stretched over rings.

use crate::prelude::*;

pub const fn stuff(tile: u32, tint: Vec3, scale: f32) -> Look {
    Look { tile, tint, scale: Vec2 { x: scale, y: scale }, ..PAINT }
}

/// The same giving light of its own colour.
pub const fn shining(look: Look, energy: f32) -> Look {
    Look { glow: WHITE, energy, ..look }
}

pub const fn grey(level: f32) -> Vec3 {
    v3(level, level, level)
}

/// A cut across a tube: its middle, and the half axes that go around it.
#[derive(Clone, Copy)]
pub struct Ring {
    pub at: Vec3,
    pub x: Vec3,
    pub z: Vec3,
    pub shade: f32,
}

/// Where a skin begins and ends.
#[derive(Clone, Copy)]
pub struct Wrap {
    pub sides: usize,
    /// In radians, from the front (-Z) to the right (+X).
    pub from: f32,
    pub to: f32,
    /// 1 is an ellipse; smaller is squarer.
    pub square: f32,
    pub closed: bool,
}

pub const fn round(sides: usize) -> Wrap {
    Wrap { sides, from: 0.0, to: TAU, square: 1.0, closed: true }
}

impl Mesh {
    pub fn is_fine(&self) -> bool {
        matches!(self.detail, FINE | RICH)
    }

    /// The sides of something round, fewer from afar.
    pub fn sides_of(&self, sides: usize) -> usize {
        match self.detail {
            FINE => sides,
            RICH => sides * 8 / 5,
            PLAIN => (sides * 3 / 5).max(4),
            _ => (sides * 2 / 5).max(3),
        }
    }

    pub fn vertex(&mut self, at: Vec3, normal: Vec3, uv: Vec2, shade: f32, s: Look) -> u16 {
        self.put(at, normal, uv, grey(shade), s);
        (self.vertices.len() - 1) as u16
    }

    pub fn quad(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.indices.extend([a, b, c, a, c, d])
    }

    /// A box with round edges, cut every half metre so that light and texture bend little. When they
    /// would be smaller than a pixel, they stay square: that is 12 triangles instead of 108.
    pub fn rounded(&mut self, place: Transform, size: Vec3, radius: f32, s: Look) {
        let half = size.scale(0.5);
        if size.x.max(size.y).max(size.z) > 0.08 {
            self.blockers.push(Blocker::of_box(place, size))
        }
        // The high graphics see the edges of what is smaller, and the bend of what is larger.
        let least = if self.detail == RICH { 0.0035 } else { 0.0125 };
        let is_bent = self.detail == RICH && radius >= 0.0125;
        let r = if radius < least || !self.is_fine() { 0.0 } else { radius.min(half.x).min(half.y).min(half.z) };
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let along = |axis: usize| [half.x, half.y, half.z][axis];
        let cell = [0.5, 1.0, 4.0, 0.5][self.detail as usize];
        let steps = |h: f32| {
            let inner = h - r;
            let cuts = (inner * 2.0 / cell).ceil().max(1.0) as usize;
            let mut all: Vec<f32> = (0..=cuts).map(|i| -inner + inner * 2.0 * i as f32 / cuts as f32).collect();
            if r > 0.0 {
                if is_bent {
                    // Half of the way around the corner.
                    all.insert(0, -inner - r * 0.414);
                    all.push(inner + r * 0.414)
                }
                all.insert(0, -h);
                all.push(h);
            }
            all
        };
        let shift = place.translation;
        for n in 0..3 {
            let (u, v) = ((n + 1) % 3, (n + 2) % 3);
            let (us, vs) = (steps(along(u)), steps(along(v)));
            for side in [1.0_f32, -1.0] {
                let first = self.vertices.len();
                for b in &vs {
                    for a in &us {
                        let on = axes[n].scale(side * along(n)).add(axes[u].scale(*a)).add(axes[v].scale(*b));
                        let core = v3(
                            on.x.clamp(r - half.x, half.x - r),
                            on.y.clamp(r - half.y, half.y - r),
                            on.z.clamp(r - half.z, half.z - r),
                        );
                        let normal = if r > 0.0 { on.sub(core).normalize_or_zero() } else { axes[n].scale(side) };
                        let p = core.add(normal.scale(r));
                        let flat = match n {
                            0 => Vec2::new(p.z + shift.z, -p.y),
                            1 => Vec2::new(p.x + shift.x, p.z + shift.z),
                            _ => Vec2::new(p.x + shift.x, -p.y),
                        };
                        let uv = Vec2::new(flat.x * s.scale.x + s.offset.x, flat.y * s.scale.y + s.offset.y);
                        self.vertex(place.transform_point3(p), place.transform_vector3(normal), uv, 1.0, s);
                    }
                }
                let line = us.len();
                for row in 0..vs.len() - 1 {
                    for column in 0..line - 1 {
                        let a = (first + row * line + column) as u16;
                        let (b, c, d) = (a + 1, a + 1 + line as u16, a + line as u16);
                        if side > 0.0 { self.quad(a, b, c, d) } else { self.quad(a, d, c, b) }
                    }
                }
            }
        }
    }

    /// A flat rectangle of `cuts` cells; `u` and `v` are its sides, and the normal is `u` x `v`.
    #[allow(clippy::too_many_arguments)]
    pub fn sheet(&mut self, corner: Vec3, u: Vec3, v: Vec3, cuts: (usize, usize), from: Vec2, to: Vec2, s: Look) {
        let normal = u.cross(v).normalize_or_zero();
        let first = self.vertices.len();
        for row in 0..=cuts.1 {
            for column in 0..=cuts.0 {
                let (a, b) = (column as f32 / cuts.0 as f32, row as f32 / cuts.1 as f32);
                let uv = Vec2::new(from.x.lerp(to.x, a), from.y.lerp(to.y, b));
                self.vertex(corner.add(u.scale(a)).add(v.scale(b)), normal, uv, 1.0, s);
            }
        }
        let line = cuts.0 + 1;
        for row in 0..cuts.1 {
            for column in 0..cuts.0 {
                let a = (first + row * line + column) as u16;
                self.quad(a, a + 1, a + 1 + line as u16, a + line as u16)
            }
        }
    }

    /// A skin over the rings, with smooth light. `turns` is how many times the texture goes around.
    pub fn skin(&mut self, rings: &[Ring], wrap: Wrap, turns: f32, s: Look) {
        let wrap = Wrap { sides: self.sides_of(wrap.sides), ..wrap };
        // From afar, every other ring; never the first nor the last.
        let last = rings.len() - 1;
        let whole = rings;
        let fewer: Vec<Ring>;
        let rings = if self.detail == ROUGH && last > 2 {
            fewer =
                rings.iter().enumerate().filter(|(i, _)| *i == last || i % 2 == 0 && *i + 1 != last).map(|(_, r)| *r).collect();
            &fewer[..]
        } else if self.detail == RICH && wrap.closed {
            fewer = finer_rings(rings);
            &fewer[..]
        } else {
            rings
        };
        // The finer rings of the high graphics hide no more light than the ones they come from.
        for r in if self.detail == RICH { whole } else { rings } {
            let radius = r.x.length().min(r.z.length());
            if radius > 0.03 {
                self.blockers.push(Blocker::Ball { at: r.at, radius: radius * 0.85 })
            }
        }
        let first = self.vertices.len();
        let begin = self.indices.len();
        let mut run = 0.0;
        for (i, r) in rings.iter().enumerate() {
            if i > 0 {
                run += r.at.distance(rings[i - 1].at);
            }
            for k in 0..=wrap.sides {
                let part = k as f32 / wrap.sides as f32;
                let turn = wrap.from + (wrap.to - wrap.from) * part;
                let bend = |c: f32| c.signum() * c.abs().powf(wrap.square);
                let out = r.x.scale(bend(turn.sin())).sub(r.z.scale(bend(turn.cos())));
                self.vertex(r.at.add(out), out, Vec2::new(part * turns, run * s.scale.y), r.shade, s);
            }
        }
        let line = (wrap.sides + 1) as u16;
        for i in 0..rings.len() as u16 - 1 {
            for k in 0..wrap.sides as u16 {
                let a = first as u16 + i * line + k;
                self.quad(a, a + 1, a + 1 + line, a + line)
            }
        }
        if wrap.closed {
            for (i, row) in [(0, 0), (rings.len() - 1, rings.len() as u16 - 1)] {
                let r = rings[i];
                let axis = r.at.sub(rings[if i == 0 { 1 } else { i - 1 }].at).normalize_or_zero();
                let middle = self.vertex(r.at, axis, Vec2::new(0.5, run * s.scale.y * f32::from(i > 0)), r.shade, s);
                for k in 0..wrap.sides as u16 {
                    let a = first as u16 + row * line + k;
                    self.indices.extend(if i == 0 { [middle, a + 1, a] } else { [middle, a, a + 1] })
                }
            }
        }
        self.face_outwards(first, begin);
        self.smooth(first, begin)
    }

    /// The normals still point away from the middle: turns the triangles the same way.
    fn face_outwards(&mut self, first: usize, begin: usize) {
        let mut agree = 0.0;
        for t in self.indices[begin..].as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| self.vertices[i as usize]);
            agree += b.at.sub(a.at).cross(c.at.sub(a.at)).dot(a.normal.add(b.normal).add(c.normal).normalize_or_zero());
        }
        debug_assert!(first < self.vertices.len());
        if agree < 0.0 {
            for t in self.indices[begin..].as_chunks_mut::<3>().0 {
                t.swap(1, 2)
            }
        }
    }

    /// Normals from the triangles since `begin`, shared by the corners in the same place.
    pub fn smooth(&mut self, first: usize, begin: usize) {
        // Which place each corner is in, and what the triangles there add up to.
        let mut places: QuickMap<(i32, i32, i32), usize> = QuickMap::default();
        let cell = |c: f32| (c * 4000.0).round_ties_even() as i32;
        let place_of: Vec<usize> = self.vertices[first..]
            .iter()
            .map(|c| {
                let next = places.len();
                *places.entry((cell(c.at.x), cell(c.at.y), cell(c.at.z))).or_insert(next)
            })
            .collect();
        let mut sums = vec![Vec3::ZERO; places.len()];
        let mut is_used = vec![false; places.len()];
        for t in self.indices[begin..].as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| self.vertices[i as usize].at);
            let n = b.sub(a).cross(c.sub(a));
            for place in t.map(|i| place_of[i as usize - first]) {
                sums[place] = sums[place].add(n);
                is_used[place] = true
            }
        }
        for (c, place) in self.vertices[first..].iter_mut().zip(place_of) {
            if is_used[place] {
                c.normal = sums[place].normalize_or_zero()
            }
        }
    }

    /// A bent tube through points, each with its half width and half depth. `side` is roughly where
    /// its width goes.
    pub fn limb(&mut self, points: &[(Vec3, f32, f32)], side: Vec3, wrap: Wrap, turns: f32, s: Look) {
        let rings: Vec<Ring> = (0..points.len())
            .map(|i| {
                let (at, wide, deep) = points[i];
                let before = points[i.saturating_sub(1)].0;
                let after = points[(i + 1).min(points.len() - 1)].0;
                let along = after.sub(before).normalize_or_zero();
                let z = side.cross(along).normalize_or_zero();
                let x = along.cross(z).normalize_or_zero();
                Ring { at, x: x.scale(wide), z: z.scale(deep), shade: 1.0 }
            })
            .collect();
        self.skin(&rings, wrap, turns, s)
    }

    /// A solid of revolution around the Y of its place: radius and height, from the bottom.
    pub fn turned(&mut self, place: Transform, outline: &[(f32, f32)], sides: usize, s: Look) {
        let rings: Vec<Ring> = outline
            .iter()
            .map(|(r, y)| Ring {
                at: place.transform_point3(v3(0.0, *y, 0.0)),
                x: place.x.scale(*r),
                z: place.z.scale(*r),
                shade: 1.0,
            })
            .collect();
        self.skin(&rings, round(sides), 1.0, s)
    }

    /// An egg.
    pub fn ball(&mut self, place: Transform, half: Vec3, sides: usize, s: Look) {
        let rows = (sides / 2).max(3);
        let rings: Vec<Ring> = (0..=rows)
            .map(|i| {
                let turn = PI * (0.04 + 0.92 * i as f32 / rows as f32);
                let r = turn.sin();
                Ring {
                    at: place.transform_point3(v3(0.0, -turn.cos() * half.y, 0.0)),
                    x: place.x.scale(half.x * r),
                    z: place.z.scale(half.z * r),
                    shade: 1.0,
                }
            })
            .collect();
        self.skin(&rings, round(sides), 1.0, s)
    }
}
