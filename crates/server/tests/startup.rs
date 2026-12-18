//! Synthetic DoW4 logs. No real player data.

use std::error::Error;
use std::net::SocketAddr;
use std::path::Path;

use server::{Config, serve_until};
use store::Store;
use studio::Game;

fn log(outcome: &str) -> Vec<u8> {
    format!(
        "x Telemetry Event sent: multiplayer_game_started\n{{\"GameSessionId\":\"A\",\"Timestamp\":\"12/01/2026 10:00:00\",\"Players\":[]}}\n\
         x Telemetry Event sent: match_result\n{{\"GameSessionId\":\"A\",\"player_match_outcome\":\"{outcome}\"}}\n"
    )
    .into_bytes()
}

fn outcome(dir: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    let matches = Store::open(dir)?.list_matches(Some(Game::Dow4), 10)?;
    Ok(serde_json::to_value(&matches)?[0]["outcome"].clone())
}

/// A parser fix must reach matches already stored: the server derives them again from their logs at start-up.
/// The stored log is swapped behind the store's back, as a new parser would read the same bytes differently.
#[tokio::test]
async fn start_up_derives_stored_matches_again_from_their_logs() {
    let dir = tempfile::tempdir().unwrap();
    let sha = Store::open(dir.path()).unwrap().ingest_log(Game::Dow4, &log("Win")).unwrap().sha256;
    assert_eq!(outcome(dir.path()).unwrap(), "win");

    let stored = dir.path().join("games/dow4/logs").join(&sha[..2]).join(&sha);
    std::fs::write(stored, log("Loss")).unwrap();

    let cfg = Config {
        data_dir: dir.path().to_owned(),
        listen: SocketAddr::from(([127, 0, 0, 1], 0)),
        token: None,
        ffmpeg: server::Ffmpeg::new("ffmpeg"),
        gate: server::Gate::open(),
    };
    serve_until(cfg, async {}).await.unwrap();

    assert_eq!(outcome(dir.path()).unwrap(), "loss");
}
