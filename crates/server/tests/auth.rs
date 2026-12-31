mod common;

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::ConnectInfo;
use axum::http::{HeaderMap, Request, StatusCode, header};
use common::{TOKEN, app, log_a_b, state};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::router;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const HOST: &str = "studio.test";
const SAME_ORIGIN: &str = "http://studio.test";
const PASSWORD: &str = "correct horse battery";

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

    fn header(mut self, name: &str, value: &str) -> Self {
        self.request = self.request.header(name, value);
        self
    }

    fn bearer(self, token: &str) -> Self {
        self.header("authorization", &format!("Bearer {token}"))
    }

    /// A browser call: the session cookie and the page's own origin.
    fn session(self, cookie: &str) -> Self {
        self.header("cookie", cookie).header("origin", SAME_ORIGIN)
    }

    fn from(mut self, peer: &str) -> Self {
        if let Ok(addr) = peer.parse::<SocketAddr>() {
            self.request = self.request.extension(ConnectInfo(addr));
        }
        self
    }
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Answer {
    fn header(&self, name: header::HeaderName) -> &str {
        self.headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default()
    }

    /// `rs_session=...`, as a browser sends it back.
    fn cookie(&self) -> String {
        self.header(header::SET_COOKIE).split(';').next().unwrap_or_default().to_owned()
    }
}

async fn send(app: &Router, call: Call) -> Result<Answer> {
    let response = app.clone().oneshot(call.request.body(Body::from(call.body))?).await?;
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await?.to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok(Answer { status, headers, body })
}

fn credentials(username: &str, password: &str) -> Value {
    json!({ "username": username, "password": password })
}

/// Creates the admin with the bootstrap token. Returns its session cookie.
async fn set_up(app: &Router) -> Result<String> {
    let answer =
        send(app, call("POST", "/api/v1/auth/setup").bearer(TOKEN).json(credentials("Admin", PASSWORD))).await?;
    assert_eq!(answer.status, StatusCode::CREATED);
    Ok(answer.cookie())
}

async fn login(app: &Router, username: &str, password: &str) -> Result<Answer> {
    send(app, call("POST", "/api/v1/auth/login").json(credentials(username, password))).await
}

fn unauthorized() -> (StatusCode, Value) {
    (StatusCode::UNAUTHORIZED, json!({ "error": "log in, or send a valid bearer token" }))
}

fn wrong_credentials() -> (StatusCode, Value) {
    (StatusCode::UNAUTHORIZED, json!({ "error": "wrong username or password" }))
}

#[tokio::test]
async fn setup_happens_once_and_only_with_the_bootstrap_token() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let state = send(&app, call("GET", "/api/v1/auth/state")).await?;
    assert_eq!((state.status, state.body), (StatusCode::OK, json!({ "state": "setup_required" })));

    let body = credentials("Admin", PASSWORD);
    let anonymous = send(&app, call("POST", "/api/v1/auth/setup").json(body.clone())).await?;
    assert_eq!((anonymous.status, anonymous.body), unauthorized());
    let wrong = send(&app, call("POST", "/api/v1/auth/setup").bearer("guess").json(body.clone())).await?;
    assert_eq!((wrong.status, wrong.body), unauthorized());
    let short =
        send(&app, call("POST", "/api/v1/auth/setup").bearer(TOKEN).json(credentials("Admin", "short"))).await?;
    assert_eq!(short.body, json!({ "error": "the password must be 8 to 1024 characters" }));

    let created = send(&app, call("POST", "/api/v1/auth/setup").bearer(TOKEN).json(body.clone())).await?;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!((created.body["id"].clone(), created.body["username"].clone()), (json!(1), json!("Admin")));
    assert_eq!(created.body["role"], "admin");
    let cookie = created.header(header::SET_COOKIE);
    assert!(cookie.starts_with("rs_session="), "{cookie}");
    assert!(cookie.ends_with("; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000"), "{cookie}");

    let again =
        send(&app, call("POST", "/api/v1/auth/setup").bearer(TOKEN).json(credentials("Other", PASSWORD))).await?;
    assert_eq!((again.status, again.body), (StatusCode::CONFLICT, json!({ "error": "the server is already set up" })));
    let state = send(&app, call("GET", "/api/v1/auth/state")).await?;
    assert_eq!(state.body, json!({ "state": "logged_out" }));
    Ok(())
}

#[tokio::test]
async fn setup_without_a_bootstrap_token_on_the_server_is_refused() -> Result {
    let (app, _dir) = app(None)?;
    let answer = send(&app, call("POST", "/api/v1/auth/setup").json(credentials("Admin", PASSWORD))).await?;
    assert_eq!(
        (answer.status, answer.body),
        (
            StatusCode::FORBIDDEN,
            json!({ "error": "set REPLAY_STUDIO_TOKEN on the server to create the first account" })
        )
    );
    Ok(())
}

#[tokio::test]
async fn the_bootstrap_token_stops_working_after_setup() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let before = send(&app, call("GET", "/api/v1/matches").bearer(TOKEN)).await?;
    assert_eq!((before.status, before.body), (StatusCode::OK, json!([])));
    set_up(&app).await?;
    let after = send(&app, call("GET", "/api/v1/matches").bearer(TOKEN)).await?;
    assert_eq!((after.status, after.body), unauthorized());
    let mcp = send(&app, call("POST", "/mcp").bearer(TOKEN).json(json!({}))).await?;
    assert_eq!(mcp.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn a_wrong_password_and_an_unknown_user_get_the_same_answer() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    let wrong = login(&app, "Admin", "not the password").await?;
    let unknown = login(&app, "nobody", PASSWORD).await?;
    assert_eq!((wrong.status, wrong.body), wrong_credentials());
    assert_eq!((unknown.status, unknown.body), wrong_credentials());
    assert_eq!(wrong.headers.get(header::SET_COOKIE), None);

    let ok = login(&app, "ADMIN", PASSWORD).await?;
    assert_eq!(ok.status, StatusCode::OK);
    assert_eq!(ok.body["username"], "Admin");
    assert!(ok.cookie().starts_with("rs_session="));
    Ok(())
}

#[tokio::test]
async fn five_failures_for_a_username_lock_it_with_429() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    for _ in 0..5 {
        assert_eq!(login(&app, "admin", "nope nope").await?.status, StatusCode::UNAUTHORIZED);
    }
    let locked = login(&app, "admin", PASSWORD).await?;
    assert_eq!(locked.status, StatusCode::TOO_MANY_REQUESTS);
    let wait: u64 = locked.header(header::RETRY_AFTER).parse()?;
    assert!((895..=900).contains(&wait), "{wait}");
    assert_eq!(locked.body, json!({ "error": format!("too many failed attempts, try again in {wait} s") }));
    Ok(())
}

#[tokio::test]
async fn five_failures_from_an_ip_lock_it_whatever_the_username() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    let attempt = |user: &str, password: &str, peer: &str| {
        call("POST", "/api/v1/auth/login").json(credentials(user, password)).from(peer)
    };
    for user in ["a", "b", "c", "d", "e"] {
        assert_eq!(send(&app, attempt(user, "x", "203.0.113.7:5000")).await?.status, StatusCode::UNAUTHORIZED);
    }
    let locked = send(&app, attempt("Admin", PASSWORD, "203.0.113.7:5001")).await?;
    assert_eq!(locked.status, StatusCode::TOO_MANY_REQUESTS);
    let elsewhere = send(&app, attempt("Admin", PASSWORD, "203.0.113.8:5000")).await?;
    assert_eq!(elsewhere.status, StatusCode::OK);

    let behind_proxy = |ip: &str| attempt("f", "x", "127.0.0.1:40000").header("x-forwarded-for", ip);
    for _ in 0..5 {
        send(&app, behind_proxy("198.51.100.1")).await?;
    }
    let proxied_ok = attempt("Admin", PASSWORD, "127.0.0.1:40000").header("x-forwarded-for", "198.51.100.2");
    assert_eq!(send(&app, proxied_ok).await?.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn a_session_reaches_the_api_until_logout() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    let cookie = login(&app, "admin", PASSWORD).await?.cookie();

    let matches = send(&app, call("GET", "/api/v1/matches").header("cookie", &cookie)).await?;
    assert_eq!((matches.status, matches.body), (StatusCode::OK, json!([])));
    let state = send(&app, call("GET", "/api/v1/auth/state").header("cookie", &cookie)).await?;
    assert_eq!(state.body["state"], "logged_in");
    assert_eq!(state.body["account"]["username"], "Admin");

    let out = send(&app, call("POST", "/api/v1/auth/logout").session(&cookie)).await?;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert!(out.header(header::SET_COOKIE).starts_with("rs_session=; "));
    let after = send(&app, call("GET", "/api/v1/matches").header("cookie", &cookie)).await?;
    assert_eq!((after.status, after.body), unauthorized());
    Ok(())
}

#[tokio::test]
async fn the_cookie_is_secure_only_behind_a_local_https_proxy() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    let from = |peer: &str| {
        call("POST", "/api/v1/auth/login")
            .json(credentials("admin", PASSWORD))
            .from(peer)
            .header("x-forwarded-proto", "https")
    };
    let proxied = send(&app, from("127.0.0.1:40000")).await?;
    assert!(proxied.header(header::SET_COOKIE).ends_with("; Secure"));
    let spoofed = send(&app, from("203.0.113.7:40000")).await?;
    assert!(!spoofed.header(header::SET_COOKIE).contains("Secure"));
    Ok(())
}

#[tokio::test]
async fn a_device_token_reaches_mcp_until_revoked() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = set_up(&app).await?;
    let created =
        send(&app, call("POST", "/api/v1/auth/devices").session(&cookie).json(json!({ "name": "Hermes MCP" }))).await?;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.body["device"]["name"], "Hermes MCP");
    let token = created.body["token"].as_str().unwrap_or_default().to_owned();
    assert!(token.starts_with("rs_") && token.len() == 67, "{token}");

    let initialize = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "0" } }
    });
    let mcp = |token: &str| {
        call("POST", "/mcp")
            .bearer(token)
            .header("accept", "application/json, text/event-stream")
            .json(initialize.clone())
    };
    let answer = send(&app, mcp(&token)).await?;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body["result"]["instructions"].as_str().is_some_and(|i| i.starts_with("Match history")));
    assert_eq!(send(&app, call("GET", "/api/v1/matches").bearer(&token)).await?.status, StatusCode::OK);

    let listed = send(&app, call("GET", "/api/v1/auth/devices").bearer(&token)).await?;
    assert_eq!(listed.body[0]["name"], "Hermes MCP");
    assert!(listed.body[0]["last_used_at"].is_string());
    assert!(!listed.body.to_string().contains(&token));

    let revoked = send(&app, call("DELETE", "/api/v1/auth/devices/1").session(&cookie)).await?;
    assert_eq!(revoked.status, StatusCode::NO_CONTENT);
    assert_eq!(send(&app, mcp(&token)).await?.status, StatusCode::UNAUTHORIZED);
    let gone = send(&app, call("DELETE", "/api/v1/auth/devices/1").session(&cookie)).await?;
    assert_eq!((gone.status, gone.body), (StatusCode::NOT_FOUND, json!({ "error": "no such device" })));
    Ok(())
}

#[tokio::test]
async fn a_session_and_a_device_token_both_choose_the_games() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = set_up(&app).await?;
    let created =
        send(&app, call("POST", "/api/v1/auth/devices").session(&cookie).json(json!({ "name": "Gaming PC" }))).await?;
    let token = created.body["token"].as_str().unwrap_or_default().to_owned();
    let both = json!({ "language": "en", "games": ["dow4", "wow"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "glass" });
    let only_wow = json!({ "language": "en", "games": ["wow"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "glass" });
    let games = |answer: &Answer| (answer.status, answer.body["games"].clone());

    let browser = send(&app, call("PUT", "/api/v1/preferences").session(&cookie).json(both.clone())).await?;
    assert_eq!(games(&browser), (StatusCode::OK, json!(["dow4", "wow"])));
    let read = send(&app, call("GET", "/api/v1/preferences").session(&cookie)).await?;
    assert_eq!(games(&read), (StatusCode::OK, json!(["dow4", "wow"])));

    let device = send(&app, call("PUT", "/api/v1/preferences").bearer(&token).json(only_wow)).await?;
    assert_eq!(games(&device), (StatusCode::OK, json!(["wow"])));
    let read = send(&app, call("GET", "/api/v1/preferences").bearer(&token)).await?;
    assert_eq!(games(&read), (StatusCode::OK, json!(["wow"])));

    let foreign = call("PUT", "/api/v1/preferences").header("cookie", &cookie).header("origin", "https://evil.example");
    assert_eq!(send(&app, foreign.json(both)).await?.status, StatusCode::FORBIDDEN);
    let anonymous = send(&app, call("PUT", "/api/v1/preferences").json(json!({ "language": "en" }))).await?;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn the_desktop_pairs_with_a_username_and_password_in_one_call() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    set_up(&app).await?;
    let pair = |password: &str| {
        call("POST", "/api/v1/auth/devices")
            .json(json!({ "username": "admin", "password": password, "name": "PC de Taurine" }))
    };
    let wrong = send(&app, pair("not it at all")).await?;
    assert_eq!((wrong.status, wrong.body), wrong_credentials());

    let paired = send(&app, pair(PASSWORD)).await?;
    assert_eq!(paired.status, StatusCode::CREATED);
    assert_eq!(paired.body["device"]["name"], "PC de Taurine");
    let token = paired.body["token"].as_str().unwrap_or_default();
    let mut upload = call("POST", "/api/v1/logs/dow4").bearer(token);
    upload.body = log_a_b();
    let uploaded = send(&app, upload).await?;
    assert_eq!((uploaded.status, uploaded.body["match_ids"].clone()), (StatusCode::OK, json!(["A", "B"])));

    let by_device = send(&app, call("POST", "/api/v1/auth/devices").bearer(token).json(json!({ "name": "x" }))).await?;
    assert_eq!(by_device.status, StatusCode::FORBIDDEN);
    let anonymous = send(&app, call("POST", "/api/v1/auth/devices").json(json!({ "name": "x" }))).await?;
    assert_eq!((anonymous.status, anonymous.body), unauthorized());
    Ok(())
}

#[tokio::test]
async fn pairing_again_with_the_old_token_replaces_it_and_keeps_one_device() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = set_up(&app).await?;
    let pair = |replaces: Option<&str>| {
        let mut body = json!({ "username": "admin", "password": PASSWORD, "name": "Sansa" });
        if let Some(old) = replaces {
            body["replaces"] = old.into();
        }
        call("POST", "/api/v1/auth/devices").json(body)
    };
    let token_of = |answer: &Answer| answer.body["token"].as_str().unwrap_or_default().to_owned();
    let first = token_of(&send(&app, pair(None)).await?);
    assert_eq!(send(&app, call("GET", "/api/v1/matches").bearer(&first)).await?.status, StatusCode::OK);

    let again = send(&app, pair(Some(&first))).await?;
    assert_eq!((again.status, again.body["device"]["id"].clone()), (StatusCode::CREATED, json!(1)));
    let second = token_of(&again);
    assert_eq!(send(&app, call("GET", "/api/v1/matches").bearer(&first)).await?.status, StatusCode::UNAUTHORIZED);
    assert_eq!(send(&app, call("GET", "/api/v1/matches").bearer(&second)).await?.status, StatusCode::OK);
    let listed = send(&app, call("GET", "/api/v1/auth/devices").session(&cookie)).await?;
    assert_eq!(listed.body.as_array().map(Vec::len), Some(1));

    let stale = send(&app, pair(Some(&first))).await?;
    assert_eq!(stale.body["device"]["id"], 2);
    let listed = send(&app, call("GET", "/api/v1/auth/devices").session(&cookie)).await?;
    assert_eq!(listed.body.as_array().map(Vec::len), Some(2));
    Ok(())
}

#[tokio::test]
async fn a_foreign_origin_cannot_use_the_session() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let cookie = set_up(&app).await?;
    let refused = (StatusCode::FORBIDDEN, json!({ "error": "cross-site request refused" }));
    let new_device = || call("POST", "/api/v1/auth/devices").json(json!({ "name": "x" })).header("cookie", &cookie);

    let foreign = send(&app, new_device().header("origin", "https://evil.example")).await?;
    assert_eq!((foreign.status, foreign.body), refused.clone());
    let no_origin = send(&app, new_device()).await?;
    assert_eq!((no_origin.status, no_origin.body), refused.clone());
    let foreign_login = call("POST", "/api/v1/auth/login")
        .json(credentials("admin", PASSWORD))
        .header("origin", "https://evil.example");
    assert_eq!(send(&app, foreign_login).await?.status, StatusCode::FORBIDDEN);

    assert_eq!(send(&app, new_device().header("origin", SAME_ORIGIN)).await?.status, StatusCode::CREATED);
    let reads =
        send(&app, call("GET", "/api/v1/matches").header("cookie", &cookie).header("origin", "https://evil.example"))
            .await?;
    assert_eq!(reads.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn changing_the_password_needs_the_current_one_and_ends_other_sessions() -> Result {
    let (app, _dir) = app(Some(TOKEN))?;
    let here = set_up(&app).await?;
    let elsewhere = login(&app, "admin", PASSWORD).await?.cookie();
    let change = |current: &str| {
        call("POST", "/api/v1/auth/password")
            .session(&here)
            .json(json!({ "current_password": current, "new_password": "a new long password" }))
    };
    let wrong = send(&app, change("not the current")).await?;
    assert_eq!((wrong.status, wrong.body), wrong_credentials());
    assert_eq!(send(&app, change(PASSWORD)).await?.status, StatusCode::NO_CONTENT);

    assert_eq!(send(&app, call("GET", "/api/v1/matches").header("cookie", &here)).await?.status, StatusCode::OK);
    let other = send(&app, call("GET", "/api/v1/matches").header("cookie", &elsewhere)).await?;
    assert_eq!((other.status, other.body), unauthorized());
    assert_eq!(login(&app, "admin", PASSWORD).await?.status, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&app, "admin", "a new long password").await?.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn reset_password_gives_a_new_password_and_ends_every_session() -> Result {
    let (state, dir) = state(Some(TOKEN))?;
    let app = router(state);
    let cookie = set_up(&app).await?;

    let password = server::reset_password(dir.path(), "admin")?;
    assert_eq!(password.len(), 24);
    let old = send(&app, call("GET", "/api/v1/matches").header("cookie", &cookie)).await?;
    assert_eq!(old.status, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&app, "admin", &password).await?.status, StatusCode::OK);
    assert_eq!(
        server::reset_password(dir.path(), "nobody").map_err(|e| e.to_string()),
        Err("no account `nobody`".into())
    );
    Ok(())
}
