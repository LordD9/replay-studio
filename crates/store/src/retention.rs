use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use studio::{Game, GlobalStoragePolicy, Keep, Marker, MatchSummary, Pins, RetentionPolicy, Span, Spans};
use ts_rs::TS;

use crate::media::{from_sql, remove_if_present, to_sql};
use crate::{Error, Result, Sha256Hex, StepOutput, Store, UnixTime};

/// A thinning that would free less than this many seconds of video is not worth a re-encode.
const MIN_GAIN_S: f64 = 1.0;
const SECONDS_PER_DAY: i64 = 86_400;

/// Where the store reads the time. Tests pass a fake one to age media without waiting.
#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> UnixTime + Send + Sync>);

impl Clock {
    pub fn system() -> Self {
        Self(Arc::new(|| {
            SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        }))
    }

    pub fn new(now: impl Fn() -> UnixTime + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }

    pub fn now(&self) -> UnixTime {
        (self.0)()
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Clock({})", self.now())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinId(pub i64);

/// Something the user wants kept whatever its age and whatever the quota.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Pin {
    pub id: PinId,
    /// In match seconds. `None` pins the whole match.
    pub span: Option<Span>,
    /// UTC, `YYYY-MM-DD HH:MM:SS`.
    pub created_at: String,
}

/// Why the worker thins or deletes a recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "rule", rename_all = "snake_case")]
#[ts(export)]
pub enum RetentionReason {
    /// The recording is this many whole days old.
    Age { days: u32 },
    /// The game's folder is over its quota.
    Quota { quota_bytes: u64 },
    /// The folders of all games together are over the global quota.
    GlobalQuota { quota_bytes: u64 },
}

impl fmt::Display for RetentionReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RetentionReason::Age { days } => write!(f, "{days} days old"),
            RetentionReason::Quota { quota_bytes } => write!(f, "over the {quota_bytes} bytes quota"),
            RetentionReason::GlobalQuota { quota_bytes } => write!(f, "over the {quota_bytes} bytes global quota"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RetentionAction {
    /// Re-encoded with fewer spans.
    Thin,
    /// No span left to keep: the file goes, a thumbnail per lost fight stays.
    Drop,
}

/// One recording the next pass reduces.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PlannedStep {
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
    pub match_id: String,
    pub action: RetentionAction,
    pub reason: RetentionReason,
    /// Estimated from the share of video seconds dropped.
    pub frees_bytes: u64,
}

/// A game's storage as the settings page shows it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StorageReport {
    pub game: Game,
    pub policy: RetentionPolicy,
    /// Bytes under the game's folder: logs, recordings, thumbnails, uploads in progress.
    pub usage_bytes: u64,
    /// What the next pass does, oldest recording first.
    pub next_pass: Vec<PlannedStep>,
    /// Estimated sum of `next_pass`.
    pub frees_bytes: u64,
    /// After the next pass the folder is still over its quota, because what is left is pinned, kept by
    /// age, or a match log.
    pub over_quota: bool,
    /// Bytes the player uploaded for this game's recordings. A file that is the video of several matches
    /// counts once.
    pub uploaded_bytes: u64,
    /// Bytes the recordings and their thumbnails hold now. A file shared by several matches counts once.
    pub recordings_bytes: u64,
}

/// The disk the games share, as the settings page shows it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct GlobalStorageReport {
    pub policy: GlobalStoragePolicy,
    /// Bytes under every game's folder. `studio.db` is not counted.
    pub usage_bytes: u64,
    /// Estimated sum of the steps `next_pass` of the games holds for the global quota.
    pub frees_bytes: u64,
    /// After the next pass the folders are still over the global quota, because what is left is pinned,
    /// kept by age, or a match log.
    pub over_quota: bool,
}

/// A frame of a fight that a retention step removes, so the match still shows what happened.
#[derive(Debug, Clone, PartialEq)]
pub struct ThumbnailShot {
    pub match_s: f64,
    /// In the input file.
    pub video_s: f64,
    pub output: PathBuf,
}

/// One thin or drop step. The worker writes the outputs, checks them, then hands them back.
#[derive(Debug, Clone, PartialEq)]
pub struct RetentionJob {
    pub sha256: Sha256Hex,
    pub game: Game,
    pub match_id: String,
    pub input: PathBuf,
    pub reason: RetentionReason,
    pub cut: RetentionCut,
    pub thumbnails: Vec<ThumbnailShot>,
    pub frees_bytes: u64,
    input_sha256: Sha256Hex,
    kept_before: Option<Spans>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RetentionCut {
    Thin {
        /// Input video seconds to keep, in order. Their total length is the output's duration.
        segments: Vec<(f64, f64)>,
        /// The same, in match seconds.
        kept: Spans,
        output: PathBuf,
    },
    Drop,
}

/// What the worker produced for a [`RetentionJob`].
#[derive(Debug, Clone, PartialEq)]
pub struct RetentionOutput {
    /// For a thin step.
    pub thinned: Option<StepOutput>,
    /// `(match_s, sha256)` of each written thumbnail, at its `ThumbnailShot::output`.
    pub thumbnails: Vec<(f64, Sha256Hex)>,
}

/// A media as retention sees it.
#[derive(Debug, Clone)]
struct Candidate {
    sha256: Sha256Hex,
    match_id: String,
    uploaded_at: UnixTime,
    file_sha256: Sha256Hex,
    file_size: u64,
    duration_s: f64,
    offset_s: f64,
    kept: Option<Spans>,
    summary: Option<MatchSummary>,
    pins: Pins,
}

#[derive(Debug, Clone, PartialEq)]
struct Planned {
    sha256: Sha256Hex,
    match_id: String,
    reason: RetentionReason,
    available: Spans,
    kept: Spans,
    frees_bytes: u64,
}

impl Candidate {
    /// Match seconds the file still holds.
    fn available(&self) -> Spans {
        available_spans(self.kept.as_ref(), self.offset_s, Some(self.duration_s))
    }

    fn markers(&self) -> &[Marker] {
        self.summary.as_ref().map_or(&[], |s| s.markers.as_slice())
    }

    /// Updates the candidate as if the step had run, so the next rule sees what is left.
    fn reduce(&mut self, keep: Keep, reason: RetentionReason) -> Option<Planned> {
        let Keep::Spans(target) = keep else { return None };
        let available = self.available();
        let kept = target.intersect(&available);
        let dropped_s = available.len_s() - kept.len_s();
        if !kept.is_empty() && dropped_s < MIN_GAIN_S {
            return None;
        }
        let share = if available.len_s() > 0.0 { kept.len_s() / available.len_s() } else { 0.0 };
        let left = (self.file_size as f64 * share).round() as u64;
        let frees_bytes = self.file_size.saturating_sub(left);
        self.file_size = left;
        self.kept = Some(kept.clone());
        Some(Planned {
            sha256: self.sha256.clone(),
            match_id: self.match_id.clone(),
            reason,
            available,
            kept,
            frees_bytes,
        })
    }

    /// Input video second of match second `match_s`, which must be in `available()`.
    fn video_s(&self, match_s: f64) -> f64 {
        video_second(self.kept.as_ref(), self.offset_s, match_s)
    }
}

/// Match seconds a file holds. `duration_s` is `None` while no step has probed the file, which then
/// holds everything after its start.
fn available_spans(kept: Option<&Spans>, offset_s: f64, duration_s: Option<f64>) -> Spans {
    match kept {
        Some(kept) => kept.clone(),
        None => Spans::union(Span::new((-offset_s).max(0.0), duration_s.map_or(f64::MAX, |d| d - offset_s)).ok()),
    }
}

/// Video second of match second `match_s`, which must be in `available_spans`.
fn video_second(kept: Option<&Spans>, offset_s: f64, match_s: f64) -> f64 {
    let Some(kept) = kept else { return match_s + offset_s };
    let mut before = 0.0;
    for span in kept.as_slice() {
        if match_s < span.end_s {
            return before + (match_s - span.start_s).max(0.0);
        }
        before += span.len_s();
    }
    before
}

impl Planned {
    fn action(&self) -> RetentionAction {
        if self.kept.is_empty() { RetentionAction::Drop } else { RetentionAction::Thin }
    }

    fn step(&self) -> PlannedStep {
        PlannedStep {
            sha256: self.sha256.clone(),
            match_id: self.match_id.clone(),
            action: self.action(),
            reason: self.reason,
            frees_bytes: self.frees_bytes,
        }
    }
}

struct GamePlan {
    game: Game,
    policy: RetentionPolicy,
    /// The media as they stand, before any step. A job is cut from these.
    candidates: Vec<Candidate>,
    /// The media as they stand once every step planned so far has run.
    reduced: Vec<Candidate>,
    steps: Vec<Planned>,
    usage_bytes: u64,
    /// Bytes under the game's folder once the steps have run.
    left_bytes: u64,
}

impl GamePlan {
    fn over_quota(&self) -> bool {
        self.policy.quota_bytes.is_some_and(|quota| self.left_bytes > quota)
    }
}

/// The next pass over every game at once, so the reports and the worker agree.
struct Plans {
    games: Vec<GamePlan>,
    global: GlobalStoragePolicy,
    usage_bytes: u64,
    left_bytes: u64,
}

impl Plans {
    fn game(&self, game: Game) -> Result<&GamePlan> {
        self.games.iter().find(|p| p.game == game).ok_or(Error::Corrupt("game missing from the plan"))
    }

    fn over_quota(&self) -> bool {
        self.global.quota_bytes.is_some_and(|quota| self.left_bytes > quota)
    }

    fn global_frees_bytes(&self) -> u64 {
        self.games
            .iter()
            .flat_map(|p| &p.steps)
            .filter(|s| matches!(s.reason, RetentionReason::GlobalQuota { .. }))
            .map(|s| s.frees_bytes)
            .sum()
    }
}

impl Store {
    /// The policy the user set for `game`, else the game's defaults.
    pub fn retention_policy(&self, game: Game) -> Result<RetentionPolicy> {
        let json: Option<String> = self
            .db
            .query_row("SELECT value FROM preferences WHERE key = ?1", [policy_key(game)], |r| r.get(0))
            .optional()?;
        Ok(json.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or(game.retention_defaults()))
    }

    /// Applies to existing media at the next pass. A media already thinned stays thinned.
    pub fn set_retention_policy(&mut self, game: Game, policy: &RetentionPolicy) -> Result<()> {
        self.db.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [policy_key(game), serde_json::to_string(policy)?],
        )?;
        Ok(())
    }

    /// The quota across games the user set, else none.
    pub fn global_storage_policy(&self) -> Result<GlobalStoragePolicy> {
        let json: Option<String> = self
            .db
            .query_row("SELECT value FROM preferences WHERE key = ?1", [GLOBAL_POLICY_KEY], |r| r.get(0))
            .optional()?;
        Ok(json.map(|json| serde_json::from_str(&json)).transpose()?.unwrap_or_default())
    }

    /// Applies at the next pass, like a game's policy.
    pub fn set_global_storage_policy(&mut self, policy: &GlobalStoragePolicy) -> Result<()> {
        self.db.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [GLOBAL_POLICY_KEY.to_owned(), serde_json::to_string(policy)?],
        )?;
        Ok(())
    }

    /// Pins a span of a match, or the whole match with `None`. Pinning the whole match twice returns the
    /// first pin.
    pub fn add_pin(&mut self, game: Game, match_id: &str, span: Option<Span>) -> Result<Pin> {
        let summary =
            self.summary(game, match_id)?.ok_or_else(|| Error::UnknownMatch { game, id: match_id.to_owned() })?;
        if let Some(span) = span
            && span.end_s > summary.duration_s
        {
            return Err(Error::PinOutsideMatch { end_s: span.end_s, duration_s: summary.duration_s });
        }
        if span.is_none()
            && let Some(pin) = self.pins(game, match_id)?.into_iter().find(|p| p.span.is_none())
        {
            return Ok(pin);
        }
        self.db.execute(
            "INSERT INTO pins (game, match_id, start_s, end_s) VALUES (?1, ?2, ?3, ?4)",
            params![game.as_str(), match_id, span.map(|s| s.start_s), span.map(|s| s.end_s)],
        )?;
        let id = PinId(self.db.last_insert_rowid());
        self.pins(game, match_id)?.into_iter().find(|p| p.id == id).ok_or(Error::UnknownPin)
    }

    pub fn remove_pin(&mut self, game: Game, match_id: &str, id: PinId) -> Result<()> {
        let removed = self.db.execute(
            "DELETE FROM pins WHERE id = ?1 AND game = ?2 AND match_id = ?3",
            params![id.0, game.as_str(), match_id],
        )?;
        if removed == 0 { Err(Error::UnknownPin) } else { Ok(()) }
    }

    /// Oldest first.
    pub fn pins(&self, game: Game, match_id: &str) -> Result<Vec<Pin>> {
        let mut stmt = self
            .db
            .prepare("SELECT id, start_s, end_s, created_at FROM pins WHERE game = ?1 AND match_id = ?2 ORDER BY id")?;
        let rows = stmt.query_map([game.as_str(), match_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<f64>>(1)?, r.get::<_, Option<f64>>(2)?, r.get(3)?))
        })?;
        rows.map(|row| {
            let (id, start_s, end_s, created_at) = row?;
            let span = match (start_s, end_s) {
                (Some(start), Some(end)) => Some(Span::new(start, end).map_err(|_| Error::Corrupt("invalid pin"))?),
                (None, None) => None,
                _ => return Err(Error::Corrupt("half a pin span")),
            };
            Ok(Pin { id: PinId(id), span, created_at })
        })
        .collect()
    }

    /// Bytes under the game's folder.
    pub fn usage(&self, game: Game) -> Result<u64> {
        Ok(dir_size(&self.layout.game_dir(game))?)
    }

    /// What the next pass would do for `game`, without doing it.
    pub fn storage_report(&self, game: Game) -> Result<StorageReport> {
        self.report(&self.plan_all()?, game)
    }

    /// One report per game, from one plan.
    pub fn storage_reports(&self) -> Result<Vec<StorageReport>> {
        let plans = self.plan_all()?;
        Game::ALL.into_iter().map(|game| self.report(&plans, game)).collect()
    }

    /// What the next pass would do about the quota across games, without doing it.
    pub fn global_storage_report(&self) -> Result<GlobalStorageReport> {
        let plans = self.plan_all()?;
        Ok(GlobalStorageReport {
            policy: plans.global,
            usage_bytes: plans.usage_bytes,
            frees_bytes: plans.global_frees_bytes(),
            over_quota: plans.over_quota(),
        })
    }

    /// The first step of the next pass over every game, if any.
    pub fn next_retention_job(&self) -> Result<Option<RetentionJob>> {
        let plans = self.plan_all()?;
        for plan in &plans.games {
            let Some(step) = plan.steps.first() else { continue };
            let Some(candidate) = plan.candidates.iter().find(|c| c.sha256 == step.sha256) else { continue };
            return Ok(Some(self.job(plan.game, candidate, step)?));
        }
        Ok(None)
    }

    /// Moves the checked outputs to their content addresses, points the media at them, then deletes the
    /// input. Does nothing but drop the outputs if the media changed since the job was planned.
    pub fn finish_retention(&mut self, job: &RetentionJob, output: &RetentionOutput) -> Result<()> {
        if !self.unchanged_since(job)? {
            self.drop_retention_outputs(job)?;
            return Ok(());
        }
        let mut thumbnails = Vec::with_capacity(output.thumbnails.len());
        for ((match_s, sha256), shot) in output.thumbnails.iter().zip(&job.thumbnails) {
            self.store_file(job.game, &shot.output, sha256)?;
            thumbnails.push((*match_s, sha256));
        }
        let thinned = match (&job.cut, &output.thinned) {
            (RetentionCut::Thin { kept, output: path, .. }, Some(out)) => {
                let size = self.store_file(job.game, path, &out.sha256)?;
                Some((kept, out, size))
            }
            (RetentionCut::Drop, None) => None,
            _ => return Err(Error::Corrupt("retention output does not match its job")),
        };

        let tx = self.db.transaction()?;
        for (match_s, sha256) in thumbnails {
            tx.execute(
                "INSERT OR IGNORE INTO thumbnails (media_sha256, match_s, file_sha256) VALUES (?1, ?2, ?3)",
                params![job.sha256.as_str(), match_s, sha256.as_str()],
            )?;
        }
        match thinned {
            Some((kept, out, size)) => tx.execute(
                "UPDATE media SET stage = 'compressed', file_sha256 = ?2, file_size = ?3, duration_s = ?4,
                    kept_spans = ?5, failure = NULL, video_codec = ?6, video_fps = ?7, video_bitrate_bps = ?8,
                    video_width = ?9, video_height = ?10
                 WHERE sha256 = ?1",
                params![
                    job.sha256.as_str(),
                    out.sha256.as_str(),
                    to_sql(size)?,
                    out.duration_s,
                    serde_json::to_string(kept)?,
                    out.video.codec,
                    out.video.fps,
                    to_sql(out.video.bitrate_bps)?,
                    out.video.width,
                    out.video.height,
                ],
            )?,
            None => tx.execute(
                "UPDATE media SET file_size = 0, duration_s = NULL, kept_spans = '[]', failure = NULL,
                    video_codec = NULL, video_fps = NULL, video_bitrate_bps = NULL, video_width = NULL,
                    video_height = NULL
                 WHERE sha256 = ?1",
                [job.sha256.as_str()],
            )?,
        };
        tx.commit()?;
        if !self.file_in_use(&job.input_sha256)? {
            remove_if_present(&job.input)?;
        }
        Ok(())
    }

    /// Records why the step failed and drops its outputs. The input stays, and the media is left alone
    /// until the next start.
    pub fn fail_retention(&mut self, job: &RetentionJob, reason: &str) -> Result<()> {
        self.db.execute("UPDATE media SET failure = ?2 WHERE sha256 = ?1", params![job.sha256.as_str(), reason])?;
        self.drop_retention_outputs(job)
    }

    /// Drops the outputs of a step stopped before its end, such as when a game starts.
    pub fn abandon_retention(&mut self, job: &RetentionJob) -> Result<()> {
        self.drop_retention_outputs(job)
    }

    pub fn thumbnail_file(&self, media: &Sha256Hex, file: &Sha256Hex) -> Result<Option<PathBuf>> {
        let game: Option<String> = self
            .db
            .query_row(
                "SELECT m.game FROM thumbnails t JOIN media m ON m.sha256 = t.media_sha256
                 WHERE t.media_sha256 = ?1 AND t.file_sha256 = ?2",
                [media.as_str(), file.as_str()],
                |r| r.get(0),
            )
            .optional()?;
        game.map(|game| Ok(self.layout.media(game.parse()?, file))).transpose()
    }

    /// The file to cut a still from for match second `match_s`, and the video second in it. Takes the
    /// newest recording of the match whose file still holds that second, so `None` means no video covers it.
    pub fn frame_source(&self, game: Game, match_id: &str, match_s: f64) -> Result<Option<(PathBuf, f64)>> {
        let mut stmt = self.db.prepare(
            "SELECT file_sha256, duration_s, match_start_offset_s, kept_spans FROM media
             WHERE game = ?1 AND match_id = ?2 AND complete = 1 AND (kept_spans IS NULL OR kept_spans != '[]')
             ORDER BY created_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([game.as_str(), match_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<f64>>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })?;
        for row in rows {
            let (file, duration_s, offset_s, kept) = row?;
            let kept: Option<Spans> = kept.map(|json| serde_json::from_str(&json)).transpose()?;
            if available_spans(kept.as_ref(), offset_s, duration_s).contains(match_s) {
                let file = self.layout.media(game, &parse_sha(&file)?);
                return Ok(Some((file, video_second(kept.as_ref(), offset_s, match_s))));
            }
        }
        Ok(None)
    }

    /// Where the server keeps the stills it cut. Outside the game folders, so retention does not count them.
    pub fn frame_cache_dir(&self) -> PathBuf {
        self.layout.frame_cache()
    }

    fn drop_retention_outputs(&self, job: &RetentionJob) -> Result<()> {
        if let RetentionCut::Thin { output, .. } = &job.cut {
            remove_if_present(output)?;
        }
        for shot in &job.thumbnails {
            remove_if_present(&shot.output)?;
        }
        Ok(())
    }

    fn unchanged_since(&self, job: &RetentionJob) -> Result<bool> {
        let row: Option<(String, Option<String>)> = self
            .db
            .query_row("SELECT file_sha256, kept_spans FROM media WHERE sha256 = ?1", [job.sha256.as_str()], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((file, kept)) = row else { return Ok(false) };
        let kept: Option<Spans> = kept.map(|json| serde_json::from_str(&json)).transpose()?;
        Ok(file == job.input_sha256.as_str() && kept == job.kept_before)
    }

    /// Content-addressed: a file already there holds the same bytes. Returns its size.
    fn store_file(&self, game: Game, from: &Path, sha256: &Sha256Hex) -> Result<u64> {
        let done = self.layout.media(game, sha256);
        if done.exists() {
            remove_if_present(from)?;
        } else {
            if let Some(dir) = done.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::rename(from, &done)?;
        }
        let file = fs::OpenOptions::new().write(true).open(&done)?;
        file.sync_all()?;
        Ok(file.metadata()?.len())
    }

    pub(crate) fn file_in_use(&self, file: &Sha256Hex) -> Result<bool> {
        let n: i64 = self.db.query_row(
            "SELECT (SELECT COUNT(*) FROM media WHERE file_sha256 = ?1 AND (kept_spans IS NULL OR kept_spans != '[]'))
                  + (SELECT COUNT(*) FROM thumbnails WHERE file_sha256 = ?1)",
            [file.as_str()],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    fn report(&self, plans: &Plans, game: Game) -> Result<StorageReport> {
        let plan = plans.game(game)?;
        let (uploaded_bytes, recordings_bytes) = self.recording_bytes(game)?;
        Ok(StorageReport {
            game,
            policy: plan.policy,
            usage_bytes: plan.usage_bytes,
            frees_bytes: plan.steps.iter().map(|s| s.frees_bytes).sum(),
            next_pass: plan.steps.iter().map(Planned::step).collect(),
            over_quota: plan.over_quota(),
            uploaded_bytes,
            recordings_bytes,
        })
    }

    /// `(uploaded, kept now)` for `game`. A file uploaded as the video of several matches has a row per
    /// match, each with the full upload size, and so does a file several matches still share: each counts
    /// once. A dropped media has no file left.
    fn recording_bytes(&self, game: Game) -> Result<(u64, u64)> {
        let (uploaded, kept): (i64, i64) = self.db.query_row(
            "SELECT
                (SELECT COALESCE(SUM(size), 0) FROM
                    (SELECT MAX(size) AS size FROM media WHERE game = ?1 AND complete = 1 GROUP BY upload_sha256)),
                (SELECT COALESCE(SUM(file_size), 0) FROM
                    (SELECT MAX(file_size) AS file_size FROM media WHERE game = ?1 AND complete = 1
                     GROUP BY file_sha256))",
            [game.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let mut stmt = self.db.prepare(
            "SELECT DISTINCT t.file_sha256 FROM thumbnails t JOIN media m ON m.sha256 = t.media_sha256
             WHERE m.game = ?1",
        )?;
        let files = stmt.query_map([game.as_str()], |r| r.get::<_, String>(0))?;
        let mut thumbnails = 0;
        for file in files {
            thumbnails += match fs::metadata(self.layout.media(game, &parse_sha(&file?)?)) {
                Ok(meta) => meta.len(),
                Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
                Err(e) => return Err(e.into()),
            };
        }
        Ok((from_sql(uploaded)?, from_sql(kept)? + thumbnails))
    }

    /// Every game's age steps and quota steps, then the steps of the global quota across all of them.
    fn plan_all(&self) -> Result<Plans> {
        let mut games = Vec::with_capacity(Game::ALL.len());
        for game in Game::ALL {
            games.push(self.plan(game, self.retention_policy(game)?)?);
        }
        let global = self.global_storage_policy()?;
        let usage_bytes = games.iter().map(|p| p.usage_bytes).sum();
        let mut left_bytes: u64 = games.iter().map(|p| p.left_bytes).sum();
        if let Some(quota_bytes) = global.quota_bytes {
            // Like a game's quota: the least kept level first, the oldest upload first within it. The
            // oldest is the oldest of all games, each media going down its own game's levels.
            'levels: for level in 0..2 {
                let mut order: Vec<(usize, usize)> =
                    games.iter().enumerate().flat_map(|(g, p)| (0..p.reduced.len()).map(move |c| (g, c))).collect();
                order.sort_by_key(|&(g, c)| games[g].reduced[c].uploaded_at);
                for (g, c) in order {
                    if left_bytes <= quota_bytes {
                        break 'levels;
                    }
                    let plan = &mut games[g];
                    let keep = plan.policy.quota_levels()[level].keep(plan.reduced[c].markers(), &plan.reduced[c].pins);
                    if let Some(step) = plan.reduced[c].reduce(keep, RetentionReason::GlobalQuota { quota_bytes }) {
                        left_bytes = left_bytes.saturating_sub(step.frees_bytes);
                        plan.left_bytes = plan.left_bytes.saturating_sub(step.frees_bytes);
                        plan.steps.push(step);
                    }
                }
            }
        }
        Ok(Plans { games, global, usage_bytes, left_bytes })
    }

    fn plan(&self, game: Game, policy: RetentionPolicy) -> Result<GamePlan> {
        let now = self.clock.now();
        let candidates = self.candidates(game)?;
        let mut reduced = candidates.clone();
        let mut steps = Vec::new();
        for c in &mut reduced {
            let Some(summary) = &c.summary else { continue };
            let age_s = now - c.uploaded_at;
            let keep = policy.level_at(age_s).keep(&summary.markers, &c.pins);
            let days = u32::try_from(age_s / SECONDS_PER_DAY).unwrap_or(u32::MAX);
            steps.extend(c.reduce(keep, RetentionReason::Age { days }));
        }

        let usage_bytes = self.usage(game)?;
        let mut left_bytes = usage_bytes.saturating_sub(steps.iter().map(|s| s.frees_bytes).sum());
        if let Some(quota_bytes) = policy.quota_bytes {
            'levels: for level in policy.quota_levels() {
                for c in &mut reduced {
                    if left_bytes <= quota_bytes {
                        break 'levels;
                    }
                    let keep = level.keep(c.markers(), &c.pins);
                    if let Some(step) = c.reduce(keep, RetentionReason::Quota { quota_bytes }) {
                        left_bytes = left_bytes.saturating_sub(step.frees_bytes);
                        steps.push(step);
                    }
                }
            }
        }
        Ok(GamePlan { game, policy, candidates, reduced, steps, usage_bytes, left_bytes })
    }

    /// Final, unfailed, not dropped media of `game`, oldest upload first.
    fn candidates(&self, game: Game) -> Result<Vec<Candidate>> {
        let mut stmt = self.db.prepare(&format!(
            "SELECT sha256, match_id, CAST(strftime('%s', created_at) AS INTEGER), file_sha256, file_size,
                duration_s, match_start_offset_s, kept_spans, stage, {}
             FROM media
             WHERE game = ?1 AND complete = 1 AND failure IS NULL AND duration_s IS NOT NULL
               AND (kept_spans IS NULL OR kept_spans != '[]')
             ORDER BY created_at, rowid",
            crate::media::VIDEO_COLUMNS
        ))?;
        let rows = stmt.query_map([game.as_str()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, String>(8)?,
                crate::media::video_columns(r, 9)?,
            ))
        })?;
        let mut candidates = Vec::new();
        for row in rows {
            let (sha256, match_id, uploaded_at, file, size, duration_s, offset_s, kept, stage, video) = row?;
            if !crate::media::is_final(game, &stage, video)? {
                continue;
            }
            let summary = self.summary(game, &match_id)?;
            let pins = self.pinned(game, &match_id)?;
            candidates.push(Candidate {
                sha256: parse_sha(&sha256)?,
                match_id,
                uploaded_at,
                file_sha256: parse_sha(&file)?,
                file_size: from_sql(size)?,
                duration_s,
                offset_s,
                kept: kept.map(|json| serde_json::from_str(&json)).transpose()?,
                summary,
                pins,
            });
        }
        Ok(candidates)
    }

    /// The user's pins plus the spans a coaching chapter points into.
    fn pinned(&self, game: Game, match_id: &str) -> Result<Pins> {
        let pins = self.pins(game, match_id)?;
        let chapters = self
            .coaching(game, match_id)?
            .into_iter()
            .flat_map(|c| c.coaching.chapters)
            .filter_map(|c| Span::new(c.start_s.max(0.0), c.end_s).ok());
        Ok(Pins {
            whole_match: pins.iter().any(|p| p.span.is_none()),
            spans: Spans::union(pins.iter().filter_map(|p| p.span).chain(chapters)),
        })
    }

    fn summary(&self, game: Game, match_id: &str) -> Result<Option<MatchSummary>> {
        let json: Option<String> = self
            .db
            .query_row("SELECT summary FROM matches WHERE game = ?1 AND id = ?2", [game.as_str(), match_id], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(json.map(|json| serde_json::from_str(&json)).transpose()?)
    }

    fn job(&self, game: Game, c: &Candidate, step: &Planned) -> Result<RetentionJob> {
        let thumbnailed = self.thumbnailed(&c.sha256)?;
        fs::create_dir_all(self.layout.work_dir(game))?;
        let thumbnails = c
            .markers()
            .iter()
            .map(|m| (m.start_s + m.end_s) / 2.0)
            .filter(|t| step.available.contains(*t) && !step.kept.contains(*t))
            .filter(|t| !thumbnailed.iter().any(|done| (done - t).abs() < f64::EPSILON))
            .enumerate()
            .map(|(n, match_s)| ThumbnailShot {
                match_s,
                video_s: c.video_s(match_s),
                output: self.layout.work_file(game, &format!("{}.thumb{n}.jpg", c.sha256)),
            })
            .collect();
        let cut = if step.kept.is_empty() {
            RetentionCut::Drop
        } else {
            let segments = step
                .kept
                .as_slice()
                .iter()
                .map(|s| {
                    let start = c.video_s(s.start_s);
                    (start, start + s.len_s())
                })
                .collect();
            RetentionCut::Thin {
                segments,
                kept: step.kept.clone(),
                output: self.layout.work_file(game, &format!("{}.thinned.mp4", c.sha256)),
            }
        };
        Ok(RetentionJob {
            sha256: c.sha256.clone(),
            game,
            match_id: c.match_id.clone(),
            input: self.layout.media(game, &c.file_sha256),
            reason: step.reason,
            cut,
            thumbnails,
            frees_bytes: step.frees_bytes,
            input_sha256: c.file_sha256.clone(),
            kept_before: c.kept.clone(),
        })
    }

    fn thumbnailed(&self, media: &Sha256Hex) -> Result<Vec<f64>> {
        let mut stmt = self.db.prepare("SELECT match_s FROM thumbnails WHERE media_sha256 = ?1")?;
        let rows = stmt.query_map([media.as_str()], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn policy_key(game: Game) -> String {
    format!("retention.{game}")
}

const GLOBAL_POLICY_KEY: &str = "retention.global";

fn parse_sha(s: &str) -> Result<Sha256Hex> {
    s.parse().map_err(|_| Error::Corrupt("invalid media hash"))
}

fn dir_size(dir: &Path) -> io::Result<u64> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e),
    };
    let mut total = 0;
    for entry in entries {
        let entry = entry?;
        let meta = entry.metadata()?;
        total += if meta.is_dir() { dir_size(&entry.path())? } else { meta.len() };
    }
    Ok(total)
}
