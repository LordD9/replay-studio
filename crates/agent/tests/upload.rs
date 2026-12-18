use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agent::{CancellationToken, Client, GameWatch, Origin, Queue, UploadOutcome, UploadState};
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
    assert_eq!(
        queue.upload_all(&client, &mut game_starts, &CancellationToken::new()).await.unwrap(),
        UploadOutcome::PausedForGame
    );
    assert_eq!(queue.jobs().unwrap(), std::slice::from_ref(&job));
    assert!(file.exists());
    let partial = Store::open(server_dir.path()).unwrap().media_status(&job.sha256).unwrap().unwrap();
    assert_eq!((partial.offset, partial.complete), (8 * 1024 * 1024, false));

    let reopened = Queue::open(&pc.path().join("queue")).unwrap();
    let mut idle = GameStartsAt { calls: 0, at: None };
    assert_eq!(
        reopened.upload_all(&client, &mut idle, &CancellationToken::new()).await.unwrap(),
        UploadOutcome::Drained
    );
    assert!(reopened.jobs().unwrap().is_empty());
    assert!(!file.exists());

    let store = Store::open(server_dir.path()).unwrap();
    assert!(store.media_status(&job.sha256).unwrap().unwrap().complete);
    assert_eq!(std::fs::read(store.media_path(Game::Dow4, &job.sha256)).unwrap(), original);
}

type Offsets = Arc<Mutex<Vec<u64>>>;

/// A real server that notes the `upload-offset` of each chunk it stores, then cancels `stop`.
async fn stopping_server(dir: &Path, stop: CancellationToken) -> Result<(SocketAddr, Offsets)> {
    let store = Store::open(dir)?;
    let offsets = Offsets::default();
    let seen = Arc::clone(&offsets);
    let app = router(AppState::new(store, Some("t".into()))?).layer(axum::middleware::from_fn(
        move |request: axum::extract::Request, next: axum::middleware::Next| {
            let (seen, stop) = (Arc::clone(&seen), stop.clone());
            async move {
                let offset = request.headers().get("upload-offset").and_then(|v| v.to_str().ok()?.parse().ok());
                let response = next.run(request).await;
                if let Some(offset) = offset {
                    seen.lock().map(|mut seen| seen.push(offset)).ok();
                    stop.cancel();
                }
                response
            }
        },
    ));
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok((addr, offsets))
}

#[tokio::test]
async fn a_stop_gives_way_after_the_chunk_in_flight_and_the_next_start_resumes_there() -> Result<()> {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let stop = CancellationToken::new();
    let (addr, offsets) = stopping_server(server_dir.path(), stop.clone()).await?;
    let client = Client::new(&format!("http://{addr}"), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue"))?;
    let job = queue.push(Game::Dow4, "A", &recording(pc.path(), 2 * 8 * 1024 * 1024 + 7)?, None, Origin::Recorder)?;
    let mut idle = GameStartsAt { calls: 0, at: None };

    assert_eq!(queue.upload_all(&client, &mut idle, &stop).await?, UploadOutcome::Stopped);
    assert_eq!(*offsets.lock().map_err(|e| e.to_string())?, [0]);
    let partial = Store::open(server_dir.path())?.media_status(&job.sha256)?.ok_or("no upload on the server")?;
    assert_eq!((partial.offset, partial.complete), (8 * 1024 * 1024, false));
    assert_eq!(queue.jobs()?, std::slice::from_ref(&job));

    assert_eq!(queue.upload_all(&client, &mut idle, &CancellationToken::new()).await?, UploadOutcome::Drained);
    assert_eq!(*offsets.lock().map_err(|e| e.to_string())?, [0, 8 * 1024 * 1024, 16 * 1024 * 1024]);
    assert!(Store::open(server_dir.path())?.media_status(&job.sha256)?.is_some_and(|m| m.complete));
    Ok(())
}

#[tokio::test]
async fn never_starts_while_the_game_runs() {
    let server_dir = tempfile::tempdir().unwrap();
    let pc = tempfile::tempdir().unwrap();
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await.unwrap()), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue")).unwrap();
    let job = queue.push(Game::Dow4, "A", &recording(pc.path(), 10).unwrap(), None, Origin::Recorder).unwrap();

    let mut running = GameStartsAt { calls: 0, at: Some(1) };
    assert_eq!(
        queue.upload_all(&client, &mut running, &CancellationToken::new()).await.unwrap(),
        UploadOutcome::PausedForGame
    );
    assert!(Store::open(server_dir.path()).unwrap().media_status(&job.sha256).unwrap().is_none());
}

/// Pauses `queue` at the given call, as the window's button would. The game never runs.
struct PausesAt {
    queue: Queue,
    calls: u32,
    at: u32,
}

impl GameWatch for PausesAt {
    fn game_running(&mut self) -> bool {
        self.calls += 1;
        if self.calls == self.at {
            self.queue.set_paused(true).ok();
        }
        false
    }
}

#[tokio::test]
async fn a_pause_gives_way_after_the_chunk_in_flight_and_lasts_until_resumed() -> Result<()> {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue"))?;
    let job = queue.push(Game::Dow4, "A", &recording(pc.path(), 20 * 1024 * 1024)?, None, Origin::Recorder)?;
    let mut pauses = PausesAt { queue: Queue::open(&pc.path().join("queue"))?, calls: 0, at: 3 };

    assert_eq!(queue.upload_all(&client, &mut pauses, &CancellationToken::new()).await?, UploadOutcome::Paused);
    let uploads = queue.monitor().snapshot(queue.jobs()?, queue.paused(), false);
    assert_eq!((uploads.jobs[0].sent, &uploads.jobs[0].state), (Some(8 * 1024 * 1024), &UploadState::Paused));

    let reopened = Queue::open(&pc.path().join("queue"))?;
    assert!(reopened.paused());
    let mut idle = GameStartsAt { calls: 0, at: None };
    assert_eq!(reopened.upload_all(&client, &mut idle, &CancellationToken::new()).await?, UploadOutcome::Paused);
    reopened.set_paused(false)?;
    assert_eq!(reopened.upload_all(&client, &mut idle, &CancellationToken::new()).await?, UploadOutcome::Drained);
    let done = reopened.monitor().snapshot(reopened.jobs()?, false, false);
    assert_eq!(done.jobs.iter().map(|j| (&j.id, &j.state)).collect::<Vec<_>>(), [(&job.id(), &UploadState::Done)]);
    Ok(())
}

#[tokio::test]
async fn removing_a_job_keeps_its_video() -> Result<()> {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue"))?;
    let file = recording(pc.path(), 10)?;
    let job = queue.push(Game::Dow4, "A", &file, None, Origin::Recorder)?;

    assert!(queue.remove(&job.id())?);
    assert!(!queue.remove(&job.id())?);
    assert_eq!(queue.jobs()?, []);
    let mut idle = GameStartsAt { calls: 0, at: None };
    assert_eq!(queue.upload_all(&client, &mut idle, &CancellationToken::new()).await?, UploadOutcome::Drained);
    assert!(file.exists());
    assert!(Store::open(server_dir.path())?.media_status(&job.sha256)?.is_none());
    Ok(())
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
