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
use updater::{AutoUpdate, Outcome, Program, Repo, Updater, Verdict};

const POLL: Duration = Duration::from_secs(1);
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
    /// Serve the ingest API, the read API and MCP over HTTP. REPLAY_STUDIO_TOKEN guards it until the admin
    /// account is created with it, then accounts and device tokens do.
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
        /// Device token from the server's UI. Defaults to REPLAY_STUDIO_TOKEN.
        #[arg(long)]
        token: Option<String>,
    },
    /// Give an account of the server a new random password and end its sessions. Prints the password once.
    ResetPassword {
        /// The data folder of `serve`.
        #[arg(long)]
        data_dir: PathBuf,
        username: String,
    },
    /// Install the newest release now if it is newer and correctly signed.
    Update,
    /// Import League of Legends matches from Riot Match-V5 into the local store.
    ImportLol {
        /// Riot ID (`GameName#TagLine`), repeatable.
        #[arg(long = "riot-id", required = true)]
        riot_ids: Vec<String>,
        /// Riot routing region of the accounts.
        #[arg(long, value_enum, default_value_t = RiotRegion::Europe)]
        region: RiotRegion,
        /// Maximum matching games to import per account.
        #[arg(long, default_value_t = 5)]
        limit: usize,
        /// Comma-separated champion slugs to filter on (e.g. `kayn,zac`).
        #[arg(long)]
        champions: Option<String>,
        /// Store data directory containing `studio.db`.
        #[arg(long)]
        data_dir: PathBuf,
    },
    /// Import recent League of Legends matches from the local running LoL client (LCU, no Riot API key).
    ImportLolLcu {
        /// Path to the League client `lockfile`. Auto-detected when omitted.
        #[arg(long)]
        lockfile: Option<PathBuf>,
        /// Maximum matching games to import.
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Comma-separated champion slugs to filter on (e.g. `kayn,zac`).
        #[arg(long)]
        champions: Option<String>,
        /// Store data directory containing `studio.db`.
        #[arg(long)]
        data_dir: PathBuf,
    },
}

#[derive(Args)]
struct PcArgs {
    /// Device token from the server's UI. Defaults to REPLAY_STUDIO_TOKEN.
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
        Command::ResetPassword { data_dir, username } => reset_password(&data_dir, &username).map(|()| Exit::Done),
        Command::Update => update().map(|()| Exit::Done),
        Command::ImportLol { riot_ids, region, limit, champions, data_dir } => {
            import_lol(&riot_ids, region, limit, champions.as_deref(), &data_dir).map(|()| Exit::Done)
        }
        Command::ImportLolLcu { lockfile, limit, champions, data_dir } => {
            import_lol_lcu(lockfile.as_deref(), limit, champions.as_deref(), &data_dir).map(|()| Exit::Done)
        }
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
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(std::io::stderr)
        .try_init()
        .map_err(|e| e.to_string())?;
    let config = server::Config { data_dir, listen, token: token(None)?, ffmpeg: ffmpeg(), gate: server::Gate::open() };
    runtime()?.block_on(server::serve(config)).map_err(|e| e.to_string())
}

fn reset_password(data_dir: &Path, username: &str) -> Result<(), String> {
    let password = server::reset_password(data_dir, username).map_err(|e| e.to_string())?;
    println!("New password for {username}: {password}");
    println!("Log in with it, then change it. Every browser session of this account is logged out.");
    Ok(())
}

fn run_agent(server: &str, pc: &PcArgs) -> Result<Exit, String> {
    let data_dir = data_dir(pc)?;
    let _log_guard = init_logging(&data_dir)?;
    let agent = agent(server, token(pc.token.clone())?, pc, &data_dir)?;
    let updates = auto_update(pc)?;
    let runtime = runtime()?;
    let exit = runtime.block_on(drive(agent, updates, None));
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
    let (game_running, gate) = tokio::sync::watch::channel(false);
    let gate = server::Gate::game_running(gate);
    let config = server::Config { data_dir: data_dir.join("server"), listen, token, ffmpeg: ffmpeg(), gate };
    tracing::info!("Replay Studio on {url}");
    let runtime = runtime()?;
    let exit = runtime.block_on(async {
        tokio::select! {
            served = server::serve(config) => served.map(|()| Exit::Done).map_err(|e| e.to_string()),
            exit = drive(agent, updates, Some(game_running)) => Ok(exit),
        }
    });
    runtime.shutdown_timeout(SHUTDOWN);
    exit
}

/// Ticks the agent every second. Returns only once an update is installed, which happens while the agent
/// is idle. Tells `game_running` whether the game runs, so the media worker of the all-in-one server waits.
async fn drive(
    mut agent: PcAgent,
    mut updates: Option<AutoUpdate>,
    game_running: Option<tokio::sync::watch::Sender<bool>>,
) -> Exit {
    let mut interval = tokio::time::interval(POLL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        agent.tick().await;
        if let Some(tx) = &game_running {
            tx.send_if_modified(|running| std::mem::replace(running, agent.activity().game_running) != *running);
        }
        if let Some(updates) = updates.as_mut()
            && updates.due()
            && agent.activity().idle()
            && updates.check_and_install().await
        {
            return Exit::Restart;
        }
    }
}

fn auto_update(pc: &PcArgs) -> Result<Option<AutoUpdate>, String> {
    if pc.no_auto_update || env::var_os("REPLAY_STUDIO_AUTO_UPDATE").is_some_and(|v| v == "0") {
        tracing::info!("auto-update off");
        return Ok(None);
    }
    Ok(Some(AutoUpdate::new(updater()?)))
}

fn updater() -> Result<Updater, String> {
    let repo = match env::var("REPLAY_STUDIO_UPDATE_REPO") {
        Ok(repo) if !repo.is_empty() => repo.parse().map_err(|e| format!("REPLAY_STUDIO_UPDATE_REPO: {e}"))?,
        Ok(_) | Err(VarError::NotPresent) => Repo::default(),
        Err(VarError::NotUnicode(_)) => return Err("REPLAY_STUDIO_UPDATE_REPO is not valid UTF-8".to_owned()),
    };
    Ok(Updater::new(repo, Program::Cli, VERSION, RELEASE_KEY))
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

fn encode_path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            let _ = write!(&mut out, "%{byte:02X}");
        }
    }
    out
}

async fn riot_get_json(client: &reqwest::Client, url: &str, api_key: &str) -> Result<serde_json::Value, String> {
    let resp = client.get(url).header("X-Riot-Token", api_key).send().await.map_err(|e| format!("GET {url}: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("GET {url} failed ({status}): {body}"));
    }
    resp.json().await.map_err(|e| format!("decode {url}: {e}"))
}

/// The routing regions of Riot's account and Match-V5 APIs. The region is the host of the requests that carry
/// the API key, so it is a closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum RiotRegion {
    Americas,
    Asia,
    Europe,
    Sea,
}

impl RiotRegion {
    fn host(self) -> &'static str {
        match self {
            RiotRegion::Americas => "americas.api.riotgames.com",
            RiotRegion::Asia => "asia.api.riotgames.com",
            RiotRegion::Europe => "europe.api.riotgames.com",
            RiotRegion::Sea => "sea.api.riotgames.com",
        }
    }
}

fn import_lol(
    riot_ids: &[String],
    region: RiotRegion,
    limit: usize,
    champions: Option<&str>,
    data_dir: &Path,
) -> Result<(), String> {
    let api_key = env::var("RIOT_API_KEY")
        .ok()
        .filter(|k| !k.is_empty())
        .ok_or_else(|| "set RIOT_API_KEY to your Riot API key".to_owned())?;
    let region = region.host();
    let champ_filter: Vec<String> = champions
        .map(|s| s.split(',').map(|c| lol::champion_slug(c.trim())).filter(|c| !c.is_empty()).collect())
        .unwrap_or_default();

    let mut store = store::Store::open(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let http =
        reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())?;
    let rt = runtime()?;

    rt.block_on(async {
        for rid in riot_ids {
            let Some((game_name, tag_line)) = rid.split_once('#') else {
                return Err(format!("invalid Riot ID `{rid}`, expected GameName#TagLine"));
            };
            let account_url = format!(
                "https://{region}/riot/account/v1/accounts/by-riot-id/{}/{}",
                encode_path_segment(game_name.trim()),
                encode_path_segment(tag_line.trim()),
            );
            let account = riot_get_json(&http, &account_url, &api_key).await?;
            let puuid = account
                .get("puuid")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("missing puuid in response for `{rid}`"))?;

            let ids_url = format!(
                "https://{region}/lol/match/v5/matches/by-puuid/{}/ids?start=0&count=50",
                encode_path_segment(puuid),
            );
            let ids_val = riot_get_json(&http, &ids_url, &api_key).await?;
            let match_ids: Vec<String> = ids_val
                .as_array()
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
                .unwrap_or_default();

            let mut imported = 0usize;
            for match_id in match_ids {
                if imported >= limit {
                    break;
                }
                let match_url = format!("https://{region}/lol/match/v5/matches/{}", encode_path_segment(&match_id));
                let match_val = riot_get_json(&http, &match_url, &api_key).await?;

                let local_champ = match_val
                    .pointer("/info/participants")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|arr| {
                        arr.iter().find(|p| p.get("puuid").and_then(serde_json::Value::as_str) == Some(puuid))
                    })
                    .and_then(|p| p.get("championName").and_then(serde_json::Value::as_str))
                    .map(lol::champion_slug);

                if !champ_filter.is_empty()
                    && !local_champ.as_deref().is_some_and(|slug| champ_filter.iter().any(|f| f == slug))
                {
                    continue;
                }

                let timeline_url =
                    format!("https://{region}/lol/match/v5/matches/{}/timeline", encode_path_segment(&match_id));
                let timeline_val = riot_get_json(&http, &timeline_url, &api_key).await?;
                let wrapped = serde_json::json!({
                    "format": "riot_match_v5",
                    "puuid": puuid,
                    "match": match_val,
                    "timeline": timeline_val,
                });
                let bytes = serde_json::to_vec(&wrapped).map_err(|e| e.to_string())?;
                store.ingest_log(Game::Lol, &bytes).map_err(|e| format!("{match_id}: {e}"))?;

                let parsed = lol::parse(&String::from_utf8_lossy(&bytes)).map_err(|e| format!("{match_id}: {e}"))?;
                let local = parsed.players.iter().find(|p| p.is_local);
                let champ = local.map_or("unknown", |p| p.champion_name.as_str());
                let pos = local.map_or("unknown", |p| p.position.as_str());
                let pd = parsed.kpis.phase_deaths;
                println!(
                    "{match_id} | {champ} ({pos}) | {:?} | {}/{}/{} | {:.2} CS/m | deaths e/m/l={}/{}/{}",
                    parsed.outcome,
                    parsed.kpis.kills,
                    parsed.kpis.deaths,
                    parsed.kpis.assists,
                    parsed.kpis.cs_per_min,
                    pd.early,
                    pd.mid,
                    pd.late
                );
                imported += 1;
            }
            if imported == 0 {
                println!("{rid}: no matching games imported");
            }
        }
        Ok(())
    })
}

fn find_lcu_lockfile(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        return if p.exists() { Ok(p.to_path_buf()) } else { Err(format!("lockfile not found at {}", p.display())) };
    }
    let candidates: &[&str] = if cfg!(windows) {
        &[r"C:\Riot Games\League of Legends\lockfile", r"D:\Riot Games\League of Legends\lockfile"]
    } else if cfg!(target_os = "macos") {
        &["/Applications/League of Legends.app/Contents/LoL/lockfile"]
    } else {
        &[]
    };
    candidates.iter().map(PathBuf::from).find(|p| p.exists()).ok_or_else(|| {
        "League of Legends client lockfile not found. Open the League client first, or pass --lockfile <path>."
            .to_owned()
    })
}

fn read_lcu_credentials(path: &Path) -> Result<(u16, String), String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if parts.len() < 4 {
        return Err(format!("{}: unexpected lockfile format", path.display()));
    }
    let port: u16 = parts[2].parse().map_err(|_| format!("{}: invalid LCU port `{}`", path.display(), parts[2]))?;
    Ok((port, parts[3].to_owned()))
}

async fn lcu_get_json(
    http: &reqwest::Client,
    base: &str,
    path: &str,
    password: &str,
) -> Result<serde_json::Value, String> {
    let url = format!("{base}{path}");
    let res = http.get(&url).basic_auth("riot", Some(password)).send().await.map_err(|e| format!("GET {path}: {e}"))?;
    let status = res.status();
    if !status.is_success() {
        let body = res.text().await.unwrap_or_default();
        return Err(format!("LCU API {status} for {path}: {body}"));
    }
    res.json::<serde_json::Value>().await.map_err(|e| format!("invalid JSON from {path}: {e}"))
}

fn import_lol_lcu(
    explicit_lockfile: Option<&Path>,
    limit: usize,
    champions: Option<&str>,
    data_dir: &Path,
) -> Result<(), String> {
    let lockfile = find_lcu_lockfile(explicit_lockfile)?;
    let (port, password) = read_lcu_credentials(&lockfile)?;
    let base = format!("https://127.0.0.1:{port}");
    let champ_filter: Vec<String> =
        champions.map(|s| s.split(',').map(lol::champion_slug).filter(|c| !c.is_empty()).collect()).unwrap_or_default();

    let mut store = store::Store::open(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let http = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    runtime()?.block_on(async {
        let summoner = lcu_get_json(&http, &base, "/lol-summoner/v1/current-summoner", &password).await?;
        let puuid = summoner
            .get("puuid")
            .and_then(serde_json::Value::as_str)
            .ok_or("missing puuid from /lol-summoner/v1/current-summoner")?
            .to_owned();

        let champ_summary =
            lcu_get_json(&http, &base, "/lol-game-data/assets/v1/champion-summary.json", &password).await?;
        let mut champ_map = serde_json::Map::new();
        if let Some(arr) = champ_summary.as_array() {
            for item in arr {
                if let (Some(id), Some(name)) = (
                    item.get("id").and_then(serde_json::Value::as_i64),
                    item.get("name").and_then(serde_json::Value::as_str),
                ) && id > 0
                {
                    champ_map.insert(id.to_string(), serde_json::Value::String(name.to_owned()));
                }
            }
        }

        let history_path = format!(
            "/lol-match-history/v1/products/lol/{}/matches?begIndex=0&endIndex=20",
            encode_path_segment(&puuid)
        );
        let history = lcu_get_json(&http, &base, &history_path, &password).await?;
        let game_ids: Vec<u64> = history
            .pointer("/games/games")
            .and_then(serde_json::Value::as_array)
            .map(|arr| arr.iter().filter_map(|g| g.get("gameId").and_then(serde_json::Value::as_u64)).collect())
            .unwrap_or_default();

        let mut imported = 0usize;
        for game_id in game_ids {
            if imported >= limit {
                break;
            }
            let game = lcu_get_json(&http, &base, &format!("/lol-match-history/v1/games/{game_id}"), &password).await?;

            if !champ_filter.is_empty() {
                let local_pid = game
                    .get("participantIdentities")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|arr| {
                        arr.iter().find(|i| {
                            i.pointer("/player/puuid").and_then(serde_json::Value::as_str) == Some(puuid.as_str())
                        })
                    })
                    .and_then(|i| i.get("participantId").and_then(serde_json::Value::as_u64));
                let local_champ = local_pid
                    .and_then(|pid| {
                        game.get("participants").and_then(serde_json::Value::as_array).and_then(|arr| {
                            arr.iter().find(|p| p.get("participantId").and_then(serde_json::Value::as_u64) == Some(pid))
                        })
                    })
                    .and_then(|p| p.get("championId").and_then(serde_json::Value::as_i64))
                    .and_then(|cid| champ_map.get(&cid.to_string()).and_then(serde_json::Value::as_str))
                    .map(lol::champion_slug);
                if !local_champ.as_deref().is_some_and(|slug| champ_filter.iter().any(|f| f == slug)) {
                    continue;
                }
            }

            let timeline =
                lcu_get_json(&http, &base, &format!("/lol-match-history/v1/game-timelines/{game_id}"), &password)
                    .await
                    .ok();

            let wrapped = serde_json::json!({
                "format": "lol_lcu",
                "puuid": puuid,
                "champions": champ_map,
                "game": game,
                "timeline": timeline,
            });
            let bytes = serde_json::to_vec(&wrapped).map_err(|e| e.to_string())?;
            store.ingest_log(Game::Lol, &bytes).map_err(|e| format!("LCU_{game_id}: {e}"))?;

            let parsed = lol::parse(&String::from_utf8_lossy(&bytes)).map_err(|e| format!("LCU_{game_id}: {e}"))?;
            let local = parsed.players.iter().find(|p| p.is_local);
            let champ = local.map_or("unknown", |p| p.champion_name.as_str());
            let pos = local.map_or("unknown", |p| p.position.as_str());
            let pd = parsed.kpis.phase_deaths;
            println!(
                "LCU_{game_id} | {champ} ({pos}) | {:?} | {}/{}/{} | {:.2} CS/m | deaths e/m/l={}/{}/{}",
                parsed.outcome,
                parsed.kpis.kills,
                parsed.kpis.deaths,
                parsed.kpis.assists,
                parsed.kpis.cs_per_min,
                pd.early,
                pd.mid,
                pd.late
            );
            imported += 1;
        }
        if imported == 0 {
            println!("no matching LCU games imported");
        }
        Ok(())
    })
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
    agent::default_data_dir().ok_or_else(|| "no data folder found, pass --data-dir".to_owned())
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
