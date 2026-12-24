use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use serde::Serialize;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use ts_rs::TS;
use wow::{Cut, KeyEnd};

use crate::client::{Client, ClientError};
use crate::game_watch::GameWatch;
use crate::games::{GameProfile, LogReading, PvpMatch};
use crate::key_tail::{KeyTail, gzip};
use crate::live_lol::{DEFAULT_LIVE_LOL_URL, LiveLolTail};
use crate::queue::{Origin, Queue, UploadOutcome};
use crate::recorder::{Recorder, RecorderError};
use crate::recovery::{PickupMiss, Recovery, Suggestion, find_covering};
use crate::video::{VideoSpan, local_time};

/// Bytes compared at the start of the log to tell a new file from a grown one.
const HEAD_BYTES: usize = 512;
const FIRST_RETRY: Duration = Duration::from_secs(5);
const MAX_RETRY: Duration = Duration::from_secs(300);

/// Follows the game log. Keeps it whole in memory, since the game overwrites it at each launch.
#[derive(Debug)]
struct LogTail {
    path: PathBuf,
    buf: Vec<u8>,
}

enum Change {
    Unchanged,
    Grew,
    /// The game started a new log. Holds the previous one.
    Replaced(Vec<u8>),
}

impl LogTail {
    fn poll(&mut self) -> io::Result<Change> {
        // A game may log in a folder of files (World of Warcraft), which this tail does not read.
        if self.path.is_dir() {
            return Ok(Change::Unchanged);
        }
        let mut file = match File::open(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Change::Unchanged),
            file => file?,
        };
        let len = file.metadata()?.len();
        let known = self.buf.len();
        let mut head = vec![0; known.min(HEAD_BYTES)];
        let replaced = len < known as u64 || {
            file.read_exact(&mut head)?;
            head != self.buf[..head.len()]
        };
        if replaced {
            let old = std::mem::take(&mut self.buf);
            file.seek(SeekFrom::Start(0))?;
            file.read_to_end(&mut self.buf)?;
            return Ok(Change::Replaced(old));
        }
        file.seek(SeekFrom::Start(known as u64))?;
        Ok(if file.read_to_end(&mut self.buf)? > 0 { Change::Grew } else { Change::Unchanged })
    }
}

#[derive(Debug)]
struct Backoff {
    next: Instant,
    delay: Duration,
    /// Of the last attempt, while it failed.
    error: Option<String>,
}

impl Backoff {
    fn new() -> Self {
        Self { next: Instant::now(), delay: FIRST_RETRY, error: None }
    }

    fn ready(&self) -> bool {
        Instant::now() >= self.next
    }

    fn failed(&mut self, error: String) -> Duration {
        let waited = self.delay;
        self.next = Instant::now() + waited;
        self.delay = (self.delay * 2).min(MAX_RETRY);
        self.error = Some(error);
        waited
    }

    fn succeeded(&mut self) {
        *self = Self::new();
    }
}

/// The part of the agent that failed. Each one retries on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FailingPart {
    LogUpload,
    Recorder,
    /// Reading the upload queue or uploading a recording.
    Queue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Failure {
    pub part: FailingPart,
    pub error: String,
}

/// What the agent holds between two ticks. No upload runs between ticks, so this is all that a restart
/// could lose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub game_running: bool,
    /// A PvP match is in progress, recorded or not.
    pub match_live: bool,
    /// Logs of ended matches not yet on the server. They live in memory only.
    pub logs_unsent: usize,
    /// The live match is being recorded.
    pub recording: bool,
    /// Recordings waiting on disk. They upload once the game is closed.
    pub recordings_queued: usize,
    /// What failed at its last attempt, with the error. Retries go on.
    pub failures: Vec<Failure>,
}

impl Activity {
    /// Whether the process may be replaced now. Queued recordings do not count: the queue is on disk and
    /// resumes at the server's offset.
    pub fn idle(&self) -> bool {
        !self.game_running && !self.match_live && self.logs_unsent == 0
    }

    /// What several agents hold together, when they share one upload queue: the queue is counted once, not
    /// once per agent, and an error shows once.
    pub fn merged(activities: impl IntoIterator<Item = Activity>) -> Activity {
        let mut all = Activity {
            game_running: false,
            match_live: false,
            logs_unsent: 0,
            recording: false,
            recordings_queued: 0,
            failures: Vec::new(),
        };
        for one in activities {
            all.game_running |= one.game_running;
            all.match_live |= one.match_live;
            all.logs_unsent += one.logs_unsent;
            all.recording |= one.recording;
            all.recordings_queued = all.recordings_queued.max(one.recordings_queued);
            for failure in one.failures {
                if !all.failures.contains(&failure) {
                    all.failures.push(failure);
                }
            }
        }
        all
    }
}

/// Why a PvP match of the log is over. A match left without a result, a rematch or a crash logs no
/// outcome, so the next match in the log ends it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End<'a> {
    Outcome,
    NextMatch(&'a str),
    GameClosed,
}

impl<'a> End<'a> {
    fn of(over: bool, next: Option<&'a str>, running: bool) -> Option<Self> {
        match (over, next, running) {
            (true, _, _) => Some(End::Outcome),
            (false, Some(next), _) => Some(End::NextMatch(next)),
            (false, None, false) => Some(End::GameClosed),
            (false, None, true) => None,
        }
    }
}

/// The start and end of a match, when the log gives them.
fn match_times(m: &PvpMatch) -> Option<(SystemTime, SystemTime)> {
    let start = local_time(m.started_at.as_deref()?)?;
    Some((start, start.checked_add(Duration::try_from_secs_f64(m.duration_s).ok()?)?))
}

#[derive(Debug)]
struct Live {
    match_id: String,
    recording: bool,
}

/// The gaming PC loop: follows the log, records each PvP match, uploads the log when a match ends and the
/// recording once the game is closed.
#[derive(Debug)]
pub struct Agent<R, W> {
    profile: GameProfile,
    tail: LogTail,
    client: Client,
    queue: Queue,
    recorder: Option<R>,
    watch: W,
    live: Option<Live>,
    /// At the last read of the log. `None` before the first one.
    was_running: Option<bool>,
    /// Matches of the current log that ended, or were found unfinished while the game was closed.
    done: HashSet<String>,
    generation: u64,
    /// Log snapshots to upload, at most one per log generation.
    pending_logs: Vec<(u64, Vec<u8>)>,
    /// Set for a game whose log is cut into Mythic+ keys, not parsed whole.
    keys: Option<KeyTail>,
    /// Keys to upload, each a gzip of its own log, oldest first.
    pending_keys: Vec<Vec<u8>>,
    /// Set for League of Legends, polled via the Live Client Data API.
    live_lol: Option<LiveLolTail>,
    log_retry: Backoff,
    queue_retry: Backoff,
    /// Of the last recorder call, while it failed.
    recorder_error: Option<String>,
    /// Cancelled when the agent is stopping. An upload in progress gives way and resumes at the next start.
    stop: CancellationToken,
    /// Where to note a recording the recorder did not find, and the folders to look for it in.
    recovery: Option<(Recovery, Vec<PathBuf>)>,
}

impl<R: Recorder, W: GameWatch> Agent<R, W> {
    /// Without a recorder the agent only uploads logs.
    pub fn new(
        profile: GameProfile,
        log: PathBuf,
        client: Client,
        queue: Queue,
        recorder: Option<R>,
        watch: W,
    ) -> Self {
        let (keys, live_lol) = match profile.reading() {
            LogReading::MythicPlusKeys => (Some(KeyTail::new(log.clone(), studio::MAX_UNPACKED_LOG_BYTES)), None),
            LogReading::LiveClientApi => {
                (None, Some(LiveLolTail::new(DEFAULT_LIVE_LOL_URL, studio::MAX_UNPACKED_LOG_BYTES)))
            }
            LogReading::Matches(_) => (None, None),
        };
        Self {
            profile,
            tail: LogTail { path: log, buf: Vec::new() },
            client,
            queue,
            recorder,
            watch,
            live: None,
            was_running: None,
            done: HashSet::new(),
            generation: 0,
            pending_logs: Vec::new(),
            keys,
            pending_keys: Vec::new(),
            live_lol,
            log_retry: Backoff::new(),
            queue_retry: Backoff::new(),
            recorder_error: None,
            stop: CancellationToken::new(),
            recovery: None,
        }
    }

    /// Cancelling `stop` ends a recording upload in progress, so the tick returns within one request.
    pub fn with_stop(mut self, stop: CancellationToken) -> Self {
        self.stop = stop;
        self
    }

    /// Overrides the League of Legends Live Client Data API endpoint (used by tests).
    pub fn with_live_lol_url(mut self, url: impl Into<String>) -> Self {
        if let Some(live_lol) = self.live_lol.as_mut() {
            live_lol.set_url(url);
        }
        self
    }

    /// When the recorder finds no video, notes the folder it searched and looks for a video covering the
    /// match in `search` and their subfolders. A video found is only suggested, never uploaded.
    pub fn with_recovery(mut self, recovery: Recovery, search: Vec<PathBuf>) -> Self {
        self.recovery = Some((recovery, search));
        self
    }

    pub fn activity(&mut self) -> Activity {
        let queued = self.queue.jobs().map(|jobs| jobs.len());
        let queue_error = queued.as_ref().err().map(ToString::to_string).or_else(|| self.queue_retry.error.clone());
        let failures = [
            (FailingPart::LogUpload, self.log_retry.error.clone()),
            (FailingPart::Recorder, self.recorder_error.clone()),
            (FailingPart::Queue, queue_error),
        ];
        Activity {
            game_running: self.watch.game_running(),
            match_live: self.live.is_some(),
            logs_unsent: self.pending_logs.len() + self.pending_keys.len(),
            recording: self.live.as_ref().is_some_and(|l| l.recording),
            recordings_queued: *queued.as_ref().unwrap_or(&0),
            failures: failures.into_iter().filter_map(|(part, error)| Some(Failure { part, error: error? })).collect(),
        }
    }

    /// One pass: read the log, start or stop the recorder, upload what is due.
    pub async fn tick(&mut self) {
        if self.keys.is_some() {
            return self.tick_keys().await;
        }
        if self.live_lol.is_some() {
            return self.tick_live_lol().await;
        }
        let running = self.watch.game_running();
        let changed = match self.tail.poll() {
            Err(e) => {
                warn!(log = %self.tail.path.display(), "cannot read the game log: {e}");
                false
            }
            Ok(Change::Replaced(old)) => {
                info!("the game started a new log");
                self.observe(&old, false).await;
                self.done.clear();
                self.generation += 1;
                true
            }
            Ok(Change::Grew) => true,
            Ok(Change::Unchanged) => false,
        };
        if changed || self.was_running != Some(running) {
            let log = std::mem::take(&mut self.tail.buf);
            self.observe(&log, running).await;
            self.tail.buf = log;
            self.was_running = Some(running);
        }
        self.flush_logs().await;
        if !running {
            self.drain_queue().await;
        }
    }

    async fn observe(&mut self, log: &[u8], running: bool) {
        let LogReading::Matches(scan) = self.profile.reading() else { return };
        let matches = scan(&String::from_utf8_lossy(log));
        let mut ended = false;
        for (n, PvpMatch { id, over, .. }) in matches.iter().enumerate() {
            let next = matches.get(n + 1).map(|m| m.id.as_str());
            let Some(end) = End::of(*over, next, running).filter(|_| self.done.insert(id.clone())) else { continue };
            ended = true;
            match end {
                End::Outcome => info!(match_id = %id, "match over"),
                End::NextMatch(next) => info!(match_id = %id, next, "a later match started, this one is over"),
                End::GameClosed => info!(match_id = %id, "the game closed, the match is over"),
            }
            if end == End::Outcome
                && let Some(live) = self.live.as_ref().filter(|l| l.recording && l.match_id != *id)
            {
                warn!(match_id = %id, recording = %live.match_id, "a match that was never started is over");
            }
        }
        if ended {
            self.queue_log(log.to_vec());
            self.flush_logs().await;
        }
        if self.live.as_ref().is_some_and(|l| self.done.contains(&l.match_id))
            && let Some(live) = self.live.take()
        {
            let times = matches.iter().find(|m| m.id == live.match_id).and_then(match_times);
            self.stop(live, times).await;
        }
        if self.live.is_none()
            && running
            && let Some(m) = matches.iter().find(|m| !self.done.contains(&m.id))
        {
            self.start(m.id.clone()).await;
        }
    }

    /// A PvP match of the log, or a Mythic+ key.
    async fn start(&mut self, match_id: String) {
        info!(match_id = %match_id, "match started");
        let recording = match &mut self.recorder {
            None => false,
            Some(recorder) => match recorder.start().await {
                Ok(()) => {
                    self.recorder_error = None;
                    true
                }
                Err(e) => {
                    warn!(match_id = %match_id, "recording did not start, the match will have no video: {e}");
                    self.recorder_error = Some(format!("recording did not start: {e}"));
                    false
                }
            },
        };
        self.live = Some(Live { match_id, recording });
    }

    /// `times` are the start and end of the match, when the log gives them.
    async fn stop(&mut self, live: Live, times: Option<(SystemTime, SystemTime)>) {
        let Some(recorder) = self.recorder.as_mut().filter(|_| live.recording) else {
            return;
        };
        let video = match recorder.stop().await {
            Ok(video) => video,
            Err(e) => {
                warn!(match_id = %live.match_id, "recording lost: {e}");
                self.recorder_error = Some(format!("recording lost: {e}"));
                if let RecorderError::NoFile { gallery, .. } = e {
                    self.recover(&live.match_id, gallery, times);
                }
                return;
            }
        };
        self.recorder_error = None;
        if let Some((recovery, _)) = &self.recovery
            && let Err(e) = recovery.clear_miss()
        {
            warn!("cannot clear the last missed recording: {e}");
        }
        let offset = times.and_then(|(start, _)| Some(VideoSpan::read(&video).ok()?.match_start_offset_s(start)));
        match self.queue.push(self.profile.game, &live.match_id, &video, offset, Origin::Recorder) {
            Ok(job) => info!(match_id = %live.match_id, file = %video.display(), size = job.size, "recording queued"),
            Err(e) => warn!(match_id = %live.match_id, file = %video.display(), "cannot queue the recording: {e}"),
        }
    }

    fn recover(&self, match_id: &str, gallery: PathBuf, times: Option<(SystemTime, SystemTime)>) {
        let Some((recovery, search)) = &self.recovery else { return };
        let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Err(e) = recovery.record_miss(&PickupMiss { match_id: match_id.to_owned(), gallery, at }) {
            warn!("cannot note the missed recording: {e}");
        }
        let Some(file) = times.and_then(|(start, end)| find_covering(search, start, end)) else { return };
        info!(match_id, file = %file.display(), "a video covers the match, the app offers to attach it");
        let suggestion = Suggestion { game: self.profile.game, match_id: match_id.to_owned(), file };
        if let Err(e) = recovery.suggest(&suggestion) {
            warn!("cannot keep the suggested video: {e}");
        }
    }

    /// One pass for League of Legends: poll the Live Client Data API while the game runs, record the active match,
    /// and upload the JSONL log when the match ends or the game closes.
    async fn tick_live_lol(&mut self) {
        let running = self.watch.game_running();
        if running {
            let update = match self.live_lol.as_mut() {
                Some(live_lol) => live_lol.poll().await,
                None => return,
            };
            if let Some(update) = update {
                if update.over {
                    let times = match_times(&PvpMatch {
                        id: update.match_id.clone(),
                        over: true,
                        started_at: Some(update.started_at),
                        duration_s: update.duration_s,
                    });
                    if let Some((match_id, buf)) = self.live_lol.as_mut().and_then(LiveLolTail::take_log) {
                        info!(match_id = %match_id, bytes = buf.len(), "live LoL match over");
                        self.queue_log(buf);
                        self.generation += 1;
                        self.flush_logs().await;
                    }
                    if let Some(live) = self.live.take() {
                        self.stop(live, times).await;
                    }
                } else if self.live.is_none() {
                    self.start(update.match_id).await;
                }
            }
        } else {
            if self.live_lol.as_ref().is_some_and(LiveLolTail::has_match)
                && let Some((match_id, buf)) = self.live_lol.as_mut().and_then(LiveLolTail::take_log)
            {
                info!(match_id = %match_id, bytes = buf.len(), "the game closed, live LoL match is over");
                self.queue_log(buf);
                self.generation += 1;
                self.flush_logs().await;
                if let Some(live) = self.live.take() {
                    self.stop(live, None).await;
                }
            }
            self.drain_queue().await;
        }
        self.was_running = Some(running);
    }

    /// One pass for a game that logs whole play sessions: read what the game appended, upload each key that ended,
    /// record the key in progress.
    async fn tick_keys(&mut self) {
        let running = self.watch.game_running();
        let Some(keys) = self.keys.as_mut() else { return };
        let mut cuts = keys.poll().unwrap_or_else(|e| {
            warn!(log = %self.tail.path.display(), "cannot read the game log: {e}");
            Vec::new()
        });
        if !running && keys.key_open() {
            cuts.extend(keys.end_of_log());
        }
        for cut in cuts {
            if let Cut::Ended { log, how, truncated } = cut {
                self.key_ended(&log, how, truncated).await;
            }
        }
        // A key that began and ended while the agent caught up on an old log was never live.
        if running && self.live.is_none() && self.keys.as_ref().is_some_and(KeyTail::key_open) {
            self.start("key in progress".to_owned()).await;
        }
        self.flush_keys().await;
        if !running {
            self.drain_queue().await;
        }
    }

    async fn key_ended(&mut self, log: &[u8], how: KeyEnd, truncated: bool) {
        let parsed = studio::parse_wow_log(log);
        let ended = match parsed.as_deref() {
            Ok([run]) => Some(PvpMatch {
                id: run.summary.id.clone(),
                over: true,
                started_at: run.summary.started_at.clone(),
                duration_s: run.summary.duration_s,
            }),
            Ok(runs) => {
                warn!(runs = runs.len(), "a key's log does not hold exactly one run");
                None
            }
            Err(e) => {
                warn!("a key's log cannot be read here, the server will say why: {e}");
                None
            }
        };
        info!(match_id = ended.as_ref().map(|m| m.id.as_str()), ?how, truncated, bytes = log.len(), "key over");
        match gzip(log) {
            Ok(packed) => self.pending_keys.push(packed),
            Err(e) => warn!("cannot compress the key's log, it is lost: {e}"),
        }
        self.flush_keys().await;
        let Some(live) = self.live.take() else { return };
        match ended {
            Some(m) => {
                let times = match_times(&m);
                self.stop(Live { match_id: m.id, ..live }, times).await;
            }
            None => self.discard(live).await,
        }
    }

    /// Ends a recording of a key the server cannot make a match of, so there is nothing to attach the video to.
    async fn discard(&mut self, live: Live) {
        let Some(recorder) = self.recorder.as_mut().filter(|_| live.recording) else { return };
        if let Err(e) = recorder.stop().await {
            warn!("recording lost: {e}");
            self.recorder_error = Some(format!("recording lost: {e}"));
        }
    }

    async fn flush_keys(&mut self) {
        while self.log_retry.ready()
            && let Some(packed) = self.pending_keys.first()
        {
            match self.client.upload_gzip_log(self.profile.game, packed.clone()).await {
                Ok(ingested) => {
                    info!(matches = ?ingested.match_ids, "key uploaded");
                    self.pending_keys.remove(0);
                    self.log_retry.succeeded();
                }
                // The server read this log and will not take it, whatever the number of tries: it holds no key it can
                // use (advanced combat logging off), or is larger than the server takes. The user sees why.
                Err(ClientError::Rejected { status, message })
                    if matches!(status, StatusCode::UNPROCESSABLE_ENTITY | StatusCode::PAYLOAD_TOO_LARGE) =>
                {
                    warn!(%status, "the server refused a key, it is dropped: {message}");
                    self.pending_keys.remove(0);
                    self.log_retry.error = Some(format!("a key was refused: {message}"));
                }
                Err(e) => {
                    let wait = self.log_retry.failed(e.to_string());
                    warn!("key upload failed, retrying in {wait:?}: {e}");
                }
            }
        }
    }

    fn queue_log(&mut self, log: Vec<u8>) {
        match self.pending_logs.last_mut() {
            Some((generation, pending)) if *generation == self.generation => *pending = log,
            _ => self.pending_logs.push((self.generation, log)),
        }
    }

    async fn flush_logs(&mut self) {
        while self.log_retry.ready()
            && let Some((_, log)) = self.pending_logs.first()
        {
            match self.client.upload_log(self.profile.game, log.clone()).await {
                Ok(ingested) => {
                    info!(matches = ?ingested.match_ids, "log uploaded");
                    self.pending_logs.remove(0);
                    self.log_retry.succeeded();
                }
                Err(e) => {
                    let wait = self.log_retry.failed(e.to_string());
                    warn!("log upload failed, retrying in {wait:?}: {e}");
                }
            }
        }
    }

    async fn drain_queue(&mut self) {
        let asked = self.queue.monitor().take_retry();
        if !asked && !self.queue_retry.ready() {
            return;
        }
        match self.queue.upload_all(&self.client, &mut self.watch, &self.stop).await {
            Ok(UploadOutcome::Drained) => self.queue_retry.succeeded(),
            Ok(UploadOutcome::PausedForGame) => info!("the game started, recordings wait"),
            Ok(UploadOutcome::Paused) => {}
            Ok(UploadOutcome::Stopped) => info!("stopping, recordings resume at the next start"),
            Err(e) => {
                let wait = self.queue_retry.failed(e.to_string());
                warn!("recording upload failed, retrying in {wait:?}: {e}");
            }
        }
    }
}
