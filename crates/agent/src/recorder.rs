use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

mod nvidia;
mod pickup;

pub use nvidia::{NvidiaApp, NvidiaEndpoint};
pub use pickup::Pickup;
pub(crate) use pickup::videos;

#[derive(Debug, thiserror::Error)]
pub enum RecorderError {
    #[error("recorder not reachable at {url}: {reason}")]
    Unreachable { url: String, reason: String },
    #[error("NVIDIA overlay not ready: {0}")]
    OverlayNotReady(String),
    #[error("stop called while not recording")]
    NotRecording,
    #[error("no finished recording in {} after {waited:?}", gallery.display())]
    NoFile { gallery: PathBuf, waited: Duration },
}

/// Drives one recording at a time and hands back the finished video.
pub trait Recorder {
    fn start(&mut self) -> impl Future<Output = Result<(), RecorderError>> + Send;
    fn stop(&mut self) -> impl Future<Output = Result<PathBuf, RecorderError>> + Send;
}
