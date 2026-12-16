use store::Store;
use studio::{Game, Outcome};

fn log(sessions: &[(&str, &str, &str)]) -> Vec<u8> {
    sessions
        .iter()
        .map(|(sid, ts, outcome)| {
            format!(
                "x Telemetry Event sent: multiplayer_game_started\n{{\"GameSessionId\":\"{sid}\",\"Timestamp\":\"{ts}\",\"Players\":[]}}\n{}",
                if outcome.is_empty() {
                    String::new()
                } else {
                    format!("x Telemetry Event sent: match_result\n{{\"GameSessionId\":\"{sid}\",\"player_match_outcome\":\"{outcome}\"}}\n")
                }
            )
        })
        .collect::<String>()
        .into_bytes()
}

#[test]
fn ingest_is_idempotent_and_lists_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    let bytes = log(&[("A", "12/01/2026 10:00:00", "Win"), ("B", "12/02/2026 10:00:00", "Loss")]);

    let first = store.ingest_log(Game::Dow4, &bytes).unwrap();
    let again = store.ingest_log(Game::Dow4, &bytes).unwrap();

    assert_eq!(first, again);
    assert_eq!(first.match_ids, ["A", "B"]);
    let ids: Vec<String> = store.list_matches(None, 10).unwrap().into_iter().map(|m| m.id).collect();
    assert_eq!(ids, ["B", "A"]);
}

#[test]
fn a_later_log_replaces_a_known_match() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.ingest_log(Game::Dow4, &log(&[("A", "12/01/2026 10:00:00", "")])).unwrap();
    store.ingest_log(Game::Dow4, &log(&[("A", "12/01/2026 10:00:00", "Win")])).unwrap();

    let m = store.get_match(Game::Dow4, "A").unwrap().unwrap();
    assert_eq!(m.summary.outcome, Outcome::Win);
    assert_eq!(m.detail["session_id"], "A");
}

#[test]
fn reopen_keeps_data_and_reparse_rebuilds_from_sources() {
    let dir = tempfile::tempdir().unwrap();
    {
        let mut store = Store::open(dir.path()).unwrap();
        store.ingest_log(Game::Dow4, &log(&[("A", "12/01/2026 10:00:00", "Win")])).unwrap();
    }
    let mut store = Store::open(dir.path()).unwrap();
    assert_eq!(store.list_matches(Some(Game::Dow4), 10).unwrap().len(), 1);
    assert_eq!(store.reparse_all().unwrap(), 1);
    assert!(store.get_match(Game::Dow4, "A").unwrap().is_some());
    assert!(store.get_match(Game::Dow4, "missing").unwrap().is_none());
}
