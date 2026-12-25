//! Synthetic `Player.log` lines in the format of `crates/dow4/tests`, no real player data. Real fixtures: issue #1.
use std::net::SocketAddr;
use std::path::Path;
use std::process::{Child, Command, Output};
use std::time::{Duration, Instant};

use server::{AppState, router};
use store::Store;
use studio::Game;
use tokio::net::TcpListener;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const BIN: &str = env!("CARGO_BIN_EXE_replay-studio");

fn pvp_match(sid: &str) -> String {
    format!(
        "[Telemetry] Telemetry Event sent: multiplayer_game_started\n{{\"GameSessionId\":\"{sid}\",\"Players\":[{{\"UserId\":\"me\",\"IsAi\":false}},{{\"UserId\":\"foe\",\"IsAi\":false}}]}}\n\
         [Telemetry] Telemetry Event sent: match_result\n{{\"GameSessionId\":\"{sid}\",\"player_match_outcome\":\"Win\"}}\n"
    )
}

async fn server(dir: &Path) -> Result<SocketAddr> {
    let store = Store::open(dir)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = router(AppState::new(store, Some("t".into()))?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(addr)
}

async fn replay_studio(args: Vec<String>) -> Result<Output> {
    let run = move || {
        Command::new(BIN).args(args).env("REPLAY_STUDIO_TOKEN", "t").env("REPLAY_STUDIO_AUTO_UPDATE", "0").output()
    };
    Ok(tokio::task::spawn_blocking(run).await??)
}

#[tokio::test(flavor = "multi_thread")]
async fn send_uploads_a_log() {
    let server_dir = tempfile::tempdir().unwrap();
    let pc = tempfile::tempdir().unwrap();
    let url = format!("http://{}", server(server_dir.path()).await.unwrap());
    let log = pc.path().join("Player.log");
    std::fs::write(&log, pvp_match("A")).unwrap();

    let out =
        replay_studio(vec!["send".into(), log.display().to_string(), "--server".into(), url.clone()]).await.unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "1 match(es): A\n");
    assert!(Store::open(server_dir.path()).unwrap().get_match(Game::Dow4, "A").unwrap().is_some());

    let wrong = replay_studio(vec![
        "send".into(),
        log.display().to_string(),
        "--server".into(),
        url,
        "--token".into(),
        "wrong".into(),
    ])
    .await
    .unwrap();
    assert!(!wrong.status.success());
}

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn wait_for_ok(url: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if reqwest::get(url).await.is_ok_and(|res| res.status().is_success()) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    false
}

#[tokio::test(flavor = "multi_thread")]
async fn run_serves_and_ingests_the_watched_log() {
    let pc = tempfile::tempdir().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let log = pc.path().join("Player.log");
    std::fs::write(&log, "Unity boot\n").unwrap();
    let _app = KillOnDrop(
        Command::new(BIN)
            .args(["run", "--no-record", "--no-auto-update", "--listen", &format!("127.0.0.1:{port}")])
            .arg("--data-dir")
            .arg(pc.path().join("data"))
            .arg("--log")
            .arg(&log)
            .env_remove("REPLAY_STUDIO_TOKEN")
            .spawn()
            .unwrap(),
    );
    let base = format!("http://127.0.0.1:{port}");
    assert!(wait_for_ok(&format!("{base}/healthz")).await);

    std::fs::write(&log, format!("Unity boot\n{}", pvp_match("A"))).unwrap();
    assert!(wait_for_ok(&format!("{base}/api/v1/matches/dow4/A")).await);
    assert!(pc.path().join("data/logs").read_dir().unwrap().next().is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn version_comes_from_cargo() {
    let out = replay_studio(vec!["--version".into()]).await.unwrap();
    let expected = format!("replay-studio {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
}

#[test]
fn reset_password_prints_a_new_password_once() {
    let dir = tempfile::tempdir().unwrap();
    Store::open(dir.path()).unwrap().create_first_account("Admin", "$argon2id$old", store::Role::Admin).unwrap();
    let reset =
        |user: &str| Command::new(BIN).arg("reset-password").arg("--data-dir").arg(dir.path()).arg(user).output();

    let out = reset("admin").unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let password = stdout.lines().next().and_then(|l| l.strip_prefix("New password for admin: ")).unwrap();
    assert_eq!(password.len(), 24);
    let account = Store::open(dir.path()).unwrap().credentials("admin").unwrap().unwrap();
    assert!(account.password_hash.starts_with("$argon2id$"));
    assert_ne!(account.password_hash, "$argon2id$old");

    let unknown = reset("nobody").unwrap();
    assert!(!unknown.status.success());
    assert_eq!(String::from_utf8_lossy(&unknown.stderr), "no account `nobody`\n");
}

#[test]
fn update_refuses_a_malformed_release_repository() {
    let out = Command::new(BIN).arg("update").env("REPLAY_STUDIO_UPDATE_REPO", "not-a-repo").output().unwrap();
    assert!(!out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "REPLAY_STUDIO_UPDATE_REPO: \"not-a-repo\" is not an owner/repo GitHub repository\n"
    );
}

#[test]
fn import_lol_sends_the_riot_key_only_to_riot() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().to_str().unwrap();
    let run = |args: &[&str]| {
        Command::new(BIN)
            .args(["import-lol", "--riot-id", "Saussette#UWU", "--data-dir", data])
            .args(args)
            .env("RIOT_API_KEY", "RGAPI-test")
            .output()
            .unwrap()
    };

    let host = run(&["--region", "attacker.example/x?"]);
    assert!(!host.status.success());
    assert!(String::from_utf8_lossy(&host.stderr).contains("invalid value 'attacker.example/x?' for '--region"));

    let flag = run(&["--api-key", "RGAPI-on-the-command-line"]);
    assert!(!flag.status.success());
    assert!(String::from_utf8_lossy(&flag.stderr).contains("unexpected argument '--api-key'"));
}

#[test]
fn import_lol_asks_for_the_key_in_the_environment() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(BIN)
        .args(["import-lol", "--riot-id", "Saussette#UWU", "--data-dir", dir.path().to_str().unwrap()])
        .env_remove("RIOT_API_KEY")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "set RIOT_API_KEY to your Riot API key\n");
}
