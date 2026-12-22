//! Dawn of War IV adapter. Reads the JSON telemetry the game writes to `Player.log`.

mod analysis;
mod buildings;
mod model;
mod parse;

pub use buildings::SpaceMarineBuilding;
pub use model::*;
pub use parse::parse;
