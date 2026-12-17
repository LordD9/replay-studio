//! A real Patch 1 match (2v2 on Scrapyard, build 1.0.7), from `Player.log` of 2026-12-15.
//! Only that match's telemetry lines are kept, and every player id is replaced by a counter.

use dow4::*;

const LOG: &str = include_str!("fixtures/patch1_2v2_scrapyard_win.log");

fn the_match() -> Match {
    let mut ms = parse(LOG);
    assert_eq!(ms.len(), 1);
    ms.remove(0)
}

#[test]
fn reads_the_match_header_and_result() {
    let m = the_match();
    assert_eq!(m.session_id, "6b21bb126b1d865f5e929bbd");
    assert_eq!(m.started_at.as_deref(), Some("2026-12-15T23:12:34"));
    assert_eq!(m.scenario_id.as_deref(), Some("Highlands_Scrapyard_Scrapyard_4P_01"));
    assert_eq!(m.match_config.as_deref(), Some("2v2"));
    assert_eq!(m.version.as_deref(), Some("1.0.7"));
    assert_eq!(m.outcome, Outcome::Win);
    assert_eq!(m.duration_s, 1091.75);
}

#[test]
fn finds_the_local_player_and_the_factions() {
    let m = the_match();
    let players: Vec<_> = m.players.iter().map(|p| (p.team.as_str(), p.faction.clone(), p.is_local)).collect();
    assert_eq!(
        players,
        [
            ("1", Faction::Necrons, false),
            ("2", Faction::SpaceMarines, false),
            ("2", Faction::SpaceMarines, false),
            ("1", Faction::SpaceMarines, true),
        ]
    );
}

#[test]
fn kpis_agree_with_the_game_own_match_result() {
    let k = the_match().kpis;
    assert_eq!((k.units_killed, k.units_lost), (Some(5), 3));
    assert_eq!(k.total_req_earned, Some(8199.796));
    assert_eq!(k.total_power_earned, Some(792.875));
}

#[test]
fn space_marine_buildings_are_milestones_with_their_variant_suffix() {
    let k = the_match().kpis;
    assert_eq!(
        k.progression,
        Progression::Milestones {
            built: vec![
                Milestone { t: 56.0, building: "bdg_spm_production1".into() },
                Milestone { t: 240.9375, building: "bdg_spm_researchcenter".into() },
                Milestone { t: 679.75, building: "bdg_spm_production3".into() },
            ]
        }
    );
}

#[test]
fn detects_the_fights_of_the_match() {
    let m = the_match();
    let fights: Vec<_> = m.fights.iter().map(|f| f.start_s).collect();
    assert_eq!(fights, [194.375, 283.0, 433.5, 543.9375, 578.375, 840.6875, 948.5625]);
}
