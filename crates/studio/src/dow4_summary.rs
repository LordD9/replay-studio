use dow4::{Faction, Fight, GameMode, Match, Severity};

use crate::{Game, Importance, Marker, MarkerKind, MatchSummary, Outcome, ParsedMatch, PlayerSummary};

pub fn parsed(m: &Match) -> serde_json::Result<ParsedMatch> {
    Ok(ParsedMatch { summary: summary(m), detail: serde_json::to_value(m)? })
}

fn summary(m: &Match) -> MatchSummary {
    MatchSummary {
        game: Game::Dow4,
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
    }
}

fn mode(mode: GameMode) -> String {
    match mode {
        GameMode::Annihilation => "annihilation".into(),
        GameMode::Dropzone => "dropzone".into(),
        GameMode::Domination => "domination".into(),
        GameMode::Other(n) => format!("mode_{n}"),
    }
}

fn faction(f: &Faction) -> String {
    match f {
        Faction::SpaceMarines => "space_marines".into(),
        Faction::Orks => "orks".into(),
        Faction::Necrons => "necrons".into(),
        Faction::AdeptusMechanicus => "adeptus_mechanicus".into(),
        Faction::Unknown(id) => format!("faction_{id}"),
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
