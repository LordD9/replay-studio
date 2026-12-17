use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use agent::{Client, GameWatch, Origin, Queue, UploadOutcome};
use server::{AppState, router};
use store::Store;
use studio::Game;
use tokio::net::TcpListener;

/// Reports the game as running from the given call on.
struct GameStartsAt {
    calls: u32,
    at: Option<u32>,
}

impl GameWatch for GameStartsAt {
    fn game_running(&mut self) -> bool {
        self.calls += 1;
        self.at.is_some_and(|at| self.calls >= at)
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn server(dir: &Path) -> Result<SocketAddr> {
    let store = Store::open(dir)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = router(AppState::new(store, Some("t".into()))?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(addr)
}

fn recording(dir: &Path, bytes: usize) -> Result<PathBuf> {
    let path = dir.join("match.mp4");
    let data: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
    std::fs::write(&path, data)?;
    Ok(path)
}

#[tokio::test]
async fn pauses_for_the_game_then_resumes_and_cleans_up() {
    let server_dir = tempfile::tempdir().unwrap();
    let pc = tempfile::tempdir().unwrap();
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await.unwrap()), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue")).unwrap();
    let file = recording(pc.path(), 20 * 1024 * 1024 + 7).unwrap();
    let original = std::fs::read(&file).unwrap();
    let job = queue.push(Game::Dow4, "A", &file, None, Origin::Recorder).unwrap();
    assert_eq!(queue.push(Game::Dow4, "A", &file, None, Origin::Recorder).unwrap(), job);
    assert_eq!(queue.jobs().unwrap().len(), 1);

    let mut game_starts = GameStartsAt { calls: 0, at: Some(3) };
    assert_eq!(queue.upload_all(&client, &mut game_starts).await.unwrap(), UploadOutcome::PausedForGame);
    assert_eq!(queue.jobs().unwrap(), std::slice::from_ref(&job));
    assert!(file.exists());
    let partial = Store::open(server_dir.path()).unwrap().media_status(&job.sha256).unwrap().unwrap();
    assert_eq!((partial.offset, partial.complete), (8 * 1024 * 1024, false));

    let reopened = Queue::open(&pc.path().join("queue")).unwrap();
    let mut idle = GameStartsAt { calls: 0, at: None };
    assert_eq!(reopened.upload_all(&client, &mut idle).await.unwrap(), UploadOutcome::Drained);
    assert!(reopened.jobs().unwrap().is_empty());
    assert!(!file.exists());

    let store = Store::open(server_dir.path()).unwrap();
    assert!(store.media_status(&job.sha256).unwrap().unwrap().complete);
    assert_eq!(std::fs::read(store.media_path(Game::Dow4, &job.sha256)).unwrap(), original);
}

#[tokio::test]
async fn never_starts_while_the_game_runs() {
    let server_dir = tempfile::tempdir().unwrap();
    let pc = tempfile::tempdir().unwrap();
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await.unwrap()), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue")).unwrap();
    let job = queue.push(Game::Dow4, "A", &recording(pc.path(), 10).unwrap(), None, Origin::Recorder).unwrap();

    let mut running = GameStartsAt { calls: 0, at: Some(1) };
    assert_eq!(queue.upload_all(&client, &mut running).await.unwrap(), UploadOutcome::PausedForGame);
    assert!(Store::open(server_dir.path()).unwrap().media_status(&job.sha256).unwrap().is_none());
}

#[tokio::test]
async fn uploads_a_log_with_the_token() {
    let server_dir = tempfile::tempdir().unwrap();
    let base = format!("http://{}", server(server_dir.path()).await.unwrap());
    let log = b"x Telemetry Event sent: multiplayer_won\n{\"GameSessionId\":\"Z\",\"MissionGameTime\":42}\n".to_vec();

    let ingested = Client::new(&base, Some("t".into())).upload_log(Game::Dow4, log.clone()).await.unwrap();
    assert_eq!(ingested.match_ids, ["Z"]);
    assert!(Client::new(&base, None).upload_log(Game::Dow4, log).await.is_err());
}
