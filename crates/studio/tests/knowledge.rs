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
fn a_matchup_gets_shared_docs_and_both_factions_only() {
    let files =
        |roles: &[&str]| -> Vec<&str> { Game::Dow4.knowledge().select(roles).docs.iter().map(|d| d.file).collect() };
    assert_eq!(
        files(&["necrons", "orks"]),
        ["patches.md", "core-mechanics.md", "replay-rubric.md", "necrons.md", "orks.md"]
    );
    assert_eq!(files(&[]).len(), 7);
    let k = Game::Dow4.knowledge().select(&["orks"]);
    assert_eq!((k.game_version, k.build), ("1.0.7", "27288060"));
}
