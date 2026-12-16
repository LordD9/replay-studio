use std::env::{self, VarError};
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use agent::{Agent, Client, GameProfile, NvidiaApp, NvidiaEndpoint, Pickup, ProcessWatch, Queue};
use clap::{Args, Parser, Subcommand};
use studio::Game;
use tracing_subscriber::fmt::writer::MakeWriterExt;

const POLL: Duration = Duration::from_secs(1);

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
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Parse { log } => parse(&log),
        Command::Serve { data_dir, listen } => serve(data_dir, listen),
        Command::Agent { server, pc } => run_agent(&server, &pc),
        Command::Run { listen, pc } => run_all_in_one(listen, &pc),
        Command::Send { log, server, token: flag } => send(&log, &server, flag),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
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

fn run_agent(server: &str, pc: &PcArgs) -> Result<(), String> {
    let data_dir = data_dir(pc)?;
    let _log_guard = init_logging(&data_dir)?;
    let agent = agent(server, token(pc.token.clone())?, pc, &data_dir)?;
    runtime()?.block_on(agent.run(POLL))
}

fn run_all_in_one(listen: SocketAddr, pc: &PcArgs) -> Result<(), String> {
    let data_dir = data_dir(pc)?;
    let _log_guard = init_logging(&data_dir)?;
    let token = token(pc.token.clone())?;
    let url = format!("http://{}", reachable(listen));
    let agent = agent(&url, token.clone(), pc, &data_dir)?;
    let config = server::Config { data_dir: data_dir.join("server"), listen, token, ffmpeg: ffmpeg() };
    tracing::info!("Replay Studio on {url}");
    runtime()?.block_on(async {
        tokio::select! {
            served = server::serve(config) => served.map_err(|e| e.to_string()),
            never = agent.run(POLL) => match never {},
        }
    })
}

fn send(log: &Path, server: &str, flag: Option<String>) -> Result<(), String> {
    let bytes = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let client = Client::new(server, token(flag)?);
    let ingested = runtime()?.block_on(client.upload_log(Game::Dow4, bytes)).map_err(|e| e.to_string())?;
    println!("{} match(es): {}", ingested.match_ids.len(), ingested.match_ids.join(", "));
    Ok(())
}

fn agent(
    server: &str,
    token: Option<String>,
    pc: &PcArgs,
    data_dir: &Path,
) -> Result<Agent<NvidiaApp, ProcessWatch>, String> {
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
