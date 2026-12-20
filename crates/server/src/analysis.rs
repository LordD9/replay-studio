//! Reviews a match with the model the player configured. The Studio holds no model: the server builds the
//! dossier and calls an OpenAI-compatible API itself, see `review`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use reqwest::Url;
use store::Agent;
use studio::{AgentConfig, AgentConfigUpdate, AnalysisStatus, Game};

use crate::api::{ApiError, AppState};
use crate::auth::{Caller, now_unix};
use crate::review::{Reviewed, review};

const NO_REVIEW_MODEL: &str = "no review model is configured: the player sets one in the Studio settings";

/// The analyses asked since the server started, newest status per match.
/// Held in memory, so a restart forgets a run in flight and the UI shows `Idle`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Analyses(Arc<Mutex<HashMap<(Game, String), AnalysisStatus>>>);

impl Analyses {
    fn all(&self) -> std::sync::MutexGuard<'_, HashMap<(Game, String), AnalysisStatus>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn status(&self, game: Game, id: &str) -> AnalysisStatus {
        self.all().get(&(game, id.to_owned())).cloned().unwrap_or(AnalysisStatus::Idle)
    }

    /// Marks the match as running unless it already is. The flag says this call started it.
    fn begin(&self, game: Game, id: &str) -> (AnalysisStatus, bool) {
        let mut all = self.all();
        let key = (game, id.to_owned());
        if let Some(running @ AnalysisStatus::Running { .. }) = all.get(&key) {
            return (running.clone(), false);
        }
        let running = AnalysisStatus::Running { started_at: now_unix() };
        all.insert(key, running.clone());
        (running, true)
    }

    fn end(&self, game: Game, id: String, status: AnalysisStatus) {
        self.all().insert((game, id), status);
    }
}

/// Only a person in a browser may set the review model or start a review over HTTP. A device token belongs
/// to an MCP agent, which must not redirect the stored model token to another URL. MCP starts a review
/// itself, since the review model has no tools and cannot loop back. A server with no account and no
/// bootstrap token guards nothing and has no caller.
fn require_person(caller: &Option<Extension<Caller>>) -> Result<(), ApiError> {
    match caller {
        None | Some(Extension(Caller::Session { .. })) => Ok(()),
        Some(Extension(Caller::Device { .. } | Caller::Bootstrap)) => {
            Err(ApiError::Forbidden("only a person signed in to the web UI can do this"))
        }
    }
}

fn shown(agent: &Agent) -> AgentConfig {
    AgentConfig { url: agent.url.clone(), model: agent.model.clone(), token_set: agent.token.is_some() }
}

/// The address without a trailing slash, once it is an `http` or `https` base with nothing after the path.
fn base_url(url: &str) -> Result<String, ApiError> {
    let invalid = || ApiError::Invalid("the agent address must be an http:// or https:// URL".to_owned());
    let url = url.trim().trim_end_matches('/');
    let parsed = Url::parse(url).map_err(|_| invalid())?;
    let web = matches!(parsed.scheme(), "http" | "https");
    if !web || parsed.host_str().is_none() || parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(invalid());
    }
    Ok(url.to_owned())
}

pub(crate) async fn get_agent(State(state): State<AppState>) -> Result<Json<Option<AgentConfig>>, ApiError> {
    Ok(Json(state.with_store(|s| s.agent()).await?.as_ref().map(shown)))
}

pub(crate) async fn put_agent(
    State(state): State<AppState>,
    caller: Option<Extension<Caller>>,
    Json(update): Json<AgentConfigUpdate>,
) -> Result<Json<AgentConfig>, ApiError> {
    require_person(&caller)?;
    let url = base_url(&update.url)?;
    let model = update.model.trim().to_owned();
    if model.is_empty() {
        return Err(ApiError::Invalid("the model must not be empty".to_owned()));
    }
    let replacement = update.token.map(|t| t.trim().to_owned());
    let agent = state
        .with_store(move |s| {
            let token = match replacement {
                None => s.agent()?.and_then(|a| a.token),
                Some(token) => Some(token).filter(|t| !t.is_empty()),
            };
            let agent = Agent { url, model, token };
            s.set_agent(&agent)?;
            Ok(agent)
        })
        .await?;
    Ok(Json(shown(&agent)))
}

pub(crate) async fn delete_agent(
    State(state): State<AppState>,
    caller: Option<Extension<Caller>>,
) -> Result<StatusCode, ApiError> {
    require_person(&caller)?;
    state.with_store(|s| s.clear_agent()).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn start(
    State(state): State<AppState>,
    caller: Option<Extension<Caller>>,
    Path((game, id)): Path<(String, String)>,
) -> Result<(StatusCode, Json<AnalysisStatus>), ApiError> {
    require_person(&caller)?;
    let status = begin_review(&state, game.parse()?, id).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

/// Starts the review of a match in the background and returns its running status. A review already running
/// is returned as is, not started twice. Both the HTTP route and the MCP tool call it, after their own
/// caller check.
pub(crate) async fn begin_review(state: &AppState, game: Game, id: String) -> Result<AnalysisStatus, ApiError> {
    state.get(game, id.clone()).await?;
    let agent = state.with_store(|s| s.agent()).await?.ok_or(ApiError::Conflict(NO_REVIEW_MODEL))?;
    let (status, started) = state.analyses().begin(game, &id);
    if started {
        let state = state.clone();
        tokio::spawn(async move {
            let Reviewed { usage, outcome } = review(&state, &agent, game, &id).await;
            let status = match outcome {
                Ok(()) => AnalysisStatus::Done { finished_at: now_unix(), usage },
                Err(reason) => {
                    tracing::warn!(%game, id, reason, "the review model did not review the match");
                    AnalysisStatus::Failed { finished_at: now_unix(), reason, usage }
                }
            };
            state.analyses().end(game, id, status);
        });
    }
    Ok(status)
}

pub(crate) async fn status(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
) -> Result<Json<AnalysisStatus>, ApiError> {
    Ok(Json(state.analyses().status(game.parse()?, &id)))
}
