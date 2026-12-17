use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The language of the player's UI, and so of the coaching written for them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Language {
    #[default]
    En,
    Fr,
}

/// Settings of the whole server, shared by the web UI and the MCP agents.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preferences {
    pub language: Language,
}
