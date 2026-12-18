use std::fmt;
use std::str::FromStr;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize, Serializer};
use ts_rs::TS;

use crate::{Game, UnknownGame};

/// Wins and losses a player had before Replay Studio tracked them, entered from the in-game profile.
/// Finished matches that started after `since` are added on top.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecordBaseline {
    pub wins: u32,
    pub losses: u32,
    /// `started_at` of the latest finished match when the baseline was set, nothing when there was none.
    pub since: Option<String>,
}

/// What a baseline covers: every game together, or one game. Written `all` or the game id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaselineScope {
    All,
    Game(Game),
}

impl BaselineScope {
    const ALL: &'static str = "all";
}

impl fmt::Display for BaselineScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BaselineScope::All => f.write_str(Self::ALL),
            BaselineScope::Game(game) => f.write_str(game.as_str()),
        }
    }
}

impl FromStr for BaselineScope {
    type Err = UnknownGame;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == Self::ALL { Ok(BaselineScope::All) } else { s.parse().map(BaselineScope::Game) }
    }
}

impl Serialize for BaselineScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for BaselineScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}
