//! Synthetic `Player.log` lines in the format of `crates/dow4/tests`, no real player data. Real fixtures: issue #1.
//! The videos are minimal MP4 files: an `ftyp`, an `mdat` of filler and a `moov` holding only its `mvhd`.
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use agent::{
    Agent, CancellationToken, Client, GameProfile, GameWatch, Origin, PickupMiss, Queue, Recorder, RecorderError,
    Recovery, Suggestion, UploadOutcome, VideoError, VideoSpan, local_time,
};
use server::{AppState, router};
use store::Store;
use studio::Game;
use tokio::net::TcpListener;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn ev(name: &str, json: &str) -> String {
    format!("[Telemetry] Telemetry Event sent: {name}\n{json}\n")
}

/// Match `A`, started at 19:44:00 local time.
fn started_a() -> String {
    ev(
        "multiplayer_game_started",
        r#"{"GameSessionId":"A","Timestamp":"12/14/2026 19:44:00","Players":[{"UserId":"me","IsAi":false},{"UserId":"foe","IsAi":false}]}"#,
    )
}

/// Ends match `A` after 600 s.
fn result_a() -> String {
    ev("match_result", r#"{"GameSessionId":"A","player_match_outcome":"Win","MissionGameTime":600}"#)
}

fn match_start() -> Result<SystemTime> {
    Ok(local_time("2026-12-14T19:44:00").ok_or("no local time")?)
}

fn mp4_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut b = u32::try_from(payload.len() + 8).unwrap_or(0).to_be_bytes().to_vec();
    b.extend_from_slice(kind);
    b.extend_from_slice(payload);
    b
}

/// An MP4 of `length_ms`, last written at `ended`. `version` is the one of its `mvhd`. `filler` makes files
/// with the same length differ.
fn mp4(path: &Path, length_ms: u64, ended: SystemTime, version: u8, filler: u8) -> Result<PathBuf> {
    let mut mvhd = vec![version, 0, 0, 0];
    if version == 1 {
        mvhd.extend([0; 16]);
        mvhd.extend(1000u32.to_be_bytes());
        mvhd.extend(length_ms.to_be_bytes());
    } else {
        mvhd.extend([0; 8]);
        mvhd.extend(1000u32.to_be_bytes());
        mvhd.extend(u32::try_from(length_ms)?.to_be_bytes());
    }
    mvhd.extend([0; 80]);
    let mut bytes = mp4_box(b"ftyp", b"isom\0\0\x02\0isomiso2mp41");
    bytes.extend(mp4_box(b"mdat", &vec![filler; 4096]));
    bytes.extend(mp4_box(b"moov", &mp4_box(b"mvhd", &mvhd)));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, bytes)?;
    std::fs::File::options().write(true).open(path)?.set_modified(ended)?;
    Ok(path.to_owned())
}

fn secs(s: f64) -> Duration {
    Duration::from_secs_f64(s)
}

#[test]
fn a_video_spans_its_length_up_to_its_last_write() -> Result {
    let dir = tempfile::tempdir()?;
    let start = match_start()?;
    let ended = start + secs(1787.5);

    for version in [0, 1] {
        let file = mp4(&dir.path().join(format!("v{version}.mp4")), 1_800_000, ended, version, 0)?;
        let span = VideoSpan::read(&file)?;
        assert_eq!(span, VideoSpan { started: start - secs(12.5), ended });
        assert_eq!(span.match_start_offset_s(start), 12.5);
        assert_eq!(span.match_start_offset_s(start - secs(20.0)), -7.5);
    }
    Ok(())
}

#[test]
fn a_file_that_is_not_an_mp4_has_no_span() -> Result {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("notes.mp4");
    std::fs::write(&file, b"not a video")?;
    assert!(matches!(VideoSpan::read(&file), Err(VideoError::NoDuration { .. })));
    assert_eq!(local_time("12/14/2026 19:44:00"), None);
    Ok(())
}

struct Closed;

impl GameWatch for Closed {
    fn game_running(&mut self) -> bool {
        false
    }
}

async fn server(dir: &Path) -> Result<SocketAddr> {
    let mut store = Store::open(dir)?;
    store.ingest_log(Game::Dow4, format!("{}{}", started_a(), result_a()).as_bytes())?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = router(AppState::new(store, Some("t".into()))?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(addr)
}

/// `(sha256, match_start_offset_s)` of each video of match `A`.
fn videos_of_a(server_dir: &Path) -> Result<Vec<(String, f64)>> {
    let store = Store::open(server_dir)?;
    let media = store.get_match(Game::Dow4, "A")?.map(|m| m.media).unwrap_or_default();
    Ok(media.into_iter().map(|m| (m.sha256.to_string(), m.match_start_offset_s)).collect())
}

#[tokio::test]
async fn a_picked_video_uploads_through_the_queue_once_and_stays_on_disk() -> Result {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
    let queue = Queue::open(&pc.path().join("queue"))?;
    let start = match_start()?;

    let first = mp4(&pc.path().join("Videos/first.mp4"), 640_000, start + secs(627.5), 0, 1)?;
    let offset = VideoSpan::read(&first)?.match_start_offset_s(start);
    let job = queue.push(Game::Dow4, "A", &first, Some(offset), Origin::Picked { replace: false })?;
    assert_eq!(queue.upload_all(&client, &mut Closed, &CancellationToken::new()).await?, UploadOutcome::Drained);
    assert_eq!(videos_of_a(server_dir.path())?, [(job.sha256.to_string(), 12.5)]);
    assert!(first.exists());

    let second = mp4(&pc.path().join("Videos/second.mp4"), 640_000, start + secs(630.0), 0, 2)?;
    queue.push(Game::Dow4, "A", &second, Some(10.0), Origin::Picked { replace: false })?;
    assert_eq!(queue.upload_all(&client, &mut Closed, &CancellationToken::new()).await?, UploadOutcome::Drained);
    assert_eq!(queue.jobs()?.len(), 0);
    assert_eq!(videos_of_a(server_dir.path())?, [(job.sha256.to_string(), 12.5)]);

    let replacing = queue.push(Game::Dow4, "A", &second, Some(10.0), Origin::Picked { replace: true })?;
    assert_eq!(queue.upload_all(&client, &mut Closed, &CancellationToken::new()).await?, UploadOutcome::Drained);
    assert_eq!(videos_of_a(server_dir.path())?, [(replacing.sha256.to_string(), 10.0)]);
    assert!(second.exists());
    Ok(())
}

#[tokio::test]
async fn one_video_picked_for_two_matches_gives_each_its_own_offset() -> Result {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
    let started_b = started_a().replace(r#""A""#, r#""B""#).replace("19:44:00", "19:56:00");
    client.upload_log(Game::Dow4, (started_a() + &result_a() + &started_b).into_bytes()).await?;
    let queue = Queue::open(&pc.path().join("queue"))?;
    let start = match_start()?;

    let session = mp4(&pc.path().join("Videos/session.mp4"), 1_500_000, start + secs(1490.0), 0, 1)?;
    let span = VideoSpan::read(&session)?;
    for (id, at) in [("A", start), ("B", start + secs(720.0))] {
        queue.push(Game::Dow4, id, &session, Some(span.match_start_offset_s(at)), Origin::Picked { replace: false })?;
    }
    assert_eq!(queue.jobs()?.len(), 2);
    assert_eq!(queue.upload_all(&client, &mut Closed, &CancellationToken::new()).await?, UploadOutcome::Drained);

    let store = Store::open(server_dir.path())?;
    let offsets = ["A", "B"].map(|id| {
        store.get_match(Game::Dow4, id).ok().flatten().map(|m| m.media.iter().map(|v| v.match_start_offset_s).collect())
    });
    assert_eq!(offsets, [Some(vec![10.0]), Some(vec![730.0])]);
    assert!(session.exists());
    Ok(())
}

/// Stops like NVIDIA App when its gallery is not where the agent looks.
struct LostRecorder {
    gallery: PathBuf,
}

impl Recorder for LostRecorder {
    async fn start(&mut self) -> std::result::Result<(), RecorderError> {
        Ok(())
    }

    async fn stop(&mut self) -> std::result::Result<PathBuf, RecorderError> {
        Err(RecorderError::NoFile { gallery: self.gallery.clone(), waited: Duration::from_secs(120) })
    }
}

#[derive(Clone)]
struct FakeGame(Arc<AtomicBool>);

impl GameWatch for FakeGame {
    fn game_running(&mut self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

#[tokio::test]
async fn a_lost_recording_is_noted_and_a_covering_video_in_a_subfolder_is_suggested() -> Result {
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
    let start = match_start()?;
    let videos = pc.path().join("Videos");
    mp4(&videos.join("Other game/old.mp4"), 600_000, start - secs(60.0), 0, 1)?;
    mp4(&videos.join("Too short/clip.mp4"), 60_000, start + secs(120.0), 0, 2)?;
    let covering = mp4(&videos.join("NVIDIA/DawnOfWar4/match.mp4"), 605_000, start + secs(606.0), 0, 3)?;
    mp4(&videos.join("a/b/c/too deep/exact.mp4"), 600_000, start + secs(600.0), 0, 4)?;

    let log = pc.path().join("Player.log");
    std::fs::write(&log, "Unity boot\n")?;
    let recovery = Recovery::open(&pc.path().join("recovery"))?;
    let game = FakeGame(Arc::new(AtomicBool::new(true)));
    let mut agent = Agent::new(
        GameProfile::of(Game::Dow4),
        log.clone(),
        client,
        Queue::open(&pc.path().join("queue"))?,
        Some(LostRecorder { gallery: "D:/elsewhere".into() }),
        game.clone(),
    )
    .with_recovery(recovery.clone(), vec![videos]);
    std::fs::write(&log, format!("Unity boot\n{}", started_a()))?;
    agent.tick().await;
    std::fs::write(&log, format!("Unity boot\n{}{}", started_a(), result_a()))?;
    agent.tick().await;
    game.0.store(false, Ordering::SeqCst);
    agent.tick().await;

    let miss = recovery.last_miss()?.ok_or("no miss noted")?;
    assert_eq!((miss.match_id.as_str(), miss.gallery.as_path()), ("A", Path::new("D:/elsewhere")));
    assert_eq!(recovery.suggestions()?, [Suggestion { game: Game::Dow4, match_id: "A".into(), file: covering }]);
    assert_eq!(videos_of_a(server_dir.path())?, []);
    assert_eq!(Queue::open(&pc.path().join("queue"))?.jobs()?.len(), 0);

    recovery.dismiss("A")?;
    assert_eq!(recovery.suggestions()?, []);
    assert!(matches!(recovery.last_miss()?, Some(PickupMiss { .. })));
    Ok(())
}
