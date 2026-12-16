use std::env::{self, VarError};
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use agent::{Agent, Client, GameProfile, NvidiaApp, NvidiaEndpoint, Pickup, ProcessWatch, Queue};
use clap::{Args, Parser, Subcommand};
use studio::Game;
use tokio::time::Instant;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use updater::{Outcome, Repo, Updater, Verdict};

const POLL: Duration = Duration::from_secs(1);
const UPDATE_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// How long a restart waits for background work, such as an FFmpeg job, before cutting it.
const SHUTDOWN: Duration = Duration::from_secs(5);
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// zipsign public key of the release archives. See docs/release.md.
const RELEASE_KEY: updater::VerifyingKey = *include_bytes!("../release-key.pub");

type PcAgent = Agent<NvidiaApp, ProcessWatch>;

#[derive(Parser)]
#[command(version, about = "Replay Studio: game logs to matches, fights and coaching")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse a Dawn of War IV Player.log and print its matches as JSON.
    Parse { log: PathBuf },
    /// Serve the ingest API, the read API and MCP over HTTP. Set REPLAY_STUDIO_TOKEN to require a bearer token.
    Serve {
        #[arg(long)]
        data_dir: PathBuf,
        #[arg(long, default_value = "127.0.0.1:17420")]
        listen: SocketAddr,
    },
    /// Watch the game on this PC, record each PvP match and upload it to a Replay Studio server.
    Agent {
        /// Server URL, for example http://homeserver:17420.
        #[arg(long)]
        server: String,
        #[command(flatten)]
        pc: PcArgs,
    },
    /// All in one: serve on this PC and run the agent against it.
    Run {
        #[arg(long, default_value = "127.0.0.1:17420")]
        listen: SocketAddr,
        #[command(flatten)]
        pc: PcArgs,
    },
    /// Upload one Dawn of War IV Player.log to a server.
    Send {
        log: PathBuf,
        #[arg(long)]
        server: String,
        /// Bearer token of the server. Defaults to REPLAY_STUDIO_TOKEN.
        #[arg(long)]
        token: Option<String>,
    },
    /// Install the newest release now if it is newer and correctly signed.
    Update,
}

#[derive(Args)]
struct PcArgs {
    /// Bearer token of the server. Defaults to REPLAY_STUDIO_TOKEN.
    #[arg(long)]
    token: Option<String>,
    /// Game log to watch. Defaults to where the game writes it on this OS.
    #[arg(long)]
    log: Option<PathBuf>,
    /// Upload queue and log files of the agent, and the matches with `run`. Defaults to the OS data folder.
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// Only upload logs, never record.
    #[arg(long)]
    no_record: bool,
    /// Folder where NVIDIA App saves recordings. Defaults to the Videos folder of the user.
    #[arg(long)]
    gallery: Option<PathBuf>,
    /// Never update this binary. REPLAY_STUDIO_AUTO_UPDATE=0 does the same.
    #[arg(long)]
    no_auto_update: bool,
}

enum Exit {
    Done,
    /// A newer binary is installed and replaces this process.
    Restart,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Parse { log } => parse(&log).map(|()| Exit::Done),
        Command::Serve { data_dir, listen } => serve(data_dir, listen).map(|()| Exit::Done),
        Command::Agent { server, pc } => run_agent(&server, &pc),
        Command::Run { listen, pc } => run_all_in_one(listen, &pc),
        Command::Send { log, server, token: flag } => send(&log, &server, flag).map(|()| Exit::Done),
        Command::Update => update().map(|()| Exit::Done),
    };
    match result {
        Ok(Exit::Done) => ExitCode::SUCCESS,
        Ok(Exit::Restart) => match updater::restart() {
            Ok(never) => match never {},
            Err(e) => {
                eprintln!("the update is installed but the restart failed, start Replay Studio again: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn parse(log: &Path) -> Result<(), String> {
    let bytes = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let matches = dow4::parse(&String::from_utf8_lossy(&bytes));
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &matches).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())
}

fn serve(data_dir: PathBuf, listen: SocketAddr) -> Result<(), String> {
    let config = server::Config { data_dir, listen, token: token(None)?, ffmpeg: ffmpeg() };
    runtime()?.block_on(server::serve(config)).map_err(|e| e.to_string())
}

fn run_agent(server: &str, pc: &PcArgs) -> Result<Exit, String> {
    let data_dir = data_dir(pc)?;
    let _log_guard = init_logging(&data_dir)?;
    let agent = agent(server, token(pc.token.clone())?, pc, &data_dir)?;
    let updates = auto_update(pc)?;
    let runtime = runtime()?;
    let exit = runtime.block_on(drive(agent, updates));
    runtime.shutdown_timeout(SHUTDOWN);
    Ok(exit)
}

fn run_all_in_one(listen: SocketAddr, pc: &PcArgs) -> Result<Exit, String> {
    let data_dir = data_dir(pc)?;
    let _log_guard = init_logging(&data_dir)?;
    let token = token(pc.token.clone())?;
    let url = format!("http://{}", reachable(listen));
    let agent = agent(&url, token.clone(), pc, &data_dir)?;
    let updates = auto_update(pc)?;
    let config = server::Config { data_dir: data_dir.join("server"), listen, token, ffmpeg: ffmpeg() };
    tracing::info!("Replay Studio on {url}");
    let runtime = runtime()?;
    let exit = runtime.block_on(async {
        tokio::select! {
            served = server::serve(config) => served.map(|()| Exit::Done).map_err(|e| e.to_string()),
            exit = drive(agent, updates) => Ok(exit),
        }
    });
    runtime.shutdown_timeout(SHUTDOWN);
    exit
}

/// Ticks the agent every second. Returns only once an update is installed, which happens while the agent
/// is idle.
async fn drive(mut agent: PcAgent, mut updates: Option<AutoUpdate>) -> Exit {
    let mut interval = tokio::time::interval(POLL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        agent.tick().await;
        if let Some(updates) = updates.as_mut()
            && Instant::now() >= updates.next
            && agent.activity().idle()
            && updates.check_and_install().await
        {
            return Exit::Restart;
        }
    }
}

struct AutoUpdate {
    updater: Updater,
    next: Instant,
    /// The last check failed and was logged. Later failures stay quiet.
    failing: bool,
}

impl AutoUpdate {
    /// `true` once a newer binary is installed.
    async fn check_and_install(&mut self) -> bool {
        self.next = Instant::now() + UPDATE_EVERY;
        let updater = self.updater.clone();
        let outcome = match tokio::task::spawn_blocking(move || updater.check_and_install()).await {
            Ok(outcome) => outcome.map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        match &outcome {
            Ok(Outcome::Installed { version }) => {
                tracing::info!(version, "update installed, restarting");
                return true;
            }
            Ok(Outcome::Kept { latest, .. }) => tracing::info!(latest, "no newer release"),
            Err(e) if !self.failing => {
                tracing::warn!(repo = %self.updater.repo(), "no update reachable, checking again quietly every 6 hours: {e}");
            }
            Err(_) => {}
        }
        self.failing = outcome.is_err();
        false
    }
}

fn auto_update(pc: &PcArgs) -> Result<Option<AutoUpdate>, String> {
    if pc.no_auto_update || env::var_os("REPLAY_STUDIO_AUTO_UPDATE").is_some_and(|v| v == "0") {
        tracing::info!("auto-update off");
        return Ok(None);
    }
    Ok(Some(AutoUpdate { updater: updater()?, next: Instant::now(), failing: false }))
}

fn updater() -> Result<Updater, String> {
    let repo = match env::var("REPLAY_STUDIO_UPDATE_REPO") {
        Ok(repo) if !repo.is_empty() => repo.parse().map_err(|e| format!("REPLAY_STUDIO_UPDATE_REPO: {e}"))?,
        Ok(_) | Err(VarError::NotPresent) => Repo::default(),
        Err(VarError::NotUnicode(_)) => return Err("REPLAY_STUDIO_UPDATE_REPO is not valid UTF-8".to_owned()),
    };
    Ok(Updater::new(repo, VERSION, RELEASE_KEY))
}

fn update() -> Result<(), String> {
    let updater = updater()?;
    println!("replay-studio {VERSION}, checking {}", updater.repo());
    match updater.check_and_install().map_err(|e| e.to_string())? {
        Outcome::Installed { version } => println!("Installed {version}. Restart Replay Studio to run it."),
        Outcome::Kept { latest, verdict: Verdict::Downgrade } => {
            println!("The latest release, {latest}, is older. Kept {VERSION}.");
        }
        Outcome::Kept { latest, .. } => println!("Up to date, the latest release is {latest}."),
    }
    Ok(())
}

fn send(log: &Path, server: &str, flag: Option<String>) -> Result<(), String> {
    let bytes = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let client = Client::new(server, token(flag)?);
    let ingested = runtime()?.block_on(client.upload_log(Game::Dow4, bytes)).map_err(|e| e.to_string())?;
    println!("{} match(es): {}", ingested.match_ids.len(), ingested.match_ids.join(", "));
    Ok(())
}

fn agent(server: &str, token: Option<String>, pc: &PcArgs, data_dir: &Path) -> Result<PcAgent, String> {
    let profile = GameProfile::of(Game::Dow4);
    let log = match &pc.log {
        Some(log) => log.clone(),
        None => profile.default_log().ok_or("no home folder to find the game log, pass --log")?,
    };
    let recorder = if pc.no_record {
        None
    } else if cfg!(windows) {
        let pickup = match &pc.gallery {
            Some(gallery) => Pickup::new(gallery),
            None => Pickup::user_videos().ok_or("no Videos folder, pass --gallery or --no-record")?,
        };
        Some(NvidiaApp::new(NvidiaEndpoint::windows_default(), pickup))
    } else {
        tracing::info!("recording needs NVIDIA App on Windows, uploading logs only");
        None
    };
    let queue = Queue::open(&data_dir.join("queue")).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    tracing::info!(log = %log.display(), server, recording = recorder.is_some(), "agent started");
    let watch = ProcessWatch::new(profile.process_names);
    Ok(Agent::new(profile, log, Client::new(server, token), queue, recorder, watch))
}

/// The address a client on this machine uses to reach `listen`.
fn reachable(listen: SocketAddr) -> SocketAddr {
    let ip = match listen.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };
    SocketAddr::new(ip, listen.port())
}

fn token(flag: Option<String>) -> Result<Option<String>, String> {
    if flag.is_some() {
        return Ok(flag);
    }
    match env::var("REPLAY_STUDIO_TOKEN") {
        Ok(token) if !token.is_empty() => Ok(Some(token)),
        Ok(_) | Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err("REPLAY_STUDIO_TOKEN is not valid UTF-8".to_owned()),
    }
}

fn ffmpeg() -> server::Ffmpeg {
    server::Ffmpeg::new(
        env::var_os("REPLAY_STUDIO_FFMPEG").filter(|path| !path.is_empty()).unwrap_or_else(|| "ffmpeg".into()),
    )
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e| e.to_string())
}

fn data_dir(pc: &PcArgs) -> Result<PathBuf, String> {
    if let Some(dir) = &pc.data_dir {
        return Ok(dir.clone());
    }
    let os_dir = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("ReplayStudio"))
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/ReplayStudio"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|dir| dir.join("replay-studio"))
    };
    os_dir.ok_or_else(|| "no data folder found, pass --data-dir".to_owned())
}

/// Logs to stderr and to `<data_dir>/logs`, one file per day, the last 7 kept.
fn init_logging(data_dir: &Path) -> Result<tracing_appender::non_blocking::WorkerGuard, String> {
    let dir = data_dir.join("logs");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let files = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("replay-studio")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let (files, guard) = tracing_appender::non_blocking(files);
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(std::io::stderr.and(files))
        .try_init()
        .map_err(|e| e.to_string())?;
    Ok(guard)
}
