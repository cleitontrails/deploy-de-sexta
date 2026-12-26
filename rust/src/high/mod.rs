//! The high graphics: finer textures and bodies, shadows, a wet floor, dust in the light and a camera
//! in front of it all. The light graphics, for whoever has no video card, are those of `gfx/`.
//!
//! Here are the qualities, the bodies and the textures; `render.rs` draws with them, from inside the renderer.

mod bodies;
#[cfg(test)]
mod bodies_tests;
mod details;
mod dynamics;
pub mod gl;
pub mod shaders;
mod textures;
mod tool;

pub use bodies::*;
pub use dynamics::*;
pub use textures::*;

use crate::rules::Quality;

/// What changes from one quality to another. The look is the same in all of them.
pub struct Style {
    /// Of the picture of the room, before it is enlarged to the window. Like the two sizes below, for a window of
    /// 4:3: in the others there is more to the sides.
    pub size: (i32, i32),
    /// The pixels of each side of the shadow of the flashlight, and of the lamp that casts one.
    pub shadow: i32,
    pub lamp_shadow: i32,
    /// The room upside down that the floor shows.
    pub mirror_size: (i32, i32),
    /// Of the dust in the air.
    pub mist_size: (i32, i32),
    /// How many motes of dust, and how many puffs of smoke where it burns.
    pub motes: i32,
    pub puffs: i32,
    /// How many times farther than in the light graphics things keep their detail.
    pub reach: f32,
    /// The parts of the programs that are on, and their numbers.
    switches: &'static str,
}

const LOW: Style = Style {
    size: (640, 480),
    shadow: 1024,
    lamp_shadow: 768,
    mirror_size: (320, 240),
    mist_size: (240, 180),
    motes: 350,
    puffs: 120,
    reach: 1.4,
    switches: "
#define SOFT 6
#define LAMP_SOFT 3
#define STEPS 12
#define CORNER_TAPS 6
",
};

/// The one the player chose among the proposals.
const MEDIUM: Style = Style {
    size: (960, 720),
    shadow: 2048,
    lamp_shadow: 1536,
    mirror_size: (640, 480),
    mist_size: (480, 360),
    motes: 700,
    puffs: 240,
    reach: 2.0,
    switches: "
#define WIDENING
#define SOFT 14
#define LAMP_SOFT 5
#define STEPS 24
#define CORNER_TAPS 12
",
};

const HIGH: Style = Style {
    size: (1280, 960),
    shadow: 2048,
    lamp_shadow: 2048,
    mirror_size: (960, 720),
    mist_size: (640, 480),
    reach: 2.6,
    ..MEDIUM
};

static STYLES: [Style; 3] = [LOW, MEDIUM, HIGH];

impl Style {
    pub fn of(quality: Quality) -> &'static Style {
        &STYLES[quality as usize]
    }

    pub fn surface(&self) -> Option<u32> {
        let (vertex, fragment) = shaders::surface(self);
        crate::gfx::rl::program(&vertex, &fragment)
    }
}
