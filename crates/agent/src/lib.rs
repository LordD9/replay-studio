mod client;
mod game_watch;
mod games;
mod queue;
mod recorder;
mod watcher;

pub use client::{Client, ClientError};
pub use game_watch::{GameWatch, ProcessWatch};
pub use games::{GameProfile, PvpMatch};
pub use queue::{Job, Queue, QueueError, UploadOutcome};
pub use recorder::{NvidiaApp, NvidiaEndpoint, Pickup, Recorder, RecorderError};
pub use watcher::{Activity, Agent};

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
