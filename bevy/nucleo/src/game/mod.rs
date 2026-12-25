//! O jogo em volta do andar: menus, opções, preferências e as cenas prontas para fotos e medições.

#[path = "../../../../rust/src/game/preferences.rs"]
mod preferences;
#[path = "../../../../rust/src/game/session.rs"]
mod session;
#[cfg(test)]
#[path = "../../../../rust/src/game/session_tests.rs"]
pub mod session_tests;
#[path = "../../../../rust/src/game/tools.rs"]
mod tools;
mod window;

pub use preferences::*;
pub use session::*;
pub use tools::*;
pub use window::*;
