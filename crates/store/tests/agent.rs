use store::{Agent, Store};

fn agent(token: Option<&str>) -> Agent {
    Agent { url: "http://friday:8642/v1".to_owned(), model: "hermes-agent".to_owned(), token: token.map(str::to_owned) }
}

#[test]
fn no_agent_until_one_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    assert_eq!(store.agent().unwrap(), None);
}

#[test]
fn an_agent_is_replaced_kept_across_opens_and_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();

    store.set_agent(&agent(Some("sk-1"))).unwrap();
    store.set_agent(&agent(None)).unwrap();
    assert_eq!(Store::open(dir.path()).unwrap().agent().unwrap(), Some(agent(None)));

    store.set_agent(&agent(Some("sk-2"))).unwrap();
    assert_eq!(store.agent().unwrap(), Some(agent(Some("sk-2"))));

    store.clear_agent().unwrap();
    store.clear_agent().unwrap();
    assert_eq!(store.agent().unwrap(), None);
}

#[test]
fn the_agent_does_not_touch_the_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store
        .set_preferences(&studio::Preferences {
            language: studio::Language::Fr,
            minimap: None,
            minimap_colours: None,
            games: studio::EnabledGames::new(vec![studio::Game::Dow4]).unwrap(),
            accents: studio::Accents::default(),
            theme: studio::Theme::Glass,
        })
        .unwrap();

    store.set_agent(&agent(None)).unwrap();
    store.clear_agent().unwrap();

    assert_eq!(store.preferences().unwrap().language, studio::Language::Fr);
}

#[test]
fn the_debug_output_hides_the_token() {
    let shown = format!("{:?}", agent(Some("sk-secret")));

    assert!(!shown.contains("sk-secret"), "{shown}");
}
