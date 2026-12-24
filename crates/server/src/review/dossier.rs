//! A compact, deterministic projection of one stored match: what a model needs to review it, and nothing
//! it could not use. The same match always gives the same bytes.

use std::collections::BTreeMap;

use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};
use store::StoredMatch;
use studio::{Game, GameDetails, Knowledge, Language, MatchScope, MatchSummary, Outcome, Progression};

use crate::frames::{clock, is_recorded};

/// One timeline step and one resource sample cover this many match seconds.
const WINDOW_S: f64 = 30.0;

/// What the first pass sends: the notes of the matchup, then the facts of the match.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dossier {
    /// Coaching notes of the matchup, first so that reviews of one matchup share the start of their prompt.
    pub knowledge: Knowledge,
    #[serde(flatten)]
    pub facts: MatchFacts,
}

/// The dossier without the notes, which the second pass sends: the first answer already applied them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MatchFacts {
    /// The language the review is written in.
    pub language: Language,
    pub game: Game,
    pub match_id: String,
    /// The game build the match was played on, when the log says.
    pub game_version: Option<String>,
    pub mode: Option<String>,
    pub map: Option<String>,
    pub outcome: Outcome,
    pub duration_s: f64,
    /// `duration_s` as `m:ss`, the form a review cites times in.
    pub duration: String,
    /// A recording of the match is stored, so frames can be cut from it.
    pub recorded: bool,
    pub players: Vec<DossierPlayer>,
    pub kpis: Kpis,
    pub progression: Option<DossierProgression>,
    /// In match order. `index` is what a video request names.
    pub fights: Vec<DossierFight>,
    /// What the local player produced, built, researched and captured, per 30 s of match time.
    pub timeline: Vec<TimelineStep>,
    /// The local player's bank, one sample per 30 s of match time.
    pub resources: Vec<ResourcePoint>,
}

/// [`Progression`] with each time also as `m:ss`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DossierProgression {
    Tiers { reached: Vec<DossierTier> },
    Milestones { built: Vec<DossierMilestone> },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierTier {
    pub tier: u8,
    pub t_s: f64,
    pub t: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierMilestone {
    pub t_s: f64,
    pub t: String,
    pub building: String,
}

impl DossierProgression {
    fn of(progression: &Progression) -> DossierProgression {
        match progression {
            Progression::Tiers { reached } => DossierProgression::Tiers {
                reached: reached.iter().map(|r| DossierTier { tier: r.tier, t_s: r.t_s, t: clock(r.t_s) }).collect(),
            },
            Progression::Milestones { built } => DossierProgression::Milestones {
                built: built
                    .iter()
                    .map(|m| DossierMilestone { t_s: m.t_s, t: clock(m.t_s), building: m.building.clone() })
                    .collect(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierPlayer {
    pub side: Side,
    pub faction: String,
    pub is_ai: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    You,
    Ally,
    Enemy,
    /// The log does not say which player is the local one, so no team is theirs.
    Unknown,
}

/// A span of match time. It reads from seconds and writes them with the same times as `m:ss`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Window {
    pub start_s: f64,
    pub end_s: f64,
}

impl Serialize for Window {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut window = serializer.serialize_struct("Window", 4)?;
        window.serialize_field("start_s", &self.start_s)?;
        window.serialize_field("end_s", &self.end_s)?;
        window.serialize_field("start", &clock(self.start_s))?;
        window.serialize_field("end", &clock(self.end_s))?;
        window.end()
    }
}

/// The game's own totals for the local player. `units_killed` and `vehicles_killed` are the enemy's losses, the
/// only figure of them the log has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kpis {
    pub units_produced: u32,
    pub units_lost: u32,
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
    pub total_req_earned: Option<f64>,
    pub total_power_earned: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Skirmish,
    Major,
    Critical,
}

/// A blueprint id and how many of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Count {
    pub id: String,
    pub n: u32,
}

/// A cluster of losses. The log reports the local player's losses only, so there is no count for the other side
/// except the match total in `kpis.units_killed`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DossierFight {
    pub index: usize,
    pub start_s: f64,
    pub end_s: f64,
    /// `start_s` as `m:ss`.
    pub start: String,
    /// `end_s` as `m:ss`.
    pub end: String,
    pub severity: Severity,
    pub units_lost: usize,
    pub buildings_lost: usize,
    /// Sum of the game's rating of the lost units.
    pub total_rating: f64,
    /// The local player's losses, by blueprint, most numerous first.
    pub lost: Vec<Count>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimelineStep {
    /// Start of the 30 s window.
    pub t_s: u32,
    /// `t_s` as `m:ss`.
    pub t: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub produced: Vec<Count>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub built: Vec<Count>,
    /// Research and upgrades.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub finished: Vec<Count>,
    #[serde(skip_serializing_if = "is_zero")]
    pub captures: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResourcePoint {
    pub t_s: u32,
    /// `t_s` as `m:ss`.
    pub t: String,
    pub req: u32,
    pub pow: u32,
    pub dom: u32,
    pub waaagh: u32,
    pub cp: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the stored match detail cannot be read: {0}")]
pub struct UnreadableDetail(String);

#[derive(Deserialize)]
struct Detail {
    version: Option<String>,
    #[serde(default)]
    resources: Vec<Sample>,
    #[serde(default)]
    events: Vec<Event>,
    #[serde(default)]
    fights: Vec<RawFight>,
    kpis: Kpis,
}

#[derive(Deserialize)]
struct Sample {
    t: f64,
    current: Bank,
}

#[derive(Deserialize)]
struct Bank {
    req: f64,
    pow: f64,
    dom: f64,
    waaagh: f64,
    cp: f64,
}

#[derive(Deserialize)]
struct Event {
    t: f64,
    #[serde(flatten)]
    kind: EventKind,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum EventKind {
    UnitProduced(Entity),
    UnitLost(Entity),
    StructureBuilt(Entity),
    StructureDestroyed(Entity),
    UpgradeFinished(Entity),
    ResearchFinished(Entity),
    PointCaptured {},
}

#[derive(Deserialize)]
struct Entity {
    id: String,
}

#[derive(Deserialize)]
struct RawFight {
    index: usize,
    start_s: f64,
    end_s: f64,
    units_lost: usize,
    buildings_lost: usize,
    total_rating: f64,
    severity: Severity,
    events: Vec<usize>,
}

/// Counts per blueprint id, in a stable order.
#[derive(Default)]
struct Tally(BTreeMap<String, u32>);

impl Tally {
    fn add(&mut self, id: &str) {
        let n = self.0.entry(id.to_owned()).or_default();
        *n = n.saturating_add(1);
    }

    fn counts(self) -> Vec<Count> {
        self.0.into_iter().map(|(id, n)| Count { id, n }).collect()
    }

    fn by_most(self) -> Vec<Count> {
        let mut counts = self.counts();
        counts.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.id.cmp(&b.id)));
        counts
    }
}

#[derive(Default)]
struct Step {
    produced: Tally,
    built: Tally,
    finished: Tally,
    captures: u32,
}

fn window_of(t: f64) -> u32 {
    (t.max(0.0) / WINDOW_S).floor() as u32
}

fn whole(amount: f64) -> u32 {
    amount.max(0.0).round() as u32
}

impl Dossier {
    pub fn of(found: &StoredMatch, language: Language) -> Result<Dossier, UnreadableDetail> {
        let summary = &found.summary;
        let detail: Detail =
            serde_json::from_value(found.detail.clone()).map_err(|e| UnreadableDetail(e.to_string()))?;
        let facts = MatchFacts {
            language,
            game: summary.game(),
            match_id: summary.id.clone(),
            game_version: detail.version.clone(),
            mode: summary.mode.clone(),
            map: summary.map.clone(),
            outcome: summary.outcome,
            duration_s: summary.duration_s,
            duration: clock(summary.duration_s),
            recorded: is_recorded(&found.media),
            players: players(summary),
            progression: match &summary.details {
                GameDetails::Dow4 { progression } => progression.as_ref().map(DossierProgression::of),
                GameDetails::Wow {} | GameDetails::Lol {} => None,
            },
            fights: fights(&detail),
            timeline: timeline(&detail.events),
            resources: resources(&detail.resources),
            kpis: detail.kpis,
        };
        Ok(Dossier { knowledge: summary.game().knowledge().select_for(&MatchScope::for_match(summary)), facts })
    }
}

fn players(summary: &MatchSummary) -> Vec<DossierPlayer> {
    let local_team = summary.players.iter().find(|p| p.is_local).map(|p| p.team.as_str());
    summary
        .players
        .iter()
        .map(|p| DossierPlayer {
            side: match local_team {
                None => Side::Unknown,
                Some(_) if p.is_local => Side::You,
                Some(team) if team == p.team => Side::Ally,
                Some(_) => Side::Enemy,
            },
            faction: p.role.clone(),
            is_ai: p.is_ai,
        })
        .collect()
}

fn fights(detail: &Detail) -> Vec<DossierFight> {
    detail
        .fights
        .iter()
        .map(|f| {
            let mut lost = Tally::default();
            for event in f.events.iter().filter_map(|i| detail.events.get(*i)) {
                if let EventKind::UnitLost(e) | EventKind::StructureDestroyed(e) = &event.kind {
                    lost.add(&e.id);
                }
            }
            DossierFight {
                index: f.index,
                start_s: f.start_s,
                end_s: f.end_s,
                start: clock(f.start_s),
                end: clock(f.end_s),
                severity: f.severity,
                units_lost: f.units_lost,
                buildings_lost: f.buildings_lost,
                total_rating: f.total_rating,
                lost: lost.by_most(),
            }
        })
        .collect()
}

fn timeline(events: &[Event]) -> Vec<TimelineStep> {
    let mut steps: BTreeMap<u32, Step> = BTreeMap::new();
    for event in events {
        let step = steps.entry(window_of(event.t)).or_default();
        match &event.kind {
            EventKind::UnitProduced(e) => step.produced.add(&e.id),
            EventKind::StructureBuilt(e) => step.built.add(&e.id),
            EventKind::UpgradeFinished(e) | EventKind::ResearchFinished(e) => step.finished.add(&e.id),
            EventKind::PointCaptured {} => step.captures += 1,
            EventKind::UnitLost(_) | EventKind::StructureDestroyed(_) => {}
        }
    }
    steps
        .into_iter()
        .map(|(window, s)| TimelineStep {
            t_s: window * WINDOW_S as u32,
            t: clock(f64::from(window * WINDOW_S as u32)),
            produced: s.produced.counts(),
            built: s.built.counts(),
            finished: s.finished.counts(),
            captures: s.captures,
        })
        .filter(|s| !(s.produced.is_empty() && s.built.is_empty() && s.finished.is_empty() && s.captures == 0))
        .collect()
}

/// The first sample of each window.
fn resources(samples: &[Sample]) -> Vec<ResourcePoint> {
    let mut last: Option<u32> = None;
    samples
        .iter()
        .filter(|s| {
            let window = window_of(s.t);
            let fresh = last != Some(window);
            last = Some(window);
            fresh
        })
        .map(|s| ResourcePoint {
            t_s: whole(s.t),
            t: clock(f64::from(whole(s.t))),
            req: whole(s.current.req),
            pow: whole(s.current.pow),
            dom: whole(s.current.dom),
            waaagh: whole(s.current.waaagh),
            cp: whole(s.current.cp),
        })
        .collect()
}
