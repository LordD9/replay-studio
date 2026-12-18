//! Synthetic log covering edge cases a real match rarely shows. A real match: `real_log.rs`.

use dow4::*;

fn ev(name: &str, json: &str) -> String {
    format!("[Telemetry] Telemetry Event sent: {name}\n{json}\n")
}

fn sample() -> String {
    let s = r#""GameSessionId":"S1","PlayerId":"me""#;
    [
        "Unity noise line\n".to_string(),
        ev(
            "multiplayer_game_started",
            &format!(
                r#"{{{s},"Timestamp":"12/14/2026 19:44:00","ScenarioId":"mp_dropzone_x","MatchConfig":"1v1","Version":"1.0.7","Players":"[{{\"UserId\":\"me\",\"SlotOrderId\":0,\"IsAi\":false,\"Properties\":{{\"Team\":1,\"Faction\":3}}}},{{\"UserId\":\"foe\",\"SlotOrderId\":1,\"IsAi\":false,\"Properties\":{{\"Team\":2,\"Faction\":\"1\",\"FactionHero\":\"unit_spm_chaplainuniq_default\"}}}}]"}}"#
            ),
        ),
        ev("multiplayer_current_resources", &format!(r#"{{{s},"MissionGameTime":10,"Requisition":100,"Dominion":80}}"#)),
        ev("multiplayer_income_earned_resources", &format!(r#"{{{s},"MissionGameTime":10,"Dominion":2}}"#)),
        ev("multiplayer_current_resources", &format!(r#"{{{s},"MissionGameTime":40,"Dominion":90}}"#)),
        ev("multiplayer_current_resources", &format!(r#"{{{s},"MissionGameTime":50,"Dominion":10}}"#)),
        ev("multiplayer_unit_produced", &format!(r#"{{{s},"MissionGameTime":20,"Identifier":"unit_nec_warrior_gaussflayer_default","Rating":2}}"#)),
        ev("multiplayer_upgrade_finished", &format!(r#"{{{s},"MissionGameTime":200,"Identifier":"upg_nec_hq_upgrade1"}}"#)),
        ev("multiplayer_unit_killed", &format!(r#"{{{s},"MissionGameTime":300,"Identifier":"unit_nec_warrior_gaussflayer_default","Rating":"3"}}"#)),
        ev("multiplayer_unit_killed", &format!(r#"{{{s},"MissionGameTime":320,"Identifier":"unit_nec_immortal_gaussblaster_default","Rating":3}}"#)),
        ev("multiplayer_structure_destroyed", &format!(r#"{{{s},"MissionGameTime":330,"Identifier":"bdg_com_relay"}}"#)),
        ev("multiplayer_unit_killed", &format!(r#"{{{s},"MissionGameTime":500,"Identifier":"unit_nec_scarabs_standard_default","Rating":1}}"#)),
        "[Telemetry] Telemetry Event sent: multiplayer_unit_killed\n{broken json\n".to_string(),
        ev("match_result", &format!(r#"{{{s},"MissionGameTime":610,"player_match_outcome":"Loss","game_mode":1,"units_killed":7,"total_losses":5}}"#)),
        ev("multiplayer_game_started", r#"{"GameSessionId":"S2","Players":[]}"#),
    ]
    .concat()
}

#[test]
fn parses_one_match_per_session_in_log_order() {
    let ms = parse(&sample());
    assert_eq!(ms.iter().map(|m| m.session_id.as_str()).collect::<Vec<_>>(), ["S1", "S2"]);
    assert_eq!(ms[1].outcome, Outcome::Incomplete);
}

#[test]
fn reads_match_header_and_players() {
    let m = &parse(&sample())[0];
    assert_eq!(m.started_at.as_deref(), Some("2026-12-14T19:44:00"));
    assert_eq!(m.game_mode, Some(GameMode::Dropzone));
    assert_eq!(m.outcome, Outcome::Loss);
    assert_eq!(m.duration_s, 610.0);
    let me = m.players.iter().find(|p| p.is_local).unwrap();
    assert_eq!((me.user_id.as_str(), &me.faction, me.team.as_str()), ("me", &Faction::Necrons, "1"));
    let foe = m.players.iter().find(|p| !p.is_local).unwrap();
    assert_eq!(foe.faction, Faction::SpaceMarines);
    assert_eq!(foe.hero_id.as_deref(), Some("unit_spm_chaplainuniq_default"));
}

#[test]
fn skips_malformed_payloads_and_sorts_events() {
    let m = &parse(&sample())[0];
    let ts: Vec<f64> = m.events.iter().map(|e| e.t).collect();
    assert_eq!(ts, [20.0, 200.0, 300.0, 320.0, 330.0, 500.0]);
}

#[test]
fn clusters_losses_into_fights_ignoring_neutral_structures() {
    let m = &parse(&sample())[0];
    assert_eq!(m.fights.len(), 1, "the lone rating-1 loss at 500s is not a fight");
    let f = &m.fights[0];
    assert_eq!((f.start_s, f.end_s), (286.0, 328.0));
    assert_eq!((f.units_lost, f.buildings_lost, f.total_rating), (2, 0, 6.0));
    assert_eq!(f.severity, Severity::Major);
}

#[test]
fn computes_kpis_with_match_result_overrides() {
    let k = &parse(&sample())[0].kpis;
    assert_eq!(k.progression, Progression::Tiers { reached: vec![TierReached { tier: 2, t: 200.0 }] });
    assert_eq!((k.units_lost, k.units_killed), (5, Some(7)));
    assert_eq!(k.structures_lost, 0);
    assert_eq!(k.max_bank_dom, 90.0);
    assert_eq!(k.banking_windows, [Window { start_s: 10.0, end_s: 50.0 }]);
    assert_eq!(k.banking_seconds, 36.0);
}

/// One 1v1 match where `me` is on team `my_team` and `team` surrenders. The game reports `win` either way.
fn surrender(sid: &str, my_team: u8, team: u8) -> String {
    let s = format!(r#""GameSessionId":"{sid}","PlayerId":"me""#);
    let foe_team = 3 - my_team;
    [
        ev(
            "multiplayer_game_started",
            &format!(
                r#"{{{s},"Players":[{{"UserId":"me","SlotOrderId":0,"Properties":{{"Team":{my_team},"Faction":1}}}},{{"UserId":"foe","SlotOrderId":1,"Properties":{{"Team":{foe_team},"Faction":3}}}}]}}"#
            ),
        ),
        format!("<Info>: [MultiplayerSystem] [Debug] Team {team} added to surrendered teams.\r\n"),
        ev("match_result", &format!(r#"{{{s},"MissionGameTime":852.5,"player_match_outcome":"win"}}"#)),
    ]
    .concat()
}

#[test]
fn a_surrender_decides_the_outcome_over_the_game_result() {
    let log = [surrender("S1", 2, 2), surrender("S2", 1, 2), surrender("S3", 1, 1)].concat();
    let outcomes: Vec<_> = parse(&log).iter().map(|m| (m.session_id.clone(), m.outcome)).collect();
    assert_eq!(
        outcomes,
        [("S1".to_owned(), Outcome::Loss), ("S2".to_owned(), Outcome::Win), ("S3".to_owned(), Outcome::Loss)]
    );
}
