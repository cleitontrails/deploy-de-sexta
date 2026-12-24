//! The materials of the game: which texture, tint and glow each surface has. Same table as
//! `tools/level_kit.gd`.

use crate::prelude::*;

/// Index of each texture in the atlas. The order is the one of `TILE_FILES`.
#[allow(dead_code)]
pub const T_PLAIN: u32 = 0;
pub const T_CARPET: u32 = 1;
pub const T_PLANKS: u32 = 2;
pub const T_CEILING: u32 = 3;
pub const T_WALL: u32 = 4;
pub const T_PANELLING: u32 = 5;
pub const T_TILE: u32 = 6;
pub const T_WOOD: u32 = 7;
pub const T_METAL: u32 = 8;
pub const T_FABRIC: u32 = 9;
pub const T_SUIT: u32 = 10;
pub const T_SKIN: u32 = 11;
pub const T_NIGHT_WINDOW: u32 = 12;
pub const T_DOOR: u32 = 13;
pub const T_VENDING: u32 = 14;
pub const T_GLASS: u32 = 15;
pub const T_FACE: u32 = 16;
pub const T_SHIRT: u32 = 17;
pub const T_LEAF: u32 = 18;
pub const T_BALLOON: u32 = 19;
pub const T_MONITOR: u32 = 20;
pub const T_POSTER: u32 = 21;
pub const T_WHITEBOARD: u32 = 22;
pub const T_BADGE: u32 = 23;
pub const T_EXIT_SIGN: u32 = 24;

#[allow(dead_code)]
pub const T_ICON_BADGE: u32 = 25;
pub const T_PLAID: u32 = 26;
pub const T_VEST: u32 = 27;
pub const T_FACE_HOODED: u32 = 28;
pub const T_FACE_STUBBLE: u32 = 29;
pub const T_FACE_LONGBEARD: u32 = 30;
pub const T_FACE_YOUNG: u32 = 31;

/// Not in `TILE_FILES`: the font has a region of its own.
pub const T_FONT: u32 = 32;

/// How the fragment shader treats the surface.
#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    Lit,
    /// Blended; the brightness of the texture is the opacity.
    Glass,
    /// Fades with distance, but the fog never swallows it.
    Beacon,
    /// Letters: only where the texture is opaque.
    Cutout,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub tile: u32,
    pub tint: Vec3,
    /// Repeats of the texture per metre, projected on the faces of the box.
    pub scale: Vec2,
    pub offset: Vec2,
    pub glow: Vec3,
    pub energy: f32,
    pub finish: Finish,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            tile: 0,
            tint: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
            scale: Vec2 { x: 1.0, y: 1.0 },
            offset: Vec2 { x: 0.0, y: 0.0 },
            glow: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            energy: 0.0,
            finish: Finish::Lit,
        }
    }
}

pub const WHITE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
pub const HALF: Vec2 = Vec2 { x: 0.5, y: 0.5 };
pub const TWICE: Vec2 = Vec2 { x: 2.0, y: 2.0 };
pub const TOP: Vec2 = Vec2 { x: 0.0, y: 0.5 };

pub const PAINT: Look = Look {
    tile: 0,
    tint: WHITE,
    scale: Vec2 { x: 1.0, y: 1.0 },
    offset: Vec2 { x: 0.0, y: 0.0 },
    glow: Vec3::ZERO,
    energy: 0.0,
    finish: Finish::Lit,
};

pub const CARPET: Look = Look { tile: T_CARPET, tint: Vec3 { x: 1.3, y: 1.2, z: 1.05 }, scale: HALF, ..PAINT };
pub const PLANKS: Look = Look { tile: T_PLANKS, scale: HALF, ..PAINT };
pub const CEILING: Look = Look { tile: T_CEILING, scale: HALF, ..PAINT };
pub const WALL_WHITE: Look = Look { tile: T_WALL, tint: Vec3 { x: 1.25, y: 1.27, z: 1.35 }, scale: HALF, ..PAINT };
pub const WALL_MEETING: Look = Look { tile: T_WALL, tint: Vec3 { x: 0.95, y: 0.95, z: 0.95 }, scale: HALF, ..PAINT };
pub const WALL_OFFICE: Look = Look { tile: T_WALL, tint: Vec3 { x: 0.9, y: 0.62, z: 0.5 }, scale: HALF, ..PAINT };
pub const PANELLING: Look = Look { tile: T_PANELLING, scale: Vec2 { x: 1.25, y: 1.25 }, ..PAINT };
pub const TILES: Look = Look { tile: T_TILE, ..PAINT };

pub const TILE_WALL: Look =
    Look { tile: T_TILE, tint: Vec3 { x: 0.85, y: 0.95, z: 0.9 }, scale: Vec2 { x: 1.4, y: 1.4 }, ..PAINT };

pub const CONCRETE: Look = Look { tint: Vec3 { x: 0.5, y: 0.52, z: 0.5 }, ..PAINT };
pub const WOOD: Look = Look { tile: T_WOOD, ..PAINT };
pub const WOOD_DARK: Look = Look { tile: T_WOOD, tint: Vec3 { x: 0.55, y: 0.42, z: 0.38 }, ..PAINT };
pub const METAL: Look = Look { tile: T_METAL, tint: Vec3 { x: 0.7, y: 0.74, z: 0.78 }, ..PAINT };

pub const LOCKER: Look =
    Look { tile: T_METAL, tint: Vec3 { x: 0.5, y: 0.62, z: 0.66 }, scale: Vec2 { x: 1.4, y: 0.55 }, ..PAINT };

pub const FABRIC_DARK: Look = Look { tile: T_FABRIC, tint: Vec3 { x: 0.45, y: 0.4, z: 0.42 }, ..PAINT };
pub const PLASTIC_DARK: Look = Look { tint: Vec3 { x: 0.14, y: 0.14, z: 0.16 }, ..PAINT };
pub const PLASTIC_LIGHT: Look = Look { tint: Vec3 { x: 0.8, y: 0.8, z: 0.76 }, ..PAINT };
pub const PAPER: Look = Look { tint: Vec3 { x: 1.0, y: 1.0, z: 0.94 }, ..PAINT };
pub const WATER: Look = Look { tint: Vec3 { x: 0.35, y: 0.55, z: 0.75 }, ..PAINT };
pub const READER: Look = Look { tint: Vec3 { x: 0.2, y: 0.2, z: 0.22 }, ..PAINT };
pub const SUIT: Look = Look { tile: T_SUIT, scale: TWICE, ..PAINT };
pub const PLAID: Look = Look { tile: T_PLAID, scale: Vec2 { x: 3.0, y: 3.0 }, ..PAINT };

pub const RECEIPT_PAPER: Look =
    Look { tint: Vec3 { x: 1.0, y: 1.0, z: 0.94 }, glow: Vec3 { x: 1.0, y: 0.98, z: 0.88 }, energy: 0.5, ..PAINT };

pub const SKIN: Look = Look { tile: T_SKIN, scale: TWICE, glow: Vec3 { x: 1.0, y: 0.9, z: 0.8 }, energy: 0.05, ..PAINT };

pub const TUBE: Look =
    Look { tint: Vec3 { x: 0.9, y: 0.95, z: 0.9 }, glow: Vec3 { x: 0.85, y: 1.0, z: 0.92 }, energy: 2.2, ..PAINT };

pub const BATTERY: Look =
    Look { tint: Vec3 { x: 0.9, y: 0.6, z: 0.12 }, glow: Vec3 { x: 1.0, y: 0.6, z: 0.1 }, energy: 0.35, ..PAINT };

pub const WARM_BULB: Look = Look { glow: Vec3 { x: 1.0, y: 0.75, z: 0.4 }, energy: 1.6, ..PAINT };
pub const BULB: Look = Look { glow: WHITE, energy: 2.4, ..PAINT };

pub const NIGHT_WINDOW: Look =
    Look { tile: T_NIGHT_WINDOW, scale: Vec2 { x: 0.5, y: 0.37037037 }, offset: TOP, glow: WHITE, energy: 0.9, ..PAINT };

pub const DOOR: Look = Look { tile: T_DOOR, scale: Vec2 { x: 0.8333333, y: 0.45454547 }, offset: HALF, ..PAINT };

pub const EXIT_DOOR: Look =
    Look { tile: T_METAL, tint: Vec3 { x: 0.75, y: 0.42, z: 0.36 }, scale: Vec2 { x: 0.84, y: 0.46 }, offset: HALF, ..PAINT };

pub const VENDING: Look =
    Look { tile: T_VENDING, scale: Vec2 { x: 1.0, y: 0.5 }, offset: HALF, glow: WHITE, energy: 0.75, ..PAINT };

pub const GLASS: Look = Look {
    tile: T_GLASS,
    tint: Vec3 { x: 0.62, y: 0.74, z: 0.8 },
    scale: Vec2 { x: 0.4, y: 0.37037037 },
    offset: TOP,
    finish: Finish::Glass,
    ..PAINT
};

// These use the coordinates of the panel.
pub const FACE: Look = Look { tile: T_FACE, tint: Vec3 { x: 0.78, y: 0.76, z: 0.74 }, glow: WHITE, energy: 0.12, ..PAINT };
pub const COLLEAGUE_FACE: Look = Look { tint: Vec3 { x: 0.82, y: 0.8, z: 0.78 }, glow: WHITE, energy: 0.03, ..PAINT };
pub const VEST: Look = Look { tile: T_VEST, ..PAINT };
pub const SHIRT: Look = Look { tile: T_SHIRT, glow: WHITE, energy: 0.05, ..PAINT };
pub const LEAF: Look = Look { tile: T_LEAF, glow: WHITE, energy: 0.02, ..PAINT };
pub const BALLOON: Look = Look { tile: T_BALLOON, ..PAINT };
pub const SCREEN: Look = Look { tile: T_MONITOR, glow: WHITE, energy: 1.5, ..PAINT };
pub const POSTER: Look = Look { tile: T_POSTER, ..PAINT };
pub const WHITEBOARD: Look = Look { tile: T_WHITEBOARD, ..PAINT };
pub const BADGE: Look = Look { tile: T_BADGE, glow: WHITE, energy: 0.45, ..PAINT };
pub const EXIT_SIGN: Look = Look { tile: T_EXIT_SIGN, energy: 1.5, finish: Finish::Beacon, ..PAINT };
pub const BIG_SCREEN: Look = Look { tint: Vec3 { x: 0.09, y: 0.22, z: 0.44 }, energy: 1.0, finish: Finish::Beacon, ..PAINT };
pub const SCREEN_BLANK: Look = Look { tint: Vec3 { x: 0.06, y: 0.13, z: 0.2 }, energy: 1.0, finish: Finish::Beacon, ..PAINT };

/// Lettering, coloured by the paint.
pub const INK: Look = Look { tile: T_FONT, glow: WHITE, energy: 1.0, finish: Finish::Cutout, ..PAINT };
pub const GREEN: Vec3 = Vec3 { x: 0.26, y: 0.5, z: 0.24 };
pub const RED_LEAF: Vec3 = Vec3 { x: 0.85, y: 0.1, z: 0.09 };
pub const CREAM: Vec3 = Vec3 { x: 1.0, y: 0.95, z: 0.82 };
pub const DARK_METAL: Vec3 = Vec3 { x: 0.2, y: 0.2, z: 0.22 };
pub const CHAIR_BLACK: Vec3 = Vec3 { x: 0.2, y: 0.2, z: 0.22 };
pub const NAVY: Vec3 = Vec3 { x: 0.12, y: 0.17, z: 0.36 };
pub const LANYARD: Vec3 = Vec3 { x: 0.1, y: 0.32, z: 0.85 };
pub const BLACK: Vec3 = Vec3 { x: 0.09, y: 0.09, z: 0.1 };
pub const CLOTH_WHITE: Vec3 = Vec3 { x: 0.9, y: 0.9, z: 0.88 };
pub const FLESH: Vec3 = Vec3 { x: 0.9, y: 0.76, z: 0.64 };

pub fn to_linear(c: Vec3) -> Vec3 {
    v3(c.x.max(0.0).powf(2.2), c.y.max(0.0).powf(2.2), c.z.max(0.0).powf(2.2))
}
