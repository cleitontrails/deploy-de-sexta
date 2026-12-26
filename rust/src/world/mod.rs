//! The floor: its geometry, who walks on it and what happens there. Nothing here draws or plays.

mod assist;
mod bake;
mod balloons;
mod bot;
mod breakers;
mod colleagues;
#[cfg(test)]
mod colleagues_floor_tests;
mod collision;
#[cfg(test)]
mod collision_tests;
mod crew;
mod daniel;
mod encounters;
#[cfg(test)]
mod encounters_tests;
mod errands;
#[cfg(test)]
mod escape_tests;
mod fire;
#[cfg(test)]
mod fire_tests;
mod fixtures;
mod floor;
#[cfg(test)]
mod floor_tests;
mod forms;
mod furniture;
mod hands;
mod handset;
#[cfg(test)]
mod handset_tests;
#[cfg(test)]
mod helps_tests;
mod hiding;
#[cfg(test)]
mod hiding_tests;
mod light;
#[cfg(test)]
mod light_tests;
mod login;
#[cfg(test)]
mod login_tests;
mod look;
#[cfg(test)]
mod masking_tests;
mod mesh;
#[cfg(test)]
mod mesh_tests;
#[cfg(test)]
mod mission_tests;
mod monster;
#[cfg(test)]
mod monster_tests;
mod navigation;
#[cfg(test)]
mod noise_tests;
mod office;
#[cfg(test)]
mod office_tests;
#[cfg(test)]
mod orders_tests;
mod pack;
#[cfg(test)]
mod pack_tests;
mod people;
mod pieces;
mod plan;
#[cfg(test)]
mod plan_tests;
mod player;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod robot;
#[cfg(test)]
mod robot_tests;
mod scenery;
#[cfg(test)]
mod scenery_tests;
mod script;
mod showdown;
#[cfg(test)]
mod showdown_tests;
mod sounds;
mod speech;
#[cfg(test)]
mod speech_tests;
mod tricks;
#[cfg(test)]
mod tricks_tests;
mod walls;

pub use bake::*;
pub use balloons::*;
pub use bot::*;
pub use breakers::*;
pub use colleagues::*;
pub use collision::*;
pub use crew::*;
pub use daniel::*;
pub use encounters::*;
pub use errands::*;
pub use fire::*;
pub use fixtures::*;
pub use floor::*;
pub use forms::*;
pub use furniture::*;
pub use hands::*;
pub use handset::*;
pub use hiding::*;
pub use light::*;
pub use login::*;
pub use look::*;
pub use mesh::*;
pub use monster::*;
pub use navigation::*;
pub use office::*;
pub use pack::*;
pub use people::*;
pub use pieces::*;
pub use plan::*;
pub use player::*;
pub use scenery::*;
pub use script::*;
pub use showdown::*;
pub use sounds::*;
pub use speech::*;
pub use tricks::*;
pub use walls::*;

/// The tests share their helpers.
#[cfg(test)]
pub use {
    colleagues_floor_tests::*, mesh_tests::*, mission_tests::*, office_tests::*, plan_tests::*, reach_tests::*, robot::*,
    scenery_tests::*, showdown_tests::*, speech_tests::*, tricks_tests::*,
};
