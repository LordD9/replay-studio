use std::sync::{Arc, Mutex, PoisonError};

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::Deserialize;
use serde_json::json;
use store::{Ingested, Store, StoredMatch};
use studio::{Game, MatchSummary, UnknownGame};
use subtle::ConstantTimeEq;

use crate::mcp::StudioMcp;

const MAX_LOG_BYTES: usize = 64 * 1024 * 1024;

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
    NotFound { game: Game, id: String },
    Unauthorized,
    Store(store::Error),
    Worker,
}

impl ApiError {
    pub(crate) fn message(&self) -> String {
        match self {
            ApiError::UnknownGame(e) => e.to_string(),
            ApiError::NotFound { game, id } => format!("no {game} match `{id}`"),
            ApiError::Unauthorized => "missing or wrong bearer token".to_owned(),
            ApiError::Store(_) | ApiError::Worker => "storage error".to_owned(),
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            ApiError::UnknownGame(_) => StatusCode::BAD_REQUEST,
            ApiError::NotFound { .. } => StatusCode::NOT_FOUND,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::Store(_) | ApiError::Worker => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl From<UnknownGame> for ApiError {
    fn from(e: UnknownGame) -> Self {
        ApiError::UnknownGame(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if let ApiError::Store(e) = &self {
            eprintln!("store error: {e}");
        }
        let mut response = (self.status(), Json(json!({ "error": self.message() }))).into_response();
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
}

impl AppState {
    pub fn new(store: Store, token: Option<String>) -> Self {
        Self { store: Arc::new(Mutex::new(store)), token: token.map(Arc::from) }
    }

    async fn with_store<T: Send + 'static>(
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
        .route_service("/mcp", mcp)
        .layer(middleware::from_fn_with_state(state.clone(), require_token))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state)
}

async fn require_token(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(expected) = &state.token else {
        return next.run(request).await;
    };
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default();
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
