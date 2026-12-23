//! A parses.gg that answers from the real answers saved in `tests/fixtures/parses`, for the specs the WoW keys of the
//! tests are played by (Elemental Shaman, +10). Nothing reaches the network.

use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use serde_json::Value;
use server::parses::Client;
use tokio::net::TcpListener;

const TALENTS: &str = include_str!("../fixtures/parses/talents-262-b10.json");
const GEAR: &str = include_str!("../fixtures/parses/gear-262-b10.json");
const BUILDS: &str = include_str!("../fixtures/parses/builds.json");

async fn answer(State(listing): State<String>, uri: Uri) -> Response {
    let body = match uri.path() {
        "/api/builds" => listing,
        "/api/builds/262/b10/talents" => TALENTS.to_owned(),
        "/api/builds/262/b10/gear" => GEAR.to_owned(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// A client of a local parses.gg. The real answer of `/api/builds` is a bare array, which the fixture wraps in `rows`.
pub async fn client() -> Result<Client, Box<dyn std::error::Error>> {
    let listing = serde_json::from_str::<Value>(BUILDS)?["rows"].to_string();
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = Router::new().fallback(answer).with_state(listing);
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(Client::with_base_url(&format!("http://{addr}/api"))?.with_min_gap(Duration::ZERO))
}
