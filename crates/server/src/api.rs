use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use axum::Extension;
use axum::Json;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::Deserialize;
use serde_json::json;
use store::{
    DeviceId, GlobalStorageReport, Ingested, InvalidSha256, MediaKind, MediaRequest, MediaStatus, OnExisting, Pin,
    PinId, Reception, Sha256Hex, StorageReport, Store, StoredMatch,
};
use studio::{
    BaselineScope, Coaching, Game, GlobalStoragePolicy, MatchSummary, Preferences, RecordBaseline, RetentionPolicy,
    Span, UnknownGame,
};
use tokio::sync::Notify;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::analysis::{self, Analyses};
use crate::auth::{self, Attempts, Caller, SecretError};
use crate::frames::screen_frame;
use crate::mcp::StudioMcp;
use crate::media::Ffmpeg;
use crate::ui;
use crate::worker::{Processing, WorkerStatus};

const MAX_LOG_BYTES: usize = 64 * 1024 * 1024;
const MAX_MEDIA_CHUNK_BYTES: usize = 32 * 1024 * 1024;
/// Where the next chunk of a media upload starts, as in the tus protocol.
const UPLOAD_OFFSET: &str = "upload-offset";
const MEDIA_CONTENT_ROUTE: &str = "/api/v1/media/{sha256}/content";
const MEDIA_CONTENT_PREFIX: &str = "/api/v1/media/";
const MEDIA_CONTENT_SUFFIX: &str = "/content";

/// A page size that is always in `MIN..=MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limit(u32);

impl Limit {
    const MIN: u32 = 1;
    const MAX: u32 = 500;
    const DEFAULT: u32 = 50;

    pub(crate) fn clamped(requested: Option<i64>) -> Self {
        let n = requested.map_or(i64::from(Self::DEFAULT), |n| n.clamp(i64::from(Self::MIN), i64::from(Self::MAX)));
        Self(u32::try_from(n).unwrap_or(Self::MAX))
    }
}

#[derive(Debug)]
pub(crate) enum ApiError {
    UnknownGame(UnknownGame),
    BadRequest(String),
    NotFound { game: Game, id: String },
    Missing(&'static str),
    Unauthorized,
    WrongCredentials,
    TooManyAttempts { retry_after_s: u64 },
    Forbidden(&'static str),
    Conflict(&'static str),
    Invalid(String),
    TooLarge(&'static str),
    Store(store::Error),
    Secret(SecretError),
    Worker,
    Frame,
}

impl ApiError {
    pub(crate) fn message(&self) -> String {
        match self {
            ApiError::UnknownGame(e) => e.to_string(),
            ApiError::BadRequest(m) | ApiError::Invalid(m) => m.clone(),
            ApiError::NotFound { game, id } => format!("no {game} match `{id}`"),
            ApiError::Missing(m) | ApiError::Forbidden(m) | ApiError::Conflict(m) | ApiError::TooLarge(m) => {
                (*m).to_owned()
            }
            ApiError::Unauthorized => "log in, or send a valid bearer token".to_owned(),
            ApiError::WrongCredentials => "wrong username or password".to_owned(),
            ApiError::TooManyAttempts { retry_after_s } => {
                format!("too many failed attempts, try again in {retry_after_s} s")
            }
            ApiError::Store(e) if self.status() != StatusCode::INTERNAL_SERVER_ERROR => e.to_string(),
            ApiError::Store(_) | ApiError::Worker => "storage error".to_owned(),
            ApiError::Secret(_) => "server error".to_owned(),
            ApiError::Frame => "cannot cut a frame from the recording".to_owned(),
        }
    }

    pub(crate) fn status(&self) -> StatusCode {
        match self {
            ApiError::UnknownGame(_) | ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::NotFound { .. } | ApiError::Missing(_) => StatusCode::NOT_FOUND,
            ApiError::Unauthorized | ApiError::WrongCredentials => StatusCode::UNAUTHORIZED,
            ApiError::TooManyAttempts { .. } => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApiError::Conflict(_) => StatusCode::CONFLICT,
            ApiError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            ApiError::Secret(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::Store(e) => match e {
                store::Error::UnknownGame(_) => StatusCode::BAD_REQUEST,
                store::Error::AlreadySetUp => StatusCode::CONFLICT,
                store::Error::UnknownAccount => StatusCode::NOT_FOUND,
                store::Error::UnknownMedia | store::Error::UnknownMatch { .. } | store::Error::UnknownPin => {
                    StatusCode::NOT_FOUND
                }
                store::Error::PinOutsideMatch { .. } => StatusCode::UNPROCESSABLE_ENTITY,
                store::Error::InvalidCoaching(_) | store::Error::Log(studio::LogError::Wow(_)) => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                store::Error::MediaSizeConflict { .. }
                | store::Error::OffsetMismatch { .. }
                | store::Error::MatchHasVideo { .. }
                | store::Error::SharedFileThinned => StatusCode::CONFLICT,
                store::Error::MediaOverflow { .. } => StatusCode::PAYLOAD_TOO_LARGE,
                store::Error::ChecksumMismatch => StatusCode::UNPROCESSABLE_ENTITY,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            ApiError::Worker | ApiError::Frame => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl From<UnknownGame> for ApiError {
    fn from(e: UnknownGame) -> Self {
        ApiError::UnknownGame(e)
    }
}

impl From<InvalidSha256> for ApiError {
    fn from(e: InvalidSha256) -> Self {
        ApiError::BadRequest(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        match &self {
            ApiError::Store(e) if status == StatusCode::INTERNAL_SERVER_ERROR => tracing::error!("store error: {e}"),
            ApiError::Secret(e) => tracing::error!("{e}"),
            _ => {}
        }
        let mut body = json!({ "error": self.message() });
        if let ApiError::Store(store::Error::OffsetMismatch { expected }) = &self {
            body["expected_offset"] = json!(expected);
        }
        let mut response = (status, Json(body)).into_response();
        match self {
            ApiError::Unauthorized => {
                response.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            }
            ApiError::TooManyAttempts { retry_after_s } => {
                response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(retry_after_s));
            }
            _ => {}
        }
        response
    }
}

#[derive(Clone)]
pub struct AppState {
    store: Arc<Mutex<Store>>,
    bootstrap: Option<Arc<str>>,
    /// An account exists. Accounts are never deleted, so this only goes from false to true.
    set_up: Arc<AtomicBool>,
    attempts: Arc<Attempts>,
    media_ready: Arc<Notify>,
    worker: WorkerStatus,
    analyses: Analyses,
    ffmpeg: Ffmpeg,
    /// The parses.gg client, or why it could not be built.
    parses: Result<crate::parses::Client, String>,
}

impl AppState {
    /// `bootstrap` is `REPLAY_STUDIO_TOKEN`: it guards `/api` and `/mcp` until the first account exists, and
    /// creating that account needs it.
    pub fn new(store: Store, bootstrap: Option<String>) -> store::Result<Self> {
        let set_up = store.has_accounts()?;
        let state = Self {
            store: Arc::new(Mutex::new(store)),
            bootstrap: bootstrap.filter(|t| !t.is_empty()).map(Arc::from),
            set_up: Arc::new(AtomicBool::new(set_up)),
            attempts: Arc::default(),
            media_ready: Arc::default(),
            worker: WorkerStatus::default(),
            analyses: Analyses::default(),
            ffmpeg: Ffmpeg::new("ffmpeg"),
            parses: crate::parses::Client::new().map_err(|e| e.to_string()),
        };
        if set_up {
            state.warn_bootstrap_unused();
        }
        Ok(state)
    }

    /// The FFmpeg that cuts stills for MCP. `ffmpeg` on `PATH` until this is called.
    #[must_use]
    pub fn with_ffmpeg(mut self, ffmpeg: Ffmpeg) -> Self {
        self.ffmpeg = ffmpeg;
        self
    }

    pub(crate) fn ffmpeg(&self) -> &Ffmpeg {
        &self.ffmpeg
    }

    /// The parses.gg client for reference builds. The real `https://parses.gg/api` until this is called.
    #[must_use]
    pub fn with_parses(mut self, client: crate::parses::Client) -> Self {
        self.parses = Ok(client);
        self
    }

    pub(crate) fn parses(&self) -> Result<&crate::parses::Client, &str> {
        self.parses.as_ref().map_err(String::as_str)
    }

    pub(crate) fn bootstrap(&self) -> Option<&str> {
        self.bootstrap.as_deref()
    }

    /// An account exists, so sessions and device tokens guard the API instead of the bootstrap token.
    pub fn set_up(&self) -> bool {
        self.set_up.load(Ordering::Acquire)
    }

    pub(crate) fn mark_set_up(&self) {
        self.set_up.store(true, Ordering::Release);
        self.warn_bootstrap_unused();
    }

    fn warn_bootstrap_unused(&self) {
        if self.bootstrap.is_some() {
            tracing::warn!("an account exists: REPLAY_STUDIO_TOKEN no longer opens /api and /mcp, use a device token");
        }
    }

    pub(crate) fn attempts(&self) -> &Attempts {
        &self.attempts
    }

    /// Woken when an upload completes, so the media worker picks it up.
    pub(crate) fn media_ready(&self) -> &Notify {
        &self.media_ready
    }

    pub(crate) fn analyses(&self) -> &Analyses {
        &self.analyses
    }

    pub(crate) fn worker(&self) -> &WorkerStatus {
        &self.worker
    }

    pub(crate) async fn with_store<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Store) -> store::Result<T> + Send + 'static,
    ) -> Result<T, ApiError> {
        let store = Arc::clone(&self.store);
        tokio::task::spawn_blocking(move || f(&mut store.lock().unwrap_or_else(PoisonError::into_inner)))
            .await
            .map_err(|_| ApiError::Worker)?
            .map_err(ApiError::Store)
    }

    pub(crate) async fn ingest(&self, game: Game, log: Bytes) -> Result<Ingested, ApiError> {
        self.with_store(move |s| s.ingest_log(game, &log)).await
    }

    pub(crate) async fn list(&self, game: Option<Game>, limit: Limit) -> Result<Vec<MatchSummary>, ApiError> {
        self.with_store(move |s| s.list_matches(game, limit.0)).await
    }

    pub(crate) async fn get(&self, game: Game, id: String) -> Result<StoredMatch, ApiError> {
        let key = id.clone();
        self.with_store(move |s| s.get_match(game, &key)).await?.ok_or(ApiError::NotFound { game, id })
    }

    pub(crate) async fn save_coaching(&self, game: Game, id: String, coaching: Coaching) -> Result<i64, ApiError> {
        self.with_store(move |s| s.save_coaching(game, &id, &coaching)).await
    }

    pub(crate) async fn preferences(&self) -> Result<Preferences, ApiError> {
        self.with_store(|s| s.preferences()).await
    }

    async fn begin_media(&self, req: MediaRequest, from: Option<DeviceId>) -> Result<MediaStatus, ApiError> {
        self.with_store(move |s| sent_by(s.begin_media(&req)?, s, from)).await
    }

    async fn media_status(&self, sha256: Sha256Hex) -> Result<MediaStatus, ApiError> {
        self.with_store(move |s| s.media_status(&sha256)).await?.ok_or(ApiError::Store(store::Error::UnknownMedia))
    }

    async fn append_media(&self, sha256: Sha256Hex, offset: u64, chunk: Bytes) -> Result<MediaStatus, ApiError> {
        self.with_store(move |s| s.append_media(&sha256, offset, &chunk)).await
    }
}

pub fn router(state: AppState) -> Router {
    let mcp_state = state.clone();
    let mcp = StreamableHttpService::new(
        move || Ok(StudioMcp::new(mcp_state.clone())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .disable_allowed_hosts(),
    );
    Router::new()
        .route("/api/v1/logs/{game}", post(ingest).layer(DefaultBodyLimit::max(MAX_LOG_BYTES)))
        .route("/api/v1/matches", get(list))
        .route("/api/v1/matches/{game}/{id}", get(get_match))
        .route("/api/v1/matches/{game}/{id}/coaching", post(save_coaching))
        .route("/api/v1/matches/{game}/{id}/frame", get(match_frame))
        .route("/api/v1/matches/{game}/{id}/pins", post(add_pin))
        .route("/api/v1/matches/{game}/{id}/pins/{pin}", delete(remove_pin))
        .route("/api/v1/matches/{game}/{id}/media", post(attach_media))
        .route("/api/v1/matches/{game}/{id}/analysis", get(analysis::status).post(analysis::start))
        .route("/api/v1/agent", get(analysis::get_agent).put(analysis::put_agent).delete(analysis::delete_agent))
        .route("/api/v1/preferences", get(get_preferences).put(put_preferences))
        .route("/api/v1/record-baselines", get(get_record_baselines))
        .route("/api/v1/record-baselines/{scope}", put(put_record_baseline).delete(delete_record_baseline))
        .route("/api/v1/storage", get(storage))
        .route("/api/v1/storage/global", get(global_storage).put(set_global_storage))
        .route("/api/v1/storage/{game}", put(set_storage))
        .route("/api/v1/media/receptions", get(receptions))
        .route("/api/v1/media/processing", get(processing))
        .route("/api/v1/media/{sha256}/thumbnails/{file}", get(thumbnail))
        .route("/api/v1/media", post(begin_media))
        .route(
            "/api/v1/media/{sha256}",
            get(media_status).patch(append_media).layer(DefaultBodyLimit::max(MAX_MEDIA_CHUNK_BYTES)),
        )
        .route(MEDIA_CONTENT_ROUTE, get(media_content))
        .route_service("/mcp", mcp)
        .merge(auth::routes())
        .fallback(ui::serve)
        .layer(middleware::from_fn_with_state(state.clone(), auth::authenticate))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state)
}

async fn ingest(
    State(state): State<AppState>,
    Path(game): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Ingested>, ApiError> {
    let game = game.parse()?;
    Ok(Json(state.ingest(game, unpack_log(&headers, body).await?).await?))
}

/// The log as the game wrote it: the body, or its gunzip when the agent sent `Content-Encoding: gzip`. The unpacked
/// log is what the store hashes and keeps, so the same log has one hash however it travelled.
async fn unpack_log(headers: &HeaderMap, body: Bytes) -> Result<Bytes, ApiError> {
    let encoding = headers.get(header::CONTENT_ENCODING).map(HeaderValue::to_str).transpose();
    match encoding.map(|e| e.map(str::trim)) {
        Ok(None | Some("identity")) => Ok(body),
        Ok(Some("gzip")) => tokio::task::spawn_blocking(move || {
            let mut log = Vec::new();
            let limit = studio::MAX_UNPACKED_LOG_BYTES as u64;
            flate2::read::GzDecoder::new(&body[..])
                .take(limit + 1)
                .read_to_end(&mut log)
                .map_err(|_| ApiError::BadRequest("the log is not valid gzip".to_owned()))?;
            if log.len() as u64 > limit {
                return Err(ApiError::TooLarge("the log is larger than 256 MiB once unpacked"));
            }
            Ok(Bytes::from(log))
        })
        .await
        .map_err(|_| ApiError::Worker)?,
        _ => Err(ApiError::BadRequest("Content-Encoding must be gzip or identity".to_owned())),
    }
}

#[derive(Deserialize)]
struct ListQuery {
    game: Option<String>,
    limit: Option<i64>,
}

async fn list(State(state): State<AppState>, Query(q): Query<ListQuery>) -> Result<Json<Vec<MatchSummary>>, ApiError> {
    let game = q.game.as_deref().map(str::parse).transpose()?;
    Ok(Json(state.list(game, Limit::clamped(q.limit)).await?))
}

async fn get_match(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
) -> Result<Json<StoredMatch>, ApiError> {
    Ok(Json(state.get(game.parse()?, id).await?))
}

#[derive(Deserialize)]
struct FrameQuery {
    /// Match seconds.
    t: f64,
}

/// The whole screen of the recording at match second `t`, as the player saw it.
async fn match_frame(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
    Query(q): Query<FrameQuery>,
) -> Result<Response, ApiError> {
    if !q.t.is_finite() || q.t < 0.0 {
        return Err(ApiError::Invalid("t must be a match time in seconds, 0 or more".to_owned()));
    }
    let jpeg = screen_frame(&state, game.parse()?, &id, q.t)
        .await?
        .ok_or(ApiError::Missing("no recording covers that second of the match"))?;
    let headers = [
        (header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg")),
        (header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=86400")),
    ];
    Ok((headers, jpeg).into_response())
}

async fn save_coaching(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
    Json(coaching): Json<Coaching>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(json!({ "id": state.save_coaching(game.parse()?, id, coaching).await? })))
}

#[derive(Deserialize)]
struct PinRequest {
    span: Option<Span>,
}

async fn add_pin(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
    Json(req): Json<PinRequest>,
) -> Result<(StatusCode, Json<Pin>), ApiError> {
    let game: Game = game.parse()?;
    let pin = state.with_store(move |s| s.add_pin(game, &id, req.span)).await?;
    Ok((StatusCode::CREATED, Json(pin)))
}

async fn remove_pin(
    State(state): State<AppState>,
    Path((game, id, pin)): Path<(String, String, i64)>,
) -> Result<StatusCode, ApiError> {
    let game: Game = game.parse()?;
    state.with_store(move |s| s.remove_pin(game, &id, PinId(pin))).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn storage(State(state): State<AppState>) -> Result<Json<Vec<StorageReport>>, ApiError> {
    let reports = state.with_store(|s| s.storage_reports()).await?;
    Ok(Json(reports))
}

/// Wakes the worker, so the new policy applies at once.
async fn set_storage(
    State(state): State<AppState>,
    Path(game): Path<String>,
    Json(policy): Json<RetentionPolicy>,
) -> Result<Json<StorageReport>, ApiError> {
    let game: Game = game.parse()?;
    let report = state
        .with_store(move |s| {
            s.set_retention_policy(game, &policy)?;
            s.storage_report(game)
        })
        .await?;
    state.media_ready.notify_one();
    Ok(Json(report))
}

async fn global_storage(State(state): State<AppState>) -> Result<Json<GlobalStorageReport>, ApiError> {
    Ok(Json(state.with_store(|s| s.global_storage_report()).await?))
}

/// Wakes the worker, so the new quota applies at once.
async fn set_global_storage(
    State(state): State<AppState>,
    Json(policy): Json<GlobalStoragePolicy>,
) -> Result<Json<GlobalStorageReport>, ApiError> {
    let report = state
        .with_store(move |s| {
            s.set_global_storage_policy(&policy)?;
            s.global_storage_report()
        })
        .await?;
    state.media_ready.notify_one();
    Ok(Json(report))
}

/// Content-addressed, so a browser may keep it.
async fn thumbnail(
    State(state): State<AppState>,
    Path((media, file)): Path<(String, String)>,
    request: Request,
) -> Result<Response, ApiError> {
    let (media, file): (Sha256Hex, Sha256Hex) = (media.parse()?, file.parse()?);
    let path = state
        .with_store(move |s| s.thumbnail_file(&media, &file))
        .await?
        .ok_or(ApiError::Missing("no such thumbnail"))?;
    let mut response = match ServeFile::new(path).oneshot(request).await {
        Ok(response) => response.map(Body::new),
        Err(never) => match never {},
    };
    if response.status().is_success() {
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=31536000, immutable"));
    }
    Ok(response)
}

async fn get_preferences(State(state): State<AppState>) -> Result<Json<Preferences>, ApiError> {
    Ok(Json(state.preferences().await?))
}

async fn put_preferences(
    State(state): State<AppState>,
    Json(preferences): Json<Preferences>,
) -> Result<Json<Preferences>, ApiError> {
    let stored = preferences.clone();
    state.with_store(move |s| s.set_preferences(&stored)).await?;
    Ok(Json(preferences))
}

async fn get_record_baselines(
    State(state): State<AppState>,
) -> Result<Json<BTreeMap<String, RecordBaseline>>, ApiError> {
    let baselines = state.with_store(|s| s.record_baselines()).await?;
    Ok(Json(baselines.into_iter().map(|(scope, baseline)| (scope.to_string(), baseline)).collect()))
}

async fn put_record_baseline(
    State(state): State<AppState>,
    Path(scope): Path<String>,
    Json(baseline): Json<RecordBaseline>,
) -> Result<Json<RecordBaseline>, ApiError> {
    let scope: BaselineScope = scope.parse()?;
    let stored = baseline.clone();
    state.with_store(move |s| s.set_record_baseline(scope, &baseline)).await?;
    Ok(Json(stored))
}

async fn delete_record_baseline(
    State(state): State<AppState>,
    Path(scope): Path<String>,
) -> Result<StatusCode, ApiError> {
    let scope: BaselineScope = scope.parse()?;
    state.with_store(move |s| s.remove_record_baseline(scope)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The device token that announced an upload names it on the media page.
fn sent_by(status: MediaStatus, store: &mut Store, from: Option<DeviceId>) -> store::Result<MediaStatus> {
    if let Some(device) = from {
        store.note_sender(&status.sha256, device)?;
    }
    Ok(status)
}

fn device_of(caller: Option<Extension<Caller>>) -> Option<DeviceId> {
    match caller {
        Some(Extension(Caller::Device { device, .. })) => Some(device),
        _ => None,
    }
}

async fn receptions(State(state): State<AppState>) -> Result<Json<Vec<Reception>>, ApiError> {
    Ok(Json(state.with_store(|s| s.receptions()).await?))
}

async fn processing(State(state): State<AppState>) -> Result<Json<Processing>, ApiError> {
    let queue = state.with_store(|s| s.processing_queue()).await?;
    Ok(Json(state.worker.processing(queue)))
}

async fn begin_media(
    State(state): State<AppState>,
    caller: Option<Extension<Caller>>,
    Json(req): Json<MediaRequest>,
) -> Result<Json<MediaStatus>, ApiError> {
    Ok(Json(state.begin_media(req, device_of(caller)).await?))
}

#[derive(Deserialize)]
struct AttachRequest {
    kind: MediaKind,
    sha256: Sha256Hex,
    size: u64,
    #[serde(default)]
    match_start_offset_s: Option<f64>,
    #[serde(default)]
    replace: bool,
}

async fn attach_media(
    State(state): State<AppState>,
    caller: Option<Extension<Caller>>,
    Path((game, id)): Path<(String, String)>,
    Json(req): Json<AttachRequest>,
) -> Result<Json<MediaStatus>, ApiError> {
    let from = device_of(caller);
    let media = MediaRequest {
        game: game.parse()?,
        match_id: id,
        kind: req.kind,
        sha256: req.sha256,
        size: req.size,
        match_start_offset_s: req.match_start_offset_s,
    };
    let on_existing = if req.replace { OnExisting::Replace } else { OnExisting::Refuse };
    Ok(Json(state.with_store(move |s| sent_by(s.attach_media(&media, on_existing)?, s, from)).await?))
}

async fn media_status(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> Result<Json<MediaStatus>, ApiError> {
    Ok(Json(state.media_status(sha256.parse()?).await?))
}

async fn append_media(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
    headers: HeaderMap,
    chunk: Bytes,
) -> Result<Json<MediaStatus>, ApiError> {
    let offset = headers
        .get(UPLOAD_OFFSET)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or_else(|| ApiError::BadRequest(format!("missing or invalid `{UPLOAD_OFFSET}` header")))?;
    let status = state.append_media(sha256.parse()?, offset, chunk).await?;
    if status.complete {
        state.media_ready.notify_one();
    }
    Ok(Json(status))
}

#[derive(Deserialize)]
pub(crate) struct TokenQuery {
    pub(crate) token: Option<String>,
}

/// The one route that also takes the token as `?token=`, since a `<video src>` cannot send a header.
pub(crate) fn is_media_content(path: &str) -> bool {
    path.strip_prefix(MEDIA_CONTENT_PREFIX)
        .and_then(|rest| rest.strip_suffix(MEDIA_CONTENT_SUFFIX))
        .is_some_and(|sha| sha.parse::<Sha256Hex>().is_ok())
}

/// Streams the file a media serves now, with `Range` support.
async fn media_content(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
    request: Request,
) -> Result<Response, ApiError> {
    let sha256: Sha256Hex = sha256.parse()?;
    let file =
        state.with_store(move |s| s.media_file(&sha256)).await?.ok_or(ApiError::Store(store::Error::UnknownMedia))?;
    let content_type = sniff_video(file.clone()).await;
    let mut response = match ServeFile::new(file).oneshot(request).await {
        Ok(response) => response.map(Body::new),
        Err(never) => match never {},
    };
    if response.status().is_success() {
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    }
    Ok(response)
}

/// Content addresses carry no extension, so the container is read from the first bytes.
async fn sniff_video(file: PathBuf) -> &'static str {
    let head = tokio::task::spawn_blocking(move || {
        let mut head = [0u8; 8];
        std::fs::File::open(file).and_then(|mut f| f.read_exact(&mut head)).map(|()| head)
    })
    .await;
    match head {
        Ok(Ok(head)) if head[4..8] == *b"ftyp" => "video/mp4",
        Ok(Ok(head)) if head[..4] == [0x1a, 0x45, 0xdf, 0xa3] => "video/x-matroska",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::Limit;

    #[test]
    fn limit_defaults_and_clamps() {
        let got: Vec<u32> = [None, Some(-3), Some(0), Some(1), Some(500), Some(501), Some(i64::MAX)]
            .into_iter()
            .map(|n| Limit::clamped(n).0)
            .collect();
        assert_eq!(got, [50, 1, 1, 1, 500, 500, 500]);
    }
}
