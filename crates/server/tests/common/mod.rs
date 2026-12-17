//! Synthetic DoW4 logs, built like crates/store/tests/store.rs. No real player data.
use axum::Router;
use server::{AppState, router};
use store::Store;
use tempfile::TempDir;

pub const TOKEN: &str = "s3cret";

pub fn dow4_log(sessions: &[(&str, &str, &str)]) -> Vec<u8> {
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

/// Session A (win, 2026-12-01) then session B (loss, 2026-12-02).
pub fn log_a_b() -> Vec<u8> {
    dow4_log(&[("A", "12/01/2026 10:00:00", "Win"), ("B", "12/02/2026 10:00:00", "Loss")])
}

pub fn state(token: Option<&str>) -> Result<(AppState, TempDir), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let store = Store::open(dir.path())?;
    Ok((AppState::new(store, token.map(str::to_owned))?, dir))
}

pub fn app(token: Option<&str>) -> Result<(Router, TempDir), Box<dyn std::error::Error>> {
    let (state, dir) = state(token)?;
    Ok((router(state), dir))
}
