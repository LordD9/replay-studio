mod analysis;
mod api;
mod auth;
mod frames;
mod mcp;
mod media;
pub mod parses;
pub mod review;
mod ui;
mod worker;

use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use store::Store;
use tokio::net::TcpListener;

pub use api::{AppState, router};
pub use auth::{AuthState, Caller, DEVICE_TOKEN_PREFIX, NewDevice, SecretError};
pub use media::{Ffmpeg, Gate, spawn_media_worker};
pub use ui::serve as serve_ui;
pub use worker::{Processing, RunningStep};

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub listen: SocketAddr,
    /// `REPLAY_STUDIO_TOKEN`. Guards `/api` and `/mcp` and creates the first account, then stops working.
    /// With neither a token nor an account, the server only listens on a loopback address.
    pub token: Option<String>,
    /// Runs the media steps. Without it, recordings stay raw and playable.
    pub ffmpeg: Ffmpeg,
    /// Holds the media worker while the game runs, in all-in-one mode.
    pub gate: Gate,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Store(#[from] store::Error),
    #[error(
        "refusing to serve {0} with no account and no token: set REPLAY_STUDIO_TOKEN or listen on a loopback address"
    )]
    OpenOnNetwork(SocketAddr),
    #[error("store open task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error("no account `{0}`")]
    UnknownAccount(String),
    #[error(transparent)]
    Secret(#[from] SecretError),
}

/// Runs until SIGINT or SIGTERM.
pub async fn serve(cfg: Config) -> Result<(), Error> {
    serve_until(cfg, stop_signal()).await
}

/// Runs until `stop` completes.
pub async fn serve_until(cfg: Config, stop: impl Future<Output = ()> + Send + 'static) -> Result<(), Error> {
    let data_dir = cfg.data_dir;
    let store = tokio::task::spawn_blocking(move || {
        let mut store = Store::open(&data_dir)?;
        match store.reparse_all() {
            Ok(n) => tracing::info!(matches = n, "matches parsed again from their logs"),
            Err(e) => {
                tracing::warn!(error = %e, "could not parse the stored logs again, the matches stay as they were")
            }
        }
        Ok::<_, store::Error>(store)
    })
    .await??;
    let state = AppState::new(store, cfg.token)?.with_ffmpeg(cfg.ffmpeg.clone());
    if !state.set_up() && state.bootstrap().is_none() && !cfg.listen.ip().is_loopback() {
        return Err(Error::OpenOnNetwork(cfg.listen));
    }
    let listener = TcpListener::bind(cfg.listen).await?;
    let worker = spawn_media_worker(state.clone(), cfg.ffmpeg, cfg.gate);
    let app = router(state).into_make_service_with_connect_info::<SocketAddr>();
    let served = axum::serve(listener, app).with_graceful_shutdown(stop).await;
    worker.abort();
    Ok(served?)
}

/// Gives `username` a new random password and ends its sessions. Returns the password, to print once.
pub fn reset_password(data_dir: &Path, username: &str) -> Result<String, Error> {
    let mut store = Store::open(data_dir)?;
    let account = store.credentials(username)?.ok_or_else(|| Error::UnknownAccount(username.to_owned()))?.account;
    let password = auth::one_time_password()?;
    store.set_password(account.id, &auth::hash_password(&password)?, None)?;
    tracing::info!(username = account.username, "password reset from the command line");
    Ok(password)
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
