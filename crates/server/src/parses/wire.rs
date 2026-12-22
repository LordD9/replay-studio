//! What parses.gg answers, as far as the Studio reads it. Fields the Studio does not use are not declared: serde skips
//! them, so a new field upstream breaks nothing.
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Kind {
    ChallengeMode,
    Encounter,
    DungeonRun,
    #[serde(other)]
    Other,
}

/// One row of `GET /builds`: a spec's parses at one tier and season, on one encounter or dungeon.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BracketRow {
    pub spec_id: u32,
    pub kind: Kind,
    /// The exact key level of a `k` tier, only in older seasons.
    pub keystone_level: Option<u32>,
    /// The lowest key level of a `b` tier: a band runs up to the next band's floor.
    pub keystone_band: Option<u32>,
    pub tier: String,
    pub partition: String,
    pub parses: u32,
}

/// The Mythic+ rows of `GET /builds`. The raid and dungeon-run rows are dropped on arrival, since the listing holds
/// 11,000 rows and the Studio reads only these.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "Vec<BracketRow>")]
pub struct MythicPlusRows(pub Vec<BracketRow>);

impl From<Vec<BracketRow>> for MythicPlusRows {
    fn from(rows: Vec<BracketRow>) -> Self {
        Self(rows.into_iter().filter(|r| r.kind == Kind::ChallengeMode).collect())
    }
}

/// `GET /builds/{spec}/{tier}/talents`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TalentsResponse {
    pub tier: String,
    pub partition: String,
    /// Parses the shares are drawn from, for the requested cohort.
    pub sample: u32,
    pub distinct_builds: u32,
    /// Most played first.
    pub builds: Vec<TalentBuildRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TalentBuildRow {
    pub count: u32,
    pub prevalence: f64,
    pub median_value: Option<f64>,
    /// The in-game import string.
    pub export_code: String,
    pub picks: Vec<PickRow>,
}

/// One talent node chosen: the node, the entry picked in it (a choice node has several) and the points put in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickRow {
    pub node_id: u32,
    pub entry_id: u32,
    pub rank: u32,
}

/// `GET /builds/{spec}/{tier}/gear`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GearResponse {
    pub sample: u32,
    pub avg_item_level: Option<f64>,
    pub slots: Vec<SlotRow>,
    pub gems: Vec<GemRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SlotRow {
    pub slot: String,
    /// Parses with something in this slot.
    pub worn: u32,
    /// Most worn first.
    pub items: Vec<ItemRow>,
    pub enchants: Vec<EnchantRow>,
    /// Share of the worn items that carry an enchant.
    pub enchanted: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRow {
    pub item_id: u32,
    pub name: String,
    pub count: u32,
    pub prevalence: f64,
    pub avg_item_level: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EnchantRow {
    pub id: u32,
    pub name: String,
    pub count: u32,
    pub prevalence: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GemRow {
    pub id: u32,
    pub name: String,
    pub count: u32,
    pub share: f64,
}
