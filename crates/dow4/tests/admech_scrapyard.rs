//! A real 1v1 on Scrapyard (build 1.0.8), from `Player.log` of 2026-12-29: local Adeptus Mechanicus lose to Necrons.
//! Only that match's telemetry lines are kept, and every player id is replaced by a counter.

use dow4::*;

const LOG: &str = include_str!("fixtures/patch1_1v1_scrapyard_admech_loss.log");

fn the_match() -> Match {
    let mut ms = parse(LOG);
    assert_eq!(ms.len(), 1);
    ms.remove(0)
}

#[test]
fn reads_an_admech_loss_against_necrons() {
    let m = the_match();
    assert_eq!(m.scenario_id.as_deref(), Some("Highlands_Scrapyard_Scrapyard_2p_02"));
    assert_eq!(m.outcome, Outcome::Loss);
    assert_eq!(m.duration_s, 657.0);
    let players: Vec<_> = m.players.iter().map(|p| (p.user_id.as_str(), p.faction.clone(), p.is_local)).collect();
    assert_eq!(
        players,
        [
            ("000000000000000000000001", Faction::Necrons, false),
            ("000000000000000000000002", Faction::AdeptusMechanicus, true)
        ]
    );
}

#[test]
fn admech_upgrade_no_hq_so_they_have_build_milestones_not_tiers() {
    let m = the_match();
    let upgrades: Vec<_> = m
        .events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::UpgradeFinished(x) => Some(x.id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(upgrades, ["upg_adm_powergenerator1", "upg_adm_powergenerator2"]);
    assert_eq!(
        m.kpis.progression,
        Progression::Milestones {
            built: vec![
                Milestone { t: 45.625, building: "bdg_adm_production1".into() },
                Milestone { t: 338.1875, building: "bdg_adm_production2".into() },
            ]
        }
    );
}
