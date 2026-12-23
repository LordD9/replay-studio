//! A play session of World of Warcraft through the agent and a real server: the Blinding Vale +10 and the Den of
//! Nalorakk +9 of the `wow` crate's fixtures (real, anonymized) with synthetic raid and open-world lines between and
//! after them, see `crates/wow/tests/fixtures/README.md`. Issue: #156.
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use agent::{Activity, Agent, Client, FailingPart, GameProfile, GameWatch, Queue, Recorder, RecorderError};
use server::{AppState, router};
use store::Store;
use studio::{Game, Outcome};
use tokio::net::TcpListener;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const VALE: &[u8] = include_bytes!("../../wow/tests/fixtures/the-blinding-vale-10.txt.gz");
const NALORAKK: &[u8] = include_bytes!("../../wow/tests/fixtures/den-of-nalorakk-9-excerpt.txt.gz");
const RAID: &[u8] = include_bytes!("../../wow/tests/fixtures/raid-between-keys-synthetic.txt");
const OPEN_WORLD: &[u8] = include_bytes!("../../wow/tests/fixtures/open-world-after-keys-synthetic.txt");
const ADVANCED_OFF: &[u8] = include_bytes!("../../wow/tests/fixtures/advanced-logging-off-synthetic.txt");
const LOG_NAME: &str = "WoWCombatLog-081926_200049.txt";
const VALE_ID: &str = "2026-08-19T20:00:50-584";
const NALORAKK_ID: &str = "2026-08-20T00:20:29-586";

fn gunzip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out)?;
    Ok(out)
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

/// Writes a new file in `dir` at each `stop`, unique per call as real videos are.
struct FakeRecorder {
    calls: Calls,
    dir: PathBuf,
}

impl Recorder for FakeRecorder {
    async fn start(&mut self) -> std::result::Result<(), RecorderError> {
        self.calls.push("start");
        Ok(())
    }

    async fn stop(&mut self) -> std::result::Result<PathBuf, RecorderError> {
        let call = self.calls.push("stop");
        let path = self.dir.join(format!("video-{call}.mp4"));
        let mut bytes = vec![call as u8];
        bytes.extend((0..10_000).map(|i| (i % 251) as u8));
        std::fs::write(&path, bytes)
            .map_err(|_| RecorderError::NoFile { gallery: self.dir.clone(), waited: Default::default() })?;
        Ok(path)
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
    async fn new() -> Result<Self> {
        let server_dir = tempfile::tempdir()?;
        let pc = tempfile::tempdir()?;
        fs::create_dir(pc.path().join("Logs"))?;
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr: SocketAddr = listener.local_addr()?;
        let app = router(AppState::new(Store::open(server_dir.path())?, Some("t".into()))?);
        tokio::spawn(async move { axum::serve(listener, app).await });
        let calls = Calls::default();
        let game = FakeGame(Arc::new(AtomicBool::new(true)));
        let agent = Agent::new(
            GameProfile::of(Game::Wow),
            pc.path().join("Logs"),
            Client::new(&format!("http://{addr}"), Some("t".into())),
            Queue::open(&pc.path().join("queue"))?,
            Some(FakeRecorder { calls: calls.clone(), dir: pc.path().to_owned() }),
            game.clone(),
        );
        Ok(Self { server_dir, pc, calls, game, agent })
    }

    fn log(&self, name: &str) -> PathBuf {
        self.pc.path().join("Logs").join(name)
    }

    fn append(&self, name: &str, bytes: &[u8]) -> Result {
        OpenOptions::new().create(true).append(true).open(self.log(name))?.write_all(bytes)?;
        Ok(())
    }

    fn store(&self) -> Result<Store> {
        Ok(Store::open(self.server_dir.path())?)
    }

    /// Each distinct log the server holds.
    fn stored_logs(&self) -> Result<Vec<Vec<u8>>> {
        let mut logs = Vec::new();
        let mut folders = vec![self.server_dir.path().join("games").join("wow").join("logs")];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    logs.push(fs::read(path)?);
                }
            }
        }
        Ok(logs)
    }

    fn queued_ids(&self) -> Result<Vec<String>> {
        Ok(Queue::open(&self.pc.path().join("queue"))?.jobs()?.into_iter().map(|j| j.match_id).collect())
    }
}

const IDLE: Activity = Activity {
    game_running: false,
    match_live: false,
    logs_unsent: 0,
    recording: false,
    recordings_queued: 0,
    failures: Vec::new(),
};

/// Offset of the second `COMBAT_LOG_VERSION` line: where the client reloaded in the middle of the key.
fn reload_in(nalorakk: &[u8]) -> Result<usize> {
    let text = String::from_utf8_lossy(nalorakk);
    let first = text.find("COMBAT_LOG_VERSION").ok_or("no header")?;
    Ok(first + 1 + text[first + 1..].find("COMBAT_LOG_VERSION").ok_or("no reload")?)
}

#[tokio::test]
async fn a_session_with_two_keys_and_a_raid_between_them_uploads_two_keys_and_records_both() -> Result {
    let mut s = Setup::new().await?;
    let (vale, nalorakk) = (gunzip(VALE)?, gunzip(NALORAKK)?);
    let reload = reload_in(&nalorakk)?;
    let mut steps: Vec<&[u8]> = vale.chunks(8 << 20).collect();
    steps.extend([RAID, &nalorakk[..reload], &nalorakk[reload..], OPEN_WORLD]);

    for step in steps {
        s.append(LOG_NAME, step)?;
        s.agent.tick().await;
    }

    assert_eq!(s.calls.get(), ["start", "stop", "start", "stop"]);
    let ids: Vec<String> = s.store()?.list_matches(Some(Game::Wow), 10)?.into_iter().map(|m| m.id).collect();
    assert_eq!(ids, [NALORAKK_ID, VALE_ID]);
    let logs = s.stored_logs()?;
    assert_eq!(logs.len(), 2, "one upload per key");
    for log in &logs {
        assert_eq!(wow::parse(log)?.len(), 1);
        assert!(!String::from_utf8_lossy(log).contains("Boss de raid"), "the raid reached an upload");
    }
    let mut queued = s.queued_ids()?;
    queued.sort();
    assert_eq!(queued, [VALE_ID, NALORAKK_ID]);
    assert_eq!(s.agent.activity(), Activity { game_running: true, recordings_queued: 2, ..IDLE });

    s.game.set(false);
    s.agent.tick().await;
    assert_eq!(s.agent.activity(), IDLE);
    for id in [VALE_ID, NALORAKK_ID] {
        let stored = s.store()?.get_match(Game::Wow, id)?.ok_or("no match")?;
        assert_eq!(stored.media.len(), 1, "{id} has its video");
    }
    Ok(())
}

#[tokio::test]
async fn the_first_read_of_a_finished_log_uploads_its_keys_and_records_nothing() -> Result {
    let mut s = Setup::new().await?;
    let nalorakk = gunzip(NALORAKK)?;
    s.append(LOG_NAME, &[RAID, &nalorakk, OPEN_WORLD].concat())?;
    s.agent.tick().await;
    assert!(s.calls.get().is_empty());
    assert_eq!(s.store()?.list_matches(Some(Game::Wow), 10)?.len(), 1);
    assert_eq!(s.agent.activity(), Activity { game_running: true, ..IDLE });
    Ok(())
}

#[tokio::test]
async fn a_key_left_open_when_the_game_closes_is_uploaded_as_abandoned() -> Result {
    let mut s = Setup::new().await?;
    let nalorakk = gunzip(NALORAKK)?;
    s.append(LOG_NAME, &nalorakk[..reload_in(&nalorakk)?])?;
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);
    assert_eq!(s.agent.activity(), Activity { game_running: true, match_live: true, recording: true, ..IDLE });

    s.game.set(false);
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);
    let stored = s.store()?.get_match(Game::Wow, NALORAKK_ID)?.ok_or("no match")?;
    assert_eq!(stored.summary.outcome, Outcome::Incomplete);
    assert_eq!(stored.media.len(), 1, "the game is closed, so the video is already on the server");
    Ok(())
}

#[tokio::test]
async fn a_newer_log_in_the_folder_is_read_from_its_first_byte() -> Result {
    let mut s = Setup::new().await?;
    let nalorakk = gunzip(NALORAKK)?;
    s.append("WoWCombatLog-082026_001000.txt", &nalorakk)?;
    s.agent.tick().await;
    assert_eq!(s.store()?.list_matches(Some(Game::Wow), 10)?[0].mode.as_deref(), Some("mythic_plus_9"));

    // The same key, one level higher, in the log the game opened next.
    let text = String::from_utf8(nalorakk)?.replace(",586,9,[", ",586,11,[").replace(",2825,1,9,", ",2825,1,11,");
    s.append("WoWCombatLog-082026_010000.txt", text.as_bytes())?;
    s.agent.tick().await;
    assert_eq!(s.store()?.list_matches(Some(Game::Wow), 10)?[0].mode.as_deref(), Some("mythic_plus_11"));
    Ok(())
}

#[tokio::test]
async fn a_log_that_starts_with_other_bytes_is_a_new_log() -> Result {
    let mut s = Setup::new().await?;
    let nalorakk = gunzip(NALORAKK)?;
    s.append(LOG_NAME, &nalorakk)?;
    s.agent.tick().await;

    let text = String::from_utf8(nalorakk)?
        .replace("BUILD_VERSION,12.1.0", "BUILD_VERSION,12.1.1")
        .replace(",586,9,[", ",586,11,[")
        .replace(",2825,1,9,", ",2825,1,11,");
    fs::write(s.log(LOG_NAME), text)?;
    s.agent.tick().await;
    assert_eq!(s.store()?.list_matches(Some(Game::Wow), 10)?[0].mode.as_deref(), Some("mythic_plus_11"));
    Ok(())
}

#[tokio::test]
async fn a_key_the_server_cannot_read_is_dropped_and_its_reason_shown() -> Result {
    let mut s = Setup::new().await?;
    s.append(LOG_NAME, ADVANCED_OFF)?;
    s.agent.tick().await;

    let activity = s.agent.activity();
    assert_eq!(activity.logs_unsent, 0);
    let [failure] = activity.failures.as_slice() else { return Err(format!("{:?}", activity.failures).into()) };
    assert_eq!(failure.part, FailingPart::LogUpload);
    assert!(failure.error.contains("advanced combat logging was off"), "{}", failure.error);
    assert!(s.store()?.list_matches(Some(Game::Wow), 10)?.is_empty());
    Ok(())
}

#[test]
fn the_wow_profile_watches_wow_exe() {
    assert_eq!(GameProfile::of(Game::Wow).process_names, ["Wow.exe"]);
}
