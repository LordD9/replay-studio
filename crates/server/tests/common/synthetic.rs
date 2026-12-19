//! A synthetic DoW4 log of a 2v2 with fights. No real player data.

use serde_json::json;

const UNIT_KINDS: [&str; 5] = [
    "unit_nec_warrior_gaussflayer_default",
    "unit_nec_immortal_default",
    "unit_nec_deathmark_default",
    "unit_nec_flayed_one_default",
    "unit_nec_lord_default",
];

/// Session `sid`, a 2v2 of `secs` seconds that the local player `p1` (Necrons) lost. Their ally `p2` plays Space
/// Marines, the enemies `p3` Orks and `p4` Adeptus Mechanicus. `p1` produces a unit every 10 s, five kinds in
/// turn, builds a production building every 60 s, finishes a research every 90 s and captures a point every
/// 120 s, and the bank is logged every 5 s. At each `(t, n)` of `losses`, `p1` loses `n` units, one every 2 s
/// from `t`, each rated 4.
pub fn match_log(sid: &str, secs: u32, losses: &[(u32, u32)]) -> Vec<u8> {
    let mut log = String::new();
    let mut event = |name: &str, mut payload: serde_json::Value| {
        payload["GameSessionId"] = json!(sid);
        log.push_str(&format!("x Telemetry Event sent: {name}\n{payload}\n"));
    };
    let player = |id: &str, slot: u32, team: &str, faction: &str| json!({ "UserId": id, "SlotOrderId": slot, "IsAi": false, "Properties": { "Team": team, "Faction": faction } });
    event(
        "multiplayer_game_started",
        json!({
            "Timestamp": "12/05/2026 10:00:00",
            "PlayerId": "p1",
            "Version": "1.0.8",
            "Players": [player("p1", 0, "1", "3"), player("p2", 1, "1", "1"), player("p3", 2, "2", "2"), player("p4", 3, "2", "4")],
        }),
    );
    for t in (5..=secs).step_by(5) {
        event(
            "multiplayer_current_resources",
            json!({
                "MissionGameTime": t, "Requisition": (t * 3) % 700, "Power": t, "Dominion": 0, "Waaagh": 0,
                "CommandPoints": 1,
            }),
        );
    }
    for t in (10..=secs).step_by(10) {
        let kind = UNIT_KINDS[(t as usize / 10) % UNIT_KINDS.len()];
        event("multiplayer_unit_produced", json!({ "MissionGameTime": t, "Identifier": kind, "Rating": 2.0 }));
    }
    for t in (60..=secs).step_by(60) {
        event("multiplayer_structure_built", json!({ "MissionGameTime": t, "Identifier": "bdg_nec_production1" }));
    }
    for t in (90..=secs).step_by(90) {
        event("multiplayer_research_finished", json!({ "MissionGameTime": t, "Identifier": "res_nec_gauss" }));
    }
    for t in (120..=secs).step_by(120) {
        event("multiplayer_resource_point_captured", json!({ "MissionGameTime": t, "Position": "1,2" }));
    }
    for &(at, n) in losses {
        for i in 0..n {
            let kind = UNIT_KINDS[(i % 2) as usize];
            event(
                "multiplayer_unit_killed",
                json!({ "MissionGameTime": at + 2 * i, "Identifier": kind, "Rating": 4.0 }),
            );
        }
    }
    event(
        "match_result",
        json!({
            "MissionGameTime": secs, "player_match_outcome": "Loss", "game_mode": 0, "units_killed": 31,
            "vehicles_killed": 4,
        }),
    );
    log.into_bytes()
}
