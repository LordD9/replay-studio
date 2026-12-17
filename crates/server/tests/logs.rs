//! Alone in its binary: a thread-local tracing subscriber misses events when other tests run beside it.
use std::io;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use tower::ServiceExt;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const BOOTSTRAP: &str = "bootstrap-token-value";
const PASSWORD: &str = "correct horse battery";

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().map_err(|e| io::Error::other(e.to_string()))?.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn post(app: &Router, uri: &str, headers: &[(&str, &str)], body: Value) -> Result<(StatusCode, String)> {
    let mut request =
        Request::post(uri).header(header::HOST, "studio.test").header(header::CONTENT_TYPE, "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = app.clone().oneshot(request.body(Body::from(body.to_string()))?).await?;
    let cookie = response.headers().get(header::SET_COOKIE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    Ok((response.status(), cookie.split(';').next().unwrap_or_default().to_owned()))
}

#[tokio::test]
async fn passwords_never_reach_the_logs() -> Result {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let dir = tempfile::tempdir()?;
    let app = router(AppState::new(Store::open(dir.path())?, Some(BOOTSTRAP.to_owned()))?);
    let credentials = |password: &str| json!({ "username": "admin", "password": password });
    let bearer = format!("Bearer {BOOTSTRAP}");
    let (status, cookie) =
        post(&app, "/api/v1/auth/setup", &[("authorization", &bearer)], credentials(PASSWORD)).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        post(&app, "/api/v1/auth/login", &[], credentials("wrong password typed")).await?.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(post(&app, "/api/v1/auth/login", &[], credentials(PASSWORD)).await?.0, StatusCode::OK);
    let pairing = json!({ "username": "admin", "password": PASSWORD, "name": "PC" });
    assert_eq!(post(&app, "/api/v1/auth/devices", &[], pairing).await?.0, StatusCode::CREATED);
    let change = json!({ "current_password": PASSWORD, "new_password": "the next password" });
    let browser = [("cookie", cookie.as_str()), ("origin", "http://studio.test")];
    assert_eq!(post(&app, "/api/v1/auth/password", &browser, change).await?.0, StatusCode::NO_CONTENT);
    let password = server::reset_password(dir.path(), "admin")?;

    let logs = String::from_utf8(captured.0.lock().map_err(|e| e.to_string())?.clone())?;
    for expected in [
        "admin account created",
        "REPLAY_STUDIO_TOKEN no longer opens /api and /mcp",
        "login refused: wrong username or password",
        "logged in",
        "device token created",
        "password changed",
        "password reset from the command line",
    ] {
        assert!(logs.contains(expected), "no {expected:?} in logs:\n{logs}");
    }
    for secret in [PASSWORD, "wrong password typed", "the next password", BOOTSTRAP, &password, "rs_"] {
        assert!(!logs.contains(secret), "{secret:?} in logs:\n{logs}");
    }
    Ok(())
}
