//! The review of a League of Legends match. Its dossier holds the match's facts, KPIs, highlights, players, and the
//! champion, role, map, and general coaching notes selected for it. The model answers with a short summary and timed
//! coaching chapters grounded in the dossier and notes.

use rmcp::schemars;
use serde::{Deserialize, Serialize};
use store::StoredMatch;
use studio::{Chapter, Coaching, Game, Knowledge, Language, MatchScope, TokenUsage, Tone};

use super::chat::{Chat, Message};
use super::{converse, json_object, prose};
use crate::api::AppState;
use crate::frames::clock;

const INSTRUCTIONS: &str = include_str!("instructions-lol.md");

/// Mirrors `lol::Outcome` so this crate stays within its existing dependency graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Win,
    Loss,
    Incomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Team {
    Blue,
    Red,
    Unknown,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LolItem {
    pub item_id: u32,
    pub display_name: String,
    pub count: u32,
    pub price: u32,
    pub slot: u8,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemTiming {
    pub t_s: u32,
    pub item_id: u32,
    pub display_name: String,
    pub price: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseDeaths {
    pub early: u32,
    pub mid: u32,
    pub late: u32,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LolHighlight {
    pub start_s: f64,
    pub end_s: f64,
    pub severity: Severity,
    pub is_finding: bool,
    pub label: String,
}

/// Subset of `lol::LolMatch` stored in `StoredMatch::detail`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct LolMatchDetail {
    #[serde(default)]
    game_mode: Option<String>,
    #[serde(default)]
    map_name: Option<String>,
    outcome: Outcome,
    players: Vec<LolPlayer>,
    kpis: LolKpis,
    highlights: Vec<LolHighlight>,
}

/// What the request sends: knowledge docs first so matches on the same map/champion share prompt prefixes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LolDossier {
    pub knowledge: Knowledge,
    #[serde(flatten)]
    pub facts: LolFacts,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LolFacts {
    pub language: Language,
    pub match_id: String,
    pub map: Option<String>,
    pub mode: Option<String>,
    pub outcome: Outcome,
    pub duration_s: f64,
    pub duration: String,
    pub players: Vec<LolPlayer>,
    pub kpis: LolKpis,
    pub highlights: Vec<LolHighlight>,
}

/// What the model answers to the LoL dossier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LolReviewAnswer {
    /// One or two sentences: the verdict of the match and the top adjustment for the next game.
    pub summary: String,
    /// Three to six timed coaching chapters in match order.
    pub chapters: Vec<LolChapterAnswer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LolChapterAnswer {
    /// Match time in seconds where the chapter starts (`0 <= start_s <= end_s <= duration_s`).
    pub start_s: f64,
    /// Match time in seconds where the chapter ends (`start_s <= end_s <= duration_s`).
    pub end_s: f64,
    /// Short, specific title.
    pub title: String,
    /// Severity or sentiment of the coaching point.
    pub tone: Tone,
    /// Concrete coaching note grounded in the dossier and knowledge docs.
    pub note: String,
}

impl LolDossier {
    pub fn of(found: &StoredMatch, language: Language) -> Result<Self, String> {
        let detail: LolMatchDetail =
            serde_json::from_value(found.detail.clone()).map_err(|e| format!("the stored match cannot be read: {e}"))?;
        let scope = MatchScope::for_match(&found.summary);
        let knowledge = Game::Lol.knowledge().select_for(&scope);
        let duration_s = found.summary.duration_s;
        let facts = LolFacts {
            language,
            match_id: found.summary.id.clone(),
            map: found.summary.map.clone().or(detail.map_name),
            mode: found.summary.mode.clone().or(detail.game_mode),
            outcome: detail.outcome,
            duration_s,
            duration: clock(duration_s),
            players: detail.players,
            kpis: detail.kpis,
            highlights: detail.highlights,
        };
        Ok(LolDossier { knowledge, facts })
    }

    pub fn answer(&self, text: &str) -> Result<Coaching, String> {
        let answer: LolReviewAnswer =
            serde_json::from_str(json_object(text)?).map_err(|e| format!("invalid JSON: {e}"))?;
        let summary = answer.summary.trim();
        if summary.is_empty() {
            return Err("summary is empty".to_owned());
        }
        let duration_s = self.facts.duration_s;
        let mut chapters: Vec<Chapter> = Vec::with_capacity(answer.chapters.len());
        for (i, c) in answer.chapters.iter().enumerate() {
            if !(c.start_s.is_finite()
                && c.end_s.is_finite()
                && 0.0 <= c.start_s
                && c.start_s <= c.end_s
                && c.end_s <= duration_s)
            {
                return Err(format!(
                    "chapter {i}: timestamps ({}, {}) must satisfy 0 <= start_s <= end_s <= match duration ({duration_s} s)",
                    c.start_s, c.end_s
                ));
            }
            if c.title.trim().is_empty() || c.note.trim().is_empty() {
                return Err(format!("chapter {i}: title and note must be non-empty"));
            }
            chapters.push(Chapter {
                start_s: c.start_s,
                end_s: c.end_s,
                title: c.title.trim().to_owned(),
                tone: c.tone,
                note: c.note.trim().to_owned(),
                annotations: Vec::new(),
            });
        }
        chapters.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
        let coaching = Coaching {
            summary: summary.to_owned(),
            chapters,
            diagrams: Vec::new(),
            wow_priorities: Vec::new(),
        };
        coaching.validate(duration_s).map_err(|e| e.to_string())?;
        prose::check(&coaching, self.facts.language)?;
        Ok(coaching)
    }
}

/// Reviews a stored League of Legends match and saves the coaching.
pub(crate) async fn run(
    state: &AppState,
    chat: &Chat,
    found: &StoredMatch,
    language: Language,
    usage: &mut TokenUsage,
) -> Result<(), String> {
    let dossier = LolDossier::of(found, language)?;
    let mut messages = vec![Message::system(INSTRUCTIONS), Message::user(request(&dossier)?)];
    let (coaching, _) = converse(chat, &mut messages, usage, |text| dossier.answer(text)).await?;
    state.save_coaching(Game::Lol, found.summary.id.clone(), coaching).await.map_err(|e| e.message())?;
    Ok(())
}

fn request(dossier: &LolDossier) -> Result<String, String> {
    Ok(format!(
        "Review this League of Legends match. The dossier, as JSON:\n\n{}\n\nAnswer with one JSON object that follows this JSON Schema, nothing else:\n\n{}",
        serde_json::to_string(dossier).map_err(|e| e.to_string())?,
        serde_json::to_string(&schemars::schema_for!(LolReviewAnswer)).map_err(|e| e.to_string())?,
    ))
}

#[cfg(test)]
mod tests {
    use studio::{GameDetails, MatchSummary, Outcome as SummaryOutcome, PlayerSummary};

    use super::*;

    #[test]
    fn dossier_selects_champion_role_and_map_notes() -> Result<(), String> {
        let summary = MatchSummary {
            id: "lol-kayn-1".to_owned(),
            started_at: Some("2026-12-24T12:00:00".to_owned()),
            duration_s: 1800.0,
            outcome: SummaryOutcome::Win,
            mode: Some("CLASSIC".to_owned()),
            map: Some("summoners_rift".to_owned()),
            players: vec![
                PlayerSummary {
                    id: "player#EUW".to_owned(),
                    team: "blue".to_owned(),
                    role: "kayn".to_owned(),
                    is_local: true,
                    is_ai: false,
                },
                PlayerSummary {
                    id: "enemy#EUW".to_owned(),
                    team: "red".to_owned(),
                    role: "viego".to_owned(),
                    is_local: false,
                    is_ai: false,
                },
            ],
            markers: Vec::new(),
            details: GameDetails::Lol {},
        };
        let detail = serde_json::json!({
            "match_id": "lol-kayn-1",
            "started_at": "2026-12-24T12:00:00Z",
            "game_mode": "CLASSIC",
            "map_name": "Summoner's Rift",
            "duration_s": 1800.0,
            "outcome": "win",
            "players": [
                {
                    "riot_id": "player#EUW",
                    "champion_name": "Kayn",
                    "champion_slug": "kayn",
                    "team": "blue",
                    "position": "jungle",
                    "is_local": true,
                    "is_ai": false,
                    "level": 16,
                    "kills": 8,
                    "deaths": 3,
                    "assists": 7,
                    "creep_score": 195,
                    "ward_score": 28.0,
                    "items": []
                }
            ],
            "events": [],
            "timeline": [],
            "kpis": {
                "kills": 8,
                "deaths": 3,
                "assists": 7,
                "kda_ratio": 5.0,
                "creep_score": 195,
                "cs_per_min": 6.5,
                "cs_at_10": 68,
                "cs_at_15": 102,
                "cs_at_20": 138,
                "ward_score": 28.0,
                "kill_participation": 0.65,
                "phase_deaths": { "early": 1, "mid": 1, "late": 1 },
                "dragons_killed": 2,
                "heralds_killed": 1,
                "horde_killed": 3,
                "barons_killed": 1,
                "turrets_killed": 3,
                "item_timings": []
            },
            "highlights": []
        });
        let found = StoredMatch { summary, detail, coaching: Vec::new(), media: Vec::new(), pins: Vec::new() };
        let dossier = LolDossier::of(&found, Language::En)?;
        let files: Vec<&str> = dossier.knowledge.docs.iter().map(|d| d.file).collect();
        for expected in ["kayn.md", "role-jungle.md", "map-summoners-rift.md", "core-mechanics.md", "replay-rubric.md"]
        {
            assert!(files.contains(&expected), "missing {expected} in {files:?}");
        }
        Ok(())
    }
}
