//! Three looks of the time of the PlayStation 2, to choose from: the game itself does not use them.
//! `deploy-de-sexta amostra <atual|a|b|c> ...` draws the same rooms with each one.
//!
//! Here are the looks, the bodies and the textures; `render.rs` draws with them, from inside the renderer.

mod bodies;
#[cfg(test)]
mod bodies_tests;
mod dynamics;
pub mod gl;
pub mod shaders;
mod textures;
mod tool;

pub use bodies::*;
pub use dynamics::*;
pub use textures::*;

/// What the floor gives back.
#[derive(Clone, Copy, PartialEq)]
pub enum Mirror {
    Nothing,
    Everything,
}

/// One way for the whole game to look.
pub struct Style {
    pub name: &'static str,
    /// Of the picture. It always fills a screen of 4 by 3, so the pixels may not be square.
    pub size: (i32, i32),
    /// The parts of the programs that are on, and their numbers.
    pub switches: &'static str,
    /// How many times farther than in the game things keep their detail.
    pub reach: f32,
    /// How much of the dirt of the game is left.
    pub dirt: f32,
    /// Textures of 16 bits.
    pub is_half: bool,
    /// The pixels of each side of the shadow of the flashlight.
    pub shadow: i32,
    /// The same for the lamp that casts one; 0 for none.
    pub lamp_shadow: i32,
    pub mirror: Mirror,
    pub mirror_size: (i32, i32),
    /// Of the dust in the air; 0 for none.
    pub mist_size: (i32, i32),
    /// The pixels of each side of a texture.
    pub texture: usize,
    /// How many motes of dust, and how many puffs of smoke where it burns.
    pub motes: i32,
    pub puffs: i32,
    pub has_wide_halo: bool,
}

/// As the horror games of the time: lines of television, fog that moves, film.
const FAITHFUL: Style = Style {
    name: "a",
    size: (640, 448),
    switches: "
#define LAMP_SHADOW
#define HEAT
#define MOTES 0.8
#define SOFT 6
#define SPREAD 0.0030
#define FOG vec3(0.0046, 0.0054, 0.0050)
#define AMBIENT vec3(0.0016, 0.0021, 0.0024)
#define BOUNCE 0.003
#define STEPS 16
#define MISTY
#define TORCH_MIST 0.0030
#define LAMP_MIST 0.0075
#define HALO 0.24
#define EDGES 1
#define EXPOSURE 1.30
#define SATURATION 0.62
#define SHADE vec3(0.95, 1.03, 0.98)
#define BRIGHT vec3(1.05, 1.0, 0.88)
#define CORNERS 1.0
#define GRAIN 0.115
#define GRAIN_SIZE 2
",
    reach: 1.5,
    dirt: 1.0,
    is_half: true,
    shadow: 768,
    lamp_shadow: 768,
    mirror: Mirror::Nothing,
    mirror_size: (0, 0),
    mist_size: (320, 224),
    texture: 256,
    motes: 420,
    puffs: 150,
    has_wide_halo: false,
};

/// Everything the machine could do, and nothing in front of it.
const CLEAN: Style = Style {
    name: "b",
    size: (640, 480),
    switches: "
#define LAMP_SHADOW
#define BUMP 0.006
#define MOTES 0.35
#define SOFT 7
#define SPREAD 0.0042
#define FOG vec3(0.0012, 0.0018, 0.0024)
#define AMBIENT vec3(0.0015, 0.0020, 0.0030)
#define BOUNCE 0.0045
#define MIRROR 1.15
#define HALO 0.34
#define EDGES 2
#define EXPOSURE 1.40
#define SATURATION 1.06
#define SHADE vec3(0.97, 1.0, 1.04)
#define BRIGHT vec3(1.03, 1.0, 0.96)
#define CORNERS 0.35
#define GRAIN 0.0
#define GRAIN_SIZE 1
",
    reach: 1.5,
    dirt: 0.42,
    is_half: false,
    shadow: 1024,
    lamp_shadow: 768,
    mirror: Mirror::Everything,
    mirror_size: (320, 240),
    mist_size: (0, 0),
    texture: 256,
    motes: 200,
    puffs: 110,
    has_wide_halo: false,
};

/// The most that a common video card gives: everything of the other two, and what they do not have.
const AMBITIOUS: Style = Style {
    name: "c",
    size: (960, 720),
    switches: "
#define LAMP_SHADOW
#define BUMP 0.0075
#define SKIN
#define WIDENING
#define CORNER_SHADE
#define HEAT
#define LENS 0.012
#define MOTES 1.0
#define SOFT 14
#define SPREAD 0.0030
#define FOG vec3(0.0014, 0.0021, 0.0025)
#define AMBIENT vec3(0.0015, 0.0021, 0.0031)
#define BOUNCE 0.0055
#define STEPS 24
#define MISTY
#define TORCH_MIST 0.0016
#define LAMP_MIST 0.0045
#define MIRROR 1.2
#define HALO 0.32
#define EDGES 2
#define EXPOSURE 1.70
#define SATURATION 0.98
#define SHADE vec3(0.94, 1.01, 1.06)
#define BRIGHT vec3(1.05, 1.0, 0.93)
#define CORNERS 0.6
#define GRAIN 0.022
#define GRAIN_SIZE 1
",
    reach: 2.0,
    dirt: 0.8,
    is_half: false,
    shadow: 2048,
    lamp_shadow: 1536,
    mirror: Mirror::Everything,
    mirror_size: (640, 480),
    mist_size: (480, 360),
    texture: 512,
    motes: 700,
    puffs: 240,
    has_wide_halo: true,
};

static STYLES: [Style; 3] = [FAITHFUL, CLEAN, AMBITIOUS];

impl Style {
    /// None for the look of the game.
    pub fn named(name: &str) -> Option<&'static Style> {
        STYLES.iter().find(|s| s.name == name)
    }

    pub fn surface(&self) -> Option<u32> {
        let (vertex, fragment) = shaders::surface(self);
        crate::gfx::rl::program(&vertex, &fragment)
    }
}
