//! The rules alone, without geometry: what Daniel thinks, the mission, the helps and the settings.

mod battery;
mod brain;
#[cfg(test)]
mod brain_tests;
#[cfg(test)]
mod colleagues_tests;
mod detection;
mod director;
#[cfg(test)]
mod director_tests;
mod endings;
mod jobs;
mod minute;
#[cfg(test)]
mod minute_tests;
mod mission;
mod pace;
#[cfg(test)]
mod pace_tests;
mod patrol;
#[cfg(test)]
mod rescue_tests;
mod roster;
#[cfg(test)]
mod senses_tests;
mod settings;
#[cfg(test)]
mod settings_tests;
mod stamina;
mod tuning;

pub use battery::*;
pub use brain::*;
pub use detection::*;
pub use director::*;
pub use endings::*;
pub use jobs::*;
pub use minute::*;
pub use mission::*;
pub use pace::*;
pub use patrol::*;
pub use roster::*;
pub use settings::*;
pub use stamina::*;
pub use tuning::*;

/// The tests share their helpers.
#[cfg(test)]
pub use {brain_tests::*, senses_tests::*};
