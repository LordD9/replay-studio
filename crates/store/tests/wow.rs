// Synthetic: no WoW log is parsed yet, so the row is written by hand. Real data comes with
// https://github.com/LordD9/replay-studio/issues/155.
use serde_json::json;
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

fn key_of(id: &str, started_at: &str, player: &str) -> MatchSummary {
    let mut summary = key();
    summary.id = id.into();
    summary.started_at = Some(started_at.into());
    summary.players[0].id = player.into();
    summary
}

fn review(summary: &str, priorities: usize) -> serde_json::Result<studio::Coaching> {
    let priority = json!({
        "key": { "kind": "idle_in_combat" }, "at_s": 30.0,
        "total": { "cost": 5000, "occurrences": 2 }, "log_start": { "kind": "key_start" },
    });
    serde_json::from_value(json!({ "summary": summary, "wow_priorities": vec![priority; priorities] }))
}

#[test]
fn the_review_a_new_key_follows_is_the_players_last_one_with_priorities_before_it() {
    let dir = tempfile::tempdir().unwrap();
    drop(Store::open(dir.path()).unwrap());
    let db = rusqlite::Connection::open(dir.path().join("studio.db")).unwrap();
    db.execute("INSERT INTO sources (sha256, game, size) VALUES ('s', 'wow', 0)", []).unwrap();
    let keys = [
        key_of("K1", "2026-12-20T21:00:00", "Me"),
        key_of("K2", "2026-12-20T21:30:00", "Me"),
        key_of("K3", "2026-12-20T22:00:00", "Other"),
        key_of("K4", "2026-12-20T22:30:00", "Me"),
    ];
    for k in &keys {
        db.execute(
            "INSERT INTO matches (game, id, started_at, summary, detail, source_seq) VALUES ('wow', ?1, ?2, ?3, '{}', 1)",
            rusqlite::params![k.id, k.started_at, serde_json::to_string(k).unwrap()],
        )
        .unwrap();
    }
    drop(db);
    let mut store = Store::open(dir.path()).unwrap();
    store.save_coaching(Game::Wow, "K1", &review("first", 3).unwrap()).unwrap();
    store.save_coaching(Game::Wow, "K1", &review("second look", 2).unwrap()).unwrap();
    store.save_coaching(Game::Wow, "K2", &review("no priorities", 0).unwrap()).unwrap();
    store.save_coaching(Game::Wow, "K3", &review("someone else's", 1).unwrap()).unwrap();
    store.save_coaching(Game::Wow, "K4", &review("later", 1).unwrap()).unwrap();

    let follows = |player: &str, before: &str| {
        store
            .last_prioritised_review(Game::Wow, player, before)
            .unwrap()
            .map(|(m, c)| (m.id, c.coaching.summary, c.coaching.wow_priorities.len()))
    };
    // K2 is newer but has none, and K1's newest review wins over its first.
    assert_eq!(follows("Me", "2026-12-20T22:30:00"), Some(("K1".to_owned(), "second look".to_owned(), 2)));
    assert_eq!(follows("Other", "2026-12-20T22:30:00"), Some(("K3".to_owned(), "someone else's".to_owned(), 1)));
    assert_eq!(follows("Me", "2026-12-20T21:00:00"), None);
    assert_eq!(follows("Nobody", "2026-12-21T00:00:00"), None);
}
