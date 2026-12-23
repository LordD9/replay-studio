//! The spell tables of the `wow` crate and the dungeon notes cannot drift: every id a finding counts is one the
//! notes call avoidable or ask to interrupt, in the notes of that dungeon.

use studio::Game;

const AVOID: [&str; 5] = ["avoid", "dodge", "step out", "run out", "move out"];
const INTERRUPT: [&str; 1] = ["interrupt"];

fn notes_of(slug: &str) -> Option<&'static str> {
    let file = format!("dungeon-{}.md", slug.replace('_', "-"));
    Game::Wow.knowledge().docs.iter().find(|d| d.file == file).map(|d| d.text)
}

/// A bullet that holds the id as a whole number and one of the `words`. The bullet is the unit: a bullet that names
/// two spells vouches for both.
fn says(notes: &str, id: u32, words: &[&str]) -> bool {
    let id = id.to_string();
    notes.lines().filter(|l| l.starts_with("- ")).any(|line| {
        let lower = line.to_lowercase();
        let holds_id = line.match_indices(&id).any(|(at, _)| {
            !line[..at].ends_with(|c: char| c.is_ascii_digit())
                && !line[at + id.len()..].starts_with(|c: char| c.is_ascii_digit())
        });
        holds_id && words.iter().any(|w| lower.contains(w))
    })
}

fn check(table: &[(&str, &[u32])], words: &[&str]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (slug, ids) in table {
        let Some(notes) = notes_of(slug) else {
            wrong.push(format!("{slug}: no notes"));
            continue;
        };
        wrong.extend(ids.iter().filter(|id| !says(notes, **id, words)).map(|id| format!("{slug}: {id}")));
    }
    wrong
}

#[test]
fn every_avoidable_spell_is_one_the_notes_of_its_dungeon_say_to_avoid() {
    assert_eq!(check(wow::avoidable_spells(), &AVOID), Vec::<String>::new());
}

#[test]
fn every_interruptible_cast_is_one_the_notes_of_its_dungeon_say_to_interrupt() {
    assert_eq!(check(wow::interruptible_spells(), &INTERRUPT), Vec::<String>::new());
}

#[test]
fn the_tables_cover_every_dungeon_of_the_notes() {
    let dungeons = Game::Wow.knowledge().docs.iter().filter(|d| d.file.starts_with("dungeon-")).count();
    assert_eq!((wow::avoidable_spells().len(), wow::interruptible_spells().len()), (dungeons, dungeons));
}

#[test]
fn a_table_row_names_each_spell_once() {
    for table in [wow::avoidable_spells(), wow::interruptible_spells()] {
        for (slug, ids) in table {
            let mut sorted = ids.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), ids.len(), "{slug}");
        }
    }
}

#[test]
fn the_checker_rejects_an_id_the_notes_do_not_say() {
    let notes = notes_of("the_blinding_vale").unwrap_or_default();
    assert!(says(notes, 1_242_138, &AVOID));
    // In the notes, but as a cast to interrupt, not to avoid.
    assert!(!says(notes, 1_301_834, &AVOID));
    assert!(says(notes, 1_301_834, &INTERRUPT));
    // 1238 is the prefix of many ids, never a whole one.
    assert!(!says(notes, 1238, &AVOID));
}
