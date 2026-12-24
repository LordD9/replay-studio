use serde::{Deserialize, Serialize};

/// Outcome of a League of Legends match from the local player's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Win,
    Loss,
    Incomplete,
}

/// Team side in League of Legends (`ORDER` = blue, `CHAOS` = red).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Team {
    Blue,
    Red,
    Unknown,
}

impl Team {
    pub fn as_str(self) -> &'static str {
        match self {
            Team::Blue => "blue",
            Team::Red => "red",
            Team::Unknown => "unknown",
        }
    }

    pub fn from_riot(s: &str) -> Self {
        match s {
            "ORDER" => Team::Blue,
            "CHAOS" => Team::Red,
            _ => Team::Unknown,
        }
    }
}

/// Position assigned to a player on Summoner's Rift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    Top,
    Jungle,
    Middle,
    Bottom,
    Support,
    Unknown,
}

impl Position {
    pub fn as_str(self) -> &'static str {
        match self {
            Position::Top => "top",
            Position::Jungle => "jungle",
            Position::Middle => "middle",
            Position::Bottom => "bottom",
            Position::Support => "support",
            Position::Unknown => "unknown",
        }
    }

    pub fn from_riot(s: &str) -> Self {
        match s {
            "TOP" => Position::Top,
            "JUNGLE" => Position::Jungle,
            "MIDDLE" | "MID" => Position::Middle,
            "BOTTOM" | "BOT" => Position::Bottom,
            "UTILITY" | "SUPPORT" => Position::Support,
            _ => Position::Unknown,
        }
    }
}

/// Item held in a player's inventory snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LolItem {
    pub item_id: u32,
    pub display_name: String,
    pub count: u32,
    pub price: u32,
    pub slot: u8,
}

/// Final or latest observed state of a player in a match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolPlayer {
    pub riot_id: String,
    pub champion_name: String,
    pub champion_slug: String,
    pub team: Team,
    pub position: Position,
    pub is_local: bool,
    pub is_ai: bool,
    pub level: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub creep_score: u32,
    pub ward_score: f64,
    pub items: Vec<LolItem>,
}

/// A discrete match event from Live Client Data `events.Events`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolEvent {
    pub event_id: u64,
    pub event_name: String,
    pub t_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub killer_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub victim_name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assisters: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turret_killed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inhib_killed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dragon_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multi_kill_length: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stolen: Option<bool>,
}

/// A time-series point sampled for the local player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolTimelinePoint {
    pub t_s: f64,
    pub level: u32,
    pub current_gold: f64,
    pub creep_score: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub ward_score: f64,
}

/// First completion time of a notable item (>= 2000g) for the local player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemTiming {
    pub t_s: u32,
    pub item_id: u32,
    pub display_name: String,
    pub price: u32,
}

/// Deaths bucketed by game phase (early < 14m, mid 14-25m, late >= 25m).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseDeaths {
    pub early: u32,
    pub mid: u32,
    pub late: u32,
}

/// Computed KPIs for the local player.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LolKpis {
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub kda_ratio: f64,
    pub creep_score: u32,
    pub cs_per_min: f64,
    pub cs_at_10: Option<u32>,
    pub cs_at_15: Option<u32>,
    pub cs_at_20: Option<u32>,
    pub ward_score: f64,
    pub kill_participation: Option<f64>,
    pub phase_deaths: PhaseDeaths,
    pub dragons_killed: u32,
    pub heralds_killed: u32,
    pub horde_killed: u32,
    pub barons_killed: u32,
    pub turrets_killed: u32,
    pub item_timings: Vec<ItemTiming>,
}

/// Importance of a highlight marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
}

/// A notable span of the match for timeline navigation and retention.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolHighlight {
    pub start_s: f64,
    pub end_s: f64,
    pub severity: Severity,
    pub is_finding: bool,
    pub label: String,
}

/// Full parsed League of Legends match record stored as `detail` JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolMatch {
    pub match_id: String,
    pub started_at: Option<String>,
    pub game_mode: Option<String>,
    pub map_name: Option<String>,
    pub duration_s: f64,
    pub outcome: Outcome,
    pub players: Vec<LolPlayer>,
    pub events: Vec<LolEvent>,
    pub timeline: Vec<LolTimelinePoint>,
    pub kpis: LolKpis,
    pub highlights: Vec<LolHighlight>,
}

/// Normalize a champion display name into a snake_case slug (e.g. `"Lee Sin"` -> `"lee_sin"`, `"Kai'Sa"` -> `"kaisa"`).
pub fn champion_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut prev_sep = true;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_sep = false;
        } else if ch == '\'' || ch == '\u{2019}' {
            continue;
        } else if !prev_sep {
            slug.push('_');
            prev_sep = true;
        }
    }
    while slug.ends_with('_') {
        slug.pop();
    }
    slug
}
