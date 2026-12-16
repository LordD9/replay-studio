mod api;
mod mcp;
mod media;
mod ui;

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;

use store::Store;
use tokio::net::TcpListener;

pub use api::{AppState, router};
pub use media::{Ffmpeg, spawn_media_worker};
pub use ui::serve as serve_ui;

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub listen: SocketAddr,
    /// Bearer token required on `/api` and `/mcp`. `None` is only accepted on a loopback address.
    pub token: Option<String>,
    /// Runs the media steps. Without it, recordings stay raw and playable.
    pub ffmpeg: Ffmpeg,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Store(#[from] store::Error),
    #[error("refusing to serve {0} without a token: set REPLAY_STUDIO_TOKEN or listen on a loopback address")]
    OpenOnNetwork(SocketAddr),
    #[error("store open task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
}

/// Runs until SIGINT or SIGTERM.
pub async fn serve(cfg: Config) -> Result<(), Error> {
    serve_until(cfg, stop_signal()).await
}

/// Runs until `stop` completes.
pub async fn serve_until(cfg: Config, stop: impl Future<Output = ()> + Send + 'static) -> Result<(), Error> {
    if cfg.token.is_none() && !cfg.listen.ip().is_loopback() {
        return Err(Error::OpenOnNetwork(cfg.listen));
    }
    let data_dir = cfg.data_dir;
    let store = tokio::task::spawn_blocking(move || Store::open(&data_dir)).await??;
    let listener = TcpListener::bind(cfg.listen).await?;
    let state = AppState::new(store, cfg.token);
    let worker = spawn_media_worker(state.clone(), cfg.ffmpeg);
    let served = axum::serve(listener, router(state)).with_graceful_shutdown(stop).await;
    worker.abort();
    Ok(served?)
}

async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let Ok(mut term) = signal(SignalKind::terminate()) else {
            return ctrl_c().await;
        };
        tokio::select! {
            _ = term.recv() => {}
            () = ctrl_c() => {}
        }
    }
    #[cfg(not(unix))]
    ctrl_c().await;
}

async fn ctrl_c() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}
