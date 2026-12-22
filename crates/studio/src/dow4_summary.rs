use dow4::{Faction, Fight, GameMode, Match, Severity, SpaceMarineBuilding};

use crate::{
    GameDetails, Importance, Marker, MarkerKind, MatchSummary, Milestone, Outcome, ParsedMatch, PlayerSummary,
    Progression, TierReached,
};

pub fn parsed(m: &Match) -> serde_json::Result<ParsedMatch> {
    Ok(ParsedMatch { summary: summary(m), detail: serde_json::to_value(m)? })
}

fn summary(m: &Match) -> MatchSummary {
    MatchSummary {
        id: m.session_id.clone(),
        started_at: m.started_at.clone(),
        duration_s: m.duration_s,
        outcome: match m.outcome {
            dow4::Outcome::Win => Outcome::Win,
            dow4::Outcome::Loss => Outcome::Loss,
            dow4::Outcome::Incomplete => Outcome::Incomplete,
        },
        mode: m.game_mode.map(mode),
        map: m.scenario_id.clone(),
        players: m
            .players
            .iter()
            .map(|p| PlayerSummary {
                id: p.user_id.clone(),
                team: p.team.clone(),
                role: faction(&p.faction),
                is_local: p.is_local,
                is_ai: p.is_ai,
            })
            .collect(),
        markers: m.fights.iter().map(marker).collect(),
        details: GameDetails::Dow4 { progression: Some(progression(&m.kpis.progression)) },
    }
}

fn progression(p: &dow4::Progression) -> Progression {
    match p {
        dow4::Progression::Tiers { reached } => {
            Progression::Tiers { reached: reached.iter().map(|r| TierReached { tier: r.tier, t_s: r.t }).collect() }
        }
        dow4::Progression::Milestones { built } => Progression::Milestones {
            built: built
                .iter()
                .map(|b| Milestone { t_s: b.t, building: building_name(&b.building).to_owned() })
                .collect(),
        },
    }
}

/// `bdg_spm_production2_s1` to `armoury`. A building we cannot name keeps its stem, `bdg_ork_production2` to
/// `production2`.
fn building_name(id: &str) -> &str {
    if let Some(known) = SpaceMarineBuilding::from_blueprint(id) {
        return known.slug();
    }
    id.strip_prefix("bdg_").and_then(|rest| rest.split_once('_')).map_or(id, |(_, name)| name)
}

fn mode(mode: GameMode) -> String {
    match mode {
        GameMode::Annihilation => "annihilation".into(),
        GameMode::Dropzone => "dropzone".into(),
        GameMode::Domination => "domination".into(),
        GameMode::Other(n) => format!("mode_{n}"),
    }
}

pub const ROLES: [(Faction, &str); 4] = [
    (Faction::SpaceMarines, "space_marines"),
    (Faction::Orks, "orks"),
    (Faction::Necrons, "necrons"),
    (Faction::AdeptusMechanicus, "adeptus_mechanicus"),
];

fn faction(f: &Faction) -> String {
    match (ROLES.iter().find(|(known, _)| known == f), f) {
        (Some((_, role)), _) => (*role).to_owned(),
        (None, Faction::Unknown(id)) => format!("faction_{id}"),
        (None, other) => format!("{other:?}"),
    }
}

fn marker(f: &Fight) -> Marker {
    Marker {
        start_s: f.start_s,
        end_s: f.end_s,
        kind: MarkerKind::Fight,
        importance: match f.severity {
            Severity::Skirmish => Importance::Low,
            Severity::Major => Importance::Medium,
            Severity::Critical => Importance::High,
        },
        label: format!("{} units, {} buildings lost", f.units_lost, f.buildings_lost),
    }
}
