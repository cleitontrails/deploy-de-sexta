//! Rounded low-poly shapes: bevelled boxes, tubes and skins stretched over rings.

use crate::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    /// Multiplies the texture; the baked shadow of the corners goes in here.
    pub color: Vec3,
    /// Light it gives, or the light of what never moves, already baked.
    pub glow: Vec3,
    pub tile: u32,
    /// How much of the ceiling lamp reaches it.
    pub lamp: f32,
}

/// What a surface is made of.
#[derive(Clone, Copy)]
pub struct Coat {
    pub tile: u32,
    pub tint: Vec3,
    /// Repeats of the texture per metre.
    pub scale: f32,
    pub glow: f32,
}

pub const fn stuff(tile: u32, tint: Vec3, scale: f32) -> Coat {
    Coat { tile, tint, scale, glow: 0.0 }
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

#[derive(Clone, Default)]
pub struct Form {
    pub corners: Vec<Corner>,
    pub indices: Vec<u16>,
}

impl Form {
    pub fn put(&mut self, at: Vec3, normal: Vec3, uv: Vec2, color: Vec3, s: Coat) -> u16 {
        let color = to_linear(color.stretch(s.tint));
        self.corners.push(Corner { at, normal, uv, color, glow: color.scale(s.glow), tile: s.tile, lamp: 1.0 });
        (self.corners.len() - 1) as u16
    }

    pub fn quad(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.indices.extend([a, b, c, a, c, d])
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// A box with round edges, cut every half metre so that light and texture bend little. When they
    /// would be smaller than a pixel, they stay square: that is 12 triangles instead of 108.
    pub fn rounded(&mut self, place: Transform, size: Vec3, radius: f32, s: Coat) {
        let half = size.scale(0.5);
        let r = if radius < 0.0125 { 0.0 } else { radius.min(half.x).min(half.y).min(half.z) };
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let along = |axis: usize| [half.x, half.y, half.z][axis];
        let steps = |h: f32| {
            let inner = h - r;
            let cuts = (inner * 2.0 / 0.5).ceil().max(1.0) as usize;
            let mut all: Vec<f32> = (0..=cuts).map(|i| -inner + inner * 2.0 * i as f32 / cuts as f32).collect();
            if r > 0.0 {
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
                let first = self.corners.len();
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
                        let uv = Vec2::new(flat.x * s.scale, flat.y * s.scale);
                        self.put(place.transform_point3(p), place.transform_vector3(normal), uv, WHITE, s);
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
    pub fn sheet(&mut self, corner: Vec3, u: Vec3, v: Vec3, cuts: (usize, usize), from: Vec2, to: Vec2, s: Coat) {
        let normal = u.cross(v).normalize_or_zero();
        let first = self.corners.len();
        for row in 0..=cuts.1 {
            for column in 0..=cuts.0 {
                let (a, b) = (column as f32 / cuts.0 as f32, row as f32 / cuts.1 as f32);
                let uv = Vec2::new(from.x.lerp(to.x, a), from.y.lerp(to.y, b));
                self.put(corner.add(u.scale(a)).add(v.scale(b)), normal, uv, WHITE, s);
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

    /// A whole texture facing the +Z of its place.
    pub fn picture(&mut self, place: Transform, width: f32, height: f32, s: Coat) {
        let corner = place.transform_point3(v3(-width * 0.5, -height * 0.5, 0.0));
        let (u, v) = (place.x.scale(width), place.y.scale(height));
        self.sheet(corner, u, v, (2, 2), Vec2::new(0.0, 0.999), Vec2::new(0.999, 0.0), s)
    }

    /// A skin over the rings, with smooth light. `turns` is how many times the texture goes around.
    pub fn skin(&mut self, rings: &[Ring], wrap: Wrap, turns: f32, s: Coat) {
        let first = self.corners.len();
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
                self.put(r.at.add(out), out, Vec2::new(part * turns, run * s.scale), grey(r.shade), s);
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
                let middle = self.put(r.at, axis, Vec2::new(0.5, run * s.scale * f32::from(i > 0)), grey(r.shade), s);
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
            let [a, b, c] = t.map(|i| self.corners[i as usize]);
            agree += b.at.sub(a.at).cross(c.at.sub(a.at)).dot(a.normal.add(b.normal).add(c.normal).normalize_or_zero());
        }
        debug_assert!(first < self.corners.len());
        if agree < 0.0 {
            for t in self.indices[begin..].as_chunks_mut::<3>().0 {
                t.swap(1, 2)
            }
        }
    }

    /// Normals from the triangles since `begin`, shared by the corners in the same place.
    pub fn smooth(&mut self, first: usize, begin: usize) {
        let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 4000.0).round() as i32);
        let mut sums: HashMap<[i32; 3], Vec3> = HashMap::new();
        for t in self.indices[begin..].as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| self.corners[i as usize].at);
            let n = b.sub(a).cross(c.sub(a));
            for p in [a, b, c] {
                let sum = sums.entry(key(p)).or_insert(Vec3::ZERO);
                *sum = sum.add(n);
            }
        }
        for c in &mut self.corners[first..] {
            if let Some(n) = sums.get(&key(c.at)) {
                c.normal = n.normalize_or_zero();
            }
        }
    }

    /// A bent tube through points, each with its half width and half depth. `side` is roughly where
    /// its width goes.
    pub fn limb(&mut self, points: &[(Vec3, f32, f32)], side: Vec3, wrap: Wrap, turns: f32, s: Coat) {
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
    pub fn turned(&mut self, place: Transform, outline: &[(f32, f32)], sides: usize, s: Coat) {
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
    pub fn ball(&mut self, place: Transform, half: Vec3, sides: usize, s: Coat) {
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
