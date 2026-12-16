use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Json;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::Deserialize;
use serde_json::json;
use store::{Ingested, InvalidSha256, MediaRequest, MediaStatus, Sha256Hex, Store, StoredMatch};
use studio::{Coaching, Game, MatchSummary, UnknownGame};
use subtle::ConstantTimeEq;
use tokio::sync::Notify;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::mcp::StudioMcp;
use crate::ui;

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
    Unauthorized,
    Store(store::Error),
    Worker,
}

impl ApiError {
    pub(crate) fn message(&self) -> String {
        match self {
            ApiError::UnknownGame(e) => e.to_string(),
            ApiError::BadRequest(m) => m.clone(),
            ApiError::NotFound { game, id } => format!("no {game} match `{id}`"),
            ApiError::Unauthorized => "missing or wrong bearer token".to_owned(),
            ApiError::Store(e) if self.status() != StatusCode::INTERNAL_SERVER_ERROR => e.to_string(),
            ApiError::Store(_) | ApiError::Worker => "storage error".to_owned(),
        }
    }

    pub(crate) fn status(&self) -> StatusCode {
        match self {
            ApiError::UnknownGame(_) | ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::NotFound { .. } => StatusCode::NOT_FOUND,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::Store(e) => match e {
                store::Error::UnknownGame(_) => StatusCode::BAD_REQUEST,
                store::Error::UnknownMedia | store::Error::UnknownMatch { .. } => StatusCode::NOT_FOUND,
                store::Error::InvalidCoaching(_) => StatusCode::UNPROCESSABLE_ENTITY,
                store::Error::MediaSizeConflict { .. } | store::Error::OffsetMismatch { .. } => StatusCode::CONFLICT,
                store::Error::MediaOverflow { .. } => StatusCode::PAYLOAD_TOO_LARGE,
                store::Error::ChecksumMismatch => StatusCode::UNPROCESSABLE_ENTITY,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            ApiError::Worker => StatusCode::INTERNAL_SERVER_ERROR,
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
        if let ApiError::Store(e) = &self
            && status == StatusCode::INTERNAL_SERVER_ERROR
        {
            eprintln!("store error: {e}");
        }
        let mut body = json!({ "error": self.message() });
        if let ApiError::Store(store::Error::OffsetMismatch { expected }) = &self {
            body["expected_offset"] = json!(expected);
        }
        let mut response = (status, Json(body)).into_response();
        if matches!(self, ApiError::Unauthorized) {
            response.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response
    }
}

#[derive(Clone)]
pub struct AppState {
    store: Arc<Mutex<Store>>,
    token: Option<Arc<str>>,
    media_ready: Arc<Notify>,
}

impl AppState {
    pub fn new(store: Store, token: Option<String>) -> Self {
        Self { store: Arc::new(Mutex::new(store)), token: token.map(Arc::from), media_ready: Arc::default() }
    }

    /// Woken when an upload completes, so the media worker picks it up.
    pub(crate) fn media_ready(&self) -> &Notify {
        &self.media_ready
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

    async fn begin_media(&self, req: MediaRequest) -> Result<MediaStatus, ApiError> {
        self.with_store(move |s| s.begin_media(&req)).await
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
        .route("/api/v1/media", post(begin_media))
        .route(
            "/api/v1/media/{sha256}",
            get(media_status).patch(append_media).layer(DefaultBodyLimit::max(MAX_MEDIA_CHUNK_BYTES)),
        )
        .route(MEDIA_CONTENT_ROUTE, get(media_content))
        .route_service("/mcp", mcp)
        .fallback(ui::serve)
        .layer(middleware::from_fn_with_state(state.clone(), require_token))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state)
}

async fn require_token(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(expected) = state.token.as_ref().filter(|_| ui::is_guarded(request.uri().path())) else {
        return next.run(request).await;
    };
    let from_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::to_owned);
    let from_query = || {
        is_media_content(request.uri().path())
            .then(|| Query::<TokenQuery>::try_from_uri(request.uri()).ok())
            .flatten()
            .and_then(|Query(q)| q.token)
    };
    let presented = from_header.or_else(from_query).unwrap_or_default();
    if bool::from(presented.as_bytes().ct_eq(expected.as_bytes())) {
        next.run(request).await
    } else {
        ApiError::Unauthorized.into_response()
    }
}

async fn ingest(
    State(state): State<AppState>,
    Path(game): Path<String>,
    body: Bytes,
) -> Result<Json<Ingested>, ApiError> {
    Ok(Json(state.ingest(game.parse()?, body).await?))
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

async fn save_coaching(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
    Json(coaching): Json<Coaching>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(json!({ "id": state.save_coaching(game.parse()?, id, coaching).await? })))
}

async fn begin_media(
    State(state): State<AppState>,
    Json(req): Json<MediaRequest>,
) -> Result<Json<MediaStatus>, ApiError> {
    Ok(Json(state.begin_media(req).await?))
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
struct TokenQuery {
    token: Option<String>,
}

/// The one route that also takes the token as `?token=`, since a `<video src>` cannot send a header.
fn is_media_content(path: &str) -> bool {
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
