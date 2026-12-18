use std::time::Duration;

use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use studio::Game;
use ts_rs::TS;

use crate::media::{MediaStage, MediaStatus, MediaStep, VIDEO_COLUMNS, from_sql, to_sql, video_columns};
use crate::{DeviceId, Error, Result, Sha256Hex, Store, UnixTime};

/// An upload in progress with no chunk for this long is stalled.
pub const STALLED_AFTER_S: i64 = 120;
/// Finished and failed uploads stay listed this long.
const RECENT_S: i64 = 7 * 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum ReceptionState {
    Receiving {
        /// Seconds since the last chunk, or since the upload began before the first one.
        idle_s: u64,
        /// No chunk for [`STALLED_AFTER_S`] or more.
        stalled: bool,
    },
    Complete,
    /// The last chunk completed the file but its SHA-256 differed, so the server dropped the bytes. The
    /// sender starts again from 0.
    Failed {
        reason: String,
    },
}

/// One file a device sends, as `/api/v1/media/receptions` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Reception {
    /// SHA-256 of the file sent.
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
    pub game: Game,
    /// The matches this file is the video of.
    pub match_ids: Vec<String>,
    /// Name of the device token that announced the upload. `None` for a browser or the bootstrap token.
    pub device: Option<String>,
    pub size: u64,
    pub received: u64,
    /// Over the last 30 s of chunks. `None` until two chunks arrived since the server started.
    pub rate_bps: Option<u64>,
    /// Unix seconds, like the two below.
    pub started_at: UnixTime,
    pub last_chunk_at: Option<UnixTime>,
    pub finished_at: Option<UnixTime>,
    pub state: ReceptionState,
}

/// What a media worker step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkKind {
    Cut,
    Compress,
    Thin,
    Drop,
}

impl From<MediaStep> for WorkKind {
    fn from(step: MediaStep) -> Self {
        match step {
            MediaStep::Cut => WorkKind::Cut,
            MediaStep::Compress => WorkKind::Compress,
        }
    }
}

/// A recording the media worker still has a step for, or whose last step failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PendingStep {
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
    pub game: Game,
    pub match_id: String,
    /// `None` for a failed retention step: the next pass plans it again.
    pub step: Option<WorkKind>,
    /// Why the last attempt failed. It runs again when the server restarts.
    pub failure: Option<String>,
}

type Row = (String, String, Option<String>, i64, i64, i64, Option<i64>, Option<i64>, Option<String>);

impl Store {
    /// A file announced and not complete: notes when it began, or where it resumes.
    pub(crate) fn reception_begun(&mut self, game: Game, status: &MediaStatus) -> Result<()> {
        if status.complete {
            return Ok(());
        }
        let now = self.clock.now();
        self.db.execute(
            "INSERT INTO receptions (sha256, game, size, received, started_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (sha256) DO UPDATE SET received = excluded.received, finished_at = NULL",
            params![status.sha256.as_str(), game.as_str(), to_sql(status.size)?, to_sql(status.offset)?, now],
        )?;
        self.receiving.entry(status.sha256.clone()).or_default().record(at(now), status.offset);
        Ok(())
    }

    /// The server holds `received` bytes of `sha256`.
    pub(crate) fn reception_chunk(&mut self, sha256: &Sha256Hex, received: u64, complete: bool) -> Result<()> {
        let now = self.clock.now();
        self.db.execute(
            "UPDATE receptions SET received = ?2, last_chunk_at = ?3, failure = NULL,
                finished_at = CASE WHEN ?4 THEN ?3 END
             WHERE sha256 = ?1",
            params![sha256.as_str(), to_sql(received)?, now, complete],
        )?;
        if complete {
            self.receiving.remove(sha256);
        } else {
            self.receiving.entry(sha256.clone()).or_default().record(at(now), received);
        }
        Ok(())
    }

    pub(crate) fn reception_failed(&mut self, sha256: &Sha256Hex, reason: &str) -> Result<()> {
        self.db.execute(
            "UPDATE receptions SET received = 0, last_chunk_at = ?2, failure = ?3 WHERE sha256 = ?1",
            params![sha256.as_str(), self.clock.now(), reason],
        )?;
        self.receiving.remove(sha256);
        Ok(())
    }

    /// Names the device that sends `sha256`, the file or a media of it.
    pub fn note_sender(&mut self, sha256: &Sha256Hex, device: DeviceId) -> Result<()> {
        let Some(status) = self.media_status(sha256)? else { return Ok(()) };
        self.db.execute(
            "UPDATE receptions SET device_id = ?2 WHERE sha256 = ?1",
            params![status.sha256.as_str(), device.0],
        )?;
        Ok(())
    }

    /// Uploads in progress, then the ones finished or failed over the last 7 days, newest first.
    pub fn receptions(&self) -> Result<Vec<Reception>> {
        let now = self.clock.now();
        let mut stmt = self.db.prepare(
            "SELECT r.sha256, r.game, d.name, r.size, r.received, r.started_at, r.last_chunk_at, r.finished_at,
                r.failure
             FROM receptions r LEFT JOIN device_tokens d ON d.id = r.device_id
             WHERE (r.finished_at IS NULL AND r.failure IS NULL)
                OR COALESCE(r.finished_at, r.last_chunk_at, r.started_at) >= ?1
             ORDER BY r.finished_at IS NOT NULL OR r.failure IS NOT NULL,
                COALESCE(r.finished_at, r.last_chunk_at, r.started_at) DESC, r.rowid DESC",
        )?;
        let rows: Vec<Row> = stmt
            .query_map([now - RECENT_S], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut matches = self.db.prepare("SELECT match_id FROM media WHERE upload_sha256 = ?1 ORDER BY rowid")?;
        rows.into_iter()
            .map(|(sha256, game, device, size, received, started_at, last_chunk_at, finished_at, failure)| {
                let sha256: Sha256Hex = sha256.parse().map_err(|_| Error::Corrupt("invalid media hash"))?;
                let match_ids = matches.query_map([sha256.as_str()], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
                let state = match (finished_at, failure) {
                    (_, Some(reason)) => ReceptionState::Failed { reason },
                    (Some(_), None) => ReceptionState::Complete,
                    (None, None) => {
                        let idle_s = now - last_chunk_at.unwrap_or(started_at);
                        ReceptionState::Receiving {
                            idle_s: u64::try_from(idle_s).unwrap_or(0),
                            stalled: idle_s >= STALLED_AFTER_S,
                        }
                    }
                };
                Ok(Reception {
                    rate_bps: match state {
                        ReceptionState::Receiving { .. } => {
                            self.receiving.get(&sha256).and_then(studio::Throughput::bytes_per_s)
                        }
                        _ => None,
                    },
                    sha256,
                    game: game.parse()?,
                    match_ids,
                    device,
                    size: from_sql(size)?,
                    received: from_sql(received)?,
                    started_at,
                    last_chunk_at,
                    finished_at,
                    state,
                })
            })
            .collect()
    }

    /// Fully uploaded recordings with a processing step left or a failed step, oldest first.
    pub fn processing_queue(&self) -> Result<Vec<PendingStep>> {
        let mut stmt = self.db.prepare(&format!(
            "SELECT sha256, game, match_id, stage, failure, {VIDEO_COLUMNS} FROM media
             WHERE complete = 1 AND (failure IS NOT NULL OR (kept_spans IS NULL AND stage != 'compressed'))
             ORDER BY created_at, rowid",
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                video_columns(r, 5)?,
            ))
        })?;
        let mut steps = Vec::new();
        for row in rows {
            let (sha256, game, match_id, stage, failure, video) = row?;
            let game: Game = game.parse()?;
            let step = MediaStage::next_step_of(game, &stage, video)?.map(WorkKind::from);
            if step.is_none() && failure.is_none() {
                continue;
            }
            steps.push(PendingStep {
                sha256: sha256.parse().map_err(|_| Error::Corrupt("invalid media hash"))?,
                game,
                match_id,
                step,
                failure,
            });
        }
        Ok(steps)
    }

    /// The match of a media, for the worker's report.
    pub fn media_match(&self, sha256: &Sha256Hex) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT match_id FROM media WHERE sha256 = ?1", [sha256.as_str()], |r| r.get(0))
            .optional()?)
    }
}

fn at(now: UnixTime) -> Duration {
    Duration::from_secs(u64::try_from(now).unwrap_or(0))
}
