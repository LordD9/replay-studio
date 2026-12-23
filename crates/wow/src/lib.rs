//! World of Warcraft adapter. Reads `WoWCombatLog` files (advanced combat logging on) and returns the Mythic+ runs
//! they hold.
//!
//! Every name in the log is localized, so nothing here matches on a name: dungeons, specs, spells and encounters
//! are keyed on their ids.

mod cut;
mod dungeon;
mod fields;
mod model;
mod parse;
mod spec;
mod time;

pub use cut::{Cut, KeyCutter, KeyEnd};
pub use dungeon::{Build, Dungeon};
pub use model::*;
pub use parse::{ParseError, Parsed, Skipped, parse, parse_report};
pub use spec::role_of_spec;
pub use time::WallClock;
