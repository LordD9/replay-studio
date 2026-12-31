use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent::{Activity, FailingPart, Failure};
use axum::Router;
use axum::http::{self, HeaderMap, StatusCode};
use axum::routing;
use desktop::app::{App, Detected, DetectedLog, Paths, Pick, SaveSettings, Shell};
use desktop::services::{Plan, Report};
use desktop::settings::{Mode, ServerUrl, Settings};
use desktop::token::Tokens;
use desktop::tray::{self, TrayState};
use desktop::upstream::{self, ConnectionTest, ProxyError, Upstream};
use studio::Game;
use tokio::net::TcpListener;
use tokio::sync::{Notify, oneshot, watch};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const TOKEN: &str = "s3cret";

fn settings(mode: Mode) -> Settings {
    Settings {
        mode,
        gallery: PathBuf::from("C:/Users/player/Videos"),
        games: BTreeMap::from([(
            Game::Dow4,
            PathBuf::from("C:/Users/player/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log"),
        )]),
        launch_at_login: true,
        recording: true,
    }
}

fn remote(url: &str) -> Result<Mode> {
    Ok(Mode::Remote { url: url.parse()? })
}

async fn serve(router: Router) -> Result<SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, router).await.ok() });
    Ok(addr)
}

/// A real Replay Studio server with a token.
async fn studio_server(dir: &Path) -> Result<SocketAddr> {
    let store = store::Store::open(dir)?;
    serve(server::router(server::AppState::new(store, Some(TOKEN.to_owned()))?)).await
}

type Seen = Arc<Mutex<Vec<(String, Option<String>, Option<String>)>>>;

/// Answers 200 to anything and records the path, the Authorization and the Range of each request.
async fn recording_server() -> Result<(SocketAddr, Seen)> {
    let seen = Seen::default();
    let log = Arc::clone(&seen);
    let router = Router::new().fallback(move |uri: http::Uri, headers: HeaderMap| {
        let log = Arc::clone(&log);
        async move {
            let header = |name| headers.get(name).and_then(|v: &http::HeaderValue| v.to_str().ok()).map(str::to_owned);
            log.lock().map(|mut log| log.push((uri.to_string(), header("authorization"), header("range")))).ok();
            "ok"
        }
    });
    Ok((serve(router).await?, seen))
}

fn closed_port() -> Result<SocketAddr> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?)
}

fn get(path: &str) -> http::Request<Vec<u8>> {
    http::Request::get(path).body(Vec::new()).unwrap_or_default()
}

fn json(method: &str, path: &str, body: &serde_json::Value) -> http::Request<Vec<u8>> {
    http::Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .body(serde_json::to_vec(body).unwrap_or_default())
        .unwrap_or_default()
}

fn body_json(response: &http::Response<Vec<u8>>) -> Result<serde_json::Value> {
    Ok(serde_json::from_slice(response.body())?)
}

#[test]
fn settings_survive_a_save_and_load() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config/settings.json");
    assert_eq!(Settings::load(&path)?, None);

    let saved = settings(remote("https://studio.example.net:8443/")?);
    saved.save(&path)?;
    assert_eq!(Settings::load(&path)?, Some(saved.clone()));
    let on_disk: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    assert_eq!(on_disk["mode"], serde_json::json!({ "kind": "remote", "url": "https://studio.example.net:8443" }));

    let all_in_one = settings(Mode::AllInOne {});
    all_in_one.save(&path)?;
    assert_eq!(Settings::load(&path)?, Some(all_in_one));
    Ok(())
}

#[test]
fn invalid_settings_files_are_refused() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let rest = r#""gallery": "V", "player_log": "P", "launch_at_login": false, "recording": true"#;
    for mode in [
        r#"{ "kind": "remote" }"#,
        r#"{ "kind": "remote", "url": "homeserver:17420" }"#,
        r#"{ "kind": "remote", "url": "ftp://homeserver" }"#,
        r#"{ "kind": "remote", "url": "http://user:pw@homeserver" }"#,
        r#"{ "kind": "all_in_one", "url": "http://homeserver:17420" }"#,
        r#"{ "kind": "cloud" }"#,
    ] {
        std::fs::write(&path, format!(r#"{{ "mode": {mode}, {rest} }}"#))?;
        assert!(Settings::load(&path).is_err(), "{mode}");
    }
    std::fs::write(&path, format!(r#"{{ "mode": {{ "kind": "all_in_one" }}, {rest}, "token": "leak" }}"#))?;
    assert!(Settings::load(&path).is_err());
    std::fs::write(&path, "{")?;
    assert!(Settings::load(&path).is_err());

    std::fs::write(&path, format!(r#"{{ "mode": {{ "kind": "all_in_one" }}, {rest} }}"#))?;
    assert_eq!(Settings::load(&path)?.map(|s| s.mode), Some(Mode::AllInOne {}));
    Ok(())
}

#[test]
fn a_settings_file_from_before_the_games_loads_as_dow4_alone() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{
  "mode": { "kind": "remote", "url": "http://homeserver:17420" },
  "gallery": "C:/Users/player/Videos",
  "player_log": "C:/Users/player/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log",
  "launch_at_login": true,
  "recording": false
}"#,
    )?;
    let loaded = Settings::load(&path)?.ok_or("the file exists")?;
    assert_eq!(
        loaded.games,
        BTreeMap::from([(
            Game::Dow4,
            PathBuf::from("C:/Users/player/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log")
        )])
    );
    assert_eq!(
        (loaded.gallery.clone(), loaded.launch_at_login, loaded.recording),
        ("C:/Users/player/Videos".into(), true, false)
    );

    loaded.save(&path)?;
    let on_disk: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    assert_eq!(
        on_disk["games"],
        serde_json::json!({ "dow4": "C:/Users/player/AppData/LocalLow/KingArt GmbH/DawnOfWar4/Player.log" })
    );
    assert_eq!(on_disk.get("player_log"), None);
    Ok(())
}

#[test]
fn settings_name_at_least_one_game() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let write = |games: &str| {
        std::fs::write(
            &path,
            format!(
                r#"{{ "mode": {{ "kind": "all_in_one" }}, "gallery": "V", {games} "launch_at_login": false, "recording": true }}"#
            ),
        )
    };
    for games in [
        r#""games": {},"#,
        "",
        r#""games": {}, "player_log": "P","#,
        r#""games": { "dow4": "P" }, "player_log": "P","#,
        r#""games": { "chess": "P" },"#,
    ] {
        write(games)?;
        assert!(Settings::load(&path).is_err(), "{games}");
    }
    write(r#""games": { "wow": "W" },"#)?;
    assert_eq!(Settings::load(&path)?.map(|s| s.games), Some(BTreeMap::from([(Game::Wow, PathBuf::from("W"))])));
    Ok(())
}

#[test]
fn server_urls_are_normalised() -> Result<()> {
    assert_eq!("  http://homeserver:17420/ ".parse::<ServerUrl>()?.as_str(), "http://homeserver:17420");
    assert_eq!("https://example.net/studio".parse::<ServerUrl>()?.as_str(), "https://example.net/studio");
    for bad in ["", "homeserver", "http://", "http://:17420", "http://h/?x=1", "http://h#top"] {
        assert!(bad.parse::<ServerUrl>().is_err(), "{bad:?}");
    }
    Ok(())
}

#[tokio::test]
async fn the_proxy_adds_the_token_and_drops_one_from_the_window() -> Result<()> {
    let (addr, seen) = recording_server().await?;
    let upstream = Upstream::new(&format!("http://{addr}"), Some(TOKEN.to_owned()), Duration::from_secs(5));
    let request = http::Request::get("/api/v1/matches?limit=200")
        .header("authorization", "Bearer from-javascript")
        .body(Vec::new())?;
    let response = upstream.forward(request).await?;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.body(), b"ok");
    let seen = seen.lock().map_err(|e| e.to_string())?.clone();
    assert_eq!(seen, [("/api/v1/matches?limit=200".to_owned(), Some("Bearer s3cret".to_owned()), None)]);
    Ok(())
}

/// The all-in-one server runs with no token, and the window's WebView sends its own `Origin`.
#[tokio::test]
async fn the_proxy_lets_the_window_write_to_a_server_without_token() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let studio = serve(server::router(server::AppState::new(store::Store::open(dir.path())?, None)?)).await?;
    let upstream = Upstream::new(&format!("http://{studio}"), None, Duration::from_secs(5));
    let mut request = json("PUT", "/api/v1/preferences", &serde_json::json!({ "language": "fr" }));
    request.headers_mut().insert("origin", http::HeaderValue::from_static("http://tauri.localhost"));
    let response = upstream.forward(request).await?;
    assert_eq!(response.status(), StatusCode::OK, "{:?}", body_json(&response));
    assert_eq!(
        body_json(&response)?,
        serde_json::json!({ "language": "fr", "games": ["dow4"], "minimap": null, "minimap_colours": null, "accents": {}, "theme": "glass" })
    );
    Ok(())
}

#[tokio::test]
async fn the_proxy_bounds_open_video_ranges() -> Result<()> {
    let (addr, seen) = recording_server().await?;
    let upstream = Upstream::new(&format!("http://{addr}"), None, Duration::from_secs(5));
    for range in ["bytes=0-", "bytes=100-199"] {
        upstream
            .forward(http::Request::get("/api/v1/media/ab/content").header("range", range).body(Vec::new())?)
            .await?;
    }
    let ranges: Vec<_> = seen.lock().map_err(|e| e.to_string())?.iter().map(|s| s.2.clone()).collect();
    assert_eq!(ranges, [Some("bytes=0-4194303".to_owned()), Some("bytes=100-199".to_owned())]);
    assert_eq!(upstream::bounded_range("bytes=5-"), Some("bytes=5-4194308".to_owned()));
    assert_eq!(upstream::bounded_range("bytes=-500"), None);
    Ok(())
}

#[tokio::test]
async fn the_proxy_maps_a_refused_token_a_dead_server_and_a_slow_one_to_typed_errors() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    let wrong = Upstream::new(&format!("http://{studio}"), Some("wrong".to_owned()), Duration::from_secs(5));
    assert_eq!(wrong.forward(get("/api/v1/matches")).await.err(), Some(ProxyError::Unauthorized));

    let dead = Upstream::new(&format!("http://{}", closed_port()?), None, Duration::from_secs(5));
    assert!(matches!(dead.forward(get("/api/v1/matches")).await, Err(ProxyError::Unreachable(_))));

    let slow = serve(Router::new().fallback(|| async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        "late"
    }))
    .await?;
    let impatient = Upstream::new(&format!("http://{slow}"), None, Duration::from_millis(300));
    let timeout = impatient.forward(get("/api/v1/matches")).await.err();
    assert_eq!(timeout, Some(ProxyError::Timeout(Duration::from_millis(300))));

    let response = ProxyError::Unauthorized.into_response();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&response)?,
        serde_json::json!({ "error": "the server refused the token, change it in the settings" })
    );
    assert_eq!(ProxyError::Unreachable("refused".into()).into_response().status(), StatusCode::BAD_GATEWAY);
    assert_eq!(ProxyError::Timeout(Duration::from_secs(150)).into_response().status(), StatusCode::GATEWAY_TIMEOUT);
    Ok(())
}

#[tokio::test]
async fn the_connection_test_tells_each_failure_apart() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let url = |addr: SocketAddr| format!("http://{addr}").parse::<ServerUrl>();
    let studio = url(studio_server(dir.path()).await?)?;
    let wait = Duration::from_secs(5);
    assert_eq!(upstream::test_connection(&studio, Some(TOKEN.into()), wait).await, ConnectionTest::Ok);
    assert_eq!(upstream::test_connection(&studio, Some("nope".into()), wait).await, ConnectionTest::Unauthorized);
    assert_eq!(upstream::test_connection(&studio, None, wait).await, ConnectionTest::Unauthorized);

    let other = url(serve(Router::new().route("/", routing::get(|| async { "a router admin page" }))).await?)?;
    assert_eq!(upstream::test_connection(&other, None, wait).await, ConnectionTest::NotReplayStudio { status: 404 });

    let dead = url(closed_port()?)?;
    assert!(matches!(upstream::test_connection(&dead, None, wait).await, ConnectionTest::Unreachable { .. }));

    let asleep = url(serve(Router::new().fallback(|| async {
        tokio::time::sleep(Duration::from_secs(5)).await;
        "ok"
    }))
    .await?)?;
    let short = Duration::from_secs(1);
    assert_eq!(upstream::test_connection(&asleep, None, short).await, ConnectionTest::Timeout { seconds: 1 });
    Ok(())
}

#[test]
fn a_plan_follows_the_mode() -> Result<()> {
    let listen: SocketAddr = "127.0.0.1:17420".parse()?;
    let local = Plan::new(&settings(Mode::AllInOne {}), None, listen);
    assert_eq!(local.server, "http://127.0.0.1:17420");
    assert_eq!(local.serve, Some(listen));
    assert_eq!(local.gallery, Some(PathBuf::from("C:/Users/player/Videos")));

    let away = Plan::new(&settings(remote("http://homeserver:17420")?), Some(TOKEN.into()), listen);
    assert_eq!(away.server, "http://homeserver:17420");
    assert_eq!(away.serve, None);
    assert_eq!(away.token.as_deref(), Some(TOKEN));

    let paused = Plan::new(&Settings { recording: false, ..settings(Mode::AllInOne {}) }, None, listen);
    assert_eq!(paused.gallery, None);
    Ok(())
}

#[test]
fn a_plan_watches_the_enabled_games_only() -> Result<()> {
    let listen: SocketAddr = "127.0.0.1:17420".parse()?;
    let wow_only =
        Settings { games: BTreeMap::from([(Game::Wow, PathBuf::from("C:/WoW/Logs"))]), ..settings(Mode::AllInOne {}) };
    let plan = Plan::new(&wow_only, None, listen);
    assert_eq!(plan.games, BTreeMap::from([(Game::Wow, PathBuf::from("C:/WoW/Logs"))]));

    let both = Settings {
        games: BTreeMap::from([
            (Game::Dow4, PathBuf::from("C:/Player.log")),
            (Game::Wow, PathBuf::from("C:/WoW/Logs")),
        ]),
        ..wow_only.clone()
    };
    let both_plan = Plan::new(&both, None, listen);
    assert_eq!(both_plan.games.keys().copied().collect::<Vec<_>>(), [Game::Dow4, Game::Wow]);
    assert_ne!(plan, both_plan, "enabling a game restarts the services with its watcher");
    assert_eq!(plan, Plan::new(&wow_only, None, listen));
    Ok(())
}

#[derive(Default)]
struct FakeShell {
    autostart: Arc<Mutex<Vec<bool>>>,
}

impl Shell for FakeShell {
    fn pick(&self, what: Pick, _start: Option<&Path>) -> oneshot::Receiver<Option<PathBuf>> {
        let (done, picked) = oneshot::channel();
        done.send(Some(PathBuf::from(format!("D:/picked/{what:?}")))).ok();
        picked
    }

    fn set_launch_at_login(&self, on: bool) -> std::result::Result<(), String> {
        self.autostart.lock().map(|mut calls| calls.push(on)).map_err(|e| e.to_string())
    }
}

struct Desk {
    _dir: tempfile::TempDir,
    app: Arc<App>,
    autostart: Arc<Mutex<Vec<bool>>>,
}

fn desk() -> Result<Desk> {
    desk_with(None)
}

/// `env` is the value of `REPLAY_STUDIO_TOKEN` the app starts with.
fn desk_with(env: Option<&str>) -> Result<Desk> {
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    let dir = tempfile::tempdir()?;
    let shell = FakeShell::default();
    let autostart = Arc::clone(&shell.autostart);
    let paths = Paths {
        settings: dir.path().join("config/settings.json"),
        data_dir: dir.path().join("data"),
        listen: closed_port()?,
    };
    let log = |path: &str| DetectedLog { path: Some(path.into()), exists: false };
    let detected =
        Detected { gallery: Some("V".into()), logs: BTreeMap::from([(Game::Dow4, log("P")), (Game::Wow, log("W"))]) };
    let app = App::new(paths, Tokens::new(env.map(str::to_owned)), Box::new(shell), None, Arc::new(|| {}), detected);
    Ok(Desk { _dir: dir, app, autostart })
}

impl Desk {
    async fn call(&self, request: http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
        Arc::clone(&self.app).handle(request).await
    }

    async fn save(&self, settings: &Settings, token: Option<&str>) -> Result<serde_json::Value> {
        let mut body = serde_json::json!({ "settings": settings });
        if let Some(token) = token {
            body["token"] = token.into();
        }
        let response = self.call(json("PUT", "/desktop/settings", &body)).await;
        assert_eq!(response.status(), StatusCode::OK, "{}", String::from_utf8_lossy(response.body()));
        body_json(&response)
    }

    /// Polls until the all-in-one server is up.
    async fn api(&self, path: &str) -> http::Response<Vec<u8>> {
        for _ in 0..50 {
            let response = self.call(get(path)).await;
            if response.status() != StatusCode::BAD_GATEWAY {
                return response;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        self.call(get(path)).await
    }
}

#[tokio::test]
async fn before_the_wizard_nothing_runs_and_the_ui_still_loads() -> Result<()> {
    let desk = desk()?;
    desk.app.start().await?;
    let state = body_json(&desk.call(get("/desktop/state")).await)?;
    assert_eq!(state["settings"], serde_json::Value::Null);
    assert_eq!(state["token"], "none");
    assert_eq!(
        state["detected"],
        serde_json::json!({
            "gallery": "V",
            "logs": {
                "dow4": { "path": "P", "exists": false },
                "wow": { "path": "W", "exists": false }
            }
        })
    );

    let api = desk.call(get("/api/v1/matches")).await;
    assert_eq!(api.status(), StatusCode::BAD_GATEWAY);
    assert_eq!(body_json(&api)?["error"], "the server cannot be reached: Replay Studio is not set up yet");

    let page = desk.call(get("/setup")).await;
    assert_eq!(page.status(), StatusCode::OK);
    assert!(page.headers().get("content-type").is_some_and(|v| v.as_bytes().starts_with(b"text/html")));
    Ok(())
}

#[tokio::test]
async fn switching_mode_moves_the_api_from_the_local_server_to_the_remote_one() -> Result<()> {
    let desk = desk()?;
    desk.save(&settings(Mode::AllInOne {}), None).await?;
    let local = desk.api("/api/v1/matches").await;
    assert_eq!(local.status(), StatusCode::OK);
    assert_eq!(body_json(&local)?, serde_json::json!([]));
    assert_eq!(desk.call(get("/healthz")).await.body(), b"ok");

    let (remote_addr, seen) = recording_server().await?;
    let state = desk.save(&settings(remote(&format!("http://{remote_addr}"))?), Some(TOKEN)).await?;
    assert_eq!(state["token"], "credential_store");
    assert!(!String::from_utf8_lossy(&serde_json::to_vec(&state)?).contains(TOKEN));
    assert_eq!(desk.call(get("/api/v1/matches?limit=5")).await.body(), b"ok");
    let seen = seen.lock().map_err(|e| e.to_string())?.clone();
    assert_eq!(seen, [("/api/v1/matches?limit=5".to_owned(), Some("Bearer s3cret".to_owned()), None)]);

    assert_eq!(*desk.autostart.lock().map_err(|e| e.to_string())?, [true]);
    desk.app.stop().await;
    Ok(())
}

#[tokio::test]
async fn a_refused_token_reaches_the_window_as_a_401() -> Result<()> {
    let desk = desk()?;
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    desk.save(&settings(remote(&format!("http://{studio}"))?), Some("wrong")).await?;
    let response = desk.call(get("/api/v1/matches")).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    desk.save(&settings(remote(&format!("http://{studio}"))?), Some(TOKEN)).await?;
    assert_eq!(desk.call(get("/api/v1/matches")).await.status(), StatusCode::OK);
    desk.app.stop().await;
    Ok(())
}

#[tokio::test]
async fn the_wizard_endpoints_answer() -> Result<()> {
    let desk = desk()?;
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    let test = |token: &str| {
        json(
            "POST",
            "/desktop/connection-test",
            &serde_json::json!({ "url": format!("http://{studio}/"), "token": token }),
        )
    };
    assert_eq!(body_json(&desk.call(test(TOKEN)).await)?, serde_json::json!({ "result": "ok" }));
    assert_eq!(body_json(&desk.call(test("nope")).await)?, serde_json::json!({ "result": "unauthorized" }));
    let bad = desk.call(json("POST", "/desktop/connection-test", &serde_json::json!({ "url": "homeserver" }))).await;
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    let picked = desk.call(json("POST", "/desktop/pick", &serde_json::json!({ "what": "player_log" }))).await;
    assert_eq!(body_json(&picked)?, serde_json::json!({ "path": "D:/picked/PlayerLog" }));
    let wow = desk.call(json("POST", "/desktop/pick", &serde_json::json!({ "what": "wow_logs" }))).await;
    assert_eq!(body_json(&wow)?, serde_json::json!({ "path": "D:/picked/WowLogs" }));

    let nvidia = body_json(&desk.call(get("/desktop/nvidia")).await)?;
    assert_eq!(nvidia["url"], "http://127.0.0.1:13508/mcp");
    Ok(())
}

#[tokio::test]
async fn the_log_check_looks_at_the_path_it_is_given() -> Result<()> {
    let desk = desk()?;
    let logs = desk._dir.path().join("World of Warcraft/_retail_/Logs");
    std::fs::create_dir_all(&logs)?;
    let check = |path: &Path| json("POST", "/desktop/log-check", &serde_json::json!({ "path": path }));

    let found = desk.call(check(&logs)).await;
    assert_eq!(body_json(&found)?, serde_json::json!({ "exists": true }));
    let missing = desk.call(check(&desk._dir.path().join("Elsewhere/Logs"))).await;
    assert_eq!(body_json(&missing)?, serde_json::json!({ "exists": false }));
    Ok(())
}

/// Creates the admin of a fresh server with its bootstrap token, as the server's UI does.
async fn create_admin(studio: SocketAddr, password: &str) -> Result<()> {
    let created = reqwest::Client::new()
        .post(format!("http://{studio}/api/v1/auth/setup"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("content-type", "application/json")
        .body(serde_json::json!({ "username": "admin", "password": password }).to_string())
        .send()
        .await?;
    assert_eq!(created.status(), StatusCode::CREATED);
    Ok(())
}

#[tokio::test]
async fn pairing_keeps_a_device_token_the_window_never_sees() -> Result<()> {
    let desk = desk()?;
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    create_admin(studio, "correct horse battery").await?;
    let url = format!("http://{studio}");
    let pair = |password: &str| {
        let body = serde_json::json!({
            "url": url, "username": "Admin", "password": password, "device_name": "PC de Taurine"
        });
        json("POST", "/desktop/pair", &body)
    };

    assert_eq!(body_json(&desk.call(pair("wrong one")).await)?, serde_json::json!({ "result": "wrong_credentials" }));
    assert_eq!(body_json(&desk.call(get("/desktop/state")).await)?["token"], "none");

    let paired = desk.call(pair("correct horse battery")).await;
    assert_eq!(body_json(&paired)?, serde_json::json!({ "result": "paired", "device": "PC de Taurine" }));
    assert_eq!(body_json(&desk.call(get("/desktop/state")).await)?["token"], "credential_store");

    desk.save(&settings(remote(&url)?), None).await?;
    let matches = desk.call(get("/api/v1/matches")).await;
    assert_eq!((matches.status(), body_json(&matches)?), (StatusCode::OK, serde_json::json!([])));

    for _ in 0..5 {
        desk.call(pair("wrong again")).await;
    }
    let locked = body_json(&desk.call(pair("correct horse battery")).await)?;
    assert_eq!(locked["result"], "too_many_attempts");
    assert!(locked["retry_after_s"].as_u64().is_some_and(|s| s > 800), "{locked}");

    let nameless = serde_json::json!({ "url": url, "username": "x", "password": "y", "device_name": " " });
    let refused = body_json(&desk.call(json("POST", "/desktop/pair", &nameless)).await)?;
    assert_eq!(
        refused,
        serde_json::json!({ "result": "refused", "error": "the device name must be 1 to 64 characters" })
    );
    let bad = desk
        .call(json(
            "POST",
            "/desktop/pair",
            &serde_json::json!({ "url": "nowhere", "username": "a", "password": "b", "device_name": "c" }),
        ))
        .await;
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
    desk.app.stop().await;
    Ok(())
}

/// The names of the admin's devices, as the server's Devices page lists them.
async fn devices(studio: SocketAddr, password: &str) -> Result<Vec<String>> {
    let client = reqwest::Client::new();
    let login = client
        .post(format!("http://{studio}/api/v1/auth/login"))
        .header("content-type", "application/json")
        .body(serde_json::json!({ "username": "admin", "password": password }).to_string())
        .send()
        .await?;
    let cookie = login.headers().get("set-cookie").and_then(|v| v.to_str().ok()).unwrap_or_default();
    let cookie = cookie.split(';').next().unwrap_or_default().to_owned();
    let listed = client.get(format!("http://{studio}/api/v1/auth/devices")).header("cookie", cookie).send().await?;
    let listed: serde_json::Value = serde_json::from_str(&listed.text().await?)?;
    let names = listed.as_array().into_iter().flatten().filter_map(|d| d["name"].as_str().map(str::to_owned));
    Ok(names.collect())
}

fn pair_request(url: &str) -> http::Request<Vec<u8>> {
    let body = serde_json::json!({
        "url": url, "username": "admin", "password": "correct horse battery", "device_name": "Sansa"
    });
    json("POST", "/desktop/pair", &body)
}

#[tokio::test]
async fn a_token_in_the_environment_shows_and_pairing_creates_no_token_it_would_hide() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    create_admin(studio, "correct horse battery").await?;
    let url = format!("http://{studio}");
    let desk = desk_with(Some(TOKEN))?;
    desk.save(&settings(remote(&url)?), None).await?;
    assert_eq!(body_json(&desk.call(get("/desktop/state")).await)?["token"], "environment");
    assert_eq!(desk.call(get("/api/v1/matches")).await.status(), StatusCode::UNAUTHORIZED);

    let paired = body_json(&desk.call(pair_request(&url)).await)?;
    assert_eq!(paired, serde_json::json!({ "result": "environment_override" }));
    assert_eq!(devices(studio, "correct horse battery").await?, Vec::<String>::new());

    let body = serde_json::json!({ "settings": settings(remote(&url)?), "token": "typed by hand" });
    let typed = desk.call(json("PUT", "/desktop/settings", &body)).await;
    assert_eq!(
        (typed.status(), body_json(&typed)?),
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "error": "this PC uses the REPLAY_STUDIO_TOKEN environment variable, which overrides a stored token. Remove it, then restart" })
        )
    );
    desk.app.stop().await;
    Ok(())
}

#[tokio::test]
async fn pairing_again_replaces_this_pcs_token_and_the_refusal_ends() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let studio = studio_server(dir.path()).await?;
    create_admin(studio, "correct horse battery").await?;
    let url = format!("http://{studio}");
    let desk = desk()?;
    desk.save(&settings(remote(&url)?), Some(TOKEN)).await?;
    assert_eq!(desk.call(get("/api/v1/matches")).await.status(), StatusCode::UNAUTHORIZED);

    for _ in 0..3 {
        let paired = body_json(&desk.call(pair_request(&url)).await)?;
        assert_eq!(paired, serde_json::json!({ "result": "paired", "device": "Sansa" }));
        let matches = desk.call(get("/api/v1/matches")).await;
        assert_eq!((matches.status(), body_json(&matches)?), (StatusCode::OK, serde_json::json!([])));
    }
    assert_eq!(devices(studio, "correct horse battery").await?, ["Sansa"]);
    let state = body_json(&desk.call(get("/desktop/state")).await)?;
    assert_eq!((&state["token"], &state["error"]), (&serde_json::json!("credential_store"), &serde_json::Value::Null));
    desk.app.stop().await;
    Ok(())
}

#[tokio::test]
async fn pausing_recording_from_the_tray_saves_it() -> Result<()> {
    let desk = desk()?;
    assert!(desk.app.set_recording(false).await.is_err());
    desk.save(&settings(Mode::AllInOne {}), None).await?;
    desk.app.set_recording(false).await?;
    assert_eq!(desk.app.settings()?.map(|s| s.recording), Some(false));
    desk.app.stop().await;
    Ok(())
}

/// A synthetic DoW4 PvP match with its result, in the format of `crates/dow4/tests`.
const ENDED_MATCH: &str = r#"[Telemetry] Telemetry Event sent: multiplayer_game_started
{"GameSessionId":"A","Timestamp":"12/14/2026 19:44:00","Players":[{"UserId":"me","IsAi":false},{"UserId":"foe","IsAi":false}]}
[Telemetry] Telemetry Event sent: match_result
{"GameSessionId":"A","player_match_outcome":"Win","MissionGameTime":600}
"#;

/// Answers "ok" to anything but a log upload. A log upload waits until `gate` opens, then fails with
/// "disk full". `arrived` is notified when one comes in.
async fn full_server(gate: watch::Receiver<bool>, arrived: Arc<Notify>) -> Result<SocketAddr> {
    let logs = routing::post(move || {
        let (mut gate, arrived) = (gate.clone(), Arc::clone(&arrived));
        async move {
            arrived.notify_one();
            gate.wait_for(|open| *open).await.ok();
            (StatusCode::SERVICE_UNAVAILABLE, axum::Json(serde_json::json!({ "error": "disk full" })))
        }
    });
    serve(Router::new().route("/api/v1/logs/{game}", logs).fallback(|| async { "ok" })).await
}

/// Remote settings with the agent reading `log`, recording off.
fn agent_settings(addr: SocketAddr, log: &Path) -> Result<Settings> {
    Ok(Settings {
        games: BTreeMap::from([(Game::Dow4, log.to_owned())]),
        recording: false,
        ..settings(remote(&format!("http://{addr}"))?)
    })
}

#[tokio::test]
async fn the_window_keeps_its_server_while_the_settings_apply() -> Result<()> {
    let desk = desk()?;
    let logs = tempfile::tempdir()?;
    std::fs::write(logs.path().join("Player.log"), ENDED_MATCH)?;
    let (gate, open) = watch::channel(false);
    let arrived = Arc::new(Notify::new());
    let addr = full_server(open, Arc::clone(&arrived)).await?;
    let first = agent_settings(addr, &logs.path().join("Player.log"))?;
    desk.save(&first, None).await?;
    tokio::time::timeout(Duration::from_secs(10), arrived.notified()).await?;

    let second = Settings { games: BTreeMap::from([(Game::Dow4, logs.path().join("Other.log"))]), ..first };
    let app = Arc::clone(&desk.app);
    let applying = tokio::spawn(async move { app.save(SaveSettings { settings: second, token: None }).await });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!applying.is_finished());
    let during = desk.call(get("/api/v1/matches")).await;
    assert_eq!((during.status(), String::from_utf8_lossy(during.body())), (StatusCode::OK, "ok".into()));

    gate.send_replace(true);
    tokio::time::timeout(Duration::from_secs(10), applying).await???;
    desk.app.stop().await;
    Ok(())
}

#[tokio::test]
async fn the_reason_of_a_failure_reaches_the_window() -> Result<()> {
    let desk = desk()?;
    let logs = tempfile::tempdir()?;
    std::fs::write(logs.path().join("Player.log"), ENDED_MATCH)?;
    let (_gate, open) = watch::channel(true);
    let addr = full_server(open, Arc::new(Notify::new())).await?;
    desk.save(&agent_settings(addr, &logs.path().join("Player.log"))?, None).await?;

    let mut state = serde_json::Value::Null;
    for _ in 0..50 {
        state = body_json(&desk.call(get("/desktop/state")).await)?;
        if state["failures"] != serde_json::json!([]) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(
        state["failures"],
        serde_json::json!([{ "part": "log_upload", "error": "server answered 503 Service Unavailable: disk full" }])
    );
    assert_eq!(state["error"], serde_json::Value::Null);
    desk.app.stop().await;
    Ok(())
}

const IDLE: Activity = Activity {
    game_running: false,
    match_live: false,
    logs_unsent: 0,
    recording: false,
    recordings_queued: 0,
    failures: Vec::new(),
};

#[test]
fn the_tray_shows_the_agent_state() {
    let with = |activity| TrayState::of(&Report { activity: Some(activity), error: None });
    assert_eq!(TrayState::of(&Report::default()), TrayState::Idle);
    assert_eq!(with(IDLE), TrayState::Idle);
    assert_eq!(with(Activity { game_running: true, match_live: true, recording: true, ..IDLE }), TrayState::Recording);
    assert_eq!(with(Activity { logs_unsent: 1, ..IDLE }), TrayState::Uploading);
    assert_eq!(with(Activity { recordings_queued: 1, ..IDLE }), TrayState::Uploading);
    assert_eq!(with(Activity { game_running: true, recordings_queued: 1, ..IDLE }), TrayState::Idle);
    let failures = vec![Failure { part: FailingPart::Recorder, error: "recording lost".into() }];
    assert_eq!(with(Activity { recording: true, failures, ..IDLE }), TrayState::Error);
    assert_eq!(TrayState::of(&Report { activity: Some(IDLE), error: Some("port taken".into()) }), TrayState::Error);
}

#[test]
fn the_tray_icon_gets_a_dot_except_when_idle() {
    let size = 32;
    let blank = vec![0u8; (size * size * 4) as usize];
    assert_eq!(tray::with_dot(&blank, size, TrayState::Idle), blank);
    let recording = tray::with_dot(&blank, size, TrayState::Recording);
    let pixel = |icon: &[u8], x: u32, y: u32| icon[((y * size + x) * 4) as usize..][..4].to_vec();
    assert_eq!(pixel(&recording, 23, 23), [0xef, 0x44, 0x44, 0xff]);
    assert_eq!(pixel(&recording, 2, 2), [0, 0, 0, 0]);
}

/// A minimal MP4 of `length_s`: an `ftyp`, then a `moov` holding only its `mvhd`.
fn mp4(path: &Path, length_s: u32, ended: std::time::SystemTime) -> Result<()> {
    let sized = |kind: &[u8; 4], payload: &[u8]| {
        let mut b = u32::try_from(payload.len() + 8).unwrap_or(0).to_be_bytes().to_vec();
        b.extend_from_slice(kind);
        b.extend_from_slice(payload);
        b
    };
    let mut mvhd = vec![0; 12];
    mvhd.extend(1u32.to_be_bytes());
    mvhd.extend(length_s.to_be_bytes());
    let mut bytes = sized(b"ftyp", b"isom");
    bytes.extend(sized(b"moov", &sized(b"mvhd", &mvhd)));
    std::fs::write(path, bytes)?;
    std::fs::File::options().write(true).open(path)?.set_modified(ended)?;
    Ok(())
}

#[tokio::test]
async fn attach_queues_the_video_with_its_offset_and_clears_the_suggestion() -> Result<()> {
    let desk = desk()?;
    let data = desk._dir.path().join("data");
    let recovery = agent::Recovery::open(&desktop::services::recovery_dir(&data))?;
    let miss = agent::PickupMiss { match_id: "A".into(), gallery: "D:/elsewhere".into(), at: 1_797_000_000 };
    recovery.record_miss(&miss)?;
    let video = desk._dir.path().join("match.mp4");
    let suggestion = agent::Suggestion { game: studio::Game::Dow4, match_id: "A".into(), file: video.clone() };
    recovery.suggest(&suggestion)?;
    let state = body_json(&desk.call(get("/desktop/state")).await)?;
    assert_eq!(
        state["pickup_miss"],
        serde_json::json!({ "match_id": "A", "gallery": "D:/elsewhere", "at": 1_797_000_000 })
    );
    assert_eq!(state["suggestions"][0]["match_id"], "A");

    let start = agent::local_time("2026-12-14T19:44:00").ok_or("no local time")?;
    mp4(&video, 640, start + Duration::from_secs(620))?;
    let attach = |file: &Path| serde_json::json!({ "game": "dow4", "match_id": "A", "started_at": "2026-12-14T19:44:00", "file": file, "replace": false });
    let response = desk.call(json("POST", "/desktop/attach", &attach(&video))).await;
    assert_eq!(response.status(), StatusCode::OK, "{}", String::from_utf8_lossy(response.body()));
    let jobs = agent::Queue::open(&desktop::services::queue_dir(&data))?.jobs()?;
    let queued: Vec<_> = jobs.iter().map(|j| (j.match_id.as_str(), j.match_start_offset_s, j.origin)).collect();
    assert_eq!(queued, [("A", Some(20.0), agent::Origin::Picked { replace: false })]);
    let state = body_json(&desk.call(get("/desktop/state")).await)?;
    assert_eq!(state["suggestions"], serde_json::json!([]));

    let text = desk._dir.path().join("notes.mp4");
    std::fs::write(&text, "not a video")?;
    let response = desk.call(json("POST", "/desktop/attach", &attach(&text))).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    Ok(())
}

#[tokio::test]
async fn the_uploads_page_lists_pauses_and_removes_jobs_and_keeps_the_video() -> Result<()> {
    let desk = desk()?;
    let data = desk._dir.path().join("data");
    let video = desk._dir.path().join("match.mp4");
    std::fs::write(&video, "a recording")?;
    let queue = agent::Queue::open(&desktop::services::queue_dir(&data))?;
    let job = queue.push(studio::Game::Dow4, "A", &video, None, agent::Origin::Recorder)?;
    let path = format!("/desktop/uploads/{}", job.id());

    let uploads = body_json(&desk.call(get("/desktop/uploads")).await)?;
    assert_eq!(
        uploads,
        serde_json::json!({ "paused": false, "jobs": [{
            "id": job.id().to_string(), "game": "dow4", "match_id": "A", "file": video, "size": 11, "sent": null,
            "state": { "state": "queued" },
        }]})
    );
    let paused =
        body_json(&desk.call(json("PUT", "/desktop/uploads/paused", &serde_json::json!({ "paused": true }))).await)?;
    assert_eq!(
        (&paused["paused"], &paused["jobs"][0]["state"]),
        (&serde_json::json!(true), &serde_json::json!({ "state": "paused" }))
    );
    assert!(queue.paused());

    let retry = desk.call(json("POST", &format!("{path}/retry"), &serde_json::json!({}))).await;
    assert_eq!(retry.status(), StatusCode::NOT_FOUND);
    let remove = http::Request::builder().method("DELETE").uri(&path).body(Vec::new())?;
    let removed = desk.call(remove).await;
    assert_eq!(body_json(&removed)?["jobs"], serde_json::json!([]));
    assert!(video.exists());
    let again = http::Request::builder().method("DELETE").uri(&path).body(Vec::new())?;
    assert_eq!(desk.call(again).await.status(), StatusCode::NOT_FOUND);

    let preferences =
        serde_json::json!({ "language": "fr", "minimap": { "left": 0, "top": 60, "width": 30, "height": 40 } });
    let language = desk.call(json("PUT", "/desktop/language", &preferences)).await;
    assert_eq!(language.status(), StatusCode::NO_CONTENT);
    assert_eq!(desk.app.language(), studio::Language::Fr);
    Ok(())
}
