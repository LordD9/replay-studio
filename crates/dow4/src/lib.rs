//! Dawn of War IV adapter. Reads the JSON telemetry the game writes to `Player.log`.

mod analysis;
mod model;
mod parse;

pub use model::*;
pub use parse::parse;
