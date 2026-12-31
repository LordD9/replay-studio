mod agent;
mod auth;
mod layout;
mod media;
mod reception;
mod retention;

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use studio::{
    BaselineScope, Coaching, EnabledGames, Game, MatchSummary, Preferences, RecordBaseline, Theme, Throughput,
};
use ts_rs::TS;

use layout::Layout;

pub use agent::Agent;
pub use auth::{Account, AccountId, Credentials, Device, DeviceId, DeviceOwner, Role, SessionHit, UnixTime};
pub use media::{
    InvalidSha256, MediaInfo, MediaJob, MediaKind, MediaRequest, MediaStage, MediaState, MediaStatus, MediaStep,
    OnExisting, Sha256Hex, StepOutput, Thumbnail, Trim, hash_file,
};
pub use reception::{PendingStep, Reception, ReceptionState, STALLED_AFTER_S, WorkKind};
pub use retention::{
    Clock, GlobalStorageReport, Pin, PinId, PlannedStep, RetentionAction, RetentionCut, RetentionJob, RetentionOutput,
    RetentionReason, StorageReport, ThumbnailShot,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    UnknownGame(#[from] studio::UnknownGame),
    /// The log is the game's and cannot be read, or a match of it cannot be stored.
    #[error(transparent)]
    Log(#[from] studio::LogError),
    #[error("database schema {found} is newer than this build ({supported})")]
    SchemaTooNew { found: u32, supported: u32 },
    #[error("corrupt store: {0}")]
    Corrupt(&'static str),
    #[error("no media announced under this hash")]
    UnknownMedia,
    #[error("media already announced with size {known}, not {announced}")]
    MediaSizeConflict { known: u64, announced: u64 },
    #[error("this recording was thinned for its other matches, so the server no longer holds it whole")]
    SharedFileThinned,
    #[error("upload must resume at offset {expected}")]
    OffsetMismatch { expected: u64 },
    #[error("chunk goes past the announced size {size}")]
    MediaOverflow { size: u64 },
    #[error("uploaded bytes do not match the announced SHA-256, upload restarts at 0")]
    ChecksumMismatch,
    #[error("no {game} match `{id}`")]
    UnknownMatch { game: Game, id: String },
    #[error(transparent)]
    InvalidCoaching(#[from] studio::InvalidCoaching),
    #[error("the server is already set up")]
    AlreadySetUp,
    #[error("no such account")]
    UnknownAccount,
    #[error("the {game} match `{id}` already has a video, replace it explicitly")]
    MatchHasVideo { game: Game, id: String },
    #[error("no such pin on this match")]
    UnknownPin,
    #[error("the pin ends at {end_s} s, after the match ({duration_s} s)")]
    PinOutsideMatch { end_s: f64, duration_s: f64 },
}

pub type Result<T> = std::result::Result<T, Error>;

/// Key prefix, in `preferences`, of the record baselines.
const BASELINE_PREFIX: &str = "baseline:";

/// Applied in order, one `user_version` each. `shipped_migrations_are_frozen` pins their content.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE sources (
        seq INTEGER PRIMARY KEY,
        sha256 TEXT NOT NULL UNIQUE,
        game TEXT NOT NULL,
        size INTEGER NOT NULL,
        ingested_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    );
    CREATE TABLE matches (
        game TEXT NOT NULL,
        id TEXT NOT NULL,
        started_at TEXT,
        summary TEXT NOT NULL,
        detail TEXT NOT NULL,
        source_seq INTEGER NOT NULL REFERENCES sources(seq),
        PRIMARY KEY (game, id)
    );
    CREATE INDEX matches_started_at ON matches (started_at DESC);
",
    "
    CREATE TABLE media (
        sha256 TEXT PRIMARY KEY,
        game TEXT NOT NULL,
        match_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        size INTEGER NOT NULL CHECK (size >= 0),
        complete INTEGER NOT NULL DEFAULT 0,
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    );
    CREATE INDEX media_match ON media (game, match_id);
",
    "
    CREATE TABLE coaching (
        id INTEGER PRIMARY KEY,
        game TEXT NOT NULL,
        match_id TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    );
    CREATE INDEX coaching_match ON coaching (game, match_id, id);
",
    "
    ALTER TABLE media ADD COLUMN stage TEXT NOT NULL DEFAULT 'raw' CHECK (stage IN ('raw', 'cut', 'compressed'));
    ALTER TABLE media ADD COLUMN failure TEXT;
    ALTER TABLE media ADD COLUMN file_sha256 TEXT;
    ALTER TABLE media ADD COLUMN file_size INTEGER CHECK (file_size >= 0);
    ALTER TABLE media ADD COLUMN duration_s REAL;
    ALTER TABLE media ADD COLUMN match_start_offset_s REAL NOT NULL DEFAULT 0;
    UPDATE media SET file_sha256 = sha256, file_size = size;
",
    "
    ALTER TABLE media ADD COLUMN video_codec TEXT;
    ALTER TABLE media ADD COLUMN video_fps REAL;
    ALTER TABLE media ADD COLUMN video_bitrate_bps INTEGER CHECK (video_bitrate_bps >= 0);
    ALTER TABLE media ADD COLUMN video_width INTEGER CHECK (video_width >= 0);
    ALTER TABLE media ADD COLUMN video_height INTEGER CHECK (video_height >= 0);
",
    "
    CREATE TABLE accounts (
        id INTEGER PRIMARY KEY,
        username TEXT NOT NULL UNIQUE COLLATE NOCASE,
        password_hash TEXT NOT NULL,
        role TEXT NOT NULL CHECK (role IN ('admin', 'member')),
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    );
    CREATE TABLE sessions (
        id_sha256 TEXT PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        expires_at INTEGER NOT NULL,
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    );
    CREATE INDEX sessions_account ON sessions (account_id);
    CREATE TABLE device_tokens (
        id INTEGER PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        name TEXT NOT NULL,
        token_sha256 TEXT NOT NULL UNIQUE,
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
        last_used_at TEXT,
        revoked_at TEXT
    );
    CREATE INDEX device_tokens_account ON device_tokens (account_id);
",
    "
    CREATE TABLE preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL);
",
    "
    ALTER TABLE media ADD COLUMN kept_spans TEXT;
    CREATE TABLE pins (
        id INTEGER PRIMARY KEY,
        game TEXT NOT NULL,
        match_id TEXT NOT NULL,
        start_s REAL,
        end_s REAL,
        created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
        CHECK ((start_s IS NULL AND end_s IS NULL) OR (start_s >= 0 AND end_s > start_s))
    );
    CREATE INDEX pins_match ON pins (game, match_id);
    CREATE TABLE thumbnails (
        media_sha256 TEXT NOT NULL REFERENCES media(sha256),
        match_s REAL NOT NULL,
        file_sha256 TEXT NOT NULL,
        PRIMARY KEY (media_sha256, match_s)
    );
",
    "
    ALTER TABLE media ADD COLUMN replaces_others INTEGER NOT NULL DEFAULT 0;
",
    "
    ALTER TABLE media ADD COLUMN upload_sha256 TEXT;
    UPDATE media SET upload_sha256 = sha256;
    CREATE INDEX media_upload ON media (upload_sha256);
",
    "
    CREATE TABLE receptions (
        sha256 TEXT PRIMARY KEY,
        game TEXT NOT NULL,
        device_id INTEGER REFERENCES device_tokens(id),
        size INTEGER NOT NULL,
        received INTEGER NOT NULL,
        started_at INTEGER NOT NULL,
        last_chunk_at INTEGER,
        finished_at INTEGER,
        failure TEXT
    );
",
    "
    ALTER TABLE media ADD COLUMN match_start_offset_known INTEGER NOT NULL DEFAULT 0;
",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ingested {
    pub sha256: String,
    pub match_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StoredMatch {
    pub summary: MatchSummary,
    #[ts(type = "unknown")]
    pub detail: serde_json::Value,
    /// Oldest first.
    pub coaching: Vec<StoredCoaching>,
    /// Fully uploaded recordings, oldest first.
    pub media: Vec<MediaInfo>,
    /// Oldest first.
    pub pins: Vec<Pin>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StoredCoaching {
    pub id: i64,
    /// UTC, `YYYY-MM-DD HH:MM:SS`.
    pub created_at: String,
    #[serde(flatten)]
    pub coaching: Coaching,
}

#[derive(Debug)]
pub struct Store {
    db: Connection,
    layout: Layout,
    clock: Clock,
    /// Rate of each upload in progress since the server started.
    receiving: HashMap<Sha256Hex, Throughput>,
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        Self::open_with_clock(dir, Clock::system())
    }

    /// Reads the time from `clock`: when media are uploaded and how old they are.
    pub fn open_with_clock(dir: &Path, clock: Clock) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let layout = Layout::new(dir);
        let mut db = Connection::open(layout.db())?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&mut db)?;
        layout.relocate_legacy(&db)?;
        Ok(Self { db, layout, clock, receiving: HashMap::new() })
    }

    /// Keeps the raw log and indexes its matches. Re-ingesting the same bytes changes nothing.
    /// A later log that holds an already known match replaces it, since it saw more of it.
    pub fn ingest_log(&mut self, game: Game, log: &[u8]) -> Result<Ingested> {
        let sha256 = hex(&Sha256::digest(log));
        let known: Option<i64> =
            self.db.query_row("SELECT seq FROM sources WHERE sha256 = ?1", [&sha256], |r| r.get(0)).optional()?;
        let parsed = game.parse_log(log)?;
        let match_ids = parsed.iter().map(|p| p.summary.id.clone()).collect();
        if known.is_some() {
            return Ok(Ingested { sha256, match_ids });
        }

        write_once(&self.layout.log(game, &sha256), log)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO sources (sha256, game, size) VALUES (?1, ?2, ?3)",
            params![sha256, game.as_str(), log.len() as i64],
        )?;
        let seq = tx.last_insert_rowid();
        for p in &parsed {
            upsert_match(&tx, p, seq)?;
        }
        tx.commit()?;
        Ok(Ingested { sha256, match_ids })
    }

    /// Re-derives every match from the stored sources, oldest first, so a parser fix reaches old games.
    pub fn reparse_all(&mut self) -> Result<usize> {
        let sources: Vec<(i64, String, String)> = self
            .db
            .prepare("SELECT seq, sha256, game FROM sources ORDER BY seq")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM matches", [])?;
        let mut count = 0;
        for (seq, sha256, game) in sources {
            let game: Game = game.parse()?;
            let log = fs::read(self.layout.log(game, &sha256))?;
            for p in game.parse_log(&log)? {
                upsert_match(&tx, &p, seq)?;
                count += 1;
            }
        }
        tx.commit()?;
        Ok(count)
    }

    /// Newest first.
    pub fn list_matches(&self, game: Option<Game>, limit: u32) -> Result<Vec<MatchSummary>> {
        let mut stmt = self.db.prepare(
            "SELECT summary FROM matches WHERE ?1 IS NULL OR game = ?1
             ORDER BY started_at IS NULL, started_at DESC, id LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![game.map(Game::as_str), limit], |r| r.get::<_, String>(0))?;
        rows.map(|json| Ok(serde_json::from_str(&json?)?)).collect()
    }

    pub fn get_match(&self, game: Game, id: &str) -> Result<Option<StoredMatch>> {
        let row: Option<(String, String)> = self
            .db
            .query_row("SELECT summary, detail FROM matches WHERE game = ?1 AND id = ?2", [game.as_str(), id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((summary, detail)) = row else { return Ok(None) };
        Ok(Some(StoredMatch {
            summary: serde_json::from_str(&summary)?,
            detail: serde_json::from_str(&detail)?,
            coaching: self.coaching(game, id)?,
            media: self.match_media(game, id)?,
            pins: self.pins(game, id)?,
        }))
    }

    /// Keeps every review, so the history of advice on a match stays readable.
    pub fn save_coaching(&mut self, game: Game, id: &str, coaching: &Coaching) -> Result<i64> {
        let summary: Option<String> = self
            .db
            .query_row("SELECT summary FROM matches WHERE game = ?1 AND id = ?2", [game.as_str(), id], |r| r.get(0))
            .optional()?;
        let summary: MatchSummary = match summary {
            Some(json) => serde_json::from_str(&json)?,
            None => return Err(Error::UnknownMatch { game, id: id.to_owned() }),
        };
        coaching.validate(summary.duration_s)?;
        self.db.execute(
            "INSERT INTO coaching (game, match_id, body) VALUES (?1, ?2, ?3)",
            params![game.as_str(), id, serde_json::to_string(coaching)?],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    /// Each setting is a row holding its JSON, so a setting added later needs no migration. A setting at its
    /// default has no row.
    /// The newest review that has priorities, of a match `player_id` played that started before `started_at`: the
    /// review the next one of that player follows. The match is returned with it.
    pub fn last_prioritised_review(
        &self,
        game: Game,
        player_id: &str,
        started_at: &str,
    ) -> Result<Option<(MatchSummary, StoredCoaching)>> {
        let mut stmt = self.db.prepare(
            "SELECT m.summary, c.id, c.created_at, c.body FROM matches m JOIN coaching c ON c.game = m.game AND c.match_id = m.id
             WHERE m.game = ?1 AND m.started_at < ?2 ORDER BY m.started_at DESC, c.id DESC",
        )?;
        let rows = stmt.query_map([game.as_str(), started_at], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        })?;
        for row in rows {
            let (summary, id, created_at, body) = row?;
            let summary: MatchSummary = serde_json::from_str(&summary)?;
            if !summary.players.iter().any(|p| p.is_local && p.id == player_id) {
                continue;
            }
            let coaching: Coaching = serde_json::from_str(&body)?;
            if !coaching.wow_priorities.is_empty() {
                return Ok(Some((summary, StoredCoaching { id, created_at, coaching })));
            }
        }
        Ok(None)
    }

    pub fn preferences(&self) -> Result<Preferences> {
        let row = |key: &str| -> Result<Option<String>> {
            Ok(self.db.query_row("SELECT value FROM preferences WHERE key = ?1", [key], |r| r.get(0)).optional()?)
        };
        Ok(Preferences {
            language: row("language")?.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or_default(),
            minimap: row("minimap")?.map(|json| serde_json::from_str(&json)).transpose()?,
            minimap_colours: row("minimap_colours")?.map(|json| serde_json::from_str(&json)).transpose()?,
            games: row("games")?.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or_default(),
            accents: row("accents")?.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or_default(),
            theme: row("theme")?.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or_default(),
        })
    }

    pub fn set_preferences(&mut self, preferences: &Preferences) -> Result<()> {
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO preferences (key, value) VALUES ('language', ?1)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [serde_json::to_string(&preferences.language)?],
        )?;
        set_or_clear(&tx, "minimap", preferences.minimap.as_ref().map(serde_json::to_string).transpose()?)?;
        set_or_clear(
            &tx,
            "minimap_colours",
            preferences.minimap_colours.as_ref().map(serde_json::to_string).transpose()?,
        )?;
        set_or_clear(
            &tx,
            "games",
            (preferences.games != EnabledGames::default())
                .then(|| serde_json::to_string(&preferences.games))
                .transpose()?,
        )?;
        set_or_clear(
            &tx,
            "accents",
            (!preferences.accents.is_default()).then(|| serde_json::to_string(&preferences.accents)).transpose()?,
        )?;
        set_or_clear(
            &tx,
            "theme",
            (preferences.theme != Theme::default()).then(|| serde_json::to_string(&preferences.theme)).transpose()?,
        )?;
        tx.commit()?;
        Ok(())
    }

    /// One row per scope, `baseline:<scope>`, so a baseline needs no migration. A row whose scope is no
    /// longer a game, after a game is removed, is left alone and not listed.
    pub fn record_baselines(&self) -> Result<Vec<(BaselineScope, RecordBaseline)>> {
        let mut stmt =
            self.db.prepare("SELECT key, value FROM preferences WHERE key LIKE 'baseline:%' ORDER BY key")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut baselines = Vec::new();
        for row in rows {
            let (key, json) = row?;
            if let Some(scope) = key.strip_prefix(BASELINE_PREFIX).and_then(|s| s.parse().ok()) {
                baselines.push((scope, serde_json::from_str(&json)?));
            }
        }
        Ok(baselines)
    }

    pub fn set_record_baseline(&mut self, scope: BaselineScope, baseline: &RecordBaseline) -> Result<()> {
        self.db.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [format!("{BASELINE_PREFIX}{scope}"), serde_json::to_string(baseline)?],
        )?;
        Ok(())
    }

    /// Nothing happens when the scope has no baseline.
    pub fn remove_record_baseline(&mut self, scope: BaselineScope) -> Result<()> {
        self.db.execute("DELETE FROM preferences WHERE key = ?1", [format!("{BASELINE_PREFIX}{scope}")])?;
        Ok(())
    }

    fn coaching(&self, game: Game, id: &str) -> Result<Vec<StoredCoaching>> {
        let mut stmt = self
            .db
            .prepare("SELECT id, created_at, body FROM coaching WHERE game = ?1 AND match_id = ?2 ORDER BY id")?;
        let rows = stmt.query_map([game.as_str(), id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        rows.map(|row| {
            let (id, created_at, body) = row?;
            Ok(StoredCoaching { id, created_at, coaching: serde_json::from_str(&body)? })
        })
        .collect()
    }
}

fn migrate(db: &mut Connection) -> Result<()> {
    let version: u32 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let supported = MIGRATIONS.len() as u32;
    if version > supported {
        return Err(Error::SchemaTooNew { found: version, supported });
    }
    for (sql, next) in MIGRATIONS.iter().zip(1u32..).skip(version as usize) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", next)?;
        tx.commit()?;
    }
    Ok(())
}

/// Writes the setting's JSON, or deletes its row when the setting is back at its default.
fn set_or_clear(tx: &rusqlite::Transaction<'_>, key: &str, json: Option<String>) -> Result<()> {
    match json {
        Some(json) => tx.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, &json],
        )?,
        None => tx.execute("DELETE FROM preferences WHERE key = ?1", [key])?,
    };
    Ok(())
}

fn upsert_match(tx: &rusqlite::Transaction<'_>, p: &studio::ParsedMatch, seq: i64) -> Result<()> {
    tx.execute(
        "INSERT INTO matches (game, id, started_at, summary, detail, source_seq) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (game, id) DO UPDATE SET
           started_at = excluded.started_at, summary = excluded.summary,
           detail = excluded.detail, source_seq = excluded.source_seq",
        params![
            p.summary.game().as_str(),
            p.summary.id,
            p.summary.started_at,
            serde_json::to_string(&p.summary)?,
            serde_json::to_string(&p.detail)?,
            seq
        ],
    )?;
    Ok(())
}

/// Content-addressed, so an existing file already holds these bytes.
fn write_once(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    let dir = path.parent().ok_or_else(|| io::Error::other("source path has no parent"))?;
    fs::create_dir_all(dir)?;
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    fs::rename(tmp, path)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    #[test]
    fn shipped_migrations_are_frozen() {
        let hashes: Vec<String> = super::MIGRATIONS.iter().map(|m| super::hex(&Sha256::digest(m))).collect();
        assert_eq!(
            hashes,
            [
                "8093aeb08f471e8b84a207aa04c20651b34a6293cc307bf30a09bfba93e2e313",
                "e7a2b7bf5941689bf95368d824987e1fefb1a82eeb4ee7fe6d6bf3a3bfbd3695",
                "74fa9b8bfcdc67c4d560362c3a8677d0d6a7f120864f3e5ac3417b6b1684a5f5",
                "9f63f8b121986dbb225170c6d51af7800f73f36a5f254be34a0ed4e2e715b301",
                "a0fb1b3e67feac2ec721079550b5cf3ec32e9cea3939a705c9fd011de50ec9de",
                "b8f00ec7fe18f0f0169e473580caf0e2454d531ef0ecffd6e2df66ab03b5c851",
                "b8a7c27f7f8acf53aef06a8dc0ccd0469cfaaa887e41ec05fa7ecb15581fe227",
                "ecd91e2f2d679c9ae65a528cb3814888f99f9ac48688c773fea1eb6730f0a4f2",
                "1bcce6aa346568ee221d236ca9a19dbeeef9ab3f608629bf1fbdb2e33a2055de",
                "d2eae70fa667b480fd6d554522efb2ef949b709a369d0c2acc1f24c68213e4f0",
                "d8101c05bc65bdf208e0ef258b6c57fef8b21f105b0f6aa5ed04e91b979c791f",
                "dada0c81ae804c64d14ce0934bcc4e9694df27e9333f962f2f7b700a5d613dfa"
            ],
            "append a new migration instead of editing a shipped one"
        );
    }
}
