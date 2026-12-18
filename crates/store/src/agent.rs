use std::fmt;

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

use crate::{Result, Store};

/// The agent the server sends analysis requests to, as stored. The token is only ever read back by the
/// server itself, to send it to `url`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    /// Base of an OpenAI-compatible API.
    pub url: String,
    pub model: String,
    pub token: Option<String>,
}

impl fmt::Debug for Agent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Agent")
            .field("url", &self.url)
            .field("model", &self.model)
            .field("token", &self.token.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

impl Store {
    pub fn agent(&self) -> Result<Option<Agent>> {
        let json: Option<String> =
            self.db.query_row("SELECT value FROM preferences WHERE key = 'agent'", [], |r| r.get(0)).optional()?;
        Ok(json.map(|json| serde_json::from_str(&json)).transpose()?)
    }

    pub fn set_agent(&mut self, agent: &Agent) -> Result<()> {
        self.db.execute(
            "INSERT INTO preferences (key, value) VALUES ('agent', ?1)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [serde_json::to_string(agent)?],
        )?;
        Ok(())
    }

    /// Does nothing when no agent is set.
    pub fn clear_agent(&mut self) -> Result<()> {
        self.db.execute("DELETE FROM preferences WHERE key = 'agent'", [])?;
        Ok(())
    }
}
