//! The same check as `wow_session.rs` on a whole real evening of play, which is never committed (1.7 GB, other
//! players' names in it). Run it by hand:
//!
//! `WOW_REAL_LOG=<WoWCombatLog file> cargo test --release -p agent --test wow_real_evening -- --ignored --nocapture`
//!
//! `WOW_REAL_KEYS=<folder>` may hold `key-*.txt`, the keys of that evening cut out by hand: the runs the agent's
//! uploads give must equal the runs of those files.
use std::fs::{self, File};
use std::io::Read;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Instant;

use agent::{Agent, Client, GameProfile, GameWatch, Queue};
use server::{AppState, router};
use store::Store;
use studio::Game;
use tokio::net::TcpListener;
use wow::{Cut, KeyCutter, Run};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Running;

impl GameWatch for Running {
    fn game_running(&mut self) -> bool {
        true
    }
}

/// The most memory this process held so far, in MiB.
fn peak_mib() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kib = status.lines().find_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix("kB")?.trim().parse().ok());
    kib.unwrap_or(0) / 1024
}

fn stored_logs(dir: &std::path::Path) -> Result<Vec<Vec<u8>>> {
    let mut logs = Vec::new();
    let mut folders = vec![dir.join("games").join("wow").join("logs")];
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

#[tokio::test]
#[ignore = "reads a whole real evening, set WOW_REAL_LOG"]
async fn a_real_evening_gives_one_upload_per_key() -> Result {
    let log = PathBuf::from(std::env::var("WOW_REAL_LOG")?);
    println!("log: {} MiB", fs::metadata(&log)?.len() >> 20);

    // The reader alone, in chunks of 1 MiB as the agent reads.
    let started = Instant::now();
    let (mut cutter, mut file, mut chunk) =
        (KeyCutter::new(studio::MAX_UNPACKED_LOG_BYTES), File::open(&log)?, vec![0; 1 << 20]);
    let mut keys = Vec::new();
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        keys.extend(cutter.push(&chunk[..n]).into_iter().filter_map(|c| match c {
            Cut::Ended { log, how, truncated } => Some((log.len(), how, truncated)),
            Cut::Started { .. } => None,
        }));
    }
    println!("reader: {:.1} s, peak {} MiB, keys (bytes, end): {keys:?}", started.elapsed().as_secs_f64(), peak_mib());
    assert_eq!(keys.len(), 2);

    // The whole agent: reader, local parse, gzip, upload, the server's unpack, parse and store.
    let server_dir = tempfile::tempdir()?;
    let pc = tempfile::tempdir()?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr: SocketAddr = listener.local_addr()?;
    let app = router(AppState::new(Store::open(server_dir.path())?, Some("t".into()))?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    let mut agent = Agent::<agent::NvidiaApp, Running>::new(
        GameProfile::of(Game::Wow),
        log,
        Client::new(&format!("http://{addr}"), Some("t".into())),
        Queue::open(&pc.path().join("queue"))?,
        None,
        Running,
    );
    let started = Instant::now();
    agent.tick().await;
    println!("agent tick: {:.1} s, peak {} MiB", started.elapsed().as_secs_f64(), peak_mib());

    let logs = stored_logs(server_dir.path())?;
    assert_eq!(logs.len(), 2, "one upload per key");
    let mut runs: Vec<Run> = Vec::new();
    for log in &logs {
        let mut parsed = wow::parse(log)?;
        assert_eq!(parsed.len(), 1);
        runs.append(&mut parsed);
    }
    runs.sort_by_key(|r| r.started_at);
    for r in &runs {
        println!("run: {} +{} {:?} {:?}", r.started_at.iso(), r.level, r.log_start, r.ended);
    }

    if let Ok(folder) = std::env::var("WOW_REAL_KEYS") {
        let mut reference = Vec::new();
        for name in ["key-blinding-vale-10.txt", "key-nalorakk-9.txt"] {
            reference.extend(wow::parse(&fs::read(PathBuf::from(&folder).join(name))?)?);
        }
        assert!(runs == reference, "the uploads do not read like the hand-cut keys");
        println!("the uploads read exactly like the hand-cut keys");
    }
    Ok(())
}
