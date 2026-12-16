use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::str::FromStr;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use studio::Game;

use crate::{Error, Result, Store, hex};

/// Lowercase hex SHA-256. Validated on construction, so it is always safe as a file name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256Hex(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a lowercase hex SHA-256")]
pub struct InvalidSha256(pub String);

impl FromStr for Sha256Hex {
    type Err = InvalidSha256;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            Ok(Self(s.to_owned()))
        } else {
            Err(InvalidSha256(s.to_owned()))
        }
    }
}

impl TryFrom<String> for Sha256Hex {
    type Error = InvalidSha256;

    fn try_from(s: String) -> std::result::Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<Sha256Hex> for String {
    fn from(s: Sha256Hex) -> Self {
        s.0
    }
}

impl fmt::Display for Sha256Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Sha256Hex {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Recording,
}

impl MediaKind {
    fn as_str(self) -> &'static str {
        match self {
            MediaKind::Recording => "recording",
        }
    }
}

/// Announces a file before its bytes, so the upload can resume after any interruption.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MediaRequest {
    pub game: Game,
    pub match_id: String,
    pub kind: MediaKind,
    pub sha256: Sha256Hex,
    pub size: u64,
}

/// `offset` is how many bytes the server holds. The client sends from there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MediaStatus {
    pub sha256: Sha256Hex,
    pub size: u64,
    pub offset: u64,
    pub complete: bool,
}

impl Store {
    /// Idempotent: announcing a known file returns where its upload stands.
    pub fn begin_media(&mut self, req: &MediaRequest) -> Result<MediaStatus> {
        if let Some(known) = self.media_size(&req.sha256)? {
            if known != req.size {
                return Err(Error::MediaSizeConflict { known, announced: req.size });
            }
            return self.media_status(&req.sha256)?.ok_or(Error::UnknownMedia);
        }
        self.db.execute(
            "INSERT INTO media (sha256, game, match_id, kind, size) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![req.sha256.as_str(), req.game.as_str(), req.match_id, req.kind.as_str(), to_sql(req.size)?],
        )?;
        fs::create_dir_all(self.dir.join("media/partial"))?;
        File::create(self.partial_path(&req.sha256))?.sync_all()?;
        self.media_status(&req.sha256)?.ok_or(Error::UnknownMedia)
    }

    pub fn media_status(&self, sha256: &Sha256Hex) -> Result<Option<MediaStatus>> {
        let row: Option<(i64, bool)> = self
            .db
            .query_row("SELECT size, complete FROM media WHERE sha256 = ?1", [sha256.as_str()], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((size, complete)) = row else { return Ok(None) };
        let size = from_sql(size)?;
        let offset = if complete { size } else { partial_len(&self.partial_path(sha256))? };
        Ok(Some(MediaStatus { sha256: sha256.clone(), size, offset, complete }))
    }

    /// Appends `chunk` at `offset`. On the last byte the whole file is hashed; a mismatch discards it.
    pub fn append_media(&mut self, sha256: &Sha256Hex, offset: u64, chunk: &[u8]) -> Result<MediaStatus> {
        let status = self.media_status(sha256)?.ok_or(Error::UnknownMedia)?;
        if offset != status.offset {
            return Err(Error::OffsetMismatch { expected: status.offset });
        }
        if status.complete {
            return Ok(status);
        }
        let end = offset + chunk.len() as u64;
        if end > status.size {
            return Err(Error::MediaOverflow { size: status.size });
        }

        let partial = self.partial_path(sha256);
        let mut file = OpenOptions::new().append(true).open(&partial)?;
        file.write_all(chunk)?;
        file.sync_all()?;
        if end < status.size {
            return Ok(MediaStatus { offset: end, ..status });
        }

        if hash_file(&partial)? != sha256.as_str() {
            File::create(&partial)?.sync_all()?;
            return Err(Error::ChecksumMismatch);
        }
        let done = self.media_path(sha256);
        if let Some(dir) = done.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::rename(&partial, &done)?;
        self.db.execute("UPDATE media SET complete = 1 WHERE sha256 = ?1", [sha256.as_str()])?;
        Ok(MediaStatus { offset: end, complete: true, ..status })
    }

    pub fn media_path(&self, sha256: &Sha256Hex) -> PathBuf {
        let s = sha256.as_str();
        self.dir.join("media").join(&s[..2]).join(s)
    }

    fn partial_path(&self, sha256: &Sha256Hex) -> PathBuf {
        self.dir.join("media/partial").join(sha256.as_str())
    }

    fn media_size(&self, sha256: &Sha256Hex) -> Result<Option<u64>> {
        let size: Option<i64> = self
            .db
            .query_row("SELECT size FROM media WHERE sha256 = ?1", [sha256.as_str()], |r| r.get(0))
            .optional()?;
        size.map(from_sql).transpose()
    }
}

fn partial_len(path: &std::path::Path) -> Result<u64> {
    match fs::metadata(path) {
        Ok(m) => Ok(m.len()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e.into()),
    }
}

fn hash_file(path: &std::path::Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hex(&hasher.finalize()));
        }
        hasher.update(&buf[..n]);
    }
}

fn to_sql(n: u64) -> Result<i64> {
    i64::try_from(n).map_err(|_| Error::MediaOverflow { size: n })
}

fn from_sql(n: i64) -> Result<u64> {
    u64::try_from(n).map_err(|_| Error::Corrupt("negative media size"))
}
