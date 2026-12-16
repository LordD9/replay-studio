use std::sync::Arc;

use serde::Serialize;
use ts_rs::TS;

/// Overrides the stored token, as for the CLI.
pub const ENV: &str = "REPLAY_STUDIO_TOKEN";
const SERVICE: &str = "Replay Studio";
const ACCOUNT: &str = "server token";

/// Where the server token comes from. The token itself never leaves Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TokenSource {
    Environment,
    CredentialStore,
    None,
}

#[derive(Debug, thiserror::Error)]
#[error("the OS credential store failed: {0}")]
pub struct TokenError(#[from] keyring::Error);

/// The bearer token of the server, kept in the OS credential store (Windows Credential Manager).
#[derive(Debug, Clone)]
pub struct Tokens {
    env: Option<String>,
    entry: Arc<keyring::Entry>,
}

impl Tokens {
    /// `env` is the value of [`ENV`], read once at start-up. An empty value counts as unset.
    pub fn new(env: Option<String>) -> Result<Self, TokenError> {
        Ok(Self { env: env.filter(|token| !token.is_empty()), entry: Arc::new(keyring::Entry::new(SERVICE, ACCOUNT)?) })
    }

    pub fn token(&self) -> Result<Option<String>, TokenError> {
        if let Some(token) = &self.env {
            return Ok(Some(token.clone()));
        }
        match self.entry.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn source(&self) -> Result<TokenSource, TokenError> {
        Ok(match (&self.env, self.token()?) {
            (Some(_), _) => TokenSource::Environment,
            (None, Some(_)) => TokenSource::CredentialStore,
            (None, None) => TokenSource::None,
        })
    }

    /// An empty token removes the stored one.
    pub fn save(&self, token: &str) -> Result<(), TokenError> {
        if !token.is_empty() {
            return Ok(self.entry.set_password(token)?);
        }
        match self.entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
