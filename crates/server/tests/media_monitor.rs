use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{AppState, Ffmpeg, Gate, router, spawn_media_worker};
use store::{Role, Sha256Hex, Store};
use tempfile::TempDir;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const TOKEN: &str = "rs_pc_de_taurine";
const VIDEO: &[u8] = b"0123456789abcdefghij";

fn state() -> Result<(AppState, TempDir)> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    let account = store.create_first_account("taurine", "hash", Role::Admin)?;
    store.create_device(account.id, "PC de Taurine", &Sha256Hex::of(TOKEN.as_bytes()))?;
    Ok((AppState::new(store, None)?, dir))
}

async fn send(app: &Router, method: Method, uri: &str, token: Option<&str>, body: Body) -> Result<(StatusCode, Value)> {
    let mut req = Request::builder().method(method).uri(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let res = app.clone().oneshot(req.body(body)?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

async fn chunk(app: &Router, sha: &str, offset: u64, bytes: &'static [u8]) -> Result<StatusCode> {
    let req = Request::builder()
        .method(Method::PATCH)
        .uri(format!("/api/v1/media/{sha}"))
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header("upload-offset", offset)
        .body(Body::from(bytes))?;
    Ok(app.clone().oneshot(req).await?.status())
}

async fn get(app: &Router, uri: &str) -> Result<Value> {
    let (status, body) = send(app, Method::GET, uri, Some(TOKEN), Body::empty()).await?;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    Ok(body)
}

#[tokio::test]
async fn the_media_page_sees_who_sends_what_and_what_waits_for_processing() -> Result {
    let (state, _dir) = state()?;
    let app = router(state);
    let sha = Sha256Hex::of(VIDEO).to_string();
    let begin = json!({ "game": "dow4", "match_id": "A", "kind": "recording", "sha256": sha, "size": VIDEO.len() });
    send(&app, Method::POST, "/api/v1/media", Some(TOKEN), Body::from(begin.to_string())).await?;
    assert_eq!(chunk(&app, &sha, 0, &VIDEO[..12]).await?, StatusCode::OK);

    let receptions = get(&app, "/api/v1/media/receptions").await?;
    let reception = &receptions[0];
    assert_eq!(
        (
            &reception["device"],
            &reception["match_ids"],
            &reception["received"],
            &reception["size"],
            &reception["state"]["state"],
            &reception["state"]["stalled"]
        ),
        (&json!("PC de Taurine"), &json!(["A"]), &json!(12), &json!(20), &json!("receiving"), &json!(false))
    );
    // Reception times are whole seconds: a second boundary between the chunk and this read gives 1.
    assert!(reception["state"]["idle_s"].as_u64().is_some_and(|s| s <= 1), "{reception}");
    assert_eq!(
        get(&app, "/api/v1/media/processing").await?,
        json!({ "waiting_for_game": false, "running": null, "queue": [] })
    );

    assert_eq!(chunk(&app, &sha, 12, &VIDEO[12..]).await?, StatusCode::OK);
    assert_eq!(get(&app, "/api/v1/media/receptions").await?[0]["state"], json!({ "state": "complete" }));
    assert_eq!(
        get(&app, "/api/v1/media/processing").await?,
        json!({
            "waiting_for_game": false,
            "running": null,
            "queue": [{ "sha256": sha, "game": "dow4", "match_id": "A", "step": "cut", "failure": null }],
        })
    );

    for uri in ["/api/v1/media/receptions", "/api/v1/media/processing"] {
        assert_eq!(send(&app, Method::GET, uri, None, Body::empty()).await?.0, StatusCode::UNAUTHORIZED);
    }
    Ok(())
}

#[tokio::test]
async fn the_worker_says_when_it_waits_for_the_game() -> Result {
    let (state, _dir) = state()?;
    let app = router(state.clone());
    let (game_running, gate) = tokio::sync::watch::channel(true);
    let worker = spawn_media_worker(state, Ffmpeg::new("/no/ffmpeg"), Gate::game_running(gate));

    let waiting = |want: bool| {
        let app = app.clone();
        async move {
            for _ in 0..200 {
                if get(&app, "/api/v1/media/processing").await?["waiting_for_game"] == json!(want) {
                    return Ok::<_, Box<dyn std::error::Error>>(true);
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            Ok(false)
        }
    };
    assert!(waiting(true).await?);
    game_running.send(false)?;
    assert!(waiting(false).await?);
    worker.abort();
    Ok(())
}
