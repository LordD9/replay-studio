use serde::Serialize;

/// One multiplayer match, keyed by `GameSessionId`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Match {
    pub session_id: String,
    /// `YYYY-MM-DDTHH:mm:ss` in the player's local time. The log carries no time zone.
    pub started_at: Option<String>,
    pub scenario_id: Option<String>,
    pub match_config: Option<String>,
    pub game_mode: Option<GameMode>,
    pub version: Option<String>,
    pub players: Vec<Player>,
    pub outcome: Outcome,
    /// Last `MissionGameTime` seen.
    pub duration_s: f64,
    pub resources: Vec<ResourceSample>,
    /// Sorted by `t`.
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

impl Faction {
    /// Necrons reach tier 2 and 3 through Citadel upgrades. Space Marines, Orks and Adeptus Mechanicus
    /// build instead: Orks climb Waaagh! levels (the Scrap 'Eap at 10, the Meganobz at 18, the Gunwagon
    /// at 40) and Adeptus Mechanicus builds production, so both report build milestones. Issue #84.
    pub fn has_tiers(&self) -> bool {
        match self {
            Faction::Necrons => true,
            Faction::SpaceMarines | Faction::Orks | Faction::AdeptusMechanicus | Faction::Unknown(_) => false,
        }
    }
}

/// How the local player moved up the tech, by the rule of their faction.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Progression {
    /// Tiers reached, in order. A tier never reached is absent.
    Tiers { reached: Vec<TierReached> },
    /// First completion of each production or research building, in build order.
    Milestones { built: Vec<Milestone> },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TierReached {
    pub tier: u8,
    pub t: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Milestone {
    pub t: f64,
    /// Blueprint id without its variant suffix, e.g. `bdg_spm_production3`.
    pub building: String,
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

/// `multiplayer_current_resources` at `t`, joined with the income and spent events of the same tick.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResourceSample {
    pub t: f64,
    pub current: Resources,
    pub income: Option<Resources>,
    pub spent: Option<Resources>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub t: f64,
    #[serde(flatten)]
    pub kind: EventKind,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    UnitProduced(Entity),
    UnitLost(Entity),
    StructureBuilt(Entity),
    StructureDestroyed(Entity),
    UpgradeFinished(Entity),
    ResearchFinished(Entity),
    PointCaptured { position: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entity {
    /// Blueprint id, e.g. `unit_nec_warrior_gaussflayer_default`.
    pub id: String,
    pub entity_id: Option<String>,
    pub rating: Option<f64>,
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
    /// Only `match_result` carries it, so unfinished matches have none.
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
    pub progression: Progression,
    pub total_req_earned: Option<f64>,
    pub total_power_earned: Option<f64>,
}
