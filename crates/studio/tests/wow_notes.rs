//! The sections of the WoW notes and which of them a key is sent. Issue: #172.

use std::collections::BTreeSet;

use studio::{Ask, Doc, GROUP_BRIEF_MAX, Game, KnowledgeBase, LoadoutGap, Scope, SectionKind, parse_sections};

/// The encounter ids of the Season 2 dungeons, `DungeonEncounter` of build 12.1.7.71586 (wago.tools), which is what
/// `ENCOUNTER_START` carries.
const ENCOUNTERS: [(&str, &[u32]); 8] = [
    ("altar_of_fangs", &[3456, 3457, 3458]),
    ("den_of_nalorakk", &[3207, 3208, 3209]),
    ("kings_rest", &[2139, 2140, 2142, 2143]),
    ("murder_row", &[3101, 3102, 3103, 3105]),
    ("ruby_life_pools", &[2606, 2609, 2623]),
    ("temple_of_sethraliss", &[2124, 2125, 2126, 2127]),
    ("the_blinding_vale", &[3199, 3200, 3201, 3202]),
    ("voidscar_arena", &[3285, 3286, 3287]),
];

fn wow() -> &'static KnowledgeBase {
    Game::Wow.knowledge()
}

fn ids_of(dungeon: &str) -> &'static [u32] {
    ENCOUNTERS.iter().find(|(d, _)| *d == dungeon).map_or(&[], |(_, ids)| ids)
}

#[test]
fn every_section_of_every_wow_doc_has_a_known_kind() {
    for doc in wow().docs {
        let notes = parse_sections(doc.text).unwrap_or_else(|e| panic!("{}: {e}", doc.file));
        assert!(!notes.sections.is_empty(), "{}: no section", doc.file);
        assert!(notes.title.starts_with("# "), "{}: no title", doc.file);
    }
}

#[test]
fn a_spec_doc_has_spec_kinds_and_a_dungeon_doc_dungeon_kinds() {
    for doc in wow().docs {
        let notes = parse_sections(doc.text).unwrap_or_else(|e| panic!("{}: {e}", doc.file));
        for section in &notes.sections {
            let for_dungeon = matches!(
                section.kind,
                SectionKind::Timer
                    | SectionKind::InterruptsAndStops
                    | SectionKind::Avoidable
                    | SectionKind::Route
                    | SectionKind::Guide
                    | SectionKind::Boss(_)
                    | SectionKind::ForSpec(_)
            );
            let shared = matches!(
                section.kind,
                SectionKind::Tuning | SectionKind::SpellIds | SectionKind::Gaps | SectionKind::Patch
            );
            match doc.scope {
                Scope::Map(_) => {
                    assert!(for_dungeon || shared, "{}: `{}` is not a dungeon kind", doc.file, section.title)
                }
                Scope::Role(_) | Scope::AnyRole(_) => {
                    assert!(!for_dungeon, "{}: `{}` is a dungeon kind in a spec doc", doc.file, section.title);
                }
                _ => panic!("{}: a WoW doc is scoped to a spec, a dungeon or a role", doc.file),
            }
        }
    }
}

#[test]
fn the_bosses_of_a_dungeon_doc_are_its_own_and_each_one_has_a_section() {
    for doc in wow().docs {
        let Scope::Map(dungeon) = doc.scope else { continue };
        let notes = parse_sections(doc.text).unwrap_or_else(|e| panic!("{}: {e}", doc.file));
        let known = ids_of(dungeon);
        assert!(!known.is_empty(), "{dungeon}: no encounters listed in this test");
        let named: BTreeSet<u32> = notes
            .sections
            .iter()
            .flat_map(|s| match &s.kind {
                SectionKind::Boss(ids) => ids.clone(),
                _ => Vec::new(),
            })
            .collect();
        assert!(named.iter().all(|id| known.contains(id)), "{}: an encounter of another dungeon: {named:?}", doc.file);
        for id in known {
            let own = notes.sections.iter().any(|s| s.kind == SectionKind::Boss(vec![*id]));
            assert!(own, "{}: no section of its own for encounter {id}", doc.file);
        }
    }
}

#[test]
fn a_section_with_no_kind_or_an_unknown_one_is_refused_with_its_title() {
    let missing = parse_sections("# T\n\n## Priority\n\n- x\n");
    assert_eq!(missing.map(|_| ()), Err("## Priority: no `<!-- kind: <kind> -->` line under the heading".to_owned()));
    let unknown = parse_sections("# T\n\n## Priority\n<!-- kind: rotation -->\n\n- x\n");
    assert_eq!(unknown.map(|_| ()), Err("## Priority: unknown kind `rotation`".to_owned()));
    let bad_boss = parse_sections("# T\n\n## Boss\n<!-- kind: boss:abc -->\n");
    assert!(bad_boss.is_err());
    let stray = parse_sections("# T\n\n### Under nothing\n- x\n");
    assert!(stray.is_err());
}

#[test]
fn a_subsection_has_its_own_kind_or_its_sections() {
    let text = "---\npatch: \"1\"\n---\n\n# T\n\nintro\n\n## A\n<!-- kind: avoidable -->\n\n### B\n<!-- kind: boss:7,8 -->\n\n- b\n\n### C\n\n- c\n\n## D\n<!-- kind: for_spec:druid_balance -->\n- d\n";
    let notes = parse_sections(text).unwrap_or_else(|e| panic!("{e}"));
    let seen: Vec<_> = notes.sections.iter().map(|s| (s.title, s.level, s.kind.clone(), s.parent, s.body)).collect();
    assert_eq!(
        seen,
        [
            ("A", 2, SectionKind::Avoidable, None, "\n"),
            ("B", 3, SectionKind::Boss(vec![7, 8]), Some(0), "\n- b\n\n"),
            ("C", 3, SectionKind::Avoidable, Some(0), "\n- c\n\n"),
            ("D", 2, SectionKind::ForSpec("druid_balance".to_owned()), None, "- d\n"),
        ]
    );
}

fn ask<'a>(local: &'a str, group: &'a [&'a str], spells: &'a BTreeSet<u32>) -> Ask<'a> {
    Ask {
        local: Some(local),
        group,
        dungeon: Some("the_blinding_vale"),
        bosses: &[3201, 3202],
        from_start: false,
        spells,
        interrupt_missed: false,
        loadout: LoadoutGap::default(),
    }
}

fn headings_of(knowledge: &studio::Knowledge, file: &str) -> Vec<String> {
    knowledge
        .docs
        .iter()
        .find(|d| d.file == file)
        .map(|d| {
            d.text
                .lines()
                .filter(|l| l.starts_with("##"))
                .map(|l| l.trim_start_matches('#').trim().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn files_of(knowledge: &studio::Knowledge) -> Vec<&'static str> {
    knowledge.docs.iter().map(|d| d.file).collect()
}

#[test]
fn the_coached_spec_has_the_sections_that_bear_on_coaching_and_never_log_checks_or_gaps() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("shaman_elemental", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "shaman-elemental.md"),
        [
            "What the spec does in M+",
            "Priority: single target and AoE",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    assert_eq!(files_of(&sent), ["shaman-elemental.md", "dungeon-the-blinding-vale.md"]);
    for doc in &sent.docs {
        assert!(!doc.text.contains("<!-- kind"), "{}: a marker leaked", doc.file);
        assert!(doc.text.starts_with("# "), "{}", doc.file);
    }
}

#[test]
fn a_coached_devourer_demon_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("demon_hunter_devourer", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "demon-hunter-devourer.md"),
        [
            "What the spec does in M+",
            "Priority: Annihilator in M+",
            "Priority: Void-Scarred in M+",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "demon-hunter-devourer.md").map(|d| d.text.len()).unwrap_or_default();
    println!("demon-hunter-devourer.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_havoc_demon_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("demon_hunter_havoc", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "demon-hunter-havoc.md"),
        [
            "What the spec does in M+",
            "Priority: Fel-Scarred in M+",
            "Priority: Aldrachi Reaver in M+",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "demon-hunter-havoc.md").map(|d| d.text.len()).unwrap_or_default();
    println!("demon-hunter-havoc.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_feral_druid_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("druid_feral", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "druid-feral.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "druid-feral.md").map(|d| d.text.len()).unwrap_or_default();
    println!("druid-feral.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_beast_mastery_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("hunter_beast_mastery", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "hunter-beast-mastery.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "hunter-beast-mastery.md").map(|d| d.text.len()).unwrap_or_default();
    println!("hunter-beast-mastery.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_marksmanship_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("hunter_marksmanship", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "hunter-marksmanship.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "hunter-marksmanship.md").map(|d| d.text.len()).unwrap_or_default();
    println!("hunter-marksmanship.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_survival_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("hunter_survival", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "hunter-survival.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "hunter-survival.md").map(|d| d.text.len()).unwrap_or_default();
    println!("hunter-survival.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_arcane_mage_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("mage_arcane", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "mage-arcane.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "mage-arcane.md").map(|d| d.text.len()).unwrap_or_default();
    println!("mage-arcane.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_fire_mage_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("mage_fire", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "mage-fire.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "mage-fire.md").map(|d| d.text.len()).unwrap_or_default();
    println!("mage-fire.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_frost_mage_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("mage_frost", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "mage-frost.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "mage-frost.md").map(|d| d.text.len()).unwrap_or_default();
    println!("mage-frost.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_guardian_druid_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("druid_guardian", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "druid-guardian.md"),
        [
            "What the spec does in M+",
            "Priority (what to press)",
            "Rage, Ironfur and the defensive cooldowns",
            "Interrupts and stops",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "druid-guardian.md").map(|d| d.text.len()).unwrap_or_default();
    println!("druid-guardian.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_augmentation_evoker_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("evoker_augmentation", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "evoker-augmentation.md"),
        [
            "What the spec does in M+",
            "What the simulations do not show",
            "Priority: single target",
            "Priority: AoE",
            "Buffs: Ebon Might and Prescience, targeting and timing",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "evoker-augmentation.md").map(|d| d.text.len()).unwrap_or_default();
    println!("evoker-augmentation.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_devastation_evoker_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("evoker_devastation", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "evoker-devastation.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "evoker-devastation.md").map(|d| d.text.len()).unwrap_or_default();
    println!("evoker-devastation.md sent to its coached player: {doc} bytes");
}

#[test]
fn another_player_brings_only_their_group_brief_and_only_when_a_cast_went_through() {
    let none = BTreeSet::new();
    let group = ["druid_balance", "priest_holy"];
    let quiet = wow().select_sections(&ask("shaman_elemental", &group, &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(files_of(&quiet), ["shaman-elemental.md", "dungeon-the-blinding-vale.md"]);

    let missed = Ask { interrupt_missed: true, ..ask("shaman_elemental", &group, &none) };
    let sent = wow().select_sections(&missed).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        files_of(&sent),
        ["druid-balance.md", "priest-holy.md", "shaman-elemental.md", "dungeon-the-blinding-vale.md"]
    );
    assert_eq!(headings_of(&sent, "druid-balance.md"), ["For the group"]);
    assert_eq!(headings_of(&sent, "priest-holy.md"), ["For the group"]);

    // A player who is coached and in the group at once is coached: a mirror is not two docs.
    let mirror = ["shaman_elemental"];
    let twice = wow().select_sections(&Ask { interrupt_missed: true, ..ask("shaman_elemental", &mirror, &none) });
    assert_eq!(
        files_of(&twice.unwrap_or_else(|e| panic!("{e}"))),
        ["shaman-elemental.md", "dungeon-the-blinding-vale.md"]
    );
}

#[test]
fn every_spec_with_utility_notes_has_one_short_group_brief() {
    for doc in wow().docs {
        let Scope::Role(_) = doc.scope else { continue };
        let notes = parse_sections(doc.text).unwrap_or_else(|e| panic!("{}: {e}", doc.file));
        if !notes.sections.iter().any(|s| s.kind == SectionKind::InterruptsUtility) {
            continue;
        }
        let briefs: Vec<_> = notes.sections.iter().filter(|s| s.kind == SectionKind::GroupBrief).collect();
        assert_eq!(briefs.len(), 1, "{}: one group brief", doc.file);
        let size = briefs[0].title.len() + briefs[0].body.len();
        assert!(size <= GROUP_BRIEF_MAX, "{}: group brief of {size} bytes", doc.file);
    }
}

#[test]
fn the_dungeon_has_the_bosses_of_the_log_and_the_way_in_for_a_key_logged_from_its_start() {
    let none = BTreeSet::new();
    let mid_key = wow().select_sections(&ask("shaman_elemental", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&mid_key, "dungeon-the-blinding-vale.md"),
        [
            "Timer and pack count",
            "Interrupts and stops",
            "Avoidable damage and dangerous mechanics",
            "Ruia trash and Lightwarden Ruia",
            "Ziekket trash and Ziekket"
        ]
    );
    let from_start = Ask { from_start: true, bosses: &[3199], ..ask("shaman_elemental", &[], &none) };
    let sent = wow().select_sections(&from_start).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "dungeon-the-blinding-vale.md"),
        [
            "Timer and pack count",
            "Interrupts and stops",
            "Avoidable damage and dangerous mechanics",
            "Start and the choice of wing",
            "Trinity trash",
            "Lightblossom Trinity"
        ]
    );
    // A dungeon with no known id names no boss.
    let unknown = Ask { dungeon: None, ..ask("shaman_elemental", &[], &none) };
    let sent = wow().select_sections(&unknown).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(files_of(&sent), ["shaman-elemental.md"]);
}

#[test]
fn the_dungeon_says_what_it_asks_of_the_coached_spec_only() {
    let none = BTreeSet::new();
    let unholy = wow().select_sections(&ask("death_knight_unholy", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert!(headings_of(&unholy, "dungeon-the-blinding-vale.md").contains(&"For an Unholy Death Knight".to_owned()));
    let shaman = wow().select_sections(&ask("shaman_elemental", &["death_knight_unholy"], &none));
    let shaman = shaman.unwrap_or_else(|e| panic!("{e}"));
    assert!(!headings_of(&shaman, "dungeon-the-blinding-vale.md").contains(&"For an Unholy Death Knight".to_owned()));
}

#[test]
fn gear_and_trinkets_come_with_a_gap_in_the_loadout_and_not_before() {
    let none = BTreeSet::new();
    let gear = Ask { loadout: LoadoutGap { gear: true, trinkets: false }, ..ask("shaman_elemental", &[], &none) };
    let sent = wow().select_sections(&gear).unwrap_or_else(|e| panic!("{e}"));
    let titles = headings_of(&sent, "shaman-elemental.md");
    assert!(titles.contains(&"Gear: reference set, alternatives and stats".to_owned()), "{titles:?}");
    assert!(!titles.iter().any(|t| t.starts_with("Trinkets")), "{titles:?}");
    let trinkets = Ask { loadout: LoadoutGap { gear: false, trinkets: true }, ..ask("shaman_elemental", &[], &none) };
    let sent = wow().select_sections(&trinkets).unwrap_or_else(|e| panic!("{e}"));
    let titles = headings_of(&sent, "shaman-elemental.md");
    assert!(titles.iter().any(|t| t.starts_with("Trinkets")) && !titles.iter().any(|t| t.starts_with("Gear")));
    // Never the sections that list what is missing, whatever the gap.
    assert!(!titles.iter().any(|t| t.starts_with("Log checks") || t.starts_with("Not covered")));
}

#[test]
fn a_section_that_names_a_spell_of_the_findings_is_sent_whatever_its_kind_but_not_a_list_of_ids() {
    // A talent of the hero trees section, which is not sent otherwise. It is in the list of ids as well.
    let talent = BTreeSet::from([1_264_688]);
    let sent = wow().select_sections(&ask("shaman_elemental", &[], &talent)).unwrap_or_else(|e| panic!("{e}"));
    let titles = headings_of(&sent, "shaman-elemental.md");
    assert!(titles.iter().any(|t| t.starts_with("Hero trees")), "{titles:?}");
    assert!(!titles.iter().any(|t| t.starts_with("Spell ids")), "{titles:?}");

    // A spell of another dungeon's boss brings that boss's section, though the log did not pull it.
    let roots = BTreeSet::from([1_236_658]);
    let sent = wow().select_sections(&ask("shaman_elemental", &[], &roots)).unwrap_or_else(|e| panic!("{e}"));
    assert!(headings_of(&sent, "dungeon-the-blinding-vale.md").contains(&"Ikuzz the Light Hunter".to_owned()));
}

#[test]
fn a_spell_id_is_matched_whole() {
    // 1236658 is in the notes; 123665 and 12366580 are not spells of them.
    let none = BTreeSet::new();
    let near = BTreeSet::from([123_665, 12_366_580]);
    let a = wow().select_sections(&ask("shaman_elemental", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    let b = wow().select_sections(&ask("shaman_elemental", &[], &near)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(a, b);
}

const HEALER_NOTES: Doc = Doc {
    file: "role-healer.md",
    scope: Scope::AnyRole(&wow::HEALERS),
    text: "# Healers\n\n## What a healer does\n<!-- kind: role -->\n\n- Heal. [L5 low]\n\n## Not covered\n<!-- kind: gaps -->\n\n- Much. [L5 low]\n",
};
const EVOKER_NOTES: Doc = Doc {
    file: "evoker.md",
    scope: Scope::Role("evoker_preservation"),
    text: "# Evoker\n\n## Role\n<!-- kind: role -->\n\n- Evoke. [L5 low]\n",
};
static SMALL: KnowledgeBase = KnowledgeBase {
    game_version: "1",
    patch: "1",
    build: "",
    updated_at: "2026-12-23",
    docs: &[HEALER_NOTES, EVOKER_NOTES],
};

#[test]
fn a_role_doc_is_sent_to_a_player_of_that_role_only() {
    let none = BTreeSet::new();
    let healer = SMALL.select_sections(&ask("evoker_preservation", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(files_of(&healer), ["role-healer.md", "evoker.md"]);
    assert_eq!(headings_of(&healer, "role-healer.md"), ["What a healer does"]);
    for local in ["shaman_elemental", "death_knight_blood", "unknown"] {
        let sent =
            SMALL.select_sections(&ask(local, &["evoker_preservation"], &none)).unwrap_or_else(|e| panic!("{e}"));
        assert!(!files_of(&sent).contains(&"role-healer.md"), "{local}");
    }
}

#[test]
fn a_doc_with_a_section_of_no_kind_is_an_error_not_a_panic() {
    const BROKEN: Doc =
        Doc { file: "broken.md", scope: Scope::Role("evoker_preservation"), text: "# B\n\n## Role\n\n- x\n" };
    static BASE: KnowledgeBase =
        KnowledgeBase { game_version: "1", patch: "1", build: "", updated_at: "2026-12-23", docs: &[BROKEN] };
    let none = BTreeSet::new();
    let error = BASE.select_sections(&ask("evoker_preservation", &[], &none)).map(|_| ()).unwrap_err();
    assert!(error.starts_with("broken.md: ## Role: no `<!-- kind:"), "{error}");
}

#[test]
fn the_text_of_a_kept_section_is_the_notes_own() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("shaman_elemental", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    let sent_doc =
        sent.docs.iter().find(|d| d.file == "shaman-elemental.md").map(|d| d.text.to_string()).unwrap_or_default();
    let whole = wow().docs.iter().find(|d| d.file == "shaman-elemental.md").map(|d| d.text).unwrap_or_default();
    let claim =
        "Letting a movement event cancel casts instead of spending Spiritwalker's Grace or Nature's Swiftness on it.";
    assert!(whole.contains(claim), "the claim moved");
    assert!(sent_doc.contains(claim), "a claim of a kept section is in what is sent, word for word");
    for line in sent_doc.lines().filter(|l| l.starts_with("- ")) {
        assert!(whole.contains(line), "{line}");
    }
    assert!(sent_doc.len() < whole.len() / 2);
}

#[test]
fn a_coached_vengeance_demon_hunter_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("demon_hunter_vengeance", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "demon-hunter-vengeance.md"),
        [
            "What the spec does in M+",
            "Priority (what to press)",
            "Defensive cooldowns and when to press them",
            "Interrupts and stops",
            "Common mistakes"
        ]
    );
    let doc =
        sent.docs.iter().find(|d| d.file == "demon-hunter-vengeance.md").map(|d| d.text.len()).unwrap_or_default();
    println!("demon-hunter-vengeance.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_brewmaster_monk_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("monk_brewmaster", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "monk-brewmaster.md"),
        [
            "What the spec does in M+",
            "Priority (what to press)",
            "Defensive cooldowns and when to press them",
            "Interrupts and stops",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "monk-brewmaster.md").map(|d| d.text.len()).unwrap_or_default();
    println!("monk-brewmaster.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_windwalker_monk_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("monk_windwalker", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "monk-windwalker.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "monk-windwalker.md").map(|d| d.text.len()).unwrap_or_default();
    println!("monk-windwalker.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_mistweaver_monk_has_its_core_sections_and_the_healer_notes_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("monk_mistweaver", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "monk-mistweaver.md"),
        [
            "Role in Mythic+",
            "Priority (what to press)",
            "Cooldowns and when",
            "Defensives",
            "Utility",
            "Common mistakes"
        ]
    );
    assert!(files_of(&sent).contains(&"role-healer.md"), "a healer spec also gets the advice shared by healers");
    let doc = sent.docs.iter().find(|d| d.file == "monk-mistweaver.md").map(|d| d.text.len()).unwrap_or_default();
    println!("monk-mistweaver.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_holy_paladin_has_its_core_sections_and_the_healer_notes_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("paladin_holy", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "paladin-holy.md"),
        [
            "Role in Mythic+",
            "Priority (what to press)",
            "Cooldowns and when",
            "Defensives",
            "Utility",
            "Common mistakes"
        ]
    );
    assert!(files_of(&sent).contains(&"role-healer.md"), "a healer spec also gets the advice shared by healers");
    let doc = sent.docs.iter().find(|d| d.file == "paladin-holy.md").map(|d| d.text.len()).unwrap_or_default();
    println!("paladin-holy.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_discipline_priest_has_its_core_sections_and_the_healer_notes_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("priest_discipline", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "priest-discipline.md"),
        [
            "Role in Mythic+",
            "Priority (what to press)",
            "Cooldowns and when",
            "Defensives",
            "Utility",
            "Common mistakes"
        ]
    );
    assert!(files_of(&sent).contains(&"role-healer.md"), "a healer spec also gets the advice shared by healers");
    let doc = sent.docs.iter().find(|d| d.file == "priest-discipline.md").map(|d| d.text.len()).unwrap_or_default();
    println!("priest-discipline.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_shadow_priest_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("priest_shadow", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "priest-shadow.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "priest-shadow.md").map(|d| d.text.len()).unwrap_or_default();
    println!("priest-shadow.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_holy_priest_has_its_core_sections_and_the_healer_notes_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("priest_holy", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "priest-holy.md"),
        [
            "Role in Mythic+",
            "Priority (what to press)",
            "Cooldowns and when",
            "Defensives",
            "Utility",
            "Common mistakes"
        ]
    );
    assert!(files_of(&sent).contains(&"role-healer.md"), "a healer spec also gets the advice shared by healers");
    let doc = sent.docs.iter().find(|d| d.file == "priest-holy.md").map(|d| d.text.len()).unwrap_or_default();
    println!("priest-holy.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_assassination_rogue_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("rogue_assassination", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "rogue-assassination.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "rogue-assassination.md").map(|d| d.text.len()).unwrap_or_default();
    println!("rogue-assassination.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_outlaw_rogue_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("rogue_outlaw", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "rogue-outlaw.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "rogue-outlaw.md").map(|d| d.text.len()).unwrap_or_default();
    println!("rogue-outlaw.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_subtlety_rogue_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("rogue_subtlety", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "rogue-subtlety.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "rogue-subtlety.md").map(|d| d.text.len()).unwrap_or_default();
    println!("rogue-subtlety.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_restoration_shaman_has_its_core_sections_and_the_healer_notes_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("shaman_restoration", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "shaman-restoration.md"),
        [
            "Role in Mythic+",
            "Priority (what to press)",
            "Cooldowns and when",
            "Defensives",
            "Utility",
            "Common mistakes"
        ]
    );
    assert!(files_of(&sent).contains(&"role-healer.md"), "a healer spec also gets the advice shared by healers");
    let doc = sent.docs.iter().find(|d| d.file == "shaman-restoration.md").map(|d| d.text.len()).unwrap_or_default();
    println!("shaman-restoration.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_enhancement_shaman_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("shaman_enhancement", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "shaman-enhancement.md"),
        [
            "What the spec does in M+",
            "Priority: single target (Stormbringer)",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "shaman-enhancement.md").map(|d| d.text.len()).unwrap_or_default();
    println!("shaman-enhancement.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_affliction_warlock_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warlock_affliction", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warlock-affliction.md"),
        [
            "What the spec does in M+",
            "Priority: single target (and cleave)",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warlock-affliction.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warlock-affliction.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_demonology_warlock_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warlock_demonology", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warlock-demonology.md"),
        [
            "What the spec does in M+",
            "Priority: single target and cleave",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warlock-demonology.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warlock-demonology.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_destruction_warlock_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warlock_destruction", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warlock-destruction.md"),
        [
            "What the spec does in M+",
            "Priority: single target (and cleave)",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warlock-destruction.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warlock-destruction.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_arms_warrior_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warrior_arms", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warrior-arms.md"),
        [
            "What the spec does in M+",
            "Priority: single target (and cleave)",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warrior-arms.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warrior-arms.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_fury_warrior_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warrior_fury", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warrior-fury.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warrior-fury.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warrior-fury.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_protection_warrior_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("warrior_protection", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "warrior-protection.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (3 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Mistakes to look for"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "warrior-protection.md").map(|d| d.text.len()).unwrap_or_default();
    println!("warrior-protection.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_protection_paladin_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("paladin_protection", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "paladin-protection.md"),
        [
            "What the spec does in M+",
            "Priority (what to press)",
            "Defensive cooldowns and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "paladin-protection.md").map(|d| d.text.len()).unwrap_or_default();
    println!("paladin-protection.md sent to its coached player: {doc} bytes");
}

#[test]
fn a_coached_retribution_paladin_has_its_core_sections_and_not_the_lists() {
    let none = BTreeSet::new();
    let sent = wow().select_sections(&ask("paladin_retribution", &[], &none)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        headings_of(&sent, "paladin-retribution.md"),
        [
            "What the spec does in M+",
            "Priority: single target",
            "Priority: AoE (2 or more targets)",
            "Cooldowns and alignment",
            "Defensives and when to press them",
            "Interrupts and utility",
            "Common mistakes"
        ]
    );
    let doc = sent.docs.iter().find(|d| d.file == "paladin-retribution.md").map(|d| d.text.len()).unwrap_or_default();
    println!("paladin-retribution.md sent to its coached player: {doc} bytes");
}
