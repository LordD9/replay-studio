use studio::{BaselineScope, Game, UnknownGame};

#[test]
fn a_scope_is_all_or_a_game_id() {
    assert_eq!("all".parse(), Ok(BaselineScope::All));
    assert_eq!("dow4".parse(), Ok(BaselineScope::Game(Game::Dow4)));
    assert_eq!(BaselineScope::All.to_string(), "all");
    assert_eq!(BaselineScope::Game(Game::Dow4).to_string(), "dow4");
}

#[test]
fn any_other_scope_is_refused() {
    assert_eq!("chess".parse::<BaselineScope>(), Err(UnknownGame("chess".to_owned())));
    assert_eq!("ALL".parse::<BaselineScope>(), Err(UnknownGame("ALL".to_owned())));
    assert_eq!("".parse::<BaselineScope>(), Err(UnknownGame(String::new())));
}

#[test]
fn a_scope_is_written_as_its_string() {
    assert_eq!(serde_json::to_string(&BaselineScope::Game(Game::Dow4)).unwrap(), r#""dow4""#);
    assert_eq!(serde_json::from_str::<BaselineScope>(r#""all""#).unwrap(), BaselineScope::All);
    assert!(serde_json::from_str::<BaselineScope>(r#""chess""#).is_err());
}
