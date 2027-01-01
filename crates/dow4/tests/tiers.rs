//! The tier rule per faction, from issue #84: only a faction that upgrades its HQ reaches tiers.

use dow4::Faction;

#[test]
fn only_the_necrons_upgrade_their_hq_so_only_they_have_tiers() {
    assert!(Faction::Necrons.has_tiers());
}

#[test]
fn orks_climb_waaagh_levels_rather_than_tiers() {
    assert!(!Faction::Orks.has_tiers());
}

#[test]
fn space_marines_and_adeptus_mechanicus_build_rather_than_tier() {
    assert!(!Faction::SpaceMarines.has_tiers());
    assert!(!Faction::AdeptusMechanicus.has_tiers());
}

#[test]
fn an_unknown_faction_is_not_given_tiers_it_was_never_shown() {
    assert!(!Faction::Unknown("tau".into()).has_tiers());
}
