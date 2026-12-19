use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The review model that analyses matches when the player asks from the web UI, as `GET /api/v1/agent` shows
/// it. The token is write-only: only `token_set` says one is stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentConfig {
    /// Base of an OpenAI-compatible API that accepts images, like `https://api.openai.com/v1`.
    pub url: String,
    pub model: String,
    pub token_set: bool,
}

/// Body of `PUT /api/v1/agent`. No derived `Debug`, so the token cannot end up in a log line.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentConfigUpdate {
    pub url: String,
    pub model: String,
    /// Replaces the stored token. Absent keeps it, empty removes it.
    #[serde(default)]
    #[ts(optional)]
    pub token: Option<String>,
}

impl fmt::Debug for AgentConfigUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AgentConfigUpdate")
            .field("url", &self.url)
            .field("model", &self.model)
            .field("token", &self.token.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

/// What a review cost, as the model's `usage` reports it, summed over the calls of one analysis. A model
/// that reports none counts as 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
}

impl TokenUsage {
    #[must_use]
    pub fn plus(self, other: TokenUsage) -> TokenUsage {
        TokenUsage {
            prompt_tokens: self.prompt_tokens.saturating_add(other.prompt_tokens),
            completion_tokens: self.completion_tokens.saturating_add(other.completion_tokens),
        }
    }
}

/// Where the analysis the player asked for stands, for one match. It lives in server memory, so a restart
/// forgets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum AnalysisStatus {
    /// Nothing asked since the server started.
    Idle,
    Running {
        /// Unix seconds.
        started_at: i64,
    },
    Done {
        /// Unix seconds.
        finished_at: i64,
        usage: TokenUsage,
    },
    Failed {
        /// Unix seconds.
        finished_at: i64,
        reason: String,
        /// Spent before it failed.
        usage: TokenUsage,
    },
}
