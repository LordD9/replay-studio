use wow::{Boss, Player, Run, RunEnd};

use crate::{GameDetails, Importance, LogError, Marker, MarkerKind, MatchSummary, Outcome, ParsedMatch, PlayerSummary};

/// Every Mythic+ key of a `WoWCombatLog`, as the summaries the store keeps.
pub fn parse_wow_log(bytes: &[u8]) -> Result<Vec<ParsedMatch>, LogError> {
    wow::parse(bytes).map_err(LogError::Wow)?.iter().map(|r| parsed(r).map_err(LogError::Json)).collect()
}

fn parsed(r: &Run) -> serde_json::Result<ParsedMatch> {
    Ok(ParsedMatch { summary: summary(r), detail: serde_json::to_value(r)? })
}

/// `duration_s` is the key's own time. A marker's seconds count from the first `CHALLENGE_MODE_START` of the log,
/// which is later than the key's start for a run whose log begins mid-key (`LogStart::MidKey`).
fn summary(r: &Run) -> MatchSummary {
    let (duration_ms, outcome) = match r.ended {
        RunEnd::Completed { duration_ms, in_time: Some(false) } => (duration_ms, Outcome::Loss),
        RunEnd::Completed { duration_ms, .. } => (duration_ms, Outcome::Win),
        RunEnd::Abandoned { at_ms } => (at_ms, Outcome::Incomplete),
    };
    MatchSummary {
        id: format!("{}-{}", r.started_at.iso(), r.dungeon.challenge_mode_id),
        started_at: Some(r.started_at.iso()),
        duration_s: f64::from(duration_ms) / 1000.0,
        outcome,
        mode: Some(format!("mythic_plus_{}", r.level)),
        map: r.dungeon.slug.map(str::to_owned),
        players: r.players.iter().map(player).collect(),
        markers: r.bosses.iter().map(marker).collect(),
        details: GameDetails::Wow {},
    }
}

fn player(p: &Player) -> PlayerSummary {
    let role = match (p.role(), p.spec_id) {
        (Some(role), _) => role.to_owned(),
        (None, Some(id)) => format!("spec_{id}"),
        (None, None) => "unknown".to_owned(),
    };
    PlayerSummary { id: p.guid.as_str().to_owned(), team: "party".to_owned(), role, is_local: p.local, is_ai: false }
}

fn marker(b: &Boss) -> Marker {
    let (importance, result) = if b.killed { (Importance::High, "killed") } else { (Importance::Medium, "wipe") };
    Marker {
        start_s: f64::from(b.start_ms) / 1000.0,
        end_s: f64::from(b.end_ms) / 1000.0,
        kind: MarkerKind::Fight,
        importance,
        label: format!("encounter {}, {result}", b.encounter_id),
    }
}
