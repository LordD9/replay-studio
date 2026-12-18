//! Asks the agent the player configured to review a match. The Studio holds no model: it sends one
//! request to an OpenAI-compatible API, and the agent reads the match and saves its review over MCP.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use reqwest::Url;
use reqwest::redirect::Policy;
use serde_json::json;
use store::Agent;
use studio::{AgentConfig, AgentConfigUpdate, AnalysisStatus, Game};

use crate::api::{ApiError, AppState};
use crate::auth::{Caller, now_unix};

/// An agent may read the match, look up the knowledge and write the review before it answers.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/// Enough of the agent's answer to say why it refused, short enough for the UI.
const MAX_REASON_CHARS: usize = 400;
const PROMPT: &str = "Replay Studio asks for a coaching review of match {game}/{id}. Use the Replay Studio MCP tools: get_match for this match, get_knowledge for its matchup, then save_coaching with your review. Reply with one line once the review is saved.";

fn prompt(game: Game, id: &str) -> String {
    PROMPT.replace("{game}", game.as_str()).replace("{id}", id)
}

/// The analyses asked since the server started, newest status per match.
/// Held in memory, so a restart forgets a run in flight and the UI shows `Idle`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Analyses(Arc<Mutex<HashMap<(Game, String), AnalysisStatus>>>);

impl Analyses {
    fn all(&self) -> std::sync::MutexGuard<'_, HashMap<(Game, String), AnalysisStatus>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn status(&self, game: Game, id: &str) -> AnalysisStatus {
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

/// Only a person in a browser may point the Studio at an agent or send it to work. A device token belongs
/// to an MCP agent, which must not redirect the stored agent token to another URL or loop the agent on
/// itself. A server with no account and no bootstrap token guards nothing and has no caller.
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
    let game: Game = game.parse()?;
    state.get(game, id.clone()).await?;
    let agent = state
        .with_store(|s| s.agent())
        .await?
        .ok_or(ApiError::Conflict("no analysis agent is configured, set one up on the AI assistant page"))?;
    let (status, started) = state.analyses().begin(game, &id);
    if started {
        let analyses = state.analyses().clone();
        tokio::spawn(async move {
            let status = match ask(&agent, game, &id).await {
                Ok(()) => AnalysisStatus::Done { finished_at: now_unix() },
                Err(reason) => {
                    tracing::warn!(%game, id, reason, "the agent did not analyse the match");
                    AnalysisStatus::Failed { finished_at: now_unix(), reason }
                }
            };
            analyses.end(game, id, status);
        });
    }
    Ok((StatusCode::ACCEPTED, Json(status)))
}

pub(crate) async fn status(
    State(state): State<AppState>,
    Path((game, id)): Path<(String, String)>,
) -> Result<Json<AnalysisStatus>, ApiError> {
    Ok(Json(state.analyses().status(game.parse()?, &id)))
}

/// Succeeds once the agent answers with a 2xx, which it does after it saved the review. The error says why
/// not, in a line for the UI.
async fn ask(agent: &Agent, game: Game, id: &str) -> Result<(), String> {
    let failed = |e: reqwest::Error| e.without_url().to_string().chars().take(MAX_REASON_CHARS).collect::<String>();
    let client =
        reqwest::Client::builder().timeout(REQUEST_TIMEOUT).redirect(Policy::none()).build().map_err(failed)?;
    let mut request = client.post(format!("{}/chat/completions", agent.url.trim_end_matches('/'))).json(&json!({
        "model": agent.model,
        "stream": false,
        "messages": [{ "role": "user", "content": prompt(game, id) }],
    }));
    if let Some(token) = &agent.token {
        request = request.bearer_auth(token);
    }
    let response = request.send().await.map_err(failed)?;
    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    let body = response.text().await.unwrap_or_default();
    Err(format!("HTTP {status}: {}", body.trim().chars().take(MAX_REASON_CHARS).collect::<String>()))
}
