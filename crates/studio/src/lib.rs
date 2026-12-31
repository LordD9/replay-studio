mod agent;
mod coaching;
mod dow4_knowledge;
mod dow4_summary;
mod encode;
mod knowledge;
mod lol_knowledge;
mod lol_summary;
mod preferences;
mod record;
mod retention;
mod throughput;
mod wow_knowledge;
mod wow_notes;
mod wow_summary;

pub use agent::{AgentConfig, AgentConfigUpdate, AnalysisStatus, TokenUsage};
pub use coaching::{
    Annotation, Arrow, ArrowKind, Chapter, Coaching, Diagram, DiagramSide, Group, GroupSize, InvalidCoaching,
    MAX_WOW_PRIORITIES, MapPoint, Point, ReviewDiagram, SvgDiagram, TacticalCoaching, TacticalDiagram, Tone, Zone,
};
pub use encode::{AudioEncoder, EncodeProfile, RecordingTarget, SvtAv1Preset, VideoCodec, VideoEncoder, VideoStream};
pub use knowledge::{Doc, Knowledge, KnowledgeBase, KnowledgeDoc, MatchScope, Scope, retain_sections};
pub use lol_summary::parse_lol_log;
pub use preferences::{
    Accent, Accents, EnabledGames, InvalidMinimapBox, InvalidRgb, Language, MinimapBox, MinimapColours, NoGames,
    Preferences, Rgb, Theme,
};
pub use record::{BaselineScope, RecordBaseline};
pub use retention::{GlobalStoragePolicy, InvalidPolicy, InvalidSpan, Keep, Level, Pins, RetentionPolicy, Span, Spans};
pub use throughput::Throughput;
pub use wow_notes::{Ask, GROUP_BRIEF_MAX, LoadoutGap, Notes, Section, SectionKind, parse_sections};
pub use wow_summary::parse_wow_log;

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The most a log may hold once unpacked. The server refuses a larger one, and an agent cutting a Mythic+ key out of a
/// log stops adding combat lines to the key at this size.
pub const MAX_UNPACKED_LOG_BYTES: usize = 256 * 1024 * 1024;

/// Why a log gave no matches.
#[derive(Debug)]
pub enum LogError {
    /// The log is World of Warcraft's and the parser refused it. The message tells the player what to change.
    Wow(wow::ParseError),
    /// The log is League of Legends Live Client Data JSONL and the parser refused it.
    Lol(lol::ParseError),
    /// A match could not be written as JSON.
    Json(serde_json::Error),
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogError::Wow(e) => e.fmt(f),
            LogError::Lol(e) => e.fmt(f),
            LogError::Json(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LogError {}

/// Every supported game. Adding one is a new variant, and the compiler lists every place to update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Game {
    Dow4,
    Wow,
    Lol,
}

impl Game {
    pub const ALL: [Game; 3] = [Game::Dow4, Game::Wow, Game::Lol];

    pub fn as_str(self) -> &'static str {
        match self {
            Game::Dow4 => "dow4",
            Game::Wow => "wow",
            Game::Lol => "lol",
        }
    }

    /// Every value `PlayerSummary::role` can take for this game.
    pub fn roles(self) -> Vec<&'static str> {
        match self {
            Game::Dow4 => dow4_summary::ROLES.iter().map(|(_, r)| *r).collect(),
            Game::Wow => wow_knowledge::SPECS.to_vec(),
            Game::Lol => lol_knowledge::CHAMPIONS.to_vec(),
        }
    }

    /// Every `MatchSummary::map` a doc is scoped to.
    pub fn maps(self) -> Vec<&'static str> {
        match self {
            Game::Dow4 => Vec::new(),
            Game::Wow => wow_knowledge::DUNGEONS.to_vec(),
            Game::Lol => lol_knowledge::MAPS.to_vec(),
        }
    }

    pub fn knowledge(self) -> &'static KnowledgeBase {
        match self {
            Game::Dow4 => &dow4_knowledge::BASE,
            Game::Wow => &wow_knowledge::BASE,
            Game::Lol => &lol_knowledge::BASE,
        }
    }

    pub fn encode_profile(self) -> EncodeProfile {
        match self {
            Game::Dow4 => encode::DOW4,
            Game::Wow => encode::WOW,
            Game::Lol => encode::LOL,
        }
    }

    /// What the worker keeps of recordings until the user changes it. Spans come from `MatchSummary::markers`,
    /// so the game decides what matters through their importance.
    pub fn retention_defaults(self) -> RetentionPolicy {
        match self {
            Game::Dow4 => retention::DOW4_RETENTION,
            Game::Wow => retention::WOW_RETENTION,
            Game::Lol => retention::LOL_RETENTION,
        }
    }

    /// A recording that already meets it is only stream-copied, never re-encoded.
    pub fn recording_target(self) -> RecordingTarget {
        match self {
            Game::Dow4 => encode::DOW4_TARGET,
            Game::Wow => encode::WOW_TARGET,
            Game::Lol => encode::LOL_TARGET,
        }
    }

    /// The matches of a raw log, in log order.
    pub fn parse_log(self, log: &[u8]) -> Result<Vec<ParsedMatch>, LogError> {
        match self {
            Game::Dow4 => dow4::parse(&String::from_utf8_lossy(log))
                .iter()
                .map(|m| dow4_summary::parsed(m).map_err(LogError::Json))
                .collect(),
            Game::Wow => parse_wow_log(log),
            Game::Lol => parse_lol_log(log),
        }
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownGame(pub String);

impl fmt::Display for UnknownGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown game `{}`", self.0)
    }
}

impl std::error::Error for UnknownGame {}

impl FromStr for Game {
    type Err = UnknownGame;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Game::ALL.into_iter().find(|g| g.as_str() == s).ok_or_else(|| UnknownGame(s.to_owned()))
    }
}

/// One match, as every screen, the store and the MCP tools see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchSummary {
    /// Unique within `game`.
    pub id: String,
    /// `YYYY-MM-DDTHH:mm:ss`, local time of the player.
    pub started_at: Option<String>,
    pub duration_s: f64,
    pub outcome: Outcome,
    pub mode: Option<String>,
    pub map: Option<String>,
    pub players: Vec<PlayerSummary>,
    pub markers: Vec<Marker>,
    #[serde(flatten)]
    pub details: GameDetails,
}

impl MatchSummary {
    pub fn game(&self) -> Game {
        self.details.game()
    }
}

/// What only one game has to say about a match. Serialized next to the shared fields, tagged by `game`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "game", rename_all = "snake_case")]
#[ts(export)]
pub enum GameDetails {
    Dow4 {
        /// The local player's tech progression. None when the match was stored before it existed.
        #[serde(default)]
        progression: Option<Progression>,
    },
    Wow {},
    Lol {},
}

impl GameDetails {
    pub fn game(&self) -> Game {
        match self {
            GameDetails::Dow4 { .. } => Game::Dow4,
            GameDetails::Wow {} => Game::Wow,
            GameDetails::Lol {} => Game::Lol,
        }
    }
}

/// How the local player moved up the tech. Only factions with tiers report tiers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Progression {
    /// Tiers reached, in order. A tier never reached is absent.
    Tiers { reached: Vec<TierReached> },
    /// First completion of each production or research building, in build order.
    Milestones { built: Vec<Milestone> },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TierReached {
    pub tier: u8,
    pub t_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Milestone {
    pub t_s: f64,
    /// A Space Marine building by its name, `chapel_barracks`, `armoury`, `sanctum`. Any other building keeps the
    /// stem of its blueprint: `production2`, `researchcenter`.
    pub building: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Outcome {
    Win,
    Loss,
    Incomplete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerSummary {
    pub id: String,
    pub team: String,
    /// Faction, class or champion.
    pub role: String,
    pub is_local: bool,
    pub is_ai: bool,
}

/// A span of the match worth looking at, in game seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Marker {
    pub start_s: f64,
    pub end_s: f64,
    pub kind: MarkerKind,
    pub importance: Importance,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MarkerKind {
    Fight,
    /// A mistake a game crate computed from the log, and what it cost (WoW: `wow::findings`).
    Finding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Importance {
    Low,
    Medium,
    High,
}

/// The shared summary plus the game's own model, kept as JSON for the UI and the agents.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedMatch {
    pub summary: MatchSummary,
    pub detail: serde_json::Value,
}
