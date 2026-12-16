use serde::Serialize;

/// One multiplayer match, keyed by `GameSessionId`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Match {
    pub session_id: String,
    /// Raw `Timestamp` of `multiplayer_game_started`, `MM/DD/YYYY HH:mm:ss` in the player's local time.
    pub started_at: Option<String>,
    pub scenario_id: Option<String>,
    pub match_config: Option<String>,
    pub game_mode: Option<GameMode>,
    pub version: Option<String>,
    pub players: Vec<Player>,
    pub outcome: Outcome,
    /// Last `MissionGameTime` seen, in seconds.
    pub duration_s: f64,
    pub resources: Vec<ResourceSample>,
    /// Every timed entity event, sorted by `t`.
    pub events: Vec<Event>,
    pub fights: Vec<Fight>,
    pub kpis: Kpis,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Player {
    pub user_id: String,
    pub slot: i64,
    pub is_ai: bool,
    pub team: String,
    pub faction: Faction,
    pub hero_id: Option<String>,
    pub is_local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Faction {
    SpaceMarines,
    Orks,
    Necrons,
    AdeptusMechanicus,
    Unknown(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Win,
    Loss,
    Incomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    Annihilation,
    Dropzone,
    Domination,
    Other(i64),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Resources {
    pub req: f64,
    pub pow: f64,
    pub dom: f64,
    pub waaagh: f64,
    pub cp: f64,
}

/// `multiplayer_current_resources` at `t`, joined with the income/spent events of the same tick.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResourceSample {
    pub t: f64,
    pub current: Resources,
    pub income: Option<Resources>,
    pub spent: Option<Resources>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    UnitProduced,
    /// `multiplayer_unit_killed`. The legacy code reads it as a local loss. Confirm on real logs.
    UnitLost,
    StructureBuilt,
    StructureDestroyed,
    UpgradeFinished,
    ResearchFinished,
    PointCaptured,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub t: f64,
    pub kind: EventKind,
    /// Blueprint id, e.g. `unit_nec_warrior_gaussflayer_default`. `None` for captures.
    pub id: Option<String>,
    pub entity_id: Option<String>,
    pub rating: Option<f64>,
    /// Capture point position, captures only.
    pub position: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Skirmish,
    Major,
    Critical,
}

/// A cluster of losses, padded for clip extraction. Times are game seconds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fight {
    pub index: usize,
    pub start_s: f64,
    pub end_s: f64,
    pub units_lost: usize,
    pub buildings_lost: usize,
    pub total_rating: f64,
    pub severity: Severity,
    /// Indexes into `Match::events`.
    pub events: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Window {
    pub start_s: f64,
    pub end_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kpis {
    pub units_produced: u32,
    pub units_lost: u32,
    /// From `match_result`, absent on unfinished matches.
    pub units_killed: Option<u32>,
    pub vehicles_killed: Option<u32>,
    pub structures_built: u32,
    pub structures_lost: u32,
    pub researches_finished: u32,
    pub captures: u32,
    pub max_bank_dom: f64,
    pub max_bank_req: f64,
    pub banking_seconds: f64,
    pub banking_windows: Vec<Window>,
    pub t2_s: Option<f64>,
    pub t3_s: Option<f64>,
    pub total_req_earned: Option<f64>,
    pub total_power_earned: Option<f64>,
}
