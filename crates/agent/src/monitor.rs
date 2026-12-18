use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde::Serialize;
use store::Sha256Hex;
use studio::{Game, Throughput};
use ts_rs::TS;

use crate::queue::Job;

/// Uploads done since the app started, kept for the window.
const DONE_KEPT: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum UploadState {
    /// Uploads start once the game is closed.
    WaitingForGame,
    /// Waits for the jobs before it.
    Queued,
    Uploading {
        /// `None` until two chunks are acknowledged.
        rate_bps: Option<u64>,
        eta_s: Option<u64>,
    },
    /// The user paused every upload.
    Paused,
    /// The last attempt failed. The agent tries again on its own.
    Failed {
        reason: String,
    },
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UploadJob {
    /// Names the job in `/desktop/uploads/{id}`.
    #[ts(type = "string")]
    pub id: Sha256Hex,
    pub game: Game,
    pub match_id: String,
    pub file: PathBuf,
    pub size: u64,
    /// Bytes the server holds, as of the last exchange. `None` before the first one since the app started.
    pub sent: Option<u64>,
    pub state: UploadState,
}

/// Body of `GET /desktop/uploads`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Uploads {
    pub paused: bool,
    /// Queued jobs oldest first, then the jobs done since the app started, newest first.
    pub jobs: Vec<UploadJob>,
}

#[derive(Debug)]
struct Progress {
    offset: u64,
    throughput: Throughput,
}

#[derive(Debug, Default)]
struct Live {
    origin: Option<Instant>,
    current: Option<Sha256Hex>,
    progress: HashMap<Sha256Hex, Progress>,
    failures: HashMap<Sha256Hex, String>,
    done: VecDeque<UploadJob>,
    retry: bool,
}

/// What the upload queue does now, shared between the agent and the window. Lives in memory: after a
/// restart the offsets come back from the server at the first exchange.
#[derive(Debug, Clone, Default)]
pub struct UploadMonitor(Arc<Mutex<Live>>);

impl UploadMonitor {
    fn live(&self) -> std::sync::MutexGuard<'_, Live> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The server holds `offset` bytes of `job` at `now`.
    pub fn sent(&self, job: &Job, offset: u64, now: Instant) {
        let mut live = self.live();
        let origin = *live.origin.get_or_insert(now);
        let id = job.id();
        live.failures.remove(&id);
        let progress =
            live.progress.entry(id.clone()).or_insert_with(|| Progress { offset, throughput: Throughput::default() });
        progress.offset = offset;
        progress.throughput.record(now.saturating_duration_since(origin), offset);
        live.current = Some(id);
    }

    pub fn failed(&self, job: &Job, reason: String) {
        let mut live = self.live();
        live.current = None;
        live.failures.insert(job.id(), reason);
    }

    pub fn finished(&self, job: &Job) {
        let mut live = self.live();
        let id = job.id();
        live.current = None;
        live.progress.remove(&id);
        live.failures.remove(&id);
        live.done.push_front(UploadJob {
            id,
            game: job.game,
            match_id: job.match_id.clone(),
            file: job.file.clone(),
            size: job.size,
            sent: Some(job.size),
            state: UploadState::Done,
        });
        live.done.truncate(DONE_KEPT);
    }

    /// The queue gave way: a game started, the user paused, or the agent stops.
    pub fn idle(&self) {
        self.live().current = None;
    }

    /// Clears the failure of `id` and asks the agent to try at once. `false` when `id` had not failed.
    pub fn retry(&self, id: &Sha256Hex) -> bool {
        let mut live = self.live();
        let failed = live.failures.remove(id).is_some();
        live.retry |= failed;
        failed
    }

    /// Whether a retry was asked since the last call.
    pub fn take_retry(&self) -> bool {
        std::mem::take(&mut self.live().retry)
    }

    /// `jobs` is the queue, oldest first.
    pub fn snapshot(&self, jobs: Vec<Job>, paused: bool, game_running: bool) -> Uploads {
        let live = self.live();
        let queued = jobs.into_iter().map(|job| {
            let id = job.id();
            let progress = live.progress.get(&id);
            let state = if let Some(reason) = live.failures.get(&id) {
                UploadState::Failed { reason: reason.clone() }
            } else if live.current.as_ref() == Some(&id) {
                UploadState::Uploading {
                    rate_bps: progress.and_then(|p| p.throughput.bytes_per_s()),
                    eta_s: progress.and_then(|p| p.throughput.eta_s(job.size.saturating_sub(p.offset))),
                }
            } else if paused {
                UploadState::Paused
            } else if game_running {
                UploadState::WaitingForGame
            } else {
                UploadState::Queued
            };
            UploadJob {
                sent: progress.map(|p| p.offset),
                id,
                game: job.game,
                match_id: job.match_id,
                file: job.file,
                size: job.size,
                state,
            }
        });
        Uploads { paused, jobs: queued.chain(live.done.iter().cloned()).collect() }
    }
}
