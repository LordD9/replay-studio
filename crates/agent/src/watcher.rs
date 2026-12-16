use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

use store::MediaKind;
use tokio::time::Instant;
use tracing::{info, warn};

use crate::client::Client;
use crate::game_watch::GameWatch;
use crate::games::{GameProfile, PvpMatch};
use crate::queue::{Queue, UploadOutcome};
use crate::recorder::Recorder;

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
}

impl Backoff {
    fn new() -> Self {
        Self { next: Instant::now(), delay: FIRST_RETRY }
    }

    fn ready(&self) -> bool {
        Instant::now() >= self.next
    }

    fn failed(&mut self) -> Duration {
        let waited = self.delay;
        self.next = Instant::now() + waited;
        self.delay = (self.delay * 2).min(MAX_RETRY);
        waited
    }

    fn succeeded(&mut self) {
        *self = Self::new();
    }

    /// The last attempt failed.
    fn failing(&self) -> bool {
        self.delay > FIRST_RETRY
    }
}

/// What the agent holds between two ticks. No upload runs between ticks, so this is all that a restart
/// could lose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// The last upload, queue read or recorder call failed. Retries go on.
    pub failing: bool,
}

impl Activity {
    /// Whether the process may be replaced now. Queued recordings do not count: the queue is on disk and
    /// resumes at the server's offset.
    pub fn idle(self) -> bool {
        !self.game_running && !self.match_live && self.logs_unsent == 0
    }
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
    log_retry: Backoff,
    queue_retry: Backoff,
    recorder_failed: bool,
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
            log_retry: Backoff::new(),
            queue_retry: Backoff::new(),
            recorder_failed: false,
        }
    }

    pub fn activity(&mut self) -> Activity {
        let queued = self.queue.jobs().map(|jobs| jobs.len());
        Activity {
            game_running: self.watch.game_running(),
            match_live: self.live.is_some(),
            logs_unsent: self.pending_logs.len(),
            recording: self.live.as_ref().is_some_and(|l| l.recording),
            recordings_queued: *queued.as_ref().unwrap_or(&0),
            failing: queued.is_err() || self.recorder_failed || self.log_retry.failing() || self.queue_retry.failing(),
        }
    }

    /// One pass: read the log, start or stop the recorder, upload what is due.
    pub async fn tick(&mut self) {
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
        let matches = self.profile.scan(&String::from_utf8_lossy(log));
        let mut ended = false;
        for PvpMatch { id, over } in &matches {
            if (*over || !running) && self.done.insert(id.clone()) {
                info!(match_id = %id, "match over");
                ended = true;
            }
        }
        if ended {
            self.queue_log(log.to_vec());
            self.flush_logs().await;
        }
        if self.live.as_ref().is_some_and(|l| self.done.contains(&l.match_id))
            && let Some(live) = self.live.take()
        {
            self.stop(live).await;
        }
        if self.live.is_none()
            && running
            && let Some(m) = matches.iter().find(|m| !self.done.contains(&m.id))
        {
            self.start(m.id.clone()).await;
        }
    }

    async fn start(&mut self, match_id: String) {
        info!(match_id = %match_id, "PvP match started");
        let recording = match &mut self.recorder {
            None => false,
            Some(recorder) => match recorder.start().await {
                Ok(()) => true,
                Err(e) => {
                    warn!(match_id = %match_id, "recording did not start, the match will have no video: {e}");
                    false
                }
            },
        };
        self.recorder_failed = self.recorder.is_some() && !recording;
        self.live = Some(Live { match_id, recording });
    }

    async fn stop(&mut self, live: Live) {
        let Some(recorder) = self.recorder.as_mut().filter(|_| live.recording) else {
            return;
        };
        let video = match recorder.stop().await {
            Ok(video) => video,
            Err(e) => {
                warn!(match_id = %live.match_id, "recording lost: {e}");
                self.recorder_failed = true;
                return;
            }
        };
        self.recorder_failed = false;
        match self.queue.push(self.profile.game, &live.match_id, MediaKind::Recording, &video) {
            Ok(job) => info!(match_id = %live.match_id, file = %video.display(), size = job.size, "recording queued"),
            Err(e) => warn!(match_id = %live.match_id, file = %video.display(), "cannot queue the recording: {e}"),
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
                    let wait = self.log_retry.failed();
                    warn!("log upload failed, retrying in {wait:?}: {e}");
                }
            }
        }
    }

    async fn drain_queue(&mut self) {
        if !self.queue_retry.ready() {
            return;
        }
        match self.queue.upload_all(&self.client, &mut self.watch).await {
            Ok(UploadOutcome::Drained) => self.queue_retry.succeeded(),
            Ok(UploadOutcome::PausedForGame) => info!("the game started, recordings wait"),
            Err(e) => {
                let wait = self.queue_retry.failed();
                warn!("recording upload failed, retrying in {wait:?}: {e}");
            }
        }
    }
}
