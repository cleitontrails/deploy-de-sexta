//! Meshes made of boxes, panels, leaves and lathed solids, ready to be sent to the GPU.

use crate::prelude::*;

/// Position 3, normal 3, texture 2, light it reflects 3, light it gives 3, tile and finish 1.
pub const VERTEX_FLOATS: usize = 15;

#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub lo: Vec3,
    pub hi: Vec3,
}

impl Default for Mesh {
    fn default() -> Mesh {
        Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            lo: Vec3 { x: 100000.0, y: 100000.0, z: 100000.0 },
            hi: Vec3 { x: -100000.0, y: -100000.0, z: -100000.0 },
        }
    }
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len() / VERTEX_FLOATS
    }
}

/// A transform from a position and Euler angles in degrees, in Godot's order (Y, X, Z).
pub fn placed(at: Vec3, degrees: Vec3) -> Transform {
    Transform::from_translation(at)
        .mul(Transform::from_rotation_y(radians(degrees.y)))
        .mul(Transform::from_rotation_x(radians(degrees.x)))
        .mul(Transform::from_rotation_z(radians(degrees.z)))
}

pub fn placed_yaw(at: Vec3, yaw_degrees: f32) -> Transform {
    placed(at, v3(0.0, yaw_degrees, 0.0))
}

impl Mesh {
    pub fn put(&mut self, p: Vec3, n: Vec3, uv: Vec2, color: Vec3, look: Look) {
        let paint = to_linear(color);
        let tint = to_linear(look.tint);
        let mut glow = to_linear(look.glow).scale(look.energy);
        let kind: f32 = match look.finish {
            Finish::Lit => 0.0,
            Finish::Glass => 100.0,
            Finish::Beacon => 200.0,
            Finish::Cutout => 300.0,
        };
        if look.finish == Finish::Beacon {
            glow = tint.scale(look.energy);
        }
        self.vertices.extend([
            p.x,
            p.y,
            p.z,
            n.x,
            n.y,
            n.z,
            uv.x,
            uv.y,
            paint.x * tint.x,
            paint.y * tint.y,
            paint.z * tint.z,
            paint.x * glow.x,
            paint.y * glow.y,
            paint.z * glow.z,
            kind + (look.tile as f32),
        ]);
        self.lo = v3(self.lo.x.min(p.x), self.lo.y.min(p.y), self.lo.z.min(p.z));
        self.hi = v3(self.hi.x.max(p.x), self.hi.y.max(p.y), self.hi.z.max(p.z));
    }

    pub fn triangles(&mut self, first: usize, order: &[usize]) {
        for i in order {
            self.indices.push((first + i) as u16)
        }
    }

    /// A box; `center` and `degrees` are inside `at`. Faces are cut every metre, which keeps the
    /// snapping and the affine mapping of the textures under control.
    pub fn block(&mut self, at: Transform, size: Vec3, center: Vec3, color: Vec3, look: Look, degrees: Vec3) {
        let place = at.mul(placed(center, degrees));
        self.sides(place, size, color, look, Vec3::ZERO)
    }

    /// `shift` moves the texture, so that neighbouring walls continue each other.
    pub fn sides(&mut self, place: Transform, size: Vec3, color: Vec3, look: Look, shift: Vec3) {
        let x = v3(1.0, 0.0, 0.0);
        let y = v3(0.0, 1.0, 0.0);
        let z = v3(0.0, 0.0, 1.0);
        // Normal, then the two directions that turn counterclockwise around it.
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (x, z.scale(-1.0), y),
            (x.scale(-1.0), z, y),
            (y, x, z.scale(-1.0)),
            (y.scale(-1.0), x, z),
            (z, x, y),
            (z.scale(-1.0), x.scale(-1.0), y),
        ];
        for face in faces {
            self.face(place, size, face.0, face.1, face.2, color, look, shift)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn face(&mut self, place: Transform, size: Vec3, n: Vec3, u: Vec3, v: Vec3, color: Vec3, look: Look, shift: Vec3) {
        let across = u.stretch(size);
        let upward = v.stretch(size);
        let columns = across.length().ceil().max(1.0) as usize;
        let rows = upward.length().ceil().max(1.0) as usize;
        let corner = n.stretch(size).sub(across).sub(upward).scale(0.5);
        let normal = place.transform_vector3(n);
        let first = self.vertex_count();
        for row in 0..=rows {
            for column in 0..=columns {
                let p =
                    corner.add(across.scale((column as f32) / (columns as f32))).add(upward.scale((row as f32) / (rows as f32)));
                let q = p.add(shift);
                let flat = if n.y.abs() > 0.5 {
                    Vec2::new(q.x, q.z)
                } else if n.x.abs() > 0.5 {
                    Vec2::new(q.z, -q.y)
                } else {
                    Vec2::new(q.x, -q.y)
                };
                let uv = Vec2::new(flat.x * look.scale.x + look.offset.x, flat.y * look.scale.y + look.offset.y);
                self.put(place.transform_point3(p), normal, uv, color, look)
            }
        }
        let line = columns + 1;
        for row in 0..rows {
            for column in 0..columns {
                let a = row * line + column;
                self.triangles(first, &[a, a + 1, a + line + 1, a, a + line + 1, a + line])
            }
        }
    }

    /// A flat picture facing +Z of its place, showing the whole texture.
    pub fn panel(&mut self, place: Transform, width: f32, height: f32, look: Look) {
        self.picture(place, width, height, Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0), WHITE, look)
    }

    /// The same, with a part of the texture: `from` is its top left corner and `to` the bottom right.
    #[allow(clippy::too_many_arguments)]
    pub fn picture(&mut self, place: Transform, width: f32, height: f32, from: Vec2, to: Vec2, color: Vec3, look: Look) {
        let n = place.transform_vector3(Vec3::Z);
        let first = self.vertex_count();
        let corners: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for c in corners {
            let p = v3((c.0 - 0.5) * width, (c.1 - 0.5) * height, 0.0);
            let uv = Vec2::new(from.x + (to.x - from.x) * c.0, to.y + (from.y - to.y) * c.1);
            self.put(place.transform_point3(p), n, uv, color, look)
        }
        self.triangles(first, &[0, 1, 2, 0, 2, 3])
    }

    /// Broad leaf growing along -Z and bending down, visible from both sides.
    pub fn leaf(&mut self, place: Transform, length: f32, width: f32, droop: f32, color: Vec3) {
        let widths: [f32; 4] = [0.25, 1.0, 0.85, 0.08];
        for side in 0..2 {
            let n = place.transform_vector3(if side == 0 { Vec3::Y } else { Vec3::Y.scale(-1.0) });
            let first = self.vertex_count();
            for i in 0..4 {
                let t = (i as f32) / 3.0;
                for edge in [-1.0_f32, 1.0] {
                    let p = v3(edge * width * 0.5 * widths[i], -droop * t * t, -length * t);
                    self.put(place.transform_point3(p), n, Vec2::new(0.5 + 0.5 * edge * widths[i], 1.0 - t), color, LEAF)
                }
            }
            for i in 0..3 {
                let a = i * 2;
                if side == 0 {
                    self.triangles(first, &[a, a + 1, a + 2, a + 1, a + 3, a + 2])
                } else {
                    self.triangles(first, &[a, a + 2, a + 1, a + 1, a + 2, a + 3])
                }
            }
        }
    }

    /// A solid of revolution around Y. Each point of the outline is (radius, height), from the bottom.
    pub fn lathe(&mut self, place: Transform, outline: &[(f32, f32)], segments: usize, color: Vec3, look: Look) {
        let first = self.vertex_count();
        let last = outline.len() - 1;
        for i in 0..=last {
            let below = outline[if i == 0 { 0 } else { i - 1 }];
            let above = outline[if i == last { last } else { i + 1 }];
            for s in 0..=segments {
                let turn = (s as f32) / (segments as f32);
                let x = (turn * TAU).sin();
                let z = (turn * TAU).cos();
                let n = v3(x * (above.1 - below.1), below.0 - above.0, z * (above.1 - below.1)).normalize_or_zero();
                let p = v3(x * outline[i].0, outline[i].1, z * outline[i].0);
                self.put(
                    place.transform_point3(p),
                    place.transform_vector3(n),
                    Vec2::new(turn, 1.0 - (i as f32) / (last as f32)),
                    color,
                    look,
                )
            }
        }
        let line = segments + 1;
        for i in 0..last {
            for s in 0..segments {
                let a = i * line + s;
                self.triangles(first, &[a, a + 1, a + line + 1, a, a + line + 1, a + line])
            }
        }
    }
}
