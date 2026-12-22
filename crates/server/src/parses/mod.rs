//! Reference builds from parses.gg, the open WoW log platform: what players who ran the same keys played and wore.
//! This is the only reference source the Studio uses for WoW.
mod bracket;
mod client;
mod reference;
mod spec;
mod wire;

pub use bracket::{Bracket, Levels, choose};
pub use client::{Client, DEFAULT_MIN_GAP, DEFAULT_TTL, Error, PRODUCTION_URL};
pub use reference::{
    Gear, GearSlot, KeystoneLevel, KeystoneLevelError, Named, NoData, NoDataReason, Reference, ReferenceBuild,
    THIN_SAMPLE, TalentBuild, WornItem, reference_build,
};
pub use spec::{SPECS, Spec, SpecError};
pub use wire::PickRow;
