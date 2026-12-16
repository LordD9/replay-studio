mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use common::{TOKEN, app, log_a_b};
use http_body_util::BodyExt;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Answer {
    status: StatusCode,
    content_type: String,
    body: String,
}

async fn call(app: &Router, method: Method, uri: &str, token: Option<&str>, body: Vec<u8>) -> Result<Answer> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let res = app.clone().oneshot(req.body(Body::from(body))?).await?;
    let status = res.status();
    let content_type =
        res.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
    let body = String::from_utf8_lossy(&res.into_body().collect().await?.to_bytes()).into_owned();
    Ok(Answer { status, content_type, body })
}

async fn get(app: &Router, uri: &str) -> Result<Answer> {
    call(app, Method::GET, uri, None, Vec::new()).await
}

#[tokio::test]
async fn the_ui_is_served_at_the_root_without_a_token() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;

    let root = get(&app, "/").await?;

    assert_eq!(root.status, StatusCode::OK);
    assert_eq!(root.content_type, "text/html");
    assert!(root.body.to_lowercase().starts_with("<!doctype html>"), "{}", root.body);
    Ok(())
}

#[tokio::test]
async fn a_client_route_gets_the_app_shell() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;

    let shell = get(&app, "/matches/dow4/X").await?;

    assert_eq!(shell.status, StatusCode::OK);
    assert_eq!(shell.content_type, "text/html");
    assert_eq!(shell.body, get(&app, "/").await?.body);
    Ok(())
}

#[tokio::test]
async fn a_missing_hashed_asset_is_404_not_the_app_shell() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    assert_eq!(get(&app, "/assets/missing-1a2b3c.js").await?.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn the_api_stays_behind_the_token() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;

    for uri in ["/api/v1/matches", "/api/v1/unknown", "/mcp"] {
        assert_eq!(get(&app, uri).await?.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    assert_eq!(
        call(&app, Method::GET, "/api/v1/unknown", Some(TOKEN), Vec::new()).await?.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&app, "/healthz").await?.body, "ok");
    Ok(())
}

#[tokio::test]
async fn only_get_reads_the_ui() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    assert_eq!(call(&app, Method::POST, "/", None, Vec::new()).await?.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn the_page_of_an_ingested_match_is_the_app_shell_and_its_data_needs_the_token() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    call(&app, Method::POST, "/api/v1/logs/dow4", Some(TOKEN), log_a_b()).await?;

    assert_eq!(get(&app, "/matches/dow4/A").await?.body, get(&app, "/").await?.body);
    assert_eq!(get(&app, "/api/v1/matches/dow4/A").await?.status, StatusCode::UNAUTHORIZED);
    let detail = call(&app, Method::GET, "/api/v1/matches/dow4/A", Some(TOKEN), Vec::new()).await?;
    assert_eq!(detail.status, StatusCode::OK);
    Ok(())
}
