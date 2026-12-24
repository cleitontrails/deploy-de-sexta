//! The sounds: recordings read where they are, mixed while they play.

mod clip;
mod echo;
mod mixer;
#[cfg(test)]
mod mixer_tests;
mod player;

pub use clip::*;
pub use echo::*;
pub use mixer::*;
pub use player::*;
