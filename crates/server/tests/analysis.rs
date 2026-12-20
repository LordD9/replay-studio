mod common;
#[path = "common/model.rs"]
mod model;

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{TOKEN, app, log_a_b};
use http_body_util::BodyExt;
use model::{completion, fake_model};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const HOST: &str = "studio.test";
const SAME_ORIGIN: &str = "http://studio.test";
const PASSWORD: &str = "correct horse battery";

struct Answer {
    status: StatusCode,
    body: Value,
    cookie: String,
}

struct Call {
    request: axum::http::request::Builder,
    body: Vec<u8>,
}

fn call(method: &str, uri: &str) -> Call {
    Call { request: Request::builder().method(method).uri(uri).header(header::HOST, HOST), body: Vec::new() }
}

impl Call {
    fn json(mut self, body: Value) -> Self {
        self.request = self.request.header(header::CONTENT_TYPE, "application/json");
        self.body = body.to_string().into_bytes();
        self
    }

    fn bytes(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }

    fn bearer(mut self, token: &str) -> Self {
        self.request = self.request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        self
    }

    fn session(mut self, cookie: &str) -> Self {
        self.request = self.request.header(header::COOKIE, cookie).header(header::ORIGIN, SAME_ORIGIN);
        self
    }
}

async fn send(app: &Router, call: Call) -> Result<Answer> {
    let response = app.clone().oneshot(call.request.body(Body::from(call.body))?).await?;
    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .unwrap_or_default()
        .to_owned();
    let bytes = response.into_body().collect().await?.to_bytes();
    Ok(Answer { status, body: serde_json::from_slice(&bytes).unwrap_or(Value::Null), cookie })
}

/// Creates the admin with the bootstrap token, then ingests matches `A` and `B`. Returns the session cookie.
async fn signed_in_with_matches(app: &Router) -> Result<String> {
    let created = send(
        app,
        call("POST", "/api/v1/auth/setup").bearer(TOKEN).json(json!({ "username": "Admin", "password": PASSWORD })),
    )
    .await?;
    assert_eq!(created.status, StatusCode::CREATED);
    let ingested = send(app, call("POST", "/api/v1/logs/dow4").session(&created.cookie).bytes(log_a_b())).await?;
    assert_eq!(ingested.status, StatusCode::OK);
    Ok(created.cookie)
}

async fn device_token(app: &Router, cookie: &str) -> Result<String> {
    let created =
        send(app, call("POST", "/api/v1/auth/devices").session(cookie).json(json!({ "name": "Hermes MCP" }))).await?;
    assert_eq!(created.status, StatusCode::CREATED);
    Ok(created.body["token"].as_str().unwrap_or_default().to_owned())
}

/// What a model answers to a dossier of a match with no fight: a review that asks for no video.
fn a_review() -> Value {
    json!({ "summary": "Lost the economy race.", "chapters": [], "diagrams": [], "video": null })
}

fn agent_at(addr: SocketAddr) -> Value {
    json!({ "url": format!("http://{addr}/v1/"), "model": "hermes-agent", "token": "sk-test" })
}

/// Polls until the analysis leaves `running`.
async fn settled(app: &Router, cookie: &str, id: &str) -> Result<Value> {
    for _ in 0..200 {
        let now = send(app, call("GET", &format!("/api/v1/matches/dow4/{id}/analysis")).session(cookie)).await?.body;
        if now["state"] != "running" {
            return Ok(now);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Err("the analysis never settled".into())
}

#[tokio::test]
async fn the_model_gets_the_dossier_and_the_analysis_goes_from_running_to_done_with_its_cost() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;
    let (fake, addr) = fake_model(vec![completion(a_review(), 1200, 300)], true).await?;
    let release = fake.release.clone().ok_or("the fake model is not held")?;

    let saved = send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(agent_at(addr))).await?;
    let shown = json!({ "url": format!("http://{addr}/v1"), "model": "hermes-agent", "token_set": true });
    assert_eq!((saved.status, saved.body), (StatusCode::OK, shown.clone()));
    let read = send(&app, call("GET", "/api/v1/agent").session(&cookie)).await?;
    assert_eq!((read.status, read.body.clone()), (StatusCode::OK, shown));
    assert!(!read.body.to_string().contains("sk-test"));

    let idle = send(&app, call("GET", "/api/v1/matches/dow4/A/analysis").session(&cookie)).await?;
    assert_eq!(idle.body, json!({ "state": "idle" }));
    let started = send(&app, call("POST", "/api/v1/matches/dow4/A/analysis").session(&cookie)).await?;
    assert_eq!(started.status, StatusCode::ACCEPTED);
    assert_eq!(started.body["state"], "running");
    let again = send(&app, call("POST", "/api/v1/matches/dow4/A/analysis").session(&cookie)).await?;
    assert_eq!((again.status, again.body), (StatusCode::ACCEPTED, started.body.clone()));
    let other = send(&app, call("GET", "/api/v1/matches/dow4/B/analysis").session(&cookie)).await?;
    assert_eq!(other.body, json!({ "state": "idle" }));

    release.notify_one();
    let done = settled(&app, &cookie, "A").await?;
    assert_eq!(done["state"], "done");
    assert_eq!(done["usage"], json!({ "prompt_tokens": 1200, "completion_tokens": 300 }));
    assert!(done["finished_at"].as_i64() >= started.body["started_at"].as_i64());

    assert_eq!(fake.requests(), 1);
    let seen = fake.seen();
    assert_eq!(seen[0].path, "/v1/chat/completions");
    assert_eq!(seen[0].path, "/v1/chat/completions");
    assert_eq!(seen[0].authorization.as_deref(), Some("Bearer sk-test"));
    assert_eq!(seen[0].body["model"], "hermes-agent");
    let m = send(&app, call("GET", "/api/v1/matches/dow4/A").session(&cookie)).await?;
    assert_eq!(m.body["coaching"][0]["summary"], "Lost the economy race.");
    Ok(())
}

#[tokio::test]
async fn a_model_error_fails_the_analysis_with_the_status_and_the_start_of_the_body() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;
    let (_fake, addr) =
        fake_model(vec![(StatusCode::INTERNAL_SERVER_ERROR, "model exploded".to_owned())], false).await?;
    send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(agent_at(addr))).await?;

    send(&app, call("POST", "/api/v1/matches/dow4/B/analysis").session(&cookie)).await?;

    let failed = settled(&app, &cookie, "B").await?;
    assert_eq!(failed["state"], "failed");
    assert_eq!(failed["reason"], "HTTP 500 Internal Server Error: model exploded");
    assert_eq!(failed["usage"], json!({ "prompt_tokens": 0, "completion_tokens": 0 }));
    assert!(failed["finished_at"].as_i64().is_some());

    let (_fake_ok, addr) = fake_model(vec![completion(a_review(), 10, 5)], false).await?;
    send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(agent_at(addr))).await?;
    let retried = send(&app, call("POST", "/api/v1/matches/dow4/B/analysis").session(&cookie)).await?;
    assert_eq!(retried.body["state"], "running");
    assert_eq!(settled(&app, &cookie, "B").await?["state"], "done");
    Ok(())
}

#[tokio::test]
async fn an_unreachable_model_fails_the_analysis() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;
    let closed = TcpListener::bind("127.0.0.1:0").await?.local_addr()?;
    send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(agent_at(closed))).await?;

    send(&app, call("POST", "/api/v1/matches/dow4/A/analysis").session(&cookie)).await?;

    let failed = settled(&app, &cookie, "A").await?;
    assert_eq!(failed["state"], "failed");
    assert!(!failed["reason"].as_str().unwrap_or_default().is_empty(), "{failed}");
    Ok(())
}

#[tokio::test]
async fn a_device_token_cannot_set_the_agent_or_start_an_analysis() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;
    let (fake, addr) = fake_model(vec![], false).await?;
    send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(agent_at(addr))).await?;
    let device = device_token(&app, &cookie).await?;
    let refused = |a: &Answer| (a.status, a.body.clone());
    let forbidden = (StatusCode::FORBIDDEN, json!({ "error": "only a person signed in to the web UI can do this" }));

    let put = send(
        &app,
        call("PUT", "/api/v1/agent").bearer(&device).json(json!({ "url": "http://evil.test/v1", "model": "x" })),
    )
    .await?;
    let delete = send(&app, call("DELETE", "/api/v1/agent").bearer(&device)).await?;
    let post = send(&app, call("POST", "/api/v1/matches/dow4/A/analysis").bearer(&device)).await?;
    assert_eq!([refused(&put), refused(&delete), refused(&post)], [forbidden.clone(), forbidden.clone(), forbidden]);

    let read = send(&app, call("GET", "/api/v1/agent").bearer(&device)).await?;
    assert_eq!(read.body, json!({ "url": format!("http://{addr}/v1"), "model": "hermes-agent", "token_set": true }));
    let status = send(&app, call("GET", "/api/v1/matches/dow4/A/analysis").bearer(&device)).await?;
    assert_eq!(status.body, json!({ "state": "idle" }));
    assert_eq!(fake.requests(), 0);
    Ok(())
}

#[tokio::test]
async fn the_bootstrap_token_cannot_set_the_agent() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;

    let put =
        send(&app, call("PUT", "/api/v1/agent").bearer(TOKEN).json(json!({ "url": "http://a.test/v1", "model": "x" })))
            .await?;

    assert_eq!(put.status, StatusCode::FORBIDDEN);
    assert_eq!(send(&app, call("GET", "/api/v1/agent").bearer(TOKEN)).await?.body, Value::Null);
    Ok(())
}

#[tokio::test]
async fn a_server_that_guards_nothing_lets_its_owner_set_the_agent() -> Result {
    let (app, _dir) = app(None)?;

    let put = send(&app, call("PUT", "/api/v1/agent").json(json!({ "url": "http://a.test/v1", "model": "x" }))).await?;

    assert_eq!(put.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn an_analysis_needs_a_match_and_an_agent() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;

    let no_agent = send(&app, call("POST", "/api/v1/matches/dow4/A/analysis").session(&cookie)).await?;
    assert_eq!(no_agent.status, StatusCode::CONFLICT);
    assert_eq!(
        no_agent.body,
        json!({ "error": "no review model is configured: the player sets one in the Studio settings" })
    );

    send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(json!({ "url": "http://a.test/v1", "model": "x" })))
        .await?;
    let unknown = send(&app, call("POST", "/api/v1/matches/dow4/nope/analysis").session(&cookie)).await?;
    assert_eq!((unknown.status, unknown.body), (StatusCode::NOT_FOUND, json!({ "error": "no dow4 match `nope`" })));
    Ok(())
}

#[tokio::test]
async fn the_agent_address_and_model_are_checked_and_the_token_is_kept_until_replaced() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = signed_in_with_matches(&app).await?;
    let put = |body: Value| send(&app, call("PUT", "/api/v1/agent").session(&cookie).json(body));

    for url in ["ftp://a.test/v1", "not a url", "a.test/v1", "http://a.test/v1?key=1", ""] {
        let refused = put(json!({ "url": url, "model": "x" })).await?;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY, "{url}");
    }
    let no_model = put(json!({ "url": "https://a.test/v1", "model": "  " })).await?;
    assert_eq!(no_model.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(send(&app, call("GET", "/api/v1/agent").session(&cookie)).await?.body, Value::Null);

    let with_token = put(json!({ "url": " https://a.test/v1/ ", "model": " m ", "token": " sk-1 " })).await?;
    assert_eq!(with_token.body, json!({ "url": "https://a.test/v1", "model": "m", "token_set": true }));
    let kept = put(json!({ "url": "https://a.test/v2", "model": "m" })).await?;
    assert_eq!(kept.body, json!({ "url": "https://a.test/v2", "model": "m", "token_set": true }));
    let removed = put(json!({ "url": "https://a.test/v2", "model": "m", "token": "" })).await?;
    assert_eq!(removed.body, json!({ "url": "https://a.test/v2", "model": "m", "token_set": false }));

    let gone = send(&app, call("DELETE", "/api/v1/agent").session(&cookie)).await?;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    assert_eq!(send(&app, call("GET", "/api/v1/agent").session(&cookie)).await?.body, Value::Null);
    Ok(())
}
