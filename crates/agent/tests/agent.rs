//! Synthetic `Player.log` lines in the format of `crates/dow4/tests`, no real player data. Real fixtures: issue #1.
use std::fs::OpenOptions;
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use agent::{Activity, Agent, Client, FailingPart, Failure, GameProfile, GameWatch, Queue, Recorder, RecorderError};
use server::{AppState, router};
use store::Store;
use studio::{Game, Outcome};
use tokio::net::TcpListener;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn ev(name: &str, json: &str) -> String {
    format!("[Telemetry] Telemetry Event sent: {name}\n{json}\n")
}

fn started(sid: &str, foe_is_ai: bool) -> String {
    ev(
        "multiplayer_game_started",
        &format!(
            r#"{{"GameSessionId":"{sid}","Timestamp":"12/14/2026 19:44:00","Players":[{{"UserId":"me","IsAi":false}},{{"UserId":"foe","IsAi":{foe_is_ai}}}]}}"#
        ),
    )
}

fn result(sid: &str, outcome: &str) -> String {
    ev(
        "match_result",
        &format!(r#"{{"GameSessionId":"{sid}","player_match_outcome":"{outcome}","MissionGameTime":600}}"#),
    )
}

#[derive(Clone, Default)]
struct Calls(Arc<Mutex<Vec<&'static str>>>);

impl Calls {
    fn get(&self) -> Vec<&'static str> {
        self.0.lock().map(|c| c.clone()).unwrap_or_default()
    }

    fn push(&self, call: &'static str) -> usize {
        self.0
            .lock()
            .map(|mut c| {
                c.push(call);
                c.len()
            })
            .unwrap_or_default()
    }
}

/// The video the fake recorder writes when `stop` is its `call`-th call. Unique per call, as real videos are.
fn video(call: usize) -> Vec<u8> {
    let mut bytes = vec![call as u8];
    bytes.extend((0..300_000).map(|i| (i % 251) as u8));
    bytes
}

/// Records its calls. `stop` writes a new file in `dir`.
struct FakeRecorder {
    calls: Calls,
    dir: PathBuf,
    start_fails: bool,
}

impl Recorder for FakeRecorder {
    async fn start(&mut self) -> std::result::Result<(), RecorderError> {
        self.calls.push("start");
        if self.start_fails {
            return Err(RecorderError::OverlayNotReady("off".into()));
        }
        Ok(())
    }

    async fn stop(&mut self) -> std::result::Result<PathBuf, RecorderError> {
        let call = self.calls.push("stop");
        let path = self.dir.join(format!("video-{call}.mp4"));
        match std::fs::write(&path, video(call)) {
            Ok(()) => Ok(path),
            Err(_) => Err(RecorderError::NoFile { gallery: self.dir.clone(), waited: Default::default() }),
        }
    }
}

#[derive(Clone)]
struct FakeGame(Arc<AtomicBool>);

impl FakeGame {
    fn set(&self, running: bool) {
        self.0.store(running, Ordering::SeqCst);
    }
}

impl GameWatch for FakeGame {
    fn game_running(&mut self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

struct Setup {
    server_dir: tempfile::TempDir,
    pc: tempfile::TempDir,
    calls: Calls,
    game: FakeGame,
    agent: Agent<FakeRecorder, FakeGame>,
}

impl Setup {
    async fn new(start_fails: bool) -> Result<Self> {
        let server_dir = tempfile::tempdir()?;
        let pc = tempfile::tempdir()?;
        let client = Client::new(&format!("http://{}", server(server_dir.path()).await?), Some("t".into()));
        let calls = Calls::default();
        let game = FakeGame(Arc::new(AtomicBool::new(true)));
        let recorder = FakeRecorder { calls: calls.clone(), dir: pc.path().to_owned(), start_fails };
        std::fs::write(pc.path().join("Player.log"), "Unity boot\n")?;
        let agent = Agent::new(
            GameProfile::of(Game::Dow4),
            pc.path().join("Player.log"),
            client,
            Queue::open(&pc.path().join("queue"))?,
            Some(recorder),
            game.clone(),
        );
        Ok(Self { server_dir, pc, calls, game, agent })
    }

    fn append(&self, text: &str) -> Result<()> {
        let mut f = OpenOptions::new().append(true).open(self.pc.path().join("Player.log"))?;
        Ok(f.write_all(text.as_bytes())?)
    }

    fn overwrite(&self, text: &str) -> Result<()> {
        Ok(std::fs::write(self.pc.path().join("Player.log"), text)?)
    }

    fn outcome(&self, id: &str) -> Result<Option<Outcome>> {
        let store = Store::open(self.server_dir.path())?;
        Ok(store.get_match(Game::Dow4, id)?.map(|m| m.summary.outcome))
    }

    fn videos(&self, id: &str) -> Result<Vec<Vec<u8>>> {
        let store = Store::open(self.server_dir.path())?;
        let media = store.get_match(Game::Dow4, id)?.map(|m| m.media).unwrap_or_default();
        Ok(media
            .iter()
            .map(|m| std::fs::read(store.media_path(Game::Dow4, &m.sha256)))
            .collect::<std::io::Result<_>>()?)
    }

    fn queued(&self) -> Result<usize> {
        Ok(Queue::open(&self.pc.path().join("queue"))?.jobs()?.len())
    }

    fn queued_ids(&self) -> Result<Vec<String>> {
        Ok(Queue::open(&self.pc.path().join("queue"))?.jobs()?.into_iter().map(|j| j.match_id).collect())
    }
}

async fn server(dir: &Path) -> Result<SocketAddr> {
    let store = Store::open(dir)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let app = router(AppState::new(store, Some("t".into()))?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(addr)
}

#[tokio::test]
async fn records_a_pvp_match_and_uploads_the_video_once_the_game_is_closed() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.agent.tick().await;
    assert!(s.calls.get().is_empty());

    s.append(&started("A", false))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);
    assert_eq!(s.outcome("A")?, None);

    s.append(&result("A", "Win"))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    assert_eq!(s.outcome("A")?, Some(Outcome::Win));
    assert_eq!(s.queued()?, 1);
    assert!(s.videos("A")?.is_empty());

    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    assert!(s.videos("A")?.is_empty());

    s.game.set(false);
    s.agent.tick().await;
    assert!(s.videos("A")? == [video(2)]);
    assert_eq!(s.queued()?, 0);
    assert!(!s.pc.path().join("video-2.mp4").exists());
    Ok(())
}

#[tokio::test]
async fn a_new_log_ends_the_unfinished_match_and_follows_the_next_one() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);

    s.overwrite(&format!("Unity relaunch after a crash\n{}", started("B", false)))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start"]);
    assert_eq!(s.outcome("A")?, Some(Outcome::Incomplete));

    s.append(&result("B", "Loss"))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start", "stop"]);
    assert_eq!(s.outcome("B")?, Some(Outcome::Loss));

    s.overwrite("Unity\n")?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start", "stop"]);

    s.game.set(false);
    s.agent.tick().await;
    assert!(s.videos("A")? == [video(2)]);
    assert!(s.videos("B")? == [video(4)]);
    Ok(())
}

#[tokio::test]
async fn a_match_that_never_ends_stops_its_recording_when_the_next_one_starts() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;
    s.append(&started("B", false))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start"]);

    s.append(&started("C", false))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start", "stop", "start"]);
    assert_eq!(s.outcome("B")?, Some(Outcome::Incomplete));

    s.append(&result("C", "Win"))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop", "start", "stop", "start", "stop"]);
    assert_eq!(s.queued_ids()?, ["A", "B", "C"]);

    s.game.set(false);
    s.agent.tick().await;
    assert!(s.videos("A")? == [video(2)]);
    assert!(s.videos("B")? == [video(4)]);
    assert!(s.videos("C")? == [video(6)]);
    assert_eq!(s.outcome("C")?, Some(Outcome::Win));
    Ok(())
}

#[tokio::test]
async fn a_match_over_before_it_was_seen_is_not_recorded_and_ends_the_live_one() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;
    s.append(&(started("B", false) + &result("B", "Loss")))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    assert_eq!(s.queued_ids()?, ["A"]);
    assert_eq!(s.outcome("B")?, Some(Outcome::Loss));
    Ok(())
}

#[tokio::test]
async fn the_game_closing_mid_match_stops_the_recording() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;

    s.game.set(false);
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    assert_eq!(s.outcome("A")?, Some(Outcome::Incomplete));
    assert!(s.videos("A")? == [video(2)]);

    s.game.set(true);
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    Ok(())
}

#[tokio::test]
async fn a_recorder_failure_still_uploads_the_log() -> Result<()> {
    let mut s = Setup::new(true).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;
    s.append(&result("A", "Win"))?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);
    assert_eq!(s.outcome("A")?, Some(Outcome::Win));
    assert_eq!(s.queued()?, 0);
    Ok(())
}

#[tokio::test]
async fn a_match_against_the_ai_is_not_recorded() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.append(&started("A", true))?;
    s.agent.tick().await;
    s.append(&result("A", "Win"))?;
    s.agent.tick().await;
    assert!(s.calls.get().is_empty());
    assert_eq!(s.outcome("A")?, None);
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

fn failure(part: FailingPart, error: &str) -> Vec<Failure> {
    vec![Failure { part, error: error.to_owned() }]
}

#[test]
fn two_agents_on_one_queue_show_one_activity() {
    let dow4 = Activity {
        game_running: true,
        match_live: true,
        logs_unsent: 1,
        recordings_queued: 3,
        failures: failure(FailingPart::Queue, "disk full"),
        ..IDLE
    };
    let wow =
        Activity { recording: true, logs_unsent: 2, recordings_queued: 3, failures: dow4.failures.clone(), ..IDLE };
    assert_eq!(
        Activity::merged([dow4, wow]),
        Activity {
            game_running: true,
            match_live: true,
            logs_unsent: 3,
            recording: true,
            recordings_queued: 3,
            failures: failure(FailingPart::Queue, "disk full"),
        }
    );
    assert_eq!(Activity::merged([]), IDLE);
}

#[tokio::test]
async fn a_wow_agent_on_its_logs_folder_starts_no_recording() -> Result<()> {
    let s = Setup::new(false).await?;
    let logs = s.pc.path().join("Logs");
    std::fs::create_dir(&logs)?;
    std::fs::write(logs.join("WoWCombatLog.txt"), started("A", false))?;
    let mut wow = Agent::new(
        GameProfile::of(Game::Wow),
        logs,
        Client::new("http://127.0.0.1:9", None),
        Queue::open(&s.pc.path().join("wow-queue"))?,
        Some(FakeRecorder { calls: s.calls.clone(), dir: s.pc.path().to_owned(), start_fails: false }),
        s.game.clone(),
    );
    wow.tick().await;
    assert!(s.calls.get().is_empty());
    assert_eq!(wow.activity(), Activity { game_running: true, ..IDLE });
    Ok(())
}

#[test]
fn only_an_idle_agent_may_be_replaced() {
    assert!(IDLE.idle());
    assert!(!Activity { game_running: true, ..IDLE }.idle());
    assert!(!Activity { match_live: true, ..IDLE }.idle());
    assert!(!Activity { logs_unsent: 1, ..IDLE }.idle());
    assert!(Activity { recordings_queued: 2, failures: failure(FailingPart::Queue, "disk full"), ..IDLE }.idle());
}

#[tokio::test]
async fn the_agent_is_busy_from_the_game_start_until_its_log_is_uploaded() -> Result<()> {
    let mut s = Setup::new(false).await?;
    s.agent.tick().await;
    assert_eq!(s.agent.activity(), Activity { game_running: true, ..IDLE });

    s.append(&started("A", false))?;
    s.agent.tick().await;
    assert_eq!(s.agent.activity(), Activity { game_running: true, match_live: true, recording: true, ..IDLE });

    s.append(&result("A", "Win"))?;
    s.agent.tick().await;
    assert_eq!(s.agent.activity(), Activity { game_running: true, recordings_queued: 1, ..IDLE });

    s.game.set(false);
    s.agent.tick().await;
    assert_eq!(s.agent.activity(), IDLE);
    Ok(())
}

#[tokio::test]
async fn a_recorder_that_does_not_start_shows_as_failing() -> Result<()> {
    let mut s = Setup::new(true).await?;
    s.append(&started("A", false))?;
    s.agent.tick().await;
    let failures = failure(FailingPart::Recorder, "recording did not start: NVIDIA overlay not ready: off");
    assert_eq!(s.agent.activity(), Activity { game_running: true, match_live: true, failures, ..IDLE });
    Ok(())
}

#[tokio::test]
async fn a_log_the_server_has_not_received_keeps_the_agent_busy() -> Result<()> {
    let pc = tempfile::tempdir()?;
    let log = pc.path().join("Player.log");
    std::fs::write(&log, started("A", false) + &result("A", "Win"))?;
    let mut agent = Agent::new(
        GameProfile::of(Game::Dow4),
        log,
        Client::new("http://127.0.0.1:1", None),
        Queue::open(&pc.path().join("queue"))?,
        None::<FakeRecorder>,
        FakeGame(Arc::new(AtomicBool::new(false))),
    );
    agent.tick().await;
    let failures =
        failure(FailingPart::LogUpload, "error sending request for url (http://127.0.0.1:1/api/v1/logs/dow4)");
    assert_eq!(agent.activity(), Activity { logs_unsent: 1, failures, ..IDLE });
    Ok(())
}
