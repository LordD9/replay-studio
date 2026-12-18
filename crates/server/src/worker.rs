use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use store::{PendingStep, Sha256Hex, UnixTime, WorkKind};
use studio::Game;
use ts_rs::TS;

/// The step the media worker runs now.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RunningStep {
    #[ts(type = "string")]
    pub sha256: Sha256Hex,
    pub game: Game,
    /// `None` when the media left the store meanwhile.
    pub match_id: Option<String>,
    pub step: WorkKind,
    /// Unix seconds.
    pub started_at: UnixTime,
    /// Share of the output written, from 0 to 1, once FFmpeg reports it.
    pub progress: Option<f64>,
}

/// Body of `GET /api/v1/media/processing`.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Processing {
    /// In all-in-one mode the worker holds while the game runs.
    pub waiting_for_game: bool,
    pub running: Option<RunningStep>,
    /// The other recordings with a step left or a failed step, oldest first.
    pub queue: Vec<PendingStep>,
}

#[derive(Debug, Default)]
struct Now {
    waiting_for_game: bool,
    running: Option<RunningStep>,
}

/// What the media worker does now, for the media page.
#[derive(Debug, Clone, Default)]
pub(crate) struct WorkerStatus(Arc<Mutex<Now>>);

impl WorkerStatus {
    fn now(&self) -> std::sync::MutexGuard<'_, Now> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn waiting_for_game(&self, waiting: bool) {
        self.now().waiting_for_game = waiting;
    }

    pub(crate) fn start(&self, step: RunningStep) {
        self.now().running = Some(step);
    }

    pub(crate) fn progress(&self, share: f64) {
        if let Some(running) = self.now().running.as_mut() {
            running.progress = Some(share);
        }
    }

    pub(crate) fn finish(&self) {
        self.now().running = None;
    }

    /// `queue` comes from the store, and still holds the running step.
    pub(crate) fn processing(&self, queue: Vec<PendingStep>) -> Processing {
        let now = self.now();
        let running = now.running.clone();
        let queue = queue.into_iter().filter(|p| running.as_ref().is_none_or(|r| r.sha256 != p.sha256)).collect();
        Processing { waiting_for_game: now.waiting_for_game, running, queue }
    }
}
