use wow::{Boss, CooldownMisuse, DeathCause, Evidence, Finding, Player, Run, RunEnd, findings};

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
        markers: markers(r),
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

/// The bosses and the findings, in time order.
fn markers(r: &Run) -> Vec<Marker> {
    let mut markers: Vec<Marker> = r.bosses.iter().map(marker).collect();
    markers.extend(findings(r).iter().map(finding_marker));
    markers.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
    markers
}

/// A death is high: it costs the most and the key's timer. A cost the group pays is medium, time the player wasted
/// alone low.
fn finding_marker(f: &Finding) -> Marker {
    let start_s = f64::from(f.at_ms) / 1000.0;
    let cost = f.cost.as_seconds();
    let (importance, end_s, label) = match &f.evidence {
        Evidence::Death { dead_ms, cause, .. } => {
            let by = match cause {
                DeathCause::KillingBlow { cause: wow::Cause::Spell { spell_id }, .. } => format!("spell {spell_id}"),
                DeathCause::KillingBlow { cause: wow::Cause::Melee, .. } => "melee".to_owned(),
                DeathCause::KillingBlow { cause: wow::Cause::Environment, .. } => "the environment".to_owned(),
                DeathCause::Unknown => "an unknown hit".to_owned(),
            };
            (Importance::High, start_s + f64::from(*dead_ms) / 1000.0, format!("death by {by}, {cost:.1} s lost"))
        }
        Evidence::AvoidableDamage { spell_id, .. } => {
            (Importance::Medium, start_s, format!("avoidable damage from spell {spell_id}, {cost:.1} s of healing"))
        }
        Evidence::MissedInterrupt { enemy_spell_id, .. } => {
            (Importance::Medium, start_s, format!("missed interrupt on spell {enemy_spell_id}"))
        }
        Evidence::HeldCooldown { spell_id, misuse, .. } => {
            let how = match misuse {
                CooldownMisuse::HeldWhileReady { .. } => "held while ready",
                CooldownMisuse::UsedOutOfCombat { .. } => "used out of combat",
            };
            (Importance::Medium, start_s, format!("cooldown {how}, spell {spell_id}, {cost:.1} s"))
        }
        Evidence::IdleInCombat { longest, .. } => {
            (Importance::Low, f64::from(longest.end_ms) / 1000.0, format!("not casting in a fight, {cost:.1} s"))
        }
    };
    Marker { start_s, end_s, kind: MarkerKind::Finding, importance, label }
}
