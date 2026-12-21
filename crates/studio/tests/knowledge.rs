use std::collections::BTreeSet;
use std::path::Path;

use studio::{Game, Scope};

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
            if let Scope::Role(role) = doc.scope {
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
