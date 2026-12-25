//! End-to-end tests for the League of Legends Live Client Data API recorder.
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use agent::{Agent, Client, GameProfile, GameWatch, LoopbackUrl, NotLoopback, Queue, Recorder, RecorderError};
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use server::{AppState, router};
use store::Store;
use studio::{Game, Outcome};
use tokio::net::TcpListener;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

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

#[derive(Clone, Default)]
struct MockLive(Arc<Mutex<Option<Value>>>);

impl MockLive {
    fn set(&self, snapshot: Option<Value>) {
        if let Ok(mut guard) = self.0.lock() {
            *guard = snapshot;
        }
    }
}

async fn live_handler(State(state): State<MockLive>) -> std::result::Result<Json<Value>, StatusCode> {
    let snapshot = state.0.lock().ok().and_then(|g| g.clone());
    snapshot.map(Json).ok_or(StatusCode::SERVICE_UNAVAILABLE)
}

fn snapshot(game_time: f64, events: Value, kills: u32, cs: u32) -> Value {
    json!({
        "activePlayer": {
            "riotId": "Saussette#UWU",
            "riotIdGameName": "Saussette",
            "level": 6,
            "currentGold": 650.0
        },
        "allPlayers": [
            {
                "riotId": "Saussette#UWU",
                "championName": "Lee Sin",
                "team": "ORDER",
                "position": "JUNGLE",
                "isBot": false,
                "level": 6,
                "scores": {
                    "kills": kills,
                    "deaths": 1,
                    "assists": 2,
                    "creepScore": cs,
                    "wardScore": 8.0
                },
                "items": []
            },
            {
                "riotId": "EnemyJgl#EUW",
                "championName": "Kayn",
                "team": "CHAOS",
                "position": "JUNGLE",
                "isBot": false,
                "level": 6,
                "scores": {
                    "kills": 1,
                    "deaths": kills,
                    "assists": 0,
                    "creepScore": 60,
                    "wardScore": 5.0
                },
                "items": []
            }
        ],
        "events": {
            "Events": events
        },
        "gameData": {
            "gameMode": "CLASSIC",
            "gameTime": game_time,
            "mapName": "Map11"
        }
    })
}

struct Setup {
    server_dir: tempfile::TempDir,
    _pc: tempfile::TempDir,
    calls: Calls,
    game: FakeGame,
    mock: MockLive,
    agent: Agent<FakeRecorder, FakeGame>,
}

impl Setup {
    async fn new() -> Result<Self> {
        let server_dir = tempfile::tempdir()?;
        let pc = tempfile::tempdir()?;

        let server_listener = TcpListener::bind("127.0.0.1:0").await?;
        let server_addr: SocketAddr = server_listener.local_addr()?;
        let app = router(AppState::new(Store::open(server_dir.path())?, Some("t".into()))?);
        tokio::spawn(async move { axum::serve(server_listener, app).await });

        let mock = MockLive::default();
        let mock_listener = TcpListener::bind("127.0.0.1:0").await?;
        let mock_addr: SocketAddr = mock_listener.local_addr()?;
        let mock_app = Router::new().route("/liveclientdata/allgamedata", get(live_handler)).with_state(mock.clone());
        tokio::spawn(async move { axum::serve(mock_listener, mock_app).await });

        let calls = Calls::default();
        let game = FakeGame(Arc::new(AtomicBool::new(true)));
        let agent = Agent::new(
            GameProfile::of(Game::Lol),
            pc.path().join("unused.log"),
            Client::new(&format!("http://{server_addr}"), Some("t".into())),
            Queue::open(&pc.path().join("queue"))?,
            Some(FakeRecorder { calls: calls.clone(), dir: pc.path().to_owned() }),
            game.clone(),
        )
        .with_live_lol_url(format!("http://{mock_addr}/liveclientdata/allgamedata").parse()?);

        Ok(Self { server_dir, _pc: pc, calls, game, mock, agent })
    }

    fn store(&self) -> Result<Store> {
        Ok(Store::open(self.server_dir.path())?)
    }
}

#[tokio::test]
async fn records_complete_lol_match_and_uploads_win() -> Result {
    let mut s = Setup::new().await?;

    // API not ready yet -> no recording started.
    s.agent.tick().await;
    assert!(s.calls.get().is_empty());

    // GameStart snapshot -> recorder starts.
    s.mock.set(Some(snapshot(10.0, json!([{"EventID": 0, "EventName": "GameStart", "EventTime": 0.0}]), 0, 0)));
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);
    assert!(s.store()?.list_matches(Some(Game::Lol), 10)?.is_empty());

    // Duplicate timestamp -> no extra start/stop.
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);

    // Mid-game snapshot -> still recording.
    s.mock.set(Some(snapshot(
        600.0,
        json!([
            {"EventID": 0, "EventName": "GameStart", "EventTime": 0.0},
            {"EventID": 1, "EventName": "DragonKill", "EventTime": 510.0, "KillerName": "Saussette", "DragonType": "Fire", "Stolen": "False"}
        ]),
        3,
        75,
    )));
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);

    // GameEnd Win -> recorder stops, JSONL uploaded with Outcome::Win.
    s.mock.set(Some(snapshot(
        1800.0,
        json!([
            {"EventID": 0, "EventName": "GameStart", "EventTime": 0.0},
            {"EventID": 2, "EventName": "GameEnd", "EventTime": 1800.0, "Result": "Win"}
        ]),
        9,
        190,
    )));
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);

    let matches = s.store()?.list_matches(Some(Game::Lol), 10)?;
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].game(), Game::Lol);
    assert_eq!(matches[0].outcome, Outcome::Win);
    assert!(matches[0].id.ends_with("-lee_sin"), "unexpected match_id: {}", matches[0].id);

    // Game closes -> queued recording uploaded.
    s.game.set(false);
    s.agent.tick().await;
    let stored = s.store()?.get_match(Game::Lol, &matches[0].id)?.ok_or("match missing")?;
    assert_eq!(stored.media.len(), 1);
    Ok(())
}

#[tokio::test]
async fn interrupted_lol_match_uploads_as_incomplete_when_game_closes() -> Result {
    let mut s = Setup::new().await?;

    s.mock.set(Some(snapshot(120.0, json!([{"EventID": 0, "EventName": "GameStart", "EventTime": 0.0}]), 1, 14)));
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start"]);

    // Process exits without a GameEnd event.
    s.game.set(false);
    s.agent.tick().await;
    assert_eq!(s.calls.get(), ["start", "stop"]);

    let matches = s.store()?.list_matches(Some(Game::Lol), 10)?;
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].game(), Game::Lol);
    assert_eq!(matches[0].outcome, Outcome::Incomplete);
    let stored = s.store()?.get_match(Game::Lol, &matches[0].id)?.ok_or("match missing")?;
    assert_eq!(stored.media.len(), 1);
    Ok(())
}

#[test]
fn the_live_client_url_stays_on_this_pc() {
    for url in [
        "https://127.0.0.1:2999/liveclientdata/allgamedata",
        "https://[::1]:2999/liveclientdata/allgamedata",
        "https://[0:0:0:0:0:0:0:1]:2999/liveclientdata/allgamedata",
        "http://127.0.0.2:8080/x",
        "http://2130706433:2999/x",
    ] {
        assert!(url.parse::<LoopbackUrl>().is_ok(), "{url}");
    }
    for url in [
        "https://example.com:2999/liveclientdata/allgamedata",
        "https://192.168.1.10:2999/liveclientdata/allgamedata",
        "https://127.0.0.1.example.com/liveclientdata/allgamedata",
        "https://localhost.example.com/",
        "http://localhost:2999/liveclientdata/allgamedata",
        "https://riot:secret@127.0.0.1:2999/liveclientdata/allgamedata",
        "https://127.0.0.1@example.com/",
        "https://[::ffff:127.0.0.1]:2999/",
        "https://0.0.0.0:2999/",
        "file:///etc/passwd",
        "ftp://127.0.0.1/",
        "not a url",
    ] {
        assert_eq!(url.parse::<LoopbackUrl>(), Err(NotLoopback), "{url}");
    }
}
