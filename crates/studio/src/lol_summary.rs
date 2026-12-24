use lol::{LolHighlight, LolMatch, Severity};

use crate::{GameDetails, Importance, LogError, Marker, MarkerKind, MatchSummary, Outcome, ParsedMatch, PlayerSummary};

/// Parse a JSONL recording of League of Legends Live Client Data API snapshots.
pub fn parse_lol_log(bytes: &[u8]) -> Result<Vec<ParsedMatch>, LogError> {
    let text = String::from_utf8_lossy(bytes);
    let m = lol::parse(&text).map_err(LogError::Lol)?;
    Ok(vec![parsed(&m).map_err(LogError::Json)?])
}

fn parsed(m: &LolMatch) -> serde_json::Result<ParsedMatch> {
    Ok(ParsedMatch { summary: summary(m), detail: serde_json::to_value(m)? })
}

fn summary(m: &LolMatch) -> MatchSummary {
    MatchSummary {
        id: m.match_id.clone(),
        started_at: m.started_at.clone(),
        duration_s: m.duration_s,
        outcome: match m.outcome {
            lol::Outcome::Win => Outcome::Win,
            lol::Outcome::Loss => Outcome::Loss,
            lol::Outcome::Incomplete => Outcome::Incomplete,
        },
        mode: m.game_mode.as_deref().map(mode_slug),
        map: m.map_name.as_deref().map(map_slug),
        players: m
            .players
            .iter()
            .map(|p| PlayerSummary {
                id: p.riot_id.clone(),
                team: p.team.as_str().to_owned(),
                role: p.champion_slug.clone(),
                is_local: p.is_local,
                is_ai: p.is_ai,
            })
            .collect(),
        markers: m.highlights.iter().map(marker).collect(),
        details: GameDetails::Lol {},
    }
}

fn mode_slug(mode: &str) -> String {
    mode.trim().to_ascii_lowercase()
}

fn map_slug(name: &str) -> String {
    match name {
        "Map11" => "summoners_rift".to_owned(),
        "Map12" => "howling_abyss".to_owned(),
        other => other.trim().to_ascii_lowercase(),
    }
}

fn marker(h: &LolHighlight) -> Marker {
    Marker {
        start_s: h.start_s,
        end_s: h.end_s,
        kind: if h.is_finding { MarkerKind::Finding } else { MarkerKind::Fight },
        importance: match h.severity {
            Severity::Low => Importance::Low,
            Severity::Medium => Importance::Medium,
            Severity::High => Importance::High,
        },
        label: h.label.clone(),
    }
}
