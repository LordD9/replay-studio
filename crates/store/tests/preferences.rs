use store::Store;
use studio::{BaselineScope, Game, Language, MinimapBox, Preferences, RecordBaseline};

#[test]
fn language_defaults_to_english() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::En, minimap: None });
}

#[test]
fn setting_the_language_twice_keeps_the_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();

    store.set_preferences(&Preferences { language: Language::Fr, minimap: None }).unwrap();
    store.set_preferences(&Preferences { language: Language::Fr, minimap: None }).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::Fr, minimap: None });

    store.set_preferences(&Preferences { language: Language::En, minimap: None }).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::En, minimap: None });
}

#[test]
fn the_language_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    Store::open(dir.path()).unwrap().set_preferences(&Preferences { language: Language::Fr, minimap: None }).unwrap();

    assert_eq!(
        Store::open(dir.path()).unwrap().preferences().unwrap(),
        Preferences { language: Language::Fr, minimap: None }
    );
}

fn bottom_left() -> Option<MinimapBox> {
    MinimapBox::new(0.0, 60.0, 30.0, 40.0).ok()
}

#[test]
fn the_minimap_box_survives_a_restart_and_goes_back_to_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap().minimap, None);

    let boxed = Preferences { language: Language::Fr, minimap: bottom_left() };
    store.set_preferences(&boxed).unwrap();
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap(), boxed);

    store.set_preferences(&Preferences { language: Language::Fr, minimap: None }).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::Fr, minimap: None });
}

#[test]
fn a_database_without_the_minimap_row_reads_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.set_preferences(&Preferences { language: Language::Fr, minimap: bottom_left() }).unwrap();
    rusqlite::Connection::open(dir.path().join("studio.db"))
        .unwrap()
        .execute("DELETE FROM preferences WHERE key = 'minimap'", [])
        .unwrap();

    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::Fr, minimap: None });
}

fn baseline(wins: u32, losses: u32, since: Option<&str>) -> RecordBaseline {
    RecordBaseline { wins, losses, since: since.map(str::to_owned) }
}

#[test]
fn there_is_no_record_baseline_until_one_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    assert_eq!(store.record_baselines().unwrap(), vec![]);
}

#[test]
fn a_record_baseline_is_kept_per_scope_and_the_last_set_wins() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();

    store.set_record_baseline(BaselineScope::All, &baseline(10, 4, None)).unwrap();
    store.set_record_baseline(BaselineScope::Game(Game::Dow4), &baseline(3, 1, Some("2026-12-02 10:00:00"))).unwrap();
    store.set_record_baseline(BaselineScope::All, &baseline(12, 5, Some("2026-12-03 10:00:00"))).unwrap();

    assert_eq!(
        store.record_baselines().unwrap(),
        vec![
            (BaselineScope::All, baseline(12, 5, Some("2026-12-03 10:00:00"))),
            (BaselineScope::Game(Game::Dow4), baseline(3, 1, Some("2026-12-02 10:00:00"))),
        ]
    );
}

#[test]
fn removing_a_record_baseline_leaves_the_others_and_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.set_record_baseline(BaselineScope::All, &baseline(10, 4, None)).unwrap();
    store.set_record_baseline(BaselineScope::Game(Game::Dow4), &baseline(3, 1, None)).unwrap();

    store.remove_record_baseline(BaselineScope::All).unwrap();
    store.remove_record_baseline(BaselineScope::All).unwrap();

    assert_eq!(store.record_baselines().unwrap(), vec![(BaselineScope::Game(Game::Dow4), baseline(3, 1, None))]);
}

#[test]
fn record_baselines_do_not_touch_the_language_and_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.set_preferences(&Preferences { language: Language::Fr, minimap: None }).unwrap();
    store.set_record_baseline(BaselineScope::All, &baseline(10, 4, None)).unwrap();
    drop(store);

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::Fr, minimap: None });
    assert_eq!(store.record_baselines().unwrap(), vec![(BaselineScope::All, baseline(10, 4, None))]);
}
