//! O que o jogador vê, até onde não depende de motor: textos, medidas, texturas e as telas anotadas.

#[path = "../../../../rust/src/gfx/font.rs"]
mod font;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/font_tests.rs"]
mod font_tests;
#[path = "../../../../rust/src/gfx/hud.rs"]
mod hud;
mod interface;
/// Veio da branch `rust-ps2`; quando ela entrar aqui, este arquivo dá lugar ao de lá.
mod letters;
#[path = "../../../../rust/src/gfx/login_screen.rs"]
mod login_screen;
#[path = "../../../../rust/src/gfx/map.rs"]
mod map;
#[path = "../../../../rust/src/gfx/pack_screen.rs"]
mod pack_screen;
#[path = "../../../../rust/src/gfx/packed.rs"]
mod packed;
#[cfg(test)]
#[path = "../../../../rust/src/gfx/packed_tests.rs"]
mod packed_tests;
#[path = "../../../../rust/src/gfx/paint.rs"]
mod paint;
#[path = "../../../../rust/src/gfx/phone.rs"]
mod phone;
pub mod rl;

pub use font::*;
pub use hud::*;
pub use interface::*;
pub use letters::*;
pub use map::*;
pub use pack_screen::*;
pub use packed::*;
pub use paint::*;
pub use phone::*;
