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
    pub const PARTS: [Part; 5] = [Part::Floats(3), Part::Bytes(4), Part::Floats(2), Part::Halves(4), Part::Halves(4)];

    /// From one vertex of a `Mesh`.
    pub fn new(v: &[f32; VERTEX_FLOATS]) -> PackedVertex {
        let byte = |part: f32| (part * 127.0).round() as i8;
        PackedVertex {
            at: [v[0], v[1], v[2]],
            normal: [byte(v[3]), byte(v[4]), byte(v[5]), 0],
            uv: [v[6], v[7]],
            albedo: [half(v[8]), half(v[9]), half(v[10]), half(v[14])],
            glow: [half(v[11]), half(v[12]), half(v[13]), 0],
        }
    }
}

/// A number in 16 bits: 11 of precision, up to 65504. Only for zero or more.
pub fn half(value: f32) -> u16 {
    // With the exponent of the smaller format, the bits only have to be cut, rounding.
    const REBASED: f32 = f32::from_bits((127 - 112) << 23);
    let bits = (value.clamp(0.0, 65504.0) * REBASED).to_bits();
    ((bits + (1 << 12)) >> 13) as u16
}
