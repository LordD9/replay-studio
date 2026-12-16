use serde_json::json;
use store::{Error, Store};
use studio::{Coaching, Game};

fn log() -> Vec<u8> {
    concat!(
        "x Telemetry Event sent: multiplayer_game_started\n",
        "{\"GameSessionId\":\"A\",\"Timestamp\":\"12/01/2026 10:00:00\",\"Players\":[]}\n",
        "x Telemetry Event sent: match_result\n",
        "{\"GameSessionId\":\"A\",\"player_match_outcome\":\"Win\",\"MissionGameTime\":600}\n",
    )
    .as_bytes()
    .to_vec()
}

fn coaching(value: serde_json::Value) -> serde_json::Result<Coaching> {
    serde_json::from_value(value)
}

fn review() -> serde_json::Result<Coaching> {
    coaching(json!({
        "summary": "Won on economy, lost the first fight to a bad engage.",
        "chapters": [{
            "start_s": 286, "end_s": 328, "title": "Engage into cover", "tone": "critical",
            "note": "Warriors walked into heavy cover.",
            "annotations": [
                { "shape": "arrow", "from": { "x": 10, "y": 80 }, "to": { "x": 45, "y": 50 }, "label": "flank" },
                { "shape": "label", "at": { "x": 50, "y": 10 }, "text": "cover" }
            ]
        }],
        "diagrams": [{ "title": "Matrix", "svg": "<svg viewBox=\"0 0 800 460\"></svg>" }]
    }))
}

#[test]
fn reviews_are_kept_in_order_on_the_match() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.ingest_log(Game::Dow4, &log()).unwrap();

    let first = store.save_coaching(Game::Dow4, "A", &review().unwrap()).unwrap();
    let second =
        store.save_coaching(Game::Dow4, "A", &coaching(json!({ "summary": "Second look." })).unwrap()).unwrap();

    let m = store.get_match(Game::Dow4, "A").unwrap().unwrap();
    assert_eq!(m.coaching.iter().map(|c| c.id).collect::<Vec<_>>(), [first, second]);
    assert_eq!(m.coaching[0].coaching, review().unwrap());
    assert_eq!(m.coaching[1].coaching.chapters, []);
}

#[test]
fn rejects_reviews_of_unknown_matches_and_out_of_range_drawings() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path()).unwrap();
    store.ingest_log(Game::Dow4, &log()).unwrap();

    let err = store.save_coaching(Game::Dow4, "nope", &review().unwrap()).unwrap_err();
    assert!(matches!(err, Error::UnknownMatch { .. }));

    let late = coaching(json!({ "summary": "x", "chapters": [{
        "start_s": 590, "end_s": 900, "title": "t", "tone": "info", "note": "n" }] }))
    .unwrap();
    assert!(matches!(store.save_coaching(Game::Dow4, "A", &late), Err(Error::InvalidCoaching(_))));

    let off_frame = coaching(json!({ "summary": "x", "chapters": [{
        "start_s": 1, "end_s": 2, "title": "t", "tone": "info", "note": "n",
        "annotations": [{ "shape": "circle", "center": { "x": 120, "y": 5 }, "radius": 3 }] }] }))
    .unwrap();
    assert!(matches!(store.save_coaching(Game::Dow4, "A", &off_frame), Err(Error::InvalidCoaching(_))));

    let not_svg = coaching(json!({ "summary": "x", "diagrams": [{ "title": "t", "svg": "<script>" }] })).unwrap();
    assert!(matches!(store.save_coaching(Game::Dow4, "A", &not_svg), Err(Error::InvalidCoaching(_))));
    assert!(store.get_match(Game::Dow4, "A").unwrap().unwrap().coaching.is_empty());
}
