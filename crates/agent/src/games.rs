use std::env;
use std::path::PathBuf;

use studio::Game;

/// A PvP match as the log shows it so far.
#[derive(Debug, Clone, PartialEq)]
pub struct PvpMatch {
    pub id: String,
    pub over: bool,
    /// Local time of this PC, `YYYY-MM-DDTHH:mm:ss`.
    pub started_at: Option<String>,
    pub duration_s: f64,
}

/// How the agent reads what a game logs.
#[derive(Debug, Clone, Copy)]
pub(crate) enum LogReading {
    /// One log, kept whole in memory and parsed again at each read. For a log that holds one or a few matches.
    Matches(fn(&str) -> Vec<PvpMatch>),
    /// A folder of logs, each a whole play session. The agent follows the newest by its byte offset and cuts it into
    /// Mythic+ keys as it grows, so it never holds more than the key in progress.
    MythicPlusKeys,
    /// Polls the League of Legends Live Client Data API while the game runs and buffers snapshots as JSONL.
    LiveClientApi,
}

/// Everything the agent knows about one game: how to see it run, where its log is, and how to read matches from it.
#[derive(Debug, Clone, Copy)]
pub struct GameProfile {
    pub game: Game,
    pub process_names: &'static [&'static str],
    default_log: fn() -> Option<PathBuf>,
    reading: LogReading,
}

impl GameProfile {
    pub fn of(game: Game) -> Self {
        match game {
            Game::Dow4 => DOW4,
            Game::Wow => WOW,
            Game::Lol => LOL,
        }
    }

    /// Where the game writes its log on this OS, `None` when the home directory is unknown.
    pub fn default_log(&self) -> Option<PathBuf> {
        (self.default_log)()
    }

    pub(crate) fn reading(&self) -> LogReading {
        self.reading
    }
}

const DOW4: GameProfile = GameProfile {
    game: Game::Dow4,
    process_names: &["DawnOfWar4.exe"],
    default_log: dow4_log,
    reading: LogReading::Matches(dow4_scan),
};

const WOW: GameProfile = GameProfile {
    game: Game::Wow,
    process_names: &["Wow.exe"],
    default_log: wow_logs,
    reading: LogReading::MythicPlusKeys,
};

const LOL: GameProfile = GameProfile {
    game: Game::Lol,
    process_names: &["League of Legends.exe"],
    default_log: lol_log,
    reading: LogReading::LiveClientApi,
};

fn lol_log() -> Option<PathBuf> {
    None
}

/// The `Logs` folder of the retail client in its default install, when it exists. Other installs and OSes
/// are picked by the player.
fn wow_logs() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let programs =
        env::var_os("ProgramFiles(x86)").map_or_else(|| PathBuf::from(r"C:\Program Files (x86)"), PathBuf::from);
    Some(programs.join("World of Warcraft").join("_retail_").join("Logs")).filter(|logs| logs.is_dir())
}

fn dow4_log() -> Option<PathBuf> {
    let windows_rel = ["AppData", "LocalLow", "KingArt GmbH", "DawnOfWar4", "Player.log"];
    if cfg!(windows) {
        return env::var_os("USERPROFILE").map(|home| windows_rel.iter().fold(PathBuf::from(home), |p, s| p.join(s)));
    }
    let home = PathBuf::from(env::var_os("HOME")?);
    if cfg!(target_os = "macos") {
        return Some(home.join("Library/Application Support/KingArt GmbH/DawnOfWar4/Player.log"));
    }
    // Proton prefix of Steam app 2272360.
    let prefix = home.join(".steam/steam/steamapps/compatdata/2272360/pfx/drive_c/users/steamuser");
    Some(windows_rel.iter().fold(prefix, |p, s| p.join(s)))
}

/// `multiplayer_game_started` lists the players, and two humans make a PvP match. `match_result` or
/// `multiplayer_won` decide the outcome, which ends it.
fn dow4_scan(log: &str) -> Vec<PvpMatch> {
    dow4::parse(log)
        .into_iter()
        .filter(|m| m.players.iter().filter(|p| !p.is_ai).count() >= 2)
        .map(|m| PvpMatch {
            over: m.outcome != dow4::Outcome::Incomplete,
            id: m.session_id,
            started_at: m.started_at,
            duration_s: m.duration_s,
        })
        .collect()
}
