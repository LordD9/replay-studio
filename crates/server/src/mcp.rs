use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

use crate::api::{ApiError, AppState, Limit};

const INSTRUCTIONS: &str = "Match history of a competitive game player, read only. \
Call list_matches to see recent matches, then get_match for one match in depth.";

#[derive(Clone)]
pub(crate) struct StudioMcp {
    state: AppState,
    tool_router: ToolRouter<Self>,
}

impl StudioMcp {
    pub(crate) fn new(state: AppState) -> Self {
        Self { state, tool_router: Self::tool_router() }
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListMatchesParams {
    /// Game id to filter on, for example `dow4`. Omit it to list matches of every game.
    game: Option<String>,
    /// How many matches to return, from 1 to 500. Defaults to 50.
    limit: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetMatchParams {
    /// Game id of the match, for example `dow4`.
    game: String,
    /// Match id, as returned in the `id` field of list_matches.
    id: String,
}

#[tool_router]
impl StudioMcp {
    #[tool(description = "List the player's recent matches, newest first. Each entry is a summary: game, id, \
        start time, duration in seconds, outcome (win, loss or incomplete), mode, map, the players with their \
        team and faction, and markers, which are the fights worth a closer look with their start and end in \
        game seconds. Use it to find a match to coach, or to spot trends across matches. \
        Returns a JSON array.")]
    async fn list_matches(&self, Parameters(p): Parameters<ListMatchesParams>) -> Result<CallToolResult, ErrorData> {
        let listed = async {
            let game = p.game.as_deref().map(str::parse).transpose()?;
            self.state.list(game, Limit::clamped(p.limit)).await
        };
        reply(listed.await)
    }

    #[tool(description = "Get one match in full: the same summary as list_matches under `summary`, and under \
        `detail` the game's own analysis, such as the event timeline, resource curves, detected fights and KPIs. \
        Use the game and id from list_matches. Returns a JSON object.")]
    async fn get_match(&self, Parameters(p): Parameters<GetMatchParams>) -> Result<CallToolResult, ErrorData> {
        let found = async { self.state.get(p.game.parse()?, p.id).await };
        reply(found.await)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for StudioMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(INSTRUCTIONS)
    }
}

/// A caller mistake is a tool error the model can read and correct. A storage failure is a protocol error.
fn reply<T: Serialize>(result: Result<T, ApiError>) -> Result<CallToolResult, ErrorData> {
    match result {
        Ok(value) => {
            let json = serde_json::to_string(&value).map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
            Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
        }
        Err(e @ (ApiError::UnknownGame(_) | ApiError::NotFound { .. })) => {
            Ok(CallToolResult::error(vec![ContentBlock::text(e.message())]))
        }
        Err(e) => Err(ErrorData::internal_error(e.message(), None)),
    }
}
