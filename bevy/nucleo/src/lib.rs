//! O jogo sem motor: regras, andar, pessoas, falas, telas e som.
//!
//! Quase tudo aqui é o código de `rust/src`, compilado sem cópia. Só três partes são outras: `gfx/rl.rs`,
//! que anota em vez de chamar a raylib; `gfx/interface.rs`, que ocupa telas de qualquer proporção; e
//! `game/window.rs`, que deixa a janela para quem usa este pacote.

#[path = "../../../rust/src/audio/mod.rs"]
pub mod audio;
pub mod game;
pub mod gfx;
#[path = "../../../rust/src/math.rs"]
pub mod math;
#[path = "../../../rust/src/names.rs"]
pub mod names;
#[cfg(test)]
#[path = "../../../rust/src/names_tests.rs"]
mod names_tests;
#[path = "../../../rust/src/rules/mod.rs"]
pub mod rules;
pub mod sample;
pub mod vitrine;
#[path = "../../../rust/src/world/mod.rs"]
pub mod world;

/// O mesmo de `rust/src/main.rs`: cada módulo enxerga os outros.
pub mod prelude {
    pub use crate::audio::*;
    pub use crate::game::*;
    pub use crate::gfx::*;
    pub use crate::math::*;
    pub use crate::names::*;
    pub use crate::rules::*;
    pub use crate::sample::*;
    pub use crate::vitrine::*;
    pub use crate::world::*;
    pub use std::collections::BinaryHeap;
    pub use std::ops::{Add, Mul, Sub};
}
