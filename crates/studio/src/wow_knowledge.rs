use crate::knowledge::{Doc, KnowledgeBase, Scope};

/// Every spec with a registered doc, as `PlayerSummary::role` spells it: class and spec, lowercase, `_` between.
pub const SPECS: [&str; 30] = [
    "death_knight_blood",
    "death_knight_frost",
    "death_knight_unholy",
    "demon_hunter_devourer",
    "demon_hunter_havoc",
    "demon_hunter_vengeance",
    "druid_balance",
    "druid_feral",
    "druid_guardian",
    "druid_restoration",
    "evoker_augmentation",
    "evoker_devastation",
    "evoker_preservation",
    "hunter_beast_mastery",
    "hunter_marksmanship",
    "hunter_survival",
    "mage_arcane",
    "mage_fire",
    "mage_frost",
    "monk_brewmaster",
    "monk_mistweaver",
    "monk_windwalker",
    "paladin_holy",
    "paladin_protection",
    "paladin_retribution",
    "priest_discipline",
    "priest_holy",
    "priest_shadow",
    "rogue_assassination",
    "shaman_elemental",
];

/// Every dungeon with a registered doc. For a WoW match `MatchSummary::map` is the dungeon's id: its English name in
/// lowercase with `_` between words, `the` kept (`murder_row`, `the_blinding_vale`).
pub const DUNGEONS: [&str; 8] = [
    "altar_of_fangs",
    "den_of_nalorakk",
    "kings_rest",
    "murder_row",
    "ruby_life_pools",
    "temple_of_sethraliss",
    "the_blinding_vale",
    "voidscar_arena",
];

macro_rules! doc {
    ($file:literal, $scope:expr) => {
        Doc { file: $file, scope: $scope, text: include_str!(concat!("../../../knowledge/wow/", $file)) }
    };
}

pub static BASE: KnowledgeBase = KnowledgeBase {
    game_version: "12.1.7",
    patch: "12.1.7",
    build: "",
    updated_at: "2026-12-22",
    docs: &[
        doc!("death-knight-blood.md", Scope::Role("death_knight_blood")),
        doc!("death-knight-frost.md", Scope::Role("death_knight_frost")),
        doc!("death-knight-unholy.md", Scope::Role("death_knight_unholy")),
        doc!("death-knight-unholy-gear.md", Scope::Role("death_knight_unholy")),
        doc!("demon-hunter-devourer.md", Scope::Role("demon_hunter_devourer")),
        doc!("demon-hunter-havoc.md", Scope::Role("demon_hunter_havoc")),
        doc!("demon-hunter-vengeance.md", Scope::Role("demon_hunter_vengeance")),
        doc!("druid-balance.md", Scope::Role("druid_balance")),
        doc!("druid-feral.md", Scope::Role("druid_feral")),
        doc!("druid-guardian.md", Scope::Role("druid_guardian")),
        doc!("druid-restoration.md", Scope::Role("druid_restoration")),
        doc!("evoker-augmentation.md", Scope::Role("evoker_augmentation")),
        doc!("evoker-devastation.md", Scope::Role("evoker_devastation")),
        doc!("evoker-preservation.md", Scope::Role("evoker_preservation")),
        doc!("hunter-beast-mastery.md", Scope::Role("hunter_beast_mastery")),
        doc!("hunter-marksmanship.md", Scope::Role("hunter_marksmanship")),
        doc!("hunter-survival.md", Scope::Role("hunter_survival")),
        doc!("mage-arcane.md", Scope::Role("mage_arcane")),
        doc!("mage-fire.md", Scope::Role("mage_fire")),
        doc!("mage-frost.md", Scope::Role("mage_frost")),
        doc!("monk-brewmaster.md", Scope::Role("monk_brewmaster")),
        doc!("monk-mistweaver.md", Scope::Role("monk_mistweaver")),
        doc!("monk-windwalker.md", Scope::Role("monk_windwalker")),
        doc!("paladin-holy.md", Scope::Role("paladin_holy")),
        doc!("paladin-protection.md", Scope::Role("paladin_protection")),
        doc!("paladin-retribution.md", Scope::Role("paladin_retribution")),
        doc!("priest-discipline.md", Scope::Role("priest_discipline")),
        doc!("priest-holy.md", Scope::Role("priest_holy")),
        doc!("priest-shadow.md", Scope::Role("priest_shadow")),
        doc!("rogue-assassination.md", Scope::Role("rogue_assassination")),
        doc!("shaman-elemental.md", Scope::Role("shaman_elemental")),
        doc!("role-healer.md", Scope::AnyRole(&wow::HEALERS)),
        doc!("dungeon-altar-of-fangs.md", Scope::Map("altar_of_fangs")),
        doc!("dungeon-den-of-nalorakk.md", Scope::Map("den_of_nalorakk")),
        doc!("dungeon-kings-rest.md", Scope::Map("kings_rest")),
        doc!("dungeon-murder-row.md", Scope::Map("murder_row")),
        doc!("dungeon-ruby-life-pools.md", Scope::Map("ruby_life_pools")),
        doc!("dungeon-temple-of-sethraliss.md", Scope::Map("temple_of_sethraliss")),
        doc!("dungeon-the-blinding-vale.md", Scope::Map("the_blinding_vale")),
        doc!("dungeon-voidscar-arena.md", Scope::Map("voidscar_arena")),
    ],
};
