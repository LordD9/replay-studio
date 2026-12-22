// Synthetic: no WoW log is parsed yet, so the row is written by hand. Real data comes with
// https://github.com/LordD9/replay-studio/issues/155.
use store::Store;
use studio::{Game, GameDetails, Importance, Marker, MarkerKind, MatchSummary, Outcome, PlayerSummary};

fn key() -> MatchSummary {
    MatchSummary {
        id: "K1".into(),
        started_at: Some("2026-12-20T21:00:00".into()),
        duration_s: 1500.0,
        outcome: Outcome::Win,
        mode: None,
        map: Some("Ara-Kara".into()),
        players: vec![PlayerSummary {
            id: "Healer-Realm".into(),
            team: "1".into(),
            role: "restoration_druid".into(),
            is_local: true,
            is_ai: false,
        }],
        markers: vec![Marker {
            start_s: 300.0,
            end_s: 340.0,
            kind: MarkerKind::Fight,
            importance: Importance::High,
            label: "boss".into(),
        }],
        details: GameDetails::Wow {},
    }
}

#[test]
fn a_wow_match_round_trips_through_serde_and_the_store() {
    let summary = key();
    let json = serde_json::to_string(&summary).unwrap();
    assert_eq!(serde_json::from_str::<MatchSummary>(&json).unwrap(), summary);

    let dir = tempfile::tempdir().unwrap();
    drop(Store::open(dir.path()).unwrap());
    let db = rusqlite::Connection::open(dir.path().join("studio.db")).unwrap();
    db.execute("INSERT INTO sources (sha256, game, size) VALUES ('s', 'wow', 0)", []).unwrap();
    db.execute(
        "INSERT INTO matches (game, id, started_at, summary, detail, source_seq) VALUES ('wow', 'K1', ?1, ?2, '{}', 1)",
        rusqlite::params![summary.started_at, json],
    )
    .unwrap();
    drop(db);

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.list_matches(Some(Game::Wow), 10).unwrap(), std::slice::from_ref(&summary));
    assert_eq!(store.list_matches(Some(Game::Dow4), 10).unwrap(), []);
    assert_eq!(store.get_match(Game::Wow, "K1").unwrap().unwrap().summary, summary);
}
