mod client;
mod game_watch;
mod games;
mod key_tail;
mod live_lol;
mod monitor;
mod queue;
mod recorder;
mod recovery;
mod video;
mod watcher;

pub use client::{Client, ClientError};
pub use game_watch::{GameWatch, ProcessWatch};
pub use games::{GameProfile, PvpMatch};
pub use live_lol::{LoopbackUrl, NotLoopback};
pub use monitor::{UploadJob, UploadMonitor, UploadState, Uploads};
pub use queue::{Job, Origin, Queue, QueueError, UploadOutcome};
pub use recorder::{NvidiaApp, NvidiaEndpoint, Pickup, Recorder, RecorderError};
pub use recovery::{PickupMiss, Recovery, Suggestion, find_covering};
pub use tokio_util::sync::CancellationToken;
pub use video::{VideoError, VideoSpan, local_time};
pub use watcher::{Activity, Agent, FailingPart, Failure};

use std::env;
use std::path::PathBuf;

/// Where the agent keeps its upload queue and logs, and `run` its matches: `%LOCALAPPDATA%\ReplayStudio` on
/// Windows, the user data folder elsewhere. `None` when the OS gives no such folder.
pub fn default_data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("ReplayStudio"))
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/ReplayStudio"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|dir| dir.join("replay-studio"))
    }
}
