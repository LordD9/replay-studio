use store::Store;
use studio::{
    Accent, Accents, BaselineScope, EnabledGames, Game, Language, MinimapBox, MinimapColours, Preferences,
    RecordBaseline, Rgb, Theme,
};

fn dow4() -> EnabledGames {
    EnabledGames::default()
}

#[test]
fn language_defaults_to_english() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::En,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Neon
        }
    );
}

#[test]
fn setting_the_language_twice_keeps_the_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();

    store
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    store
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );

    store
        .set_preferences(&Preferences {
            language: Language::En,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::En,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );
}

#[test]
fn the_language_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    Store::open(dir.path())
        .unwrap()
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();

    assert_eq!(
        Store::open(dir.path()).unwrap().preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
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

    let boxed = Preferences {
        language: Language::Fr,
        minimap: bottom_left(),
        minimap_colours: None,
        games: dow4(),
        accents: Accents::default(),
        theme: Theme::Glass,
    };
    store.set_preferences(&boxed).unwrap();
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap(), boxed);

    store
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );
}

#[test]
fn a_database_without_the_minimap_row_reads_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: bottom_left(),
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    rusqlite::Connection::open(dir.path().join("studio.db"))
        .unwrap()
        .execute("DELETE FROM preferences WHERE key = 'minimap'", [])
        .unwrap();

    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );
}

fn colours() -> Option<MinimapColours> {
    Some(MinimapColours {
        you: Rgb { r: 0, g: 255, b: 0 },
        allies: [Rgb { r: 0, g: 0, b: 255 }, Rgb { r: 0, g: 255, b: 255 }],
        enemies: [Rgb { r: 255, g: 0, b: 0 }, Rgb { r: 255, g: 255, b: 0 }, Rgb { r: 255, g: 0, b: 255 }],
    })
}

#[test]
fn the_minimap_colours_survive_a_restart_and_go_back_to_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap().minimap_colours, None);

    let coloured = Preferences {
        language: Language::Fr,
        minimap: bottom_left(),
        minimap_colours: colours(),
        games: dow4(),
        accents: Accents::default(),
        theme: Theme::Glass,
    };
    store.set_preferences(&coloured).unwrap();
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap(), coloured);

    store.set_preferences(&Preferences { minimap_colours: None, ..coloured }).unwrap();
    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: bottom_left(),
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );
    let rows: i64 = rusqlite::Connection::open(dir.path().join("studio.db"))
        .unwrap()
        .query_row("SELECT count(*) FROM preferences WHERE key = 'minimap_colours'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 0);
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
    store
        .set_preferences(&Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass,
        })
        .unwrap();
    store.set_record_baseline(BaselineScope::All, &baseline(10, 4, None)).unwrap();
    drop(store);

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(
        store.preferences().unwrap(),
        Preferences {
            language: Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: dow4(),
            accents: Accents::default(),
            theme: Theme::Glass
        }
    );
    assert_eq!(store.record_baselines().unwrap(), vec![(BaselineScope::All, baseline(10, 4, None))]);
}

#[test]
fn enabled_games_default_to_dow4_and_survive_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap().games.as_slice(), [Game::Dow4]);

    let both =
        Preferences { games: EnabledGames::new(vec![Game::Wow, Game::Dow4]).unwrap(), ..store.preferences().unwrap() };
    store.set_preferences(&both).unwrap();
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap().games.as_slice(), [Game::Dow4, Game::Wow]);

    store.set_preferences(&Preferences { games: dow4(), ..both }).unwrap();
    assert_eq!(store.preferences().unwrap().games.as_slice(), [Game::Dow4]);
}

#[test]
fn accents_default_to_pink_and_survive_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.preferences().unwrap().accents, Accents::default());

    let gold =
        Preferences { accents: Accents::default().with(Game::Wow, Accent::Gold), ..store.preferences().unwrap() };
    store.set_preferences(&gold).unwrap();
    drop(store);
    let mut store = Store::open(dir.path()).unwrap();
    let kept = store.preferences().unwrap().accents;
    assert_eq!((kept.get(Game::Wow), kept.get(Game::Dow4)), (Accent::Gold, Accent::Pink));

    store.set_preferences(&Preferences { accents: Accents::default(), ..gold }).unwrap();
    assert_eq!(store.preferences().unwrap().accents, Accents::default());
}

#[test]
fn the_theme_defaults_to_neon_and_every_choice_survives_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(Store::open(dir.path()).unwrap().preferences().unwrap().theme, Theme::Neon);

    for theme in [Theme::Neon, Theme::Glass, Theme::Sakura] {
        let mut store = Store::open(dir.path()).unwrap();
        let chosen = Preferences { theme, ..store.preferences().unwrap() };
        store.set_preferences(&chosen).unwrap();
        assert_eq!(Store::open(dir.path()).unwrap().preferences().unwrap(), chosen);
    }
}
