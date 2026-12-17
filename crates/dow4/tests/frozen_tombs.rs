//! A real 1v1 on Frozen Tombs (build 1.0.8), from `Player.log` of 2026-12-17: local Space Marines lose to Necrons.
//! Only that match's telemetry lines are kept, and every player id is replaced by a counter.

use dow4::*;

const LOG: &str = include_str!("fixtures/patch1_1v1_frozen_tombs_loss.log");

fn the_match() -> Match {
    let mut ms = parse(LOG);
    assert_eq!(ms.len(), 1);
    ms.remove(0)
}

#[test]
fn reads_a_space_marine_loss_against_necrons() {
    let m = the_match();
    assert_eq!(m.scenario_id.as_deref(), Some("Iceland_FrozenTombs_mp_2p_01"));
    assert_eq!(m.version.as_deref(), Some("1.0.8"));
    assert_eq!(m.outcome, Outcome::Loss);
    assert_eq!(m.duration_s, 1525.8125);
    let players: Vec<_> = m.players.iter().map(|p| (p.user_id.as_str(), p.faction.clone(), p.is_local)).collect();
    assert_eq!(
        players,
        [
            ("000000000000000000000001", Faction::Necrons, false),
            ("000000000000000000000002", Faction::SpaceMarines, true)
        ]
    );
}

#[test]
fn space_marines_have_build_milestones_in_build_order_not_tiers() {
    let k = the_match().kpis;
    assert_eq!(
        k.progression,
        Progression::Milestones {
            built: vec![
                Milestone { t: 57.75, building: "bdg_spm_production1".into() },
                Milestone { t: 306.1875, building: "bdg_spm_researchcenter".into() },
                Milestone { t: 414.9375, building: "bdg_spm_production3".into() },
                Milestone { t: 761.5, building: "bdg_spm_production2".into() },
            ]
        }
    );
}

#[test]
fn the_log_holds_only_the_local_player_telemetry() {
    let m = the_match();
    let necron_events = m.events.iter().filter(|e| match &e.kind {
        EventKind::UnitProduced(x) | EventKind::StructureBuilt(x) | EventKind::UpgradeFinished(x) => {
            x.id.contains("_nec_")
        }
        _ => false,
    });
    assert_eq!(necron_events.count(), 0, "the Necron opponent's tiers are not in this log");
}
