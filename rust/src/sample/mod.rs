//! A sample of another look for the game, to be approved before the whole floor changes: the support
//! room and Daniel with rounded shapes, dirty textures and baked shadows. The game does not use it.
//!
//!   deploy-de-sexta amostra fotos [folder]   the same cameras in the game of today and in the sample
//!   deploy-de-sexta amostra andar            walks in the sample
//!   deploy-de-sexta amostra medir <antes|depois> <fps> <seconds>

mod bake;
mod forms;
mod monster;
mod paint;
mod room;
#[cfg(test)]
mod tests;
mod tool;
mod view;

pub use tool::sample;
