//! A World of Warcraft key sent to `POST /api/v1/logs/wow`, plain or gzip. Issue: #156.
use std::io::{Read, Write};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const NALORAKK: &[u8] = include_bytes!("../../wow/tests/fixtures/den-of-nalorakk-9-excerpt.txt.gz");
const ADVANCED_OFF: &[u8] = include_bytes!("../../wow/tests/fixtures/advanced-logging-off-synthetic.txt");

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out)?;
    Ok(out)
}

fn gzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?)
}

fn app() -> Result<(Router, tempfile::TempDir)> {
    let dir = tempfile::tempdir()?;
    Ok((router(AppState::new(Store::open(dir.path())?, None)?), dir))
}

async fn post(app: &Router, encoding: Option<&str>, body: Vec<u8>) -> Result<(StatusCode, Value)> {
    let mut req = Request::builder().method("POST").uri("/api/v1/logs/wow");
    if let Some(encoding) = encoding {
        req = req.header(header::CONTENT_ENCODING, encoding);
    }
    let res = app.clone().oneshot(req.body(Body::from(body))?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[tokio::test]
async fn a_gzip_key_is_stored_and_hashed_unpacked_like_the_plain_one() -> Result {
    let (app, _dir) = app()?;
    let plain = gunzip(NALORAKK)?;

    let (status, packed) = post(&app, Some("gzip"), gzip(&plain)?).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(packed["match_ids"], json!(["2026-08-20T00:20:29-586"]));

    assert_eq!(post(&app, None, plain).await?, (StatusCode::OK, packed));
    Ok(())
}

#[tokio::test]
async fn a_key_logged_without_advanced_logging_is_422_with_the_reason() -> Result {
    let (app, _dir) = app()?;
    let expected = (
        StatusCode::UNPROCESSABLE_ENTITY,
        json!({ "error": "advanced combat logging was off: turn it on in the game's network settings" }),
    );
    assert_eq!(post(&app, None, ADVANCED_OFF.to_vec()).await?, expected);
    assert_eq!(post(&app, Some("gzip"), gzip(ADVANCED_OFF)?).await?, expected);
    Ok(())
}

#[tokio::test]
async fn a_body_that_is_not_the_gzip_it_claims_to_be_is_400() -> Result {
    let (app, _dir) = app()?;
    assert_eq!(
        post(&app, Some("gzip"), b"not gzip".to_vec()).await?,
        (StatusCode::BAD_REQUEST, json!({ "error": "the log is not valid gzip" }))
    );
    assert_eq!(
        post(&app, Some("br"), b"x".to_vec()).await?,
        (StatusCode::BAD_REQUEST, json!({ "error": "Content-Encoding must be gzip or identity" }))
    );
    Ok(())
}
