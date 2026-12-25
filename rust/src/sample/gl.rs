//! The OpenGL that raylib loads but does not offer: textures in layers, filters and mirrored drawing.

use crate::gfx::rl;
use std::ffi::c_void;

type Bind = unsafe extern "system" fn(u32, u32);
type Generate = unsafe extern "system" fn(i32, *mut u32);
type Image3 = unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
type Set = unsafe extern "system" fn(u32, u32, i32);
type One = unsafe extern "system" fn(u32);

#[allow(non_upper_case_globals)]
unsafe extern "C" {
    static glad_glBindTexture: Option<Bind>;
    static glad_glGenTextures: Option<Generate>;
    static glad_glTexImage3D: Option<Image3>;
    static glad_glTexParameteri: Option<Set>;
    static glad_glGenerateMipmap: Option<One>;
    static glad_glFrontFace: Option<One>;
}

const FLAT: u32 = 0x0DE1;
const LAYERS: u32 = 0x8C1A;
const SMALLER: u32 = 0x2801;
const LARGER: u32 = 0x2800;
const ACROSS: u32 = 0x2802;
const DOWN: u32 = 0x2803;
const NEAREST: i32 = 0x2600;
const LINEAR: i32 = 0x2601;
const LINEAR_IN_NEAREST_SIZE: i32 = 0x2701;
const TO_THE_EDGE: i32 = 0x812F;
const RGB: u32 = 0x1907;
const RGBA: u32 = 0x1908;
const RGBA8: i32 = 0x8058;
const RGB565: i32 = 0x8D62;
const BYTES: u32 = 0x1401;
const SHORT_565: u32 = 0x8363;

macro_rules! gl {
    ($name:ident($($arg:expr),*)) => {
        // SAFETY: raylib filled the pointer when it opened the window, and only numbers go in, or a
        // slice as long as the call says.
        unsafe { ($name.expect("OpenGL 3.3"))($($arg),*) }
    };
}

/// The colours of a texture in layers.
pub enum Pixels {
    Full(Vec<[u8; 4]>),
    /// Five, six and five bits, as most textures of the time: half of the memory.
    Half(Vec<u16>),
}

/// Square pictures of the same size, one behind the other, with smaller copies for the distance.
pub fn layers(pixels: &Pixels, side: usize, count: usize) -> u32 {
    let mut id = 0;
    gl!(glad_glGenTextures(1, &mut id));
    gl!(glad_glBindTexture(LAYERS, id));
    let (w, n) = (side as i32, count as i32);
    match pixels {
        Pixels::Full(p) => {
            assert_eq!(p.len(), side * side * count);
            gl!(glad_glTexImage3D(LAYERS, 0, RGBA8, w, w, n, 0, RGBA, BYTES, p.as_ptr().cast()))
        }
        Pixels::Half(p) => {
            assert_eq!(p.len(), side * side * count);
            gl!(glad_glTexImage3D(LAYERS, 0, RGB565, w, w, n, 0, RGB, SHORT_565, p.as_ptr().cast()))
        }
    }
    gl!(glad_glGenerateMipmap(LAYERS));
    gl!(glad_glTexParameteri(LAYERS, SMALLER, LINEAR_IN_NEAREST_SIZE));
    gl!(glad_glTexParameteri(LAYERS, LARGER, LINEAR));
    gl!(glad_glBindTexture(LAYERS, 0));
    id
}

/// In the first slot, where the program of the surfaces looks for them.
pub fn enable_layers(id: u32) {
    rl::texture_slot(0);
    gl!(glad_glBindTexture(LAYERS, id))
}

/// How a flat texture is read between its pixels; never past its edges.
pub fn filter(texture: u32, is_smooth: bool) {
    let how = if is_smooth { LINEAR } else { NEAREST };
    gl!(glad_glBindTexture(FLAT, texture));
    for (what, value) in [(SMALLER, how), (LARGER, how), (ACROSS, TO_THE_EDGE), (DOWN, TO_THE_EDGE)] {
        gl!(glad_glTexParameteri(FLAT, what, value))
    }
    gl!(glad_glBindTexture(FLAT, 0))
}

/// In a mirror, what turned one way turns the other.
pub fn mirror_faces(is_mirrored: bool) {
    gl!(glad_glFrontFace(if is_mirrored { 0x0900 } else { 0x0901 }))
}
