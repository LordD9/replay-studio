mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const FIRST: &[u8] = b"first video bytes";
const SECOND: &[u8] = b"second video, longer bytes";

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

async fn send(app: &Router, method: Method, uri: &str, offset: Option<u64>, body: Body) -> Result<(StatusCode, Value)> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {}", common::TOKEN));
    if let Some(offset) = offset {
        req = req.header("upload-offset", offset);
    }
    let res = app.clone().oneshot(req.body(body)?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

async fn attach(app: &Router, id: &str, bytes: &[u8], replace: bool) -> Result<(StatusCode, Value)> {
    let body = json!({
        "kind": "recording", "sha256": sha(bytes), "size": bytes.len(), "match_start_offset_s": 12.5, "replace": replace,
    });
    send(app, Method::POST, &format!("/api/v1/matches/dow4/{id}/media"), None, Body::from(body.to_string())).await
}

async fn upload(app: &Router, bytes: &[u8]) -> Result<(StatusCode, Value)> {
    send(app, Method::PATCH, &format!("/api/v1/media/{}", sha(bytes)), Some(0), Body::from(bytes.to_vec())).await
}

/// `(sha256, match_start_offset_s)` of each video of match `A`.
async fn videos_of_a(app: &Router) -> Result<Vec<(String, f64)>> {
    videos_of(app, "A").await
}

async fn videos_of(app: &Router, id: &str) -> Result<Vec<(String, f64)>> {
    let (_, body) = send(app, Method::GET, &format!("/api/v1/matches/dow4/{id}"), None, Body::empty()).await?;
    let media = body["media"].as_array().cloned().unwrap_or_default();
    Ok(media
        .iter()
        .map(|m| {
            (m["sha256"].as_str().unwrap_or_default().to_owned(), m["match_start_offset_s"].as_f64().unwrap_or(-1.0))
        })
        .collect())
}

#[tokio::test]
async fn a_match_takes_one_video_unless_the_user_replaces_it() -> Result {
    let (app, _dir) = common::app(Some(common::TOKEN))?;
    send(&app, Method::POST, "/api/v1/logs/dow4", None, Body::from(common::log_a_b())).await?;

    let anonymous = Request::post("/api/v1/matches/dow4/A/media")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "kind": "recording", "sha256": sha(FIRST), "size": 17 }).to_string()))?;
    assert_eq!(app.clone().oneshot(anonymous).await?.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(attach(&app, "Z", FIRST, false).await?.0, StatusCode::NOT_FOUND);

    let (status, body) = attach(&app, "A", FIRST, false).await?;
    assert_eq!((status, &body["offset"]), (StatusCode::OK, &json!(0)));
    assert_eq!(attach(&app, "A", FIRST, false).await?.0, StatusCode::OK);
    assert_eq!(upload(&app, FIRST).await?.1["complete"], json!(true));
    assert_eq!(videos_of_a(&app).await?, [(sha(FIRST), 12.5)]);

    let (status, body) = attach(&app, "A", SECOND, false).await?;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::CONFLICT, Some("the dow4 match `A` already has a video, replace it explicitly"))
    );

    assert_eq!(attach(&app, "A", SECOND, true).await?.0, StatusCode::OK);
    assert_eq!(videos_of_a(&app).await?, [(sha(FIRST), 12.5)]);
    assert_eq!(upload(&app, SECOND).await?.1["complete"], json!(true));
    assert_eq!(videos_of_a(&app).await?, [(sha(SECOND), 12.5)]);
    let (status, _) =
        send(&app, Method::GET, &format!("/api/v1/media/{}/content", sha(FIRST)), None, Body::empty()).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn one_recording_attached_to_two_matches_uploads_once_and_gives_each_its_own_media() -> Result {
    let (app, _dir) = common::app(Some(common::TOKEN))?;
    send(&app, Method::POST, "/api/v1/logs/dow4", None, Body::from(common::log_a_b())).await?;

    assert_eq!(attach(&app, "A", FIRST, false).await?.1["offset"], json!(0));
    let body =
        json!({ "kind": "recording", "sha256": sha(FIRST), "size": FIRST.len(), "match_start_offset_s": 1500.0 });
    let uri = "/api/v1/matches/dow4/B/media";
    let (status, shared) = send(&app, Method::POST, uri, None, Body::from(body.to_string())).await?;
    assert_eq!((status, &shared["sha256"], &shared["complete"]), (StatusCode::OK, &json!(sha(FIRST)), &json!(false)));
    assert_eq!(send(&app, Method::POST, uri, None, Body::from(body.to_string())).await?.0, StatusCode::OK);
    assert_eq!(videos_of(&app, "B").await?, []);

    assert_eq!(upload(&app, FIRST).await?.1["complete"], json!(true));
    assert_eq!(videos_of_a(&app).await?, [(sha(FIRST), 12.5)]);
    let b = sha(format!("{}\ndow4\nB", sha(FIRST)).as_bytes());
    assert_eq!(videos_of(&app, "B").await?, [(b.clone(), 1500.0)]);
    let (status, _) = send(&app, Method::GET, &format!("/api/v1/media/{b}/content"), None, Body::empty()).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}
