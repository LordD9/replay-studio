use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent::{
    Failure, Origin, Pickup, PickupMiss, Queue, QueueError, Recovery, Suggestion, UploadMonitor, Uploads, VideoSpan,
};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Path as UrlPath, Request, State};
use axum::http::{self, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use serde::{Deserialize, Serialize};
use store::Sha256Hex;
use studio::{Game, Language, Preferences};
use tokio::sync::{oneshot, watch};
use tower::ServiceExt;
use ts_rs::TS;
use updater::AutoUpdate;

use crate::services::{OnUpdate, Plan, Report, Services};
use crate::settings::{Mode, ServerUrl, Settings, SettingsError};
use crate::token::{TokenSource, Tokens};
use crate::upstream::{self, Pairing, ProxyError, Upstream, json_response};

/// Where the all-in-one server listens, the port of `replay-studio run`.
pub const LOCAL_LISTEN: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 17420);
const NVIDIA_TIMEOUT: Duration = Duration::from_secs(3);
/// Largest request the window sends, a settings file or an API call.
const MAX_REQUEST: usize = 1024 * 1024;

/// What a "browse" button asks the OS for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Pick {
    Gallery,
    PlayerLog,
    /// The `Logs` folder of World of Warcraft.
    WowLogs,
    Video,
}

/// The parts of the app only the window system can do. Tests use a fake.
pub trait Shell: Send + Sync + 'static {
    /// Opens a native dialog. `None` when the user cancels.
    fn pick(&self, what: Pick, start: Option<&Path>) -> oneshot::Receiver<Option<PathBuf>>;
    fn set_launch_at_login(&self, on: bool) -> Result<(), String>;
}

/// Where a game writes its log on this PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DetectedLog {
    /// `None` when the OS gives no hint, or the game is not installed where it usually is.
    pub path: Option<PathBuf>,
    /// The game has written its log at `path` at least once.
    pub exists: bool,
}

/// Paths that are found without asking the user. `None` when the OS gives no hint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Detected {
    pub gallery: Option<PathBuf>,
    /// Every game, enabled or not.
    pub logs: BTreeMap<Game, DetectedLog>,
}

impl Detected {
    pub fn on_this_pc() -> Self {
        let log = |game: Game| {
            let path = agent::GameProfile::of(game).default_log();
            (game, DetectedLog { exists: path.as_deref().is_some_and(Path::exists), path })
        };
        Self { gallery: Pickup::user_videos().map(|p| p.gallery), logs: Game::ALL.into_iter().map(log).collect() }
    }

    fn log(&self, game: Game) -> Option<&Path> {
        self.logs.get(&game)?.path.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DesktopState {
    /// `None` until the first-run wizard is done.
    pub settings: Option<Settings>,
    /// The settings file exists but cannot be read. The wizard replaces it.
    pub settings_error: Option<String>,
    pub token: TokenSource,
    pub detected: Detected,
    /// The agent or the all-in-one server stopped on this error.
    pub error: Option<String>,
    /// What the running agent retries after a failure, from its last tick. The tray turns to error for these.
    pub failures: Vec<Failure>,
    pub version: String,
    /// The last recording the agent did not find, while no later one was found.
    pub pickup_miss: Option<PickupMiss>,
    /// Videos on this PC that cover a match without one, waiting for the user.
    pub suggestions: Vec<Suggestion>,
}

/// Body of `POST /desktop/attach`: queues a video for a match already on the server. It uploads once the
/// game is closed, like a recording.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct AttachVideo {
    pub game: studio::Game,
    pub match_id: String,
    /// From the match summary, local time of this PC. Without it the video plays from match second 0.
    pub started_at: Option<String>,
    /// Absent opens the file dialog.
    #[ts(optional)]
    pub file: Option<PathBuf>,
    /// Deletes the match's current video once this one is uploaded.
    pub replace: bool,
}

/// `file` is `None` when the user closed the dialog.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Attached {
    pub file: Option<PathBuf>,
}

/// Body of `PUT /desktop/uploads/paused`.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct PauseUploads {
    pub paused: bool,
}

/// Body of `POST /desktop/suggestions/dismiss`.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct DismissSuggestion {
    pub match_id: String,
}

/// Body of `PUT /desktop/settings`.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct SaveSettings {
    pub settings: Settings,
    /// Replaces the stored token. Absent keeps it, empty removes it.
    #[ts(optional)]
    pub token: Option<String>,
}

/// Body of `POST /desktop/connection-test`.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct ConnectionTestRequest {
    pub url: String,
    /// Absent tests the stored token.
    #[ts(optional)]
    pub token: Option<String>,
}

/// Body of `POST /desktop/pair`: signs in to a server and keeps a new device token for this PC. No `Debug`,
/// so the password cannot end up in a log line.
#[derive(Clone, Deserialize, TS)]
#[ts(export)]
pub struct PairRequest {
    pub url: String,
    pub username: String,
    pub password: String,
    /// How the device shows in the server's list, for example "PC de Taurine".
    pub device_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NvidiaCheck {
    /// Something answers at `url`.
    pub reachable: bool,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct PickRequest {
    pub what: Pick,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Picked {
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct LogCheckRequest {
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LogCheck {
    /// The game has written its log at the requested path at least once.
    pub exists: bool,
}

/// Where things live on this PC.
#[derive(Debug, Clone)]
pub struct Paths {
    pub settings: PathBuf,
    pub data_dir: PathBuf,
    pub listen: SocketAddr,
}

/// The desktop app without its window: settings, token, running services and the requests of the window.
pub struct App {
    paths: Paths,
    tokens: Tokens,
    shell: Box<dyn Shell>,
    report: watch::Sender<Report>,
    on_update: OnUpdate,
    detected: Detected,
    /// Held across a restart of the services, so two saves never interleave.
    running: tokio::sync::Mutex<Running>,
    /// Read by every proxied request, so kept apart from the slow restart lock. A restart replaces it once
    /// the new services run, so the window never sees a set-up app as not set up.
    upstream: Mutex<Option<Upstream>>,
    /// Kept across restarts of the services, so the uploads done stay listed.
    uploads: UploadMonitor,
    /// The window's language, for the tray.
    language: Mutex<Language>,
}

struct Running {
    services: Option<Services>,
    /// Between two runs of the services.
    updates: Option<AutoUpdate>,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Token(#[from] crate::token::TokenError),
    #[error(transparent)]
    Start(#[from] crate::services::StartError),
    #[error("launch at login: {0}")]
    Autostart(String),
    #[error("finish the first-run setup first")]
    NotSetUp,
}

#[derive(Debug, thiserror::Error)]
pub enum AttachError {
    #[error(transparent)]
    Video(agent::VideoError),
    #[error("cannot queue the video: {0}")]
    Queue(String),
}

impl App {
    pub fn new(
        paths: Paths,
        tokens: Tokens,
        shell: Box<dyn Shell>,
        updates: Option<AutoUpdate>,
        on_update: OnUpdate,
        detected: Detected,
    ) -> Arc<Self> {
        Arc::new(Self {
            paths,
            tokens,
            shell,
            report: watch::Sender::new(Report::default()),
            on_update,
            detected,
            running: tokio::sync::Mutex::new(Running { services: None, updates }),
            upstream: Mutex::new(None),
            uploads: UploadMonitor::default(),
            language: Mutex::new(Language::default()),
        })
    }

    fn queue(&self) -> std::io::Result<Queue> {
        Queue::open(&crate::services::queue_dir(&self.paths.data_dir))
    }

    /// Every queued recording, then the ones uploaded since the app started.
    pub fn uploads(&self) -> Result<Uploads, QueueError> {
        let queue = self.queue()?;
        let game_running = self.report.borrow().activity.as_ref().is_some_and(|a| a.game_running);
        Ok(self.uploads.snapshot(queue.jobs()?, queue.paused(), game_running))
    }

    /// Pausing lets the chunk in flight finish.
    pub fn pause_uploads(&self, paused: bool) -> Result<Uploads, QueueError> {
        self.queue()?.set_paused(paused)?;
        self.uploads()
    }

    /// Tries a failed upload at once instead of waiting for the next retry. `false` when it had not failed.
    pub fn retry_upload(&self, id: &Sha256Hex) -> bool {
        self.uploads.retry(id)
    }

    /// Takes a recording out of the queue. Its video stays on disk. `false` when no job has this id.
    pub fn remove_upload(&self, id: &Sha256Hex) -> std::io::Result<bool> {
        let removed = self.queue()?.remove(id)?;
        self.uploads.retry(id);
        Ok(removed)
    }

    pub fn language(&self) -> Language {
        *self.language.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_language(&self, language: Language) {
        *self.language.lock().unwrap_or_else(PoisonError::into_inner) = language;
        self.report.send_modify(|_| {});
    }

    pub fn report(&self) -> watch::Receiver<Report> {
        self.report.subscribe()
    }

    /// Shows `error` in the tray and the window until the next start.
    pub fn fail(&self, error: String) {
        self.report.send_modify(|r| r.error = Some(error));
    }

    pub fn settings(&self) -> Result<Option<Settings>, SettingsError> {
        Settings::load(&self.paths.settings)
    }

    /// Starts the services for the saved settings. Nothing runs before the first-run wizard.
    pub async fn start(&self) -> Result<(), AppError> {
        match self.settings()? {
            Some(settings) => self.apply(&settings).await,
            None => Ok(()),
        }
    }

    /// Restarts the services when `settings` change what runs.
    async fn apply(&self, settings: &Settings) -> Result<(), AppError> {
        let token = self.tokens.token().unwrap_or_else(|e| {
            tracing::warn!("going on without a token: {e}");
            None
        });
        let plan = Plan::new(settings, token, self.paths.listen);
        let mut running = self.running.lock().await;
        if running.services.as_ref().is_some_and(|s| *s.plan() == plan) {
            return Ok(());
        }
        if let Some(services) = running.services.take() {
            running.updates = services.stop().await;
        }
        let services = Services::start(
            plan,
            &self.paths.data_dir,
            running.updates.take(),
            self.report.clone(),
            self.uploads.clone(),
            self.on_update.clone(),
        )?;
        *self.upstream.lock().unwrap_or_else(PoisonError::into_inner) = Some(services.upstream().clone());
        running.services = Some(services);
        Ok(())
    }

    pub async fn save(&self, save: SaveSettings) -> Result<(), AppError> {
        if let Some(token) = &save.token {
            self.tokens.save(token.trim())?;
        }
        let launch_at_login = save.settings.launch_at_login;
        if self.settings().ok().flatten().map_or(launch_at_login, |old| old.launch_at_login != launch_at_login) {
            self.shell.set_launch_at_login(save.settings.launch_at_login).map_err(AppError::Autostart)?;
        }
        save.settings.save(&self.paths.settings)?;
        self.apply(&save.settings).await
    }

    /// Gets a device token from the server at `url` and stores it in place of the current token, which the
    /// server retires. The services restart with it when they already run against a remote server. Nothing is
    /// asked of the server while [`crate::token::ENV`] would be sent instead.
    pub async fn pair(&self, url: &ServerUrl, request: &PairRequest) -> Result<Pairing, AppError> {
        if self.tokens.overridden() {
            return Ok(Pairing::EnvironmentOverride);
        }
        let current = self.tokens.stored().unwrap_or_else(|e| {
            tracing::warn!("pairing without retiring the current token: {e}");
            None
        });
        let paired = match upstream::pair(
            url,
            &request.username,
            &request.password,
            &request.device_name,
            current.as_deref(),
            upstream::TIMEOUT,
        )
        .await
        {
            Ok(paired) => paired,
            Err(refused) => return Ok(refused),
        };
        self.tokens.save(&paired.token)?;
        if let Some(settings) = self.settings()?
            && matches!(settings.mode, Mode::Remote { .. })
        {
            self.apply(&settings).await?;
        }
        Ok(Pairing::Paired { device: paired.device })
    }

    /// The tray's pause and resume.
    pub async fn set_recording(&self, on: bool) -> Result<(), AppError> {
        let settings = self.settings()?.ok_or(AppError::NotSetUp)?;
        self.save(SaveSettings { settings: Settings { recording: on, ..settings }, token: None }).await
    }

    /// The window keeps its upstream: in remote mode it still answers while the app quits.
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        if let Some(services) = running.services.take() {
            running.updates = services.stop().await;
        }
    }

    pub fn state(&self) -> DesktopState {
        let (settings, settings_error) = match self.settings() {
            Ok(settings) => (settings, None),
            Err(e) => (None, Some(e.to_string())),
        };
        let recovery = self.recovery();
        let miss = recovery.as_ref().ok().map(Recovery::last_miss);
        let suggestions = recovery.as_ref().ok().map(Recovery::suggestions);
        let report = self.report.borrow().clone();
        DesktopState {
            settings,
            settings_error,
            token: self.tokens.source().unwrap_or(TokenSource::None),
            detected: self.detected.clone(),
            error: report.error,
            failures: report.activity.map(|a| a.failures).unwrap_or_default(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            pickup_miss: miss.and_then(Result::ok).flatten(),
            suggestions: suggestions.and_then(Result::ok).unwrap_or_default(),
        }
    }

    fn recovery(&self) -> std::io::Result<Recovery> {
        Recovery::open(&crate::services::recovery_dir(&self.paths.data_dir))
    }

    /// Queues `file`, or the file the user picks, for the match. The offset comes from the file's times and
    /// the match start, as for a recording.
    pub async fn attach(&self, request: AttachVideo) -> Result<Attached, AttachError> {
        let file = match request.file {
            Some(file) => file,
            None => {
                let start = self.settings().ok().flatten().map(|s| s.gallery).or_else(|| self.detected.gallery.clone());
                match self.shell.pick(Pick::Video, start.as_deref()).await.ok().flatten() {
                    Some(file) => file,
                    None => return Ok(Attached { file: None }),
                }
            }
        };
        let queue_dir = crate::services::queue_dir(&self.paths.data_dir);
        let recovery = self.recovery().map_err(|e| AttachError::Queue(e.to_string()))?;
        let job = file.clone();
        tokio::task::spawn_blocking(move || {
            let span = VideoSpan::read(&job).map_err(AttachError::Video)?;
            let offset =
                request.started_at.as_deref().and_then(agent::local_time).map(|s| span.match_start_offset_s(s));
            let queue = Queue::open(&queue_dir).map_err(|e| AttachError::Queue(e.to_string()))?;
            let origin = Origin::Picked { replace: request.replace };
            queue
                .push(request.game, &request.match_id, &job, offset, origin)
                .map_err(|e| AttachError::Queue(e.to_string()))?;
            recovery.dismiss(&request.match_id).map_err(|e| AttachError::Queue(e.to_string()))
        })
        .await
        .map_err(|e| AttachError::Queue(e.to_string()))??;
        Ok(Attached { file: Some(file) })
    }

    /// Answers a request of the window: the desktop endpoints, the API through the current server, and the
    /// bundled UI for anything else.
    pub async fn handle(self: Arc<Self>, request: http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
        let response = match router(self).oneshot(request.map(Body::from)).await {
            Ok(response) => response,
            Err(never) => match never {},
        };
        let (parts, body) = response.into_parts();
        match to_bytes(body, usize::MAX).await {
            Ok(bytes) => http::Response::from_parts(parts, bytes.to_vec()),
            Err(e) => json_response(StatusCode::INTERNAL_SERVER_ERROR, &serde_json::json!({ "error": e.to_string() })),
        }
    }

    async fn forward(&self, request: http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
        let upstream = self.upstream.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let Some(upstream) = upstream else {
            return ProxyError::Unreachable("Replay Studio is not set up yet".to_owned()).into_response();
        };
        upstream.forward(request).await.unwrap_or_else(ProxyError::into_response)
    }
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/desktop/state", get(state))
        .route("/desktop/settings", put(save))
        .route("/desktop/connection-test", post(connection_test))
        .route("/desktop/pair", post(pair))
        .route("/desktop/nvidia", get(nvidia))
        .route("/desktop/pick", post(pick))
        .route("/desktop/log-check", post(log_check))
        .route("/desktop/attach", post(attach))
        .route("/desktop/suggestions/dismiss", post(dismiss))
        .route("/desktop/uploads", get(uploads))
        .route("/desktop/uploads/paused", put(pause_uploads))
        .route("/desktop/uploads/{id}/retry", post(retry_upload))
        .route("/desktop/uploads/{id}", delete(remove_upload))
        .route("/desktop/language", put(set_language))
        .fallback(fallback)
        .with_state(app)
}

type AppState = State<Arc<App>>;

fn failure(status: StatusCode, e: impl ToString) -> Response {
    (status, axum::Json(serde_json::json!({ "error": e.to_string() }))).into_response()
}

async fn state(State(app): AppState) -> axum::Json<DesktopState> {
    axum::Json(app.state())
}

async fn save(State(app): AppState, axum::Json(body): axum::Json<SaveSettings>) -> Response {
    match app.save(body).await {
        Ok(()) => axum::Json(app.state()).into_response(),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn connection_test(State(app): AppState, axum::Json(body): axum::Json<ConnectionTestRequest>) -> Response {
    let url = match body.url.parse::<ServerUrl>() {
        Ok(url) => url,
        Err(e) => return failure(StatusCode::BAD_REQUEST, e),
    };
    let token = match body.token {
        Some(token) => Some(token.trim().to_owned()).filter(|t| !t.is_empty()),
        None => app.tokens.token().ok().flatten(),
    };
    axum::Json(upstream::test_connection(&url, token, upstream::TIMEOUT).await).into_response()
}

async fn pair(State(app): AppState, axum::Json(body): axum::Json<PairRequest>) -> Response {
    let url = match body.url.parse::<ServerUrl>() {
        Ok(url) => url,
        Err(e) => return failure(StatusCode::BAD_REQUEST, e),
    };
    match app.pair(&url, &body).await {
        Ok(pairing) => axum::Json(pairing).into_response(),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn nvidia() -> axum::Json<NvidiaCheck> {
    let url = agent::NvidiaEndpoint::windows_default().url();
    let client = reqwest::Client::builder().timeout(NVIDIA_TIMEOUT).build().unwrap_or_default();
    let reachable = client.get(&url).send().await.is_ok();
    axum::Json(NvidiaCheck { reachable, url })
}

async fn pick(State(app): AppState, axum::Json(body): axum::Json<PickRequest>) -> axum::Json<Picked> {
    let start = match body.what {
        Pick::Gallery => app.detected.gallery.clone(),
        Pick::PlayerLog => app.detected.log(Game::Dow4).and_then(Path::parent).map(Path::to_owned),
        Pick::WowLogs => app.detected.log(Game::Wow).map(Path::to_owned),
        Pick::Video => None,
    };
    let path = app.shell.pick(body.what, start.as_deref()).await.ok().flatten();
    axum::Json(Picked { path })
}

async fn log_check(axum::Json(body): axum::Json<LogCheckRequest>) -> axum::Json<LogCheck> {
    axum::Json(LogCheck { exists: body.path.exists() })
}

async fn attach(State(app): AppState, axum::Json(body): axum::Json<AttachVideo>) -> Response {
    match app.attach(body).await {
        Ok(attached) => axum::Json(attached).into_response(),
        Err(e @ AttachError::Video(_)) => failure(StatusCode::UNPROCESSABLE_ENTITY, e),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn dismiss(State(app): AppState, axum::Json(body): axum::Json<DismissSuggestion>) -> Response {
    match app.recovery().and_then(|r| r.dismiss(&body.match_id)) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn uploads(State(app): AppState) -> Response {
    match app.uploads() {
        Ok(uploads) => axum::Json(uploads).into_response(),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn pause_uploads(State(app): AppState, axum::Json(body): axum::Json<PauseUploads>) -> Response {
    match app.pause_uploads(body.paused) {
        Ok(uploads) => axum::Json(uploads).into_response(),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

fn job_id(id: &str) -> Result<Sha256Hex, Response> {
    id.parse().map_err(|e| failure(StatusCode::BAD_REQUEST, e))
}

async fn retry_upload(State(app): AppState, UrlPath(id): UrlPath<String>) -> Response {
    let id = match job_id(&id) {
        Ok(id) => id,
        Err(refused) => return refused,
    };
    if !app.retry_upload(&id) {
        return failure(StatusCode::NOT_FOUND, "this upload has not failed");
    }
    uploads(State(app)).await
}

async fn remove_upload(State(app): AppState, UrlPath(id): UrlPath<String>) -> Response {
    let id = match job_id(&id) {
        Ok(id) => id,
        Err(refused) => return refused,
    };
    match app.remove_upload(&id) {
        Ok(true) => uploads(State(app)).await,
        Ok(false) => failure(StatusCode::NOT_FOUND, "no such upload"),
        Err(e) => failure(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn set_language(State(app): AppState, axum::Json(body): axum::Json<Preferences>) -> StatusCode {
    app.set_language(body.language);
    StatusCode::NO_CONTENT
}

async fn fallback(State(app): AppState, request: Request) -> Response {
    let path = request.uri().path();
    let proxied = matches!(path.trim_start_matches('/').split('/').next(), Some("api" | "mcp" | "healthz"));
    if !proxied {
        return server::serve_ui(request.method().clone(), request.uri().clone()).await;
    }
    let (parts, body) = request.into_parts();
    let body = match to_bytes(body, MAX_REQUEST).await {
        Ok(body) => body.to_vec(),
        Err(e) => return failure(StatusCode::PAYLOAD_TOO_LARGE, e),
    };
    app.forward(http::Request::from_parts(parts, body)).await.map(Body::from)
}
