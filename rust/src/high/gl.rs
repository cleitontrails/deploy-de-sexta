//! The OpenGL that raylib loads but does not offer: textures in layers, filters and mirrored drawing.

use crate::gfx::rl;
use std::ffi::c_void;

type Bind = unsafe extern "system" fn(u32, u32);
type Generate = unsafe extern "system" fn(i32, *mut u32);
type Image3 = unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
type Fill3 = unsafe extern "system" fn(u32, i32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
type Text = unsafe extern "system" fn(u32) -> *const u8;
type Set = unsafe extern "system" fn(u32, u32, i32);
type One = unsafe extern "system" fn(u32);

#[allow(non_upper_case_globals)]
unsafe extern "C" {
    static glad_glBindTexture: Option<Bind>;
    static glad_glGenTextures: Option<Generate>;
    static glad_glTexImage3D: Option<Image3>;
    static glad_glTexSubImage3D: Option<Fill3>;
    static glad_glGetString: Option<Text>;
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
const LINEAR_BETWEEN_SIZES: i32 = 0x2703;
const TO_THE_EDGE: i32 = 0x812F;
const RGBA: u32 = 0x1908;
const RGBA8: i32 = 0x8058;
const BYTES: u32 = 0x1401;

macro_rules! gl {
    ($name:ident($($arg:expr),*)) => {
        // SAFETY: raylib filled the pointer when it opened the window, and only numbers go in, or a
        // slice as long as the call says.
        unsafe { ($name.expect("OpenGL 3.3"))($($arg),*) }
    };
}

/// Room for square pictures of the same size, one behind the other.
pub fn layers(side: usize, count: usize) -> u32 {
    let mut id = 0;
    gl!(glad_glGenTextures(1, &mut id));
    rl::keep_texture(id);
    gl!(glad_glBindTexture(LAYERS, id));
    gl!(glad_glTexImage3D(LAYERS, 0, RGBA8, side as i32, side as i32, count as i32, 0, RGBA, BYTES, std::ptr::null()));
    gl!(glad_glBindTexture(LAYERS, 0));
    id
}

pub fn fill_layer(id: u32, side: usize, layer: usize, pixels: &[[u8; 4]]) {
    assert_eq!(pixels.len(), side * side);
    gl!(glad_glBindTexture(LAYERS, id));
    let w = side as i32;
    gl!(glad_glTexSubImage3D(LAYERS, 0, 0, 0, layer as i32, w, w, 1, RGBA, BYTES, pixels.as_ptr().cast()));
    gl!(glad_glBindTexture(LAYERS, 0));
}

/// With all of them there, makes the smaller copies for the distance.
pub fn finish_layers(id: u32) {
    gl!(glad_glBindTexture(LAYERS, id));
    gl!(glad_glGenerateMipmap(LAYERS));
    gl!(glad_glTexParameteri(LAYERS, SMALLER, LINEAR_BETWEEN_SIZES));
    gl!(glad_glTexParameteri(LAYERS, LARGER, LINEAR));
    gl!(glad_glBindTexture(LAYERS, 0));
}

/// Whether a video card draws, and not the processor in its place.
pub fn has_card() -> bool {
    const RENDERER: u32 = 0x1F01;
    // SAFETY: with the window open, OpenGL gives back a text of its own that ends in zero, or nothing.
    let name = unsafe {
        let text = (glad_glGetString.expect("OpenGL 3.3"))(RENDERER);
        if text.is_null() {
            return false;
        }
        std::ffi::CStr::from_ptr(text.cast()).to_string_lossy()
    };
    is_card(&name)
}

/// By the name that OpenGL gives to what draws.
pub fn is_card(name: &str) -> bool {
    let name = name.to_lowercase();
    let by_processor = ["llvmpipe", "softpipe", "swrast", "software", "swiftshader", "gdi generic", "basic render"];
    !name.is_empty() && !by_processor.iter().any(|known| name.contains(known))
}

#[test]
fn a_video_card_is_told_from_the_processor_by_its_name() {
    for card in [
        "Mesa Intel(R) UHD Graphics 770 (ADL-S GT1)",
        "NVIDIA GeForce RTX 3060/PCIe/SSE2",
        "AMD Radeon RX 6600",
        "Intel(R) UHD Graphics 770",
    ] {
        assert!(is_card(card), "{card}")
    }
    for none in [
        "llvmpipe (LLVM 15.0.7, 256 bits)",
        "softpipe",
        "GDI Generic",
        "D3D12 (Microsoft Basic Render Driver)",
        "Software Rasterizer",
        "",
    ] {
        assert!(!is_card(none), "{none}")
    }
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
