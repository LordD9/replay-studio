use store::Store;
use studio::{Language, Preferences};

#[test]
fn language_defaults_to_english() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::En });
}

#[test]
fn setting_the_language_twice_keeps_the_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();

    store.set_preferences(&Preferences { language: Language::Fr }).unwrap();
    store.set_preferences(&Preferences { language: Language::Fr }).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::Fr });

    store.set_preferences(&Preferences { language: Language::En }).unwrap();
    assert_eq!(store.preferences().unwrap(), Preferences { language: Language::En });
}

#[test]
fn the_language_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    Store::open(dir.path()).unwrap().set_preferences(&Preferences { language: Language::Fr }).unwrap();

    assert_eq!(Store::open(dir.path()).unwrap().preferences().unwrap(), Preferences { language: Language::Fr });
}
