//! World of Warcraft adapter. Reads `WoWCombatLog` files (advanced combat logging on) and returns the Mythic+ runs
//! they hold.
//!
//! Every name in the log is localized, so nothing here matches on a name: dungeons, specs, spells and encounters
//! are keyed on their ids.

mod cut;
mod data;
mod dungeon;
mod fields;
mod findings;
mod loadout;
mod model;
mod parse;
mod priorities;
mod spec;
mod time;

pub use cut::{Cut, KeyCutter, KeyEnd};
pub use data::{avoidable_spells, interruptible_spells};
pub use dungeon::{Build, Dungeon};
pub use findings::{
    CooldownMisuse, Cost, DeathCause, Evidence, Finding, FindingKind, ReadyAbility, SpellDamage, findings,
};
pub use loadout::{EquippedItem, Gem, Loadout, Slot, TalentPick};
pub use model::*;
pub use parse::{ParseError, Parsed, Skipped, parse, parse_report};
pub use priorities::{FindingKey, Followed, Priority, Total, UnknownWhy, Verdict, follow, total};
pub use spec::{HEALERS, TANKS, group_role, role_of_spec};
pub use time::WallClock;
