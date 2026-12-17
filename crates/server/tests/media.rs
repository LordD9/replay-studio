use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use tempfile::TempDir;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn app() -> Result<(Router, TempDir)> {
    let dir = tempfile::tempdir()?;
    Ok((router(AppState::new(Store::open(dir.path())?, None)?), dir))
}

const VIDEO: &[u8] = b"0123456789abcdefghij";

async fn send(app: &Router, method: Method, uri: &str, offset: Option<u64>, body: Body) -> Result<(StatusCode, Value)> {
    let mut req = Request::builder().method(method).uri(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(offset) = offset {
        req = req.header("upload-offset", offset);
    }
    let res = app.clone().oneshot(req.body(body)?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes).unwrap_or(Value::Null)))
}

async fn begin(app: &Router, sha: &str, size: usize) -> Result<(StatusCode, Value)> {
    let body = json!({ "game": "dow4", "match_id": "A", "kind": "recording", "sha256": sha, "size": size });
    send(app, Method::POST, "/api/v1/media", None, Body::from(body.to_string())).await
}

async fn chunk(app: &Router, sha: &str, offset: u64, bytes: &[u8]) -> Result<(StatusCode, Value)> {
    send(app, Method::PATCH, &format!("/api/v1/media/{sha}"), Some(offset), Body::from(bytes.to_vec())).await
}

fn real_sha() -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(VIDEO).iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
async fn upload_resumes_from_the_offset_the_server_reports() -> Result {
    let sha = real_sha();
    let (app, _dir) = app()?;

    let (status, body) = begin(&app, &sha, VIDEO.len()).await?;
    assert_eq!((status, &body["offset"], &body["complete"]), (StatusCode::OK, &json!(0), &json!(false)));
    assert_eq!(chunk(&app, &sha, 0, &VIDEO[..12]).await?.1["offset"], 12);

    let (status, body) = begin(&app, &sha, VIDEO.len()).await?;
    assert_eq!((status, &body["offset"]), (StatusCode::OK, &json!(12)));

    let (status, body) = chunk(&app, &sha, 4, &VIDEO[4..]).await?;
    assert_eq!((status, &body["expected_offset"]), (StatusCode::CONFLICT, &json!(12)));

    let (status, body) = chunk(&app, &sha, 12, &VIDEO[12..]).await?;
    assert_eq!((status, &body["complete"]), (StatusCode::OK, &json!(true)));
    let (status, body) = send(&app, Method::GET, &format!("/api/v1/media/{sha}"), None, Body::empty()).await?;
    assert_eq!((status, &body["offset"]), (StatusCode::OK, &json!(20)));
    Ok(())
}

#[tokio::test]
async fn rejects_bad_input_with_client_errors() -> Result {
    let sha = real_sha();
    let (app, _dir) = app()?;
    assert_eq!(begin(&app, "../../etc/passwd", 3).await?.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(chunk(&app, "nothex", 0, b"x").await?.0, StatusCode::BAD_REQUEST);
    assert_eq!(chunk(&app, &sha, 0, b"x").await?.0, StatusCode::NOT_FOUND);

    begin(&app, &sha, VIDEO.len()).await?;
    let (status, _) =
        send(&app, Method::PATCH, &format!("/api/v1/media/{sha}"), None, Body::from(VIDEO.to_vec())).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(begin(&app, &sha, 3).await?.0, StatusCode::CONFLICT);
    assert_eq!(chunk(&app, &sha, 0, &[0; 21]).await?.0, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(chunk(&app, &sha, 0, &[0; 20]).await?.0, StatusCode::UNPROCESSABLE_ENTITY);
    Ok(())
}
