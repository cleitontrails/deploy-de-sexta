//! The vertices as they go to the video card: 40 bytes instead of the 60 of the meshes. Without a
//! card of its own, that is memory of the computer.

use super::rl::Part;
use crate::prelude::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PackedVertex {
    at: [f32; 3],
    normal: [i8; 4],
    uv: [f32; 2],
    /// The light it reflects, and the tile and finish.
    albedo: [u16; 4],
    glow: [u16; 4],
}

impl PackedVertex {
    /// Between this one and another: only where it is and where it looks at change.
    pub fn toward(&self, other: &PackedVertex, part: f32) -> PackedVertex {
        let mut mixed = *self;
        for i in 0..3 {
            mixed.at[i] = self.at[i].lerp(other.at[i], part);
            mixed.normal[i] = f32::from(self.normal[i]).lerp(f32::from(other.normal[i]), part) as i8
        }
        mixed
    }

    /// Only where it is and where it looks at. See `with`.
    pub fn stand(&self) -> Pinned {
        Pinned { at: self.at.map(|c| (c * Pinned::STEPS).round() as i16), normal: self.normal }
    }

    /// The same corner in another pose, with the light that it reflects there.
    pub fn with(&self, stand: &Pinned, albedo: [u16; 4]) -> PackedVertex {
        PackedVertex { at: stand.at.map(|c| f32::from(c) / Pinned::STEPS), normal: stand.normal, albedo, ..*self }
    }

    pub fn albedo(&self) -> [u16; 4] {
        self.albedo
    }

    pub fn place(&self) -> Vec3 {
        v3(self.at[0], self.at[1], self.at[2])
    }

    pub fn put_at(&mut self, at: Vec3) {
        self.at = [at.x, at.y, at.z]
    }

    pub const PARTS: [Part; 5] = [Part::Floats(3), Part::Bytes(4), Part::Floats(2), Part::Halves(4), Part::Halves(4)];

    pub fn new(c: &Corner) -> PackedVertex {
        PackedVertex {
            at: [c.at.x, c.at.y, c.at.z],
            normal: [c.normal.x, c.normal.y, c.normal.z, 0.0].map(|part| (part * 127.0).round() as i8),
            uv: [c.uv.x, c.uv.y],
            albedo: [half(c.color.x), half(c.color.y), half(c.color.z), half(c.kind)],
            glow: [half(c.glow.x), half(c.glow.y), half(c.glow.z), 0],
        }
    }
}

/// A corner of a body in one of its poses, in a quarter of the room: there are many poses.
#[derive(Clone, Copy)]
pub struct Pinned {
    at: [i16; 3],
    normal: [i8; 4],
}

impl Pinned {
    /// In a metre. No body goes farther than four of them from its feet.
    const STEPS: f32 = 8000.0;
}

/// A number in 16 bits: 11 of precision, up to 65504. Only for zero or more.
pub fn half(value: f32) -> u16 {
    // With the exponent of the smaller format, the bits only have to be cut, rounding.
    const REBASED: f32 = f32::from_bits((127 - 112) << 23);
    let bits = (value.clamp(0.0, 65504.0) * REBASED).to_bits();
    ((bits + (1 << 12)) >> 13) as u16
}
