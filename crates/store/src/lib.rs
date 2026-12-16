mod media;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use sha2::{Digest, Sha256};
use studio::{Game, MatchSummary};

pub use media::{InvalidSha256, MediaKind, MediaRequest, MediaStatus, Sha256Hex};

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
    #[error("database schema {found} is newer than this build ({supported})")]
    SchemaTooNew { found: u32, supported: u32 },
    #[error("corrupt store: {0}")]
    Corrupt(&'static str),
    #[error("no media announced under this hash")]
    UnknownMedia,
    #[error("media already announced with size {known}, not {announced}")]
    MediaSizeConflict { known: u64, announced: u64 },
    #[error("upload must resume at offset {expected}")]
    OffsetMismatch { expected: u64 },
    #[error("chunk goes past the announced size {size}")]
    MediaOverflow { size: u64 },
    #[error("uploaded bytes do not match the announced SHA-256, upload restarts at 0")]
    ChecksumMismatch,
}

pub type Result<T> = std::result::Result<T, Error>;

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
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ingested {
    pub sha256: String,
    pub match_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoredMatch {
    pub summary: MatchSummary,
    pub detail: serde_json::Value,
}

#[derive(Debug)]
pub struct Store {
    db: Connection,
    dir: PathBuf,
    sources_dir: PathBuf,
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir.join("sources"))?;
        let mut db = Connection::open(dir.join("studio.db"))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&mut db)?;
        Ok(Self { db, dir: dir.to_owned(), sources_dir: dir.join("sources") })
    }

    /// Keeps the raw log and indexes its matches. Re-ingesting the same bytes changes nothing.
    /// A later log that holds an already known match replaces it, since it saw more of it.
    pub fn ingest_log(&mut self, game: Game, log: &[u8]) -> Result<Ingested> {
        let sha256 = hex(&Sha256::digest(log));
        let known: Option<i64> =
            self.db.query_row("SELECT seq FROM sources WHERE sha256 = ?1", [&sha256], |r| r.get(0)).optional()?;
        let parsed = game.parse_log(&String::from_utf8_lossy(log))?;
        let match_ids = parsed.iter().map(|p| p.summary.id.clone()).collect();
        if known.is_some() {
            return Ok(Ingested { sha256, match_ids });
        }

        write_once(&self.source_path(&sha256), log)?;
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
            let log = fs::read(source_path(&self.sources_dir, &sha256))?;
            for p in game.parse_log(&String::from_utf8_lossy(&log))? {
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
        row.map(|(summary, detail)| {
            Ok(StoredMatch { summary: serde_json::from_str(&summary)?, detail: serde_json::from_str(&detail)? })
        })
        .transpose()
    }

    fn source_path(&self, sha256: &str) -> PathBuf {
        source_path(&self.sources_dir, sha256)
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

fn upsert_match(tx: &rusqlite::Transaction<'_>, p: &studio::ParsedMatch, seq: i64) -> Result<()> {
    tx.execute(
        "INSERT INTO matches (game, id, started_at, summary, detail, source_seq) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (game, id) DO UPDATE SET
           started_at = excluded.started_at, summary = excluded.summary,
           detail = excluded.detail, source_seq = excluded.source_seq",
        params![
            p.summary.game.as_str(),
            p.summary.id,
            p.summary.started_at,
            serde_json::to_string(&p.summary)?,
            serde_json::to_string(&p.detail)?,
            seq
        ],
    )?;
    Ok(())
}

fn source_path(dir: &Path, sha256: &str) -> PathBuf {
    dir.join(&sha256[..2]).join(sha256)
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
                "e7a2b7bf5941689bf95368d824987e1fefb1a82eeb4ee7fe6d6bf3a3bfbd3695"
            ],
            "append a new migration instead of editing a shipped one"
        );
    }
}
