use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use studio::{Game, MatchSummary, Span, Spans, VideoStream};
use ts_rs::TS;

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
    pub fn of(bytes: &[u8]) -> Self {
        Self(hex(&Sha256::digest(bytes)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MediaKind {
    Recording,
}

impl MediaKind {
    const ALL: [MediaKind; 1] = [MediaKind::Recording];

    fn as_str(self) -> &'static str {
        match self {
            MediaKind::Recording => "recording",
        }
    }

    fn from_sql(s: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s).ok_or(Error::Corrupt("unknown media kind"))
    }
}

/// Which file a media serves. Each stage replaces the file of the previous one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MediaStage {
    /// As uploaded.
    Raw,
    /// Stream-copied to MP4, no re-encode.
    Cut,
    /// Re-encoded with the game's profile.
    Compressed,
}

impl MediaStage {
    const ALL: [MediaStage; 3] = [MediaStage::Raw, MediaStage::Cut, MediaStage::Compressed];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            MediaStage::Raw => "raw",
            MediaStage::Cut => "cut",
            MediaStage::Compressed => "compressed",
        }
    }

    fn from_sql(s: &str) -> Result<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s).ok_or(Error::Corrupt("unknown media stage"))
    }

    /// The step left for a media at `stage` with `video` probed, from its columns.
    pub(crate) fn next_step_of(game: Game, stage: &str, video: VideoColumns) -> Result<Option<MediaStep>> {
        Ok(Self::from_sql(stage)?.next_step(game, video_from_sql(video)?.as_ref()))
    }

    /// A cut whose video already meets the game's recording target is final.
    fn next_step(self, game: Game, video: Option<&VideoStream>) -> Option<MediaStep> {
        match self {
            MediaStage::Raw => Some(MediaStep::Cut),
            MediaStage::Cut if video.is_some_and(|v| game.recording_target().is_met_by(v)) => None,
            MediaStage::Cut => Some(MediaStep::Compress),
            MediaStage::Compressed => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "stage", rename_all = "snake_case")]
#[ts(export)]
pub enum MediaState {
    Raw,
    /// The `Compress` step comes next.
    Cut,
    /// Final, re-encoded with the game's profile.
    Compressed,
    /// Final, the `Cut` file: the recording already met the game's target, so it is not re-encoded.
    Copied,
    /// Re-encoded with only the spans in `MediaInfo::kept`, by the retention rules.
    Thinned,
    /// No span was left to keep, so the file is gone. The thumbnails stay.
    Dropped,
    /// The step after `kept` failed. The `kept` file is still served, and the step runs again at the next start.
    Failed {
        kept: MediaStage,
        reason: String,
    },
}

impl MediaState {
    fn new(stage: MediaStage, next: Option<MediaStep>, failure: Option<String>, kept: Option<&Spans>) -> Self {
        match (stage, next, failure) {
            (kept, _, Some(reason)) => MediaState::Failed { kept, reason },
            _ if kept.is_some_and(Spans::is_empty) => MediaState::Dropped,
            _ if kept.is_some() => MediaState::Thinned,
            (MediaStage::Raw, _, None) => MediaState::Raw,
            (MediaStage::Cut, Some(_), None) => MediaState::Cut,
            (MediaStage::Cut, None, None) => MediaState::Copied,
            (MediaStage::Compressed, _, None) => MediaState::Compressed,
        }
    }
}

/// A fully uploaded media, as the match page sees it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MediaInfo {
    /// SHA-256 of the uploaded file. It names the media for its whole life, while the file it serves changes.
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
    pub kind: MediaKind,
    pub state: MediaState,
    /// Bytes of the file served now.
    pub size: u64,
    /// Of the file served now. `None` until a processing step has probed it.
    pub duration_s: Option<f64>,
    /// Video second at which match second 0 happens.
    pub match_start_offset_s: f64,
    /// Of the file served now. `None` until a processing step has probed it.
    pub video: Option<VideoStream>,
    /// The match spans the file still holds, back to back. `None` while it holds the whole recording.
    /// Match second `t` in `kept[i]` is then video second `t - kept[i].start_s` plus the lengths of
    /// `kept[..i]`.
    pub kept: Option<Vec<Span>>,
    /// One frame per fight a retention step removed, oldest first.
    pub thumbnails: Vec<Thumbnail>,
}

/// A JPEG frame of a span the recording no longer holds.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Thumbnail {
    /// Match second of the frame.
    pub match_s: f64,
    /// Served at `/api/v1/media/{media}/thumbnails/{sha256}`.
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
}

/// One processing step, from the file a media serves to the next stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaStep {
    Cut,
    Compress,
}

impl MediaStep {
    pub fn target(self) -> MediaStage {
        match self {
            MediaStep::Cut => MediaStage::Cut,
            MediaStep::Compress => MediaStage::Compressed,
        }
    }

    fn source(self) -> MediaStage {
        match self {
            MediaStep::Cut => MediaStage::Raw,
            MediaStep::Compress => MediaStage::Cut,
        }
    }
}

/// The next step to run. The worker writes `output`, checks it, then hands it back with [`StepOutput`].
#[derive(Debug, Clone, PartialEq)]
pub struct MediaJob {
    pub sha256: Sha256Hex,
    pub game: Game,
    pub step: MediaStep,
    pub input: PathBuf,
    input_sha256: Sha256Hex,
    /// Outside the content-addressed files until the step is committed.
    pub output: PathBuf,
    /// The part of the input a `Cut` keeps. `None` keeps all of it.
    pub trim: Option<Trim>,
}

/// Seconds kept before and after the match when a recording is cut down to it.
const TRIM_PADDING_S: f64 = 30.0;

/// A window of the input video, in its seconds. `end_s` may run past the input, which then ends first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trim {
    pub start_s: f64,
    pub end_s: f64,
}

impl Trim {
    /// The match from `offset_s`, video second of its start, for `duration_s`, with [`TRIM_PADDING_S`] on
    /// each side.
    fn around(offset_s: f64, duration_s: f64) -> Self {
        Self { start_s: (offset_s - TRIM_PADDING_S).max(0.0), end_s: offset_s + duration_s.max(0.0) + TRIM_PADDING_S }
    }
}

/// The file a new media of a shared upload starts from.
struct SharedFile {
    file: Sha256Hex,
    file_size: u64,
    complete: bool,
}

/// A checked step output.
#[derive(Debug, Clone, PartialEq)]
pub struct StepOutput {
    pub sha256: Sha256Hex,
    pub duration_s: f64,
    pub video: VideoStream,
}

/// Announces a file before its bytes, so the upload can resume after any interruption.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MediaRequest {
    pub game: Game,
    pub match_id: String,
    pub kind: MediaKind,
    pub sha256: Sha256Hex,
    pub size: u64,
    /// Video second at which match second 0 happens. `None` when the recorder could not tell: the store reads
    /// it as 0 and never trims the recording of a single match around it.
    #[serde(default)]
    pub match_start_offset_s: Option<f64>,
}

/// What to do when the match already has a video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnExisting {
    /// Refuse with [`Error::MatchHasVideo`].
    Refuse,
    /// Delete the other videos of the match once this one is fully uploaded.
    Replace,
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
    /// Idempotent: announcing a known file for the same match returns where its upload stands. A file
    /// already announced for another match is shared: it uploads once and each match gets its own media.
    pub fn begin_media(&mut self, req: &MediaRequest) -> Result<MediaStatus> {
        let status = match self.announced(req)? {
            Some(status) => status,
            None => self.insert_media(req, false)?,
        };
        self.reception_begun(req.game, &status)?;
        Ok(status)
    }

    /// Announces a video for a match the store already has. With [`OnExisting::Refuse`], a match that
    /// already has a video, even one still uploading, gets [`Error::MatchHasVideo`]. Idempotent and shared
    /// like [`Store::begin_media`].
    pub fn attach_media(&mut self, req: &MediaRequest, on_existing: OnExisting) -> Result<MediaStatus> {
        let status = match self.announced(req)? {
            Some(status) => status,
            None => self.insert_attached(req, on_existing)?,
        };
        self.reception_begun(req.game, &status)?;
        Ok(status)
    }

    fn insert_attached(&mut self, req: &MediaRequest, on_existing: OnExisting) -> Result<MediaStatus> {
        let known: Option<i64> = self
            .db
            .query_row("SELECT 1 FROM matches WHERE game = ?1 AND id = ?2", [req.game.as_str(), &req.match_id], |r| {
                r.get(0)
            })
            .optional()?;
        if known.is_none() {
            return Err(Error::UnknownMatch { game: req.game, id: req.match_id.clone() });
        }
        let videos: i64 = self.db.query_row(
            "SELECT COUNT(*) FROM media WHERE game = ?1 AND match_id = ?2",
            [req.game.as_str(), &req.match_id],
            |r| r.get(0),
        )?;
        if videos > 0 && on_existing == OnExisting::Refuse {
            return Err(Error::MatchHasVideo { game: req.game, id: req.match_id.clone() });
        }
        self.insert_media(req, on_existing == OnExisting::Replace)
    }

    /// Where the upload stands when this match already has a media for the file.
    fn announced(&self, req: &MediaRequest) -> Result<Option<MediaStatus>> {
        let known: Option<i64> = self
            .db
            .query_row(
                "SELECT size FROM media WHERE upload_sha256 = ?1 AND game = ?2 AND match_id = ?3",
                [req.sha256.as_str(), req.game.as_str(), &req.match_id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(known) = known.map(from_sql).transpose()? else { return Ok(None) };
        if known != req.size {
            return Err(Error::MediaSizeConflict { known, announced: req.size });
        }
        self.media_status(&req.sha256)?.ok_or(Error::UnknownMedia).map(Some)
    }

    /// The media of another match that holds the whole file `req` announces, preferring the one still raw.
    fn shared_with(&self, req: &MediaRequest) -> Result<Option<SharedFile>> {
        let mut stmt = self.db.prepare(
            "SELECT size, file_sha256, file_size, complete, kept_spans IS NULL FROM media
             WHERE upload_sha256 = ?1 AND game = ?2
             ORDER BY kept_spans IS NULL DESC, stage = 'raw' DESC, rowid LIMIT 1",
        )?;
        let row = stmt
            .query_row([req.sha256.as_str(), req.game.as_str()], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get(3)?, r.get::<_, bool>(4)?))
            })
            .optional()?;
        let Some((size, file, file_size, complete, whole)) = row else { return Ok(None) };
        let known = from_sql(size)?;
        if known != req.size {
            return Err(Error::MediaSizeConflict { known, announced: req.size });
        }
        if !whole {
            return Err(Error::SharedFileThinned);
        }
        let file = file.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
        Ok(Some(SharedFile { file, file_size: from_sql(file_size)?, complete }))
    }

    fn insert_media(&mut self, req: &MediaRequest, replaces_others: bool) -> Result<MediaStatus> {
        let shared = self.shared_with(req)?;
        let (id, file, file_size, complete) = match &shared {
            None => (req.sha256.clone(), req.sha256.clone(), req.size, false),
            Some(s) => (
                Sha256Hex::of(format!("{}\n{}\n{}", req.sha256, req.game, req.match_id).as_bytes()),
                s.file.clone(),
                s.file_size,
                s.complete,
            ),
        };
        self.db.execute(
            "INSERT INTO media (sha256, upload_sha256, game, match_id, kind, size, file_sha256, file_size, complete,
                created_at, match_start_offset_s, replaces_others, match_start_offset_known)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, datetime(?10, 'unixepoch'), ?11, ?12, ?13)",
            params![
                id.as_str(),
                req.sha256.as_str(),
                req.game.as_str(),
                req.match_id,
                req.kind.as_str(),
                to_sql(req.size)?,
                file.as_str(),
                to_sql(file_size)?,
                complete,
                self.clock.now(),
                req.match_start_offset_s.unwrap_or(0.0),
                replaces_others,
                req.match_start_offset_s.is_some(),
            ],
        )?;
        if shared.is_none() {
            fs::create_dir_all(self.layout.partial_dir(req.game))?;
            File::create(self.layout.partial(req.game, &req.sha256))?.sync_all()?;
        }
        if complete && replaces_others {
            self.remove_others(req.game, &id)?;
        }
        self.media_status(&req.sha256)?.ok_or(Error::UnknownMedia)
    }

    /// Deletes the other media of the match of `sha256`, their files and their thumbnails.
    fn remove_others(&mut self, game: Game, sha256: &Sha256Hex) -> Result<()> {
        let mut stmt = self.db.prepare(
            "SELECT o.sha256, o.file_sha256, o.upload_sha256 FROM media m JOIN media o
               ON o.game = m.game AND o.match_id = m.match_id AND o.sha256 != m.sha256
             WHERE m.sha256 = ?1",
        )?;
        let others: Vec<(String, String, String)> = stmt
            .query_map([sha256.as_str()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        drop(stmt);
        for (other, file, upload) in others {
            let other: Sha256Hex = other.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
            let upload: Sha256Hex = upload.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
            let mut files = vec![file];
            let mut stmt = self.db.prepare("SELECT file_sha256 FROM thumbnails WHERE media_sha256 = ?1")?;
            files.extend(
                stmt.query_map([other.as_str()], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?,
            );
            drop(stmt);
            let tx = self.db.transaction()?;
            tx.execute("DELETE FROM thumbnails WHERE media_sha256 = ?1", [other.as_str()])?;
            tx.execute("DELETE FROM media WHERE sha256 = ?1", [other.as_str()])?;
            tx.commit()?;
            if self.media_upload(&upload)?.is_none() {
                remove_if_present(&self.layout.partial(game, &upload))?;
            }
            for file in files {
                let file: Sha256Hex = file.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
                if !self.file_in_use(&file)? {
                    remove_if_present(&self.layout.media(game, &file))?;
                }
            }
        }
        Ok(())
    }

    pub fn media_status(&self, sha256: &Sha256Hex) -> Result<Option<MediaStatus>> {
        Ok(self.media_upload(sha256)?.map(|(_, status)| status))
    }

    /// The upload of the file `sha256`, or of the media it names. Its status names the uploaded file.
    fn media_upload(&self, sha256: &Sha256Hex) -> Result<Option<(Game, MediaStatus)>> {
        let row: Option<(String, i64, bool, String)> = self
            .db
            .query_row(
                "SELECT game, size, complete, upload_sha256 FROM media
                 WHERE upload_sha256 = ?1 OR sha256 = ?1 ORDER BY upload_sha256 = ?1 DESC LIMIT 1",
                [sha256.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((game, size, complete, upload)) = row else { return Ok(None) };
        let game: Game = game.parse()?;
        let upload: Sha256Hex = upload.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
        let size = from_sql(size)?;
        let offset = if complete { size } else { partial_len(&self.layout.partial(game, &upload))? };
        Ok(Some((game, MediaStatus { sha256: upload, size, offset, complete })))
    }

    /// Appends `chunk` at `offset` of the file `sha256`. On the last byte the whole file is hashed; a
    /// mismatch discards it. A match completes every media of the file.
    pub fn append_media(&mut self, sha256: &Sha256Hex, offset: u64, chunk: &[u8]) -> Result<MediaStatus> {
        let (game, status) = self.media_upload(sha256)?.ok_or(Error::UnknownMedia)?;
        let sha256 = &status.sha256.clone();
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

        let partial = self.layout.partial(game, sha256);
        let mut file = OpenOptions::new().append(true).open(&partial)?;
        file.write_all(chunk)?;
        file.sync_all()?;
        if end < status.size {
            self.reception_chunk(sha256, end, false)?;
            return Ok(MediaStatus { offset: end, ..status });
        }

        if hash_file(&partial)? != *sha256 {
            File::create(&partial)?.sync_all()?;
            self.reception_failed(sha256, &Error::ChecksumMismatch.to_string())?;
            return Err(Error::ChecksumMismatch);
        }
        let done = self.layout.media(game, sha256);
        if let Some(dir) = done.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::rename(&partial, &done)?;
        self.db.execute("UPDATE media SET complete = 1 WHERE upload_sha256 = ?1", [sha256.as_str()])?;
        let mut stmt = self.db.prepare("SELECT sha256 FROM media WHERE upload_sha256 = ?1 AND replaces_others")?;
        let replacing: Vec<String> =
            stmt.query_map([sha256.as_str()], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        drop(stmt);
        for media in replacing {
            self.remove_others(game, &media.parse().map_err(|_| Error::Corrupt("invalid media hash"))?)?;
        }
        self.reception_chunk(sha256, end, true)?;
        Ok(MediaStatus { offset: end, complete: true, ..status })
    }

    /// Where the file with these bytes lives, uploaded or produced by a step.
    pub fn media_path(&self, game: Game, sha256: &Sha256Hex) -> PathBuf {
        self.layout.media(game, sha256)
    }

    /// Fully uploaded media of a match, oldest first.
    pub fn match_media(&self, game: Game, id: &str) -> Result<Vec<MediaInfo>> {
        let mut stmt = self.db.prepare(&format!(
            "SELECT sha256, kind, stage, failure, file_size, duration_s, match_start_offset_s, kept_spans, {VIDEO_COLUMNS}
             FROM media WHERE game = ?1 AND match_id = ?2 AND complete = 1 ORDER BY created_at, rowid",
        ))?;
        let rows = stmt.query_map([game.as_str(), id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, Option<f64>>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, Option<String>>(7)?,
                video_columns(r, 8)?,
            ))
        })?;
        rows.map(|row| {
            let (sha256, kind, stage, failure, size, duration_s, match_start_offset_s, kept, video) = row?;
            let sha256: Sha256Hex = sha256.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
            let stage = MediaStage::from_sql(&stage)?;
            let video = video_from_sql(video)?;
            let kept: Option<Spans> = kept.map(|json| serde_json::from_str(&json)).transpose()?;
            Ok(MediaInfo {
                thumbnails: self.thumbnails(&sha256)?,
                sha256,
                kind: MediaKind::from_sql(&kind)?,
                state: MediaState::new(stage, stage.next_step(game, video.as_ref()), failure, kept.as_ref()),
                size: from_sql(size)?,
                duration_s,
                match_start_offset_s,
                video,
                kept: kept.map(Vec::from),
            })
        })
        .collect()
    }

    fn thumbnails(&self, media: &Sha256Hex) -> Result<Vec<Thumbnail>> {
        let mut stmt =
            self.db.prepare("SELECT match_s, file_sha256 FROM thumbnails WHERE media_sha256 = ?1 ORDER BY match_s")?;
        let rows = stmt.query_map([media.as_str()], |r| Ok((r.get::<_, f64>(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (match_s, sha256) = row?;
            Ok(Thumbnail { match_s, sha256: sha256.parse().map_err(|_| Error::Corrupt("invalid thumbnail hash"))? })
        })
        .collect()
    }

    /// The file a fully uploaded media serves now.
    pub fn media_file(&self, sha256: &Sha256Hex) -> Result<Option<PathBuf>> {
        let row: Option<(String, String)> = self
            .db
            .query_row(
                "SELECT game, file_sha256 FROM media
                 WHERE sha256 = ?1 AND complete = 1 AND (kept_spans IS NULL OR kept_spans != '[]')",
                [sha256.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        row.map(|(game, file)| {
            Ok(self.layout.media(game.parse()?, &file.parse().map_err(|_| Error::Corrupt("invalid media hash"))?))
        })
        .transpose()
    }

    /// The oldest fully uploaded media with a step left and no failure, if any. A recording shared by
    /// several matches is cut down to each one. A recording of one match is cut down to it only when its
    /// offset was announced, since an offset read as 0 could cut real footage.
    pub fn next_media_job(&self) -> Result<Option<MediaJob>> {
        let mut stmt = self.db.prepare(&format!(
            "SELECT m.sha256, m.game, m.stage, m.file_sha256, m.match_start_offset_s, x.summary,
                EXISTS (SELECT 1 FROM media o WHERE o.upload_sha256 = m.upload_sha256 AND o.sha256 != m.sha256),
                m.match_start_offset_known, {VIDEO_COLUMNS}
             FROM media m LEFT JOIN matches x ON x.game = m.game AND x.id = m.match_id
             WHERE m.complete = 1 AND m.stage != 'compressed' AND m.failure IS NULL AND m.kept_spans IS NULL
             ORDER BY m.created_at, m.rowid",
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, f64>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, bool>(6)?,
                r.get::<_, bool>(7)?,
                video_columns(r, 8)?,
            ))
        })?;
        for row in rows {
            let (sha256, game, stage, file, offset_s, summary, shared, offset_known, video) = row?;
            let game: Game = game.parse()?;
            let Some(step) = MediaStage::from_sql(&stage)?.next_step(game, video_from_sql(video)?.as_ref()) else {
                continue;
            };
            let sha256: Sha256Hex = sha256.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
            let file: Sha256Hex = file.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
            let summary: Option<MatchSummary> = summary.map(|json| serde_json::from_str(&json)).transpose()?;
            let trim = summary
                .filter(|_| step == MediaStep::Cut && (shared || offset_known))
                .map(|summary| Trim::around(offset_s, summary.duration_s));
            fs::create_dir_all(self.layout.work_dir(game))?;
            return Ok(Some(MediaJob {
                output: self.layout.work_output(game, &sha256, step.target()),
                input: self.layout.media(game, &file),
                input_sha256: file,
                sha256,
                game,
                step,
                trim,
            }));
        }
        Ok(None)
    }

    /// Moves the checked output to its content address, points the media at it, then deletes the input.
    pub fn finish_media_step(&mut self, job: &MediaJob, output: &StepOutput) -> Result<()> {
        let done = self.layout.media(job.game, &output.sha256);
        if done.exists() {
            fs::remove_file(&job.output)?;
        } else {
            if let Some(dir) = done.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::rename(&job.output, &done)?;
        }
        let file = OpenOptions::new().write(true).open(&done)?;
        file.sync_all()?;
        let size = to_sql(file.metadata()?.len())?;
        let updated = self.db.execute(
            "UPDATE media SET stage = ?2, file_sha256 = ?3, file_size = ?4, duration_s = ?5, failure = NULL,
                video_codec = ?7, video_fps = ?8, video_bitrate_bps = ?9, video_width = ?10, video_height = ?11,
                match_start_offset_s = match_start_offset_s - ?12
             WHERE sha256 = ?1 AND stage = ?6",
            params![
                job.sha256.as_str(),
                job.step.target().as_str(),
                output.sha256.as_str(),
                size,
                output.duration_s,
                job.step.source().as_str(),
                output.video.codec,
                output.video.fps,
                to_sql(output.video.bitrate_bps)?,
                output.video.width,
                output.video.height,
                job.trim.map_or(0.0, |trim| trim.start_s),
            ],
        )?;
        if updated == 1 && done != job.input && !self.file_in_use(&job.input_sha256)? {
            remove_if_present(&job.input)?;
        }
        Ok(())
    }

    /// Records why a step failed and drops its output. The input stays, so the media still plays.
    pub fn fail_media_step(&mut self, job: &MediaJob, reason: &str) -> Result<()> {
        self.db.execute("UPDATE media SET failure = ?2 WHERE sha256 = ?1", params![job.sha256.as_str(), reason])?;
        remove_if_present(&job.output)
    }

    /// Clears every failure so their steps run again. Returns how many.
    pub fn retry_failed_media(&mut self) -> Result<usize> {
        Ok(self.db.execute("UPDATE media SET failure = NULL WHERE failure IS NOT NULL", [])?)
    }
}

fn partial_len(path: &std::path::Path) -> Result<u64> {
    match fs::metadata(path) {
        Ok(m) => Ok(m.len()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Reads the whole file. Several seconds for a recording, so call it without holding the store.
pub fn hash_file(path: &Path) -> io::Result<Sha256Hex> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(Sha256Hex(hex(&hasher.finalize())));
        }
        hasher.update(&buf[..n]);
    }
}

pub(crate) const VIDEO_COLUMNS: &str = "video_codec, video_fps, video_bitrate_bps, video_width, video_height";

pub(crate) type VideoColumns = (Option<String>, Option<f64>, Option<i64>, Option<u32>, Option<u32>);

/// The five `VIDEO_COLUMNS`, starting at column `first`.
pub(crate) fn video_columns(r: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<VideoColumns> {
    Ok((r.get(first)?, r.get(first + 1)?, r.get(first + 2)?, r.get(first + 3)?, r.get(first + 4)?))
}

fn video_from_sql(columns: VideoColumns) -> Result<Option<VideoStream>> {
    match columns {
        (Some(codec), Some(fps), Some(bitrate), Some(width), Some(height)) => {
            Ok(Some(VideoStream { codec, fps, bitrate_bps: from_sql(bitrate)?, width, height }))
        }
        (None, None, None, None, None) => Ok(None),
        _ => Err(Error::Corrupt("partial video probe")),
    }
}

pub(crate) fn to_sql(n: u64) -> Result<i64> {
    i64::try_from(n).map_err(|_| Error::MediaOverflow { size: n })
}

pub(crate) fn from_sql(n: i64) -> Result<u64> {
    u64::try_from(n).map_err(|_| Error::Corrupt("negative media size"))
}

/// The pipeline has no step left for this stage, so retention may work on it.
pub(crate) fn is_final(game: Game, stage: &str, video: VideoColumns) -> Result<bool> {
    Ok(MediaStage::from_sql(stage)?.next_step(game, video_from_sql(video)?.as_ref()).is_none())
}
