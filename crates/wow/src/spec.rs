/// Every playable specialization of build 12.1, as `PlayerSummary::role` spells it: class and spec, lowercase, `_`
/// between words. Spec ids are the stable ChrSpecialization ids Blizzard publishes (`playable-specialization` in the
/// Game Data API, SimulationCraft's `mastery_spells.inc`).
const SPECS: [(u32, &str); 40] = [
    (250, "death_knight_blood"),
    (251, "death_knight_frost"),
    (252, "death_knight_unholy"),
    (577, "demon_hunter_havoc"),
    (581, "demon_hunter_vengeance"),
    (1480, "demon_hunter_devourer"),
    (102, "druid_balance"),
    (103, "druid_feral"),
    (104, "druid_guardian"),
    (105, "druid_restoration"),
    (1467, "evoker_devastation"),
    (1468, "evoker_preservation"),
    (1473, "evoker_augmentation"),
    (253, "hunter_beast_mastery"),
    (254, "hunter_marksmanship"),
    (255, "hunter_survival"),
    (62, "mage_arcane"),
    (63, "mage_fire"),
    (64, "mage_frost"),
    (268, "monk_brewmaster"),
    (270, "monk_mistweaver"),
    (269, "monk_windwalker"),
    (65, "paladin_holy"),
    (66, "paladin_protection"),
    (70, "paladin_retribution"),
    (256, "priest_discipline"),
    (257, "priest_holy"),
    (258, "priest_shadow"),
    (259, "rogue_assassination"),
    (260, "rogue_outlaw"),
    (261, "rogue_subtlety"),
    (262, "shaman_elemental"),
    (263, "shaman_enhancement"),
    (264, "shaman_restoration"),
    (265, "warlock_affliction"),
    (266, "warlock_demonology"),
    (267, "warlock_destruction"),
    (71, "warrior_arms"),
    (72, "warrior_fury"),
    (73, "warrior_protection"),
];

/// `class_spec` of a spec id, or None for an id this build of the parser does not know.
pub fn role_of_spec(spec_id: u32) -> Option<&'static str> {
    SPECS.iter().find(|(id, _)| *id == spec_id).map(|(_, role)| *role)
}

/// The tank specs, as `PlayerSummary::role`.
pub const TANKS: [&str; 6] = [
    "death_knight_blood",
    "demon_hunter_vengeance",
    "druid_guardian",
    "monk_brewmaster",
    "paladin_protection",
    "warrior_protection",
];
/// The healer specs, as `PlayerSummary::role`.
pub const HEALERS: [&str; 7] = [
    "druid_restoration",
    "evoker_preservation",
    "monk_mistweaver",
    "paladin_holy",
    "priest_discipline",
    "priest_holy",
    "shaman_restoration",
];

/// What a spec does in a group: `tank`, `healer` or `dps`. None for a role this parser does not know.
pub fn group_role(role: &str) -> Option<&'static str> {
    if !SPECS.iter().any(|(_, known)| *known == role) {
        return None;
    }
    Some(if TANKS.contains(&role) {
        "tank"
    } else if HEALERS.contains(&role) {
        "healer"
    } else {
        "dps"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_roles_are_unique() {
        for (i, (id, role)) in SPECS.iter().enumerate() {
            assert!(SPECS[i + 1..].iter().all(|(other, r)| other != id && r != role), "{id} {role}");
        }
    }

    #[test]
    fn knows_the_specs_of_the_knowledge_base() {
        assert_eq!(role_of_spec(102), Some("druid_balance"));
        assert_eq!(role_of_spec(1468), Some("evoker_preservation"));
        assert_eq!(role_of_spec(9999), None);
    }

    #[test]
    fn a_spec_is_a_tank_a_healer_or_dps() {
        assert_eq!(group_role("death_knight_blood"), Some("tank"));
        assert_eq!(group_role("evoker_preservation"), Some("healer"));
        assert_eq!(group_role("evoker_augmentation"), Some("dps"));
        assert_eq!(group_role("shaman_elemental"), Some("dps"));
        assert_eq!(group_role("unknown"), None);
    }
}
