use std::collections::BTreeSet;
use std::path::Path;

use studio::{Game, MatchScope, PlayerSummary, Scope, retain_sections};

const NOT_FOR_AGENTS: [&str; 2] = ["README.md", "SOURCES.md"];

#[test]
fn every_knowledge_file_is_registered_and_every_entry_exists() {
    for game in Game::ALL {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge").join(game.as_str());
        let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|f| f.ends_with(".md") && !NOT_FOR_AGENTS.contains(&f.as_str()))
            .collect();
        let registered: BTreeSet<String> = game.knowledge().docs.iter().map(|d| d.file.to_owned()).collect();
        assert_eq!(on_disk, registered, "knowledge/{game}/ and Game::knowledge() must list the same files");
    }
}

#[test]
fn every_role_scope_names_a_real_role() {
    for game in Game::ALL {
        let roles = game.roles();
        for doc in game.knowledge().docs {
            if let Some(role) = doc.scope.role() {
                assert!(roles.contains(&role), "{}: unknown role `{role}`", doc.file);
            }
        }
    }
}

#[test]
fn a_matchup_gets_shared_docs_both_factions_and_their_matchup_only() {
    let files =
        |roles: &[&str]| -> Vec<&str> { Game::Dow4.knowledge().select(roles).docs.iter().map(|d| d.file).collect() };
    assert_eq!(
        files(&["necrons", "orks"]),
        [
            "patches.md",
            "core-mechanics.md",
            "maps.md",
            "replay-rubric.md",
            "necrons.md",
            "necrons-units.md",
            "build-orders-necrons.md",
            "orks.md",
            "orks-units.md",
            "build-orders-orks.md",
            "matchup-orks-necrons.md"
        ]
    );
    assert_eq!(files(&[]).len(), 27);
    let k = Game::Dow4.knowledge().select(&["orks"]);
    assert_eq!((k.game_version, k.build), ("1.0.8", "27447005"));
}

#[test]
fn matchup_and_team_scopes_follow_the_roles_present() {
    use studio::{Doc, KnowledgeBase};
    static BASE: KnowledgeBase = KnowledgeBase {
        game_version: "1",
        patch: "Patch 1",
        build: "1",
        updated_at: "2026-01-01",
        docs: &[
            Doc { file: "nec-ork.md", scope: Scope::Matchup("necrons", "orks"), text: "" },
            Doc { file: "nec-nec.md", scope: Scope::Matchup("necrons", "necrons"), text: "" },
            Doc { file: "team.md", scope: Scope::Team, text: "" },
        ],
    };
    let files = |roles: &[&str]| -> Vec<&str> { BASE.select(roles).docs.iter().map(|d| d.file).collect() };
    assert_eq!(files(&["orks", "necrons"]), ["nec-ork.md"]);
    assert_eq!(files(&["necrons", "space_marines"]), Vec::<&str>::new());
    assert_eq!(files(&["necrons", "necrons"]), ["nec-nec.md"]);
    assert_eq!(files(&["necrons", "orks", "necrons", "space_marines"]), ["nec-ork.md", "nec-nec.md", "team.md"]);
    assert_eq!(files(&[]).len(), 3);
}

/// Synthetic players shaped like match 6b2580c16b1d865f5e952074, whose real telemetry is not committed (#140).
fn player(id: &str, team: &str, role: &str, is_local: bool) -> PlayerSummary {
    PlayerSummary { id: id.into(), team: team.into(), role: role.into(), is_local, is_ai: false }
}

fn two_v_two() -> Vec<PlayerSummary> {
    vec![
        player("me", "1", "space_marines", true),
        player("ally", "1", "necrons", false),
        player("foe1", "2", "necrons", false),
        player("foe2", "2", "space_marines", false),
    ]
}

fn headings(text: &str, level: usize) -> Vec<&str> {
    let marks = "#".repeat(level);
    text.lines().filter(|l| l.strip_prefix(marks.as_str()).is_some_and(|rest| rest.starts_with(' '))).collect()
}

fn bytes(k: &studio::Knowledge) -> usize {
    k.docs.iter().map(|d| d.text.len()).sum()
}

#[test]
fn a_two_v_two_keeps_what_the_local_player_faces() {
    let k = Game::Dow4.knowledge().select_for(&MatchScope::of(&two_v_two()));
    let files: Vec<&str> = k.docs.iter().map(|d| d.file).collect();
    assert_eq!(
        files,
        [
            "patches.md",
            "core-mechanics.md",
            "maps.md",
            "replay-rubric.md",
            "necrons.md",
            "necrons-units.md",
            "build-orders-necrons.md",
            "space-marines.md",
            "space-marines-units.md",
            "build-orders-space-marines.md",
            "matchup-space-marines-space-marines.md",
            "matchup-space-marines-necrons.md",
            "team-games.md"
        ]
    );
    let text = |file: &str| k.docs.iter().find(|d| d.file == file).map(|d| d.text.as_ref()).unwrap_or_default();
    for file in ["build-orders-necrons.md", "build-orders-space-marines.md"] {
        let against = headings(text(file), 2);
        assert_eq!(against.len(), 2, "{file}: {against:?}");
        assert!(
            against.contains(&"## Against Space Marines") && against.contains(&"## Against Necrons"),
            "{against:?}"
        );
    }
    assert!(text("build-orders-necrons.md").starts_with("# Necron build orders\n\nPatch 2 (1.0.8)."));
    assert_eq!(
        headings(text("patches.md"), 2),
        [
            "## Timeline, newest first",
            "## Upcoming",
            "## Patch 2 (17 December 2026, build 27447005)",
            "## What Patch 2 changes for coaching"
        ]
    );
    assert_eq!(
        headings(text("patches.md"), 3),
        ["### Space Marines", "### Necrons", "### Maelstrom", "### Other Patch 2 changes"]
    );
}

#[test]
fn the_scope_drops_at_least_120_kb_on_a_two_v_two() {
    let roles = ["space_marines", "necrons", "necrons", "space_marines"];
    let before = bytes(&Game::Dow4.knowledge().select(&roles));
    let after = bytes(&Game::Dow4.knowledge().select_for(&MatchScope::of(&two_v_two())));
    assert_eq!(before, 474_321);
    assert!(after < 335_000, "{after}");
    assert!(before - after > 120_000, "{before} -> {after}");
}

#[test]
fn team_notes_keep_only_the_faction_sets_of_the_match() {
    let k = Game::Dow4.knowledge().select_for(&MatchScope::of(&two_v_two()));
    let team = k.docs.iter().find(|d| d.file == "team-games.md").map(|d| d.text.as_ref()).unwrap_or_default();
    let mut sets = headings(team, 3);
    sets.sort_unstable();
    sets.dedup();
    assert_eq!(sets, ["### Necrons", "### Space Marines", "### Space Marines and Necrons"]);
    let whole = Game::Dow4.knowledge().select(&[]);
    let all = whole.docs.iter().find(|d| d.file == "team-games.md").map(|d| d.text.as_ref()).unwrap_or_default();
    assert!(headings(all, 3).contains(&"### Orks"), "{:?}", headings(all, 3));
}

#[test]
fn a_mirror_keeps_its_matchup_and_the_build_orders_against_itself() {
    let players = [player("me", "1", "necrons", true), player("foe", "2", "necrons", false)];
    let k = Game::Dow4.knowledge().select_for(&MatchScope::of(&players));
    let files: Vec<&str> = k.docs.iter().map(|d| d.file).collect();
    assert_eq!(
        files,
        [
            "patches.md",
            "core-mechanics.md",
            "maps.md",
            "replay-rubric.md",
            "necrons.md",
            "necrons-units.md",
            "build-orders-necrons.md",
            "matchup-necrons-necrons.md"
        ]
    );
    let builds =
        k.docs.iter().find(|d| d.file == "build-orders-necrons.md").map(|d| d.text.as_ref()).unwrap_or_default();
    assert_eq!(headings(builds, 2), ["## Against Necrons"]);
}

#[test]
fn an_ally_of_the_local_faction_makes_no_mirror() {
    let players = [
        player("me", "1", "orks", true),
        player("ally", "1", "orks", false),
        player("foe1", "2", "necrons", false),
        player("foe2", "2", "necrons", false),
    ];
    let k = Game::Dow4.knowledge().select_for(&MatchScope::of(&players));
    let matchups: Vec<&str> = k.docs.iter().map(|d| d.file).filter(|f| f.starts_with("matchup-")).collect();
    assert_eq!(matchups, ["matchup-orks-necrons.md"]);
}

#[test]
fn without_a_local_player_the_selection_is_the_old_one() {
    let mut players = two_v_two();
    players[0].is_local = false;
    let scope = MatchScope::of(&players);
    assert_eq!(scope, MatchScope::from_roles(&["space_marines", "necrons", "necrons", "space_marines"]));
    let kb = Game::Dow4.knowledge();
    let old = kb.select(&["space_marines", "necrons", "necrons", "space_marines"]);
    assert_eq!(kb.select_for(&scope), old);
    assert_eq!(bytes(&old), 474_321);
    let files: Vec<&str> = old.docs.iter().map(|d| d.file).collect();
    assert!(files.contains(&"matchup-necrons-necrons.md"), "{files:?}");
}

#[test]
fn a_local_player_with_no_opponent_keeps_the_old_selection() {
    let players = [player("me", "1", "orks", true), player("ally", "1", "necrons", false)];
    let kb = Game::Dow4.knowledge();
    assert_eq!(kb.select_for(&MatchScope::of(&players)), kb.select(&["orks", "necrons"]));
    assert_eq!(
        MatchScope::of(&players),
        MatchScope::Unknown { local: Some("orks".into()), roles: vec!["orks".into(), "necrons".into()], map: None }
    );
}

#[test]
fn sides_are_the_local_players_team_and_the_others() {
    assert_eq!(
        MatchScope::of(&two_v_two()),
        MatchScope::Sides {
            local: "space_marines".into(),
            allies: vec!["necrons".into()],
            enemies: vec!["necrons".into(), "space_marines".into()],
            map: None,
        }
    );
}

#[test]
fn retain_sections_cuts_a_refused_section_with_its_subsections() {
    let text = "# Doc\nintro\n## Keep\nk1\n### Sub\ns1\n## Cut\nc1\n### Child\nc2\n## Back\nb1\n";
    let cut = retain_sections(text, |_, title| title != "Cut");
    assert_eq!(cut, "# Doc\nintro\n## Keep\nk1\n### Sub\ns1\n## Back\nb1\n");
    let sub = retain_sections(text, |level, title| !(level == 3 && title == "Child"));
    assert_eq!(sub, "# Doc\nintro\n## Keep\nk1\n### Sub\ns1\n## Cut\nc1\n## Back\nb1\n");
    assert!(matches!(retain_sections(text, |_, _| true), std::borrow::Cow::Borrowed(_)));
    let last = retain_sections("a\n## X\nx", |_, _| false);
    assert_eq!(last, "a\n");
    let unmarked = retain_sections("#not a heading\n#### deep\nz\n", |level, _| level != 4);
    assert_eq!(unmarked, "#not a heading\n");
}

fn wow_files(players: &[PlayerSummary], map: Option<&str>) -> Vec<&'static str> {
    let scope = MatchScope::of(players).on_map(map);
    Game::Wow.knowledge().select_for(&scope).docs.iter().map(|d| d.file).collect()
}

fn unholy_key() -> [PlayerSummary; 3] {
    [
        player("me", "1", "death_knight_unholy", true),
        player("tank", "1", "druid_guardian", false),
        player("heal", "1", "restoration_shaman", false),
    ]
}

#[test]
fn a_wow_match_on_murder_row_with_an_unholy_death_knight_gets_the_spec_notes_and_that_dungeon_only() {
    let key = unholy_key();
    assert_eq!(
        wow_files(&key, Some("murder_row")),
        ["death-knight-unholy.md", "death-knight-unholy-gear.md", "druid-guardian.md", "dungeon-murder-row.md"]
    );
    let k = Game::Wow.knowledge().select_for(&MatchScope::of(&key).on_map(Some("murder_row")));
    assert_eq!((k.game_version, k.patch, k.updated_at), ("12.1.7", "12.1.7", "2026-12-22"));
}

#[test]
fn a_wow_match_on_no_known_dungeon_gets_no_dungeon_notes() {
    let spec = ["death-knight-unholy.md", "death-knight-unholy-gear.md", "druid-guardian.md"];
    assert_eq!(wow_files(&unholy_key(), None), spec);
    assert_eq!(wow_files(&unholy_key(), Some("not_a_dungeon")), spec);
}

#[test]
fn a_wow_match_without_a_spec_that_has_notes_gets_its_dungeon_notes_only() {
    let key = [
        player("me", "1", "fury_warrior", true),
        player("dps", "1", "frost_mage", false),
        player("heal", "1", "restoration_shaman", false),
    ];
    assert_eq!(wow_files(&key, None), Vec::<&str>::new());
    assert_eq!(wow_files(&key, Some("kings_rest")), ["dungeon-kings-rest.md"]);
}

#[test]
fn each_spec_of_a_wow_key_gets_its_own_notes() {
    let key = [
        player("me", "1", "death_knight_blood", true),
        player("dps", "1", "druid_balance", false),
        player("heal", "1", "evoker_preservation", false),
    ];
    assert_eq!(
        wow_files(&key, Some("kings_rest")),
        ["death-knight-blood.md", "druid-balance.md", "evoker-preservation.md", "dungeon-kings-rest.md"],
        "a group always has a healer: the healer notes go to a healer being coached, not to the tank"
    );
    let heal = [player("me", "1", "druid_restoration", true), player("dps", "1", "death_knight_frost", false)];
    assert_eq!(wow_files(&heal, None), ["death-knight-frost.md", "druid-restoration.md", "role-healer.md"]);
}

#[test]
fn an_elemental_shaman_gets_the_elemental_notes_and_a_key_with_two_specs_gets_both() {
    let ele = [player("me", "1", "shaman_elemental", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&ele, None), ["druid-guardian.md", "shaman-elemental.md"]);
    let two = [player("me", "1", "shaman_elemental", true), player("dps", "1", "death_knight_unholy", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["death-knight-unholy.md", "death-knight-unholy-gear.md", "shaman-elemental.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_havoc_demon_hunter_gets_the_havoc_notes_and_a_key_with_two_specs_gets_both() {
    let havoc = [player("me", "1", "demon_hunter_havoc", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&havoc, None), ["demon-hunter-havoc.md", "druid-guardian.md"]);
    let two = [player("me", "1", "demon_hunter_havoc", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["demon-hunter-havoc.md", "druid-balance.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_devourer_demon_hunter_gets_the_devourer_notes_and_a_key_with_two_specs_gets_both() {
    let devourer = [player("me", "1", "demon_hunter_devourer", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&devourer, None), ["demon-hunter-devourer.md", "druid-guardian.md"]);
    let two = [player("me", "1", "demon_hunter_devourer", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["demon-hunter-devourer.md", "druid-balance.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_vengeance_demon_hunter_gets_the_vengeance_notes_and_a_key_with_two_specs_gets_both() {
    let vengeance = [player("me", "1", "demon_hunter_vengeance", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&vengeance, None), ["demon-hunter-vengeance.md", "druid-guardian.md"]);
    let two = [player("me", "1", "demon_hunter_vengeance", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["demon-hunter-vengeance.md", "druid-balance.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_feral_druid_gets_the_feral_notes_and_a_key_with_two_specs_gets_both() {
    let feral = [player("me", "1", "druid_feral", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&feral, None), ["druid-feral.md", "druid-guardian.md"]);
    let two = [player("me", "1", "druid_feral", true), player("dps", "1", "demon_hunter_havoc", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["demon-hunter-havoc.md", "druid-feral.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_guardian_druid_gets_the_guardian_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "druid_guardian", true)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md"]);
    let two = [player("me", "1", "druid_guardian", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["druid-balance.md", "druid-guardian.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_devastation_evoker_gets_the_devastation_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "evoker_devastation", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "evoker-devastation.md"]);
    let two = [player("me", "1", "evoker_devastation", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["druid-balance.md", "evoker-devastation.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn an_augmentation_evoker_gets_the_augmentation_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "evoker_augmentation", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "evoker-augmentation.md"]);
    let two = [player("me", "1", "evoker_augmentation", true), player("dps", "1", "evoker_devastation", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["evoker-augmentation.md", "evoker-devastation.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_beast_mastery_hunter_gets_the_beast_mastery_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "hunter_beast_mastery", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "hunter-beast-mastery.md"]);
    let two = [player("me", "1", "hunter_beast_mastery", true), player("dps", "1", "druid_balance", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["druid-balance.md", "hunter-beast-mastery.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_marksmanship_hunter_gets_the_marksmanship_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "hunter_marksmanship", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "hunter-marksmanship.md"]);
    let two = [player("me", "1", "hunter_marksmanship", true), player("dps", "1", "hunter_beast_mastery", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["hunter-beast-mastery.md", "hunter-marksmanship.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_survival_hunter_gets_the_survival_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "hunter_survival", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "hunter-survival.md"]);
    let two = [player("me", "1", "hunter_survival", true), player("dps", "1", "hunter_marksmanship", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["hunter-marksmanship.md", "hunter-survival.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn an_arcane_mage_gets_the_arcane_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "mage_arcane", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "mage-arcane.md"]);
    let two = [player("me", "1", "mage_arcane", true), player("dps", "1", "hunter_marksmanship", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["hunter-marksmanship.md", "mage-arcane.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_fire_mage_gets_the_fire_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "mage_fire", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "mage-fire.md"]);
    let two = [player("me", "1", "mage_fire", true), player("dps", "1", "mage_arcane", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-arcane.md", "mage-fire.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_frost_mage_gets_the_frost_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "mage_frost", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "mage-frost.md"]);
    let two = [player("me", "1", "mage_frost", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "mage-frost.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_brewmaster_monk_gets_the_brewmaster_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "monk_brewmaster", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "monk-brewmaster.md"]);
    let two = [player("me", "1", "monk_brewmaster", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "monk-brewmaster.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_mistweaver_monk_gets_the_mistweaver_and_healer_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "monk_mistweaver", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "monk-mistweaver.md", "role-healer.md"]);
    let two = [player("me", "1", "monk_mistweaver", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "monk-mistweaver.md", "role-healer.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_windwalker_monk_gets_the_windwalker_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "monk_windwalker", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "monk-windwalker.md"]);
    let two = [player("me", "1", "monk_windwalker", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "monk-windwalker.md", "dungeon-murder-row.md"]);
}

#[test]
fn an_assassination_rogue_gets_the_assassination_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "rogue_assassination", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "rogue-assassination.md"]);
    let two = [player("me", "1", "rogue_assassination", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "rogue-assassination.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn an_outlaw_rogue_gets_the_outlaw_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "rogue_outlaw", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "rogue-outlaw.md"]);
    let two = [player("me", "1", "rogue_outlaw", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "rogue-outlaw.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_subtlety_rogue_gets_the_subtlety_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "rogue_subtlety", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "rogue-subtlety.md"]);
    let two = [player("me", "1", "rogue_subtlety", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "rogue-subtlety.md", "dungeon-murder-row.md"]);
}

#[test]
fn an_enhancement_shaman_gets_the_enhancement_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "shaman_enhancement", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "shaman-enhancement.md"]);
    let two = [player("me", "1", "shaman_enhancement", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "shaman-enhancement.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_restoration_shaman_gets_the_restoration_and_healer_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "shaman_restoration", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "shaman-restoration.md", "role-healer.md"]);
    let two = [player("me", "1", "shaman_restoration", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "shaman-restoration.md", "role-healer.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn an_affliction_warlock_gets_the_affliction_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warlock_affliction", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "warlock-affliction.md"]);
    let two = [player("me", "1", "warlock_affliction", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "warlock-affliction.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_demonology_warlock_gets_the_demonology_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warlock_demonology", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "warlock-demonology.md"]);
    let two = [player("me", "1", "warlock_demonology", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "warlock-demonology.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_destruction_warlock_gets_the_destruction_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warlock_destruction", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "warlock-destruction.md"]);
    let two = [player("me", "1", "warlock_destruction", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "warlock-destruction.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn an_arms_warrior_gets_the_arms_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warrior_arms", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "warrior-arms.md"]);
    let two = [player("me", "1", "warrior_arms", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "warrior-arms.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_fury_warrior_gets_the_fury_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warrior_fury", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "warrior-fury.md"]);
    let two = [player("me", "1", "warrior_fury", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "warrior-fury.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_protection_warrior_gets_the_protection_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "warrior_protection", true), player("heal", "1", "druid_restoration", false)];
    assert_eq!(wow_files(&alone, None), ["druid-restoration.md", "warrior-protection.md"]);
    let two = [player("me", "1", "warrior_protection", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "warrior-protection.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_holy_paladin_gets_the_holy_paladin_and_healer_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "paladin_holy", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "paladin-holy.md", "role-healer.md"]);
    let two = [player("me", "1", "paladin_holy", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "paladin-holy.md", "role-healer.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_protection_paladin_gets_the_protection_paladin_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "paladin_protection", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "paladin-protection.md"]);
    let two = [player("me", "1", "paladin_protection", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "paladin-protection.md", "dungeon-murder-row.md"]);
}

#[test]
fn a_retribution_paladin_gets_the_retribution_paladin_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "paladin_retribution", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "paladin-retribution.md"]);
    let two = [player("me", "1", "paladin_retribution", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "paladin-retribution.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_discipline_priest_gets_the_discipline_and_healer_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "priest_discipline", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "priest-discipline.md", "role-healer.md"]);
    let two = [player("me", "1", "priest_discipline", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "priest-discipline.md", "role-healer.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_holy_priest_gets_the_holy_priest_and_healer_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "priest_holy", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "priest-holy.md", "role-healer.md"]);
    let two = [player("me", "1", "priest_holy", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(
        wow_files(&two, Some("murder_row")),
        ["mage-fire.md", "priest-holy.md", "role-healer.md", "dungeon-murder-row.md"]
    );
}

#[test]
fn a_shadow_priest_gets_the_shadow_notes_and_a_key_with_two_specs_gets_both() {
    let alone = [player("me", "1", "priest_shadow", true), player("tank", "1", "druid_guardian", false)];
    assert_eq!(wow_files(&alone, None), ["druid-guardian.md", "priest-shadow.md"]);
    let two = [player("me", "1", "priest_shadow", true), player("dps", "1", "mage_fire", false)];
    assert_eq!(wow_files(&two, Some("murder_row")), ["mage-fire.md", "priest-shadow.md", "dungeon-murder-row.md"]);
}

#[test]
fn explicit_roles_and_map_pick_the_notes_without_a_match() {
    let kb = Game::Wow.knowledge();
    let files = |scope: MatchScope| -> Vec<&str> { kb.select_for(&scope).docs.iter().map(|d| d.file).collect() };
    assert_eq!(kb.select(&["death_knight_unholy"]).docs.len(), 2);
    assert_eq!(kb.select(&["druid_restoration"]).docs.len(), 2, "roles by name, no local player: any of them");
    assert_eq!(kb.select(&[]).docs.len(), 50);
    assert_eq!(
        files(MatchScope::from_roles(&["death_knight_unholy"]).on_map(Some("the_blinding_vale"))),
        ["death-knight-unholy.md", "death-knight-unholy-gear.md", "dungeon-the-blinding-vale.md"]
    );
    assert_eq!(
        files(MatchScope::from_roles(&[]).on_map(Some("voidscar_arena"))),
        [
            "death-knight-blood.md",
            "death-knight-frost.md",
            "death-knight-unholy.md",
            "death-knight-unholy-gear.md",
            "demon-hunter-devourer.md",
            "demon-hunter-havoc.md",
            "demon-hunter-vengeance.md",
            "druid-balance.md",
            "druid-feral.md",
            "druid-guardian.md",
            "druid-restoration.md",
            "evoker-augmentation.md",
            "evoker-devastation.md",
            "evoker-preservation.md",
            "hunter-beast-mastery.md",
            "hunter-marksmanship.md",
            "hunter-survival.md",
            "mage-arcane.md",
            "mage-fire.md",
            "mage-frost.md",
            "monk-brewmaster.md",
            "monk-mistweaver.md",
            "monk-windwalker.md",
            "paladin-holy.md",
            "paladin-protection.md",
            "paladin-retribution.md",
            "priest-discipline.md",
            "priest-holy.md",
            "priest-shadow.md",
            "rogue-assassination.md",
            "rogue-outlaw.md",
            "rogue-subtlety.md",
            "shaman-elemental.md",
            "shaman-enhancement.md",
            "shaman-restoration.md",
            "warlock-affliction.md",
            "warlock-demonology.md",
            "warlock-destruction.md",
            "warrior-arms.md",
            "warrior-fury.md",
            "warrior-protection.md",
            "role-healer.md",
            "dungeon-voidscar-arena.md"
        ]
    );
}

#[test]
fn a_dow4_match_ignores_the_map() {
    let on_a_map = Game::Dow4.knowledge().select_for(&MatchScope::of(&two_v_two()).on_map(Some("murder_row")));
    assert_eq!(on_a_map, Game::Dow4.knowledge().select_for(&MatchScope::of(&two_v_two())));
    assert_eq!(on_a_map.docs.len(), 13);
}

#[test]
fn every_map_scope_names_a_real_map() {
    for game in Game::ALL {
        let maps = game.maps();
        for doc in game.knowledge().docs {
            if let Some(map) = doc.scope.map() {
                assert!(maps.contains(&map), "{}: unknown map `{map}`", doc.file);
            }
        }
        for map in &maps {
            assert!(game.knowledge().docs.iter().any(|d| d.scope.map() == Some(map)), "{game}: no doc for `{map}`");
        }
    }
}

/// The front matter of a doc is served with it, so what it says about the doc must match the registry.
#[test]
fn a_front_matter_names_the_patch_specs_and_dungeons_the_registry_gives() {
    for game in Game::ALL {
        for doc in game.knowledge().docs {
            let Some(rest) = doc.text.strip_prefix("---\n") else { continue };
            let (front, _) =
                rest.split_once("\n---\n").unwrap_or_else(|| panic!("{}: front matter never closes", doc.file));
            let field = |name: &str| front.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(": "));
            let list = |name: &str| -> Vec<&str> {
                field(name)
                    .unwrap_or_default()
                    .trim_matches(['[', ']'])
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            let patch = field("patch").unwrap_or_else(|| panic!("{}: no `patch`", doc.file));
            assert_eq!(patch.trim_matches('"'), game.knowledge().patch, "{}: patch", doc.file);
            assert_eq!(list("specs"), doc.scope.role().into_iter().collect::<Vec<_>>(), "{}: specs", doc.file);
            assert_eq!(list("dungeons"), doc.scope.map().into_iter().collect::<Vec<_>>(), "{}: dungeons", doc.file);
        }
    }
}
