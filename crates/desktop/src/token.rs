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
pub enum TokenError {
    #[error("the OS credential store failed: {0}")]
    Store(#[from] keyring::Error),
    #[error("the OS credential store cannot be opened: {0}")]
    Unavailable(String),
    #[error("this PC uses the {ENV} environment variable, which overrides a stored token. Remove it, then restart")]
    Overridden,
}

/// The bearer token of the server, kept in the OS credential store (Windows Credential Manager).
#[derive(Debug, Clone)]
pub struct Tokens {
    env: Option<String>,
    /// The store can be missing, as in a container. The app then runs without a stored token.
    entry: Result<Arc<keyring::Entry>, String>,
}

impl Tokens {
    /// `env` is the value of [`ENV`], read once at start-up. An empty value counts as unset.
    pub fn new(env: Option<String>) -> Self {
        Self {
            env: env.filter(|token| !token.is_empty()),
            entry: keyring::Entry::new(SERVICE, ACCOUNT).map(Arc::new).map_err(|e| e.to_string()),
        }
    }

    fn entry(&self) -> Result<&keyring::Entry, TokenError> {
        self.entry.as_deref().map_err(|e| TokenError::Unavailable(e.clone()))
    }

    /// The token sent to the server: [`ENV`] when set, else the stored one.
    pub fn token(&self) -> Result<Option<String>, TokenError> {
        match &self.env {
            Some(token) => Ok(Some(token.clone())),
            None => self.stored(),
        }
    }

    /// [`ENV`] is set, so the stored token is never sent.
    pub fn overridden(&self) -> bool {
        self.env.is_some()
    }

    /// The token in the credential store, used or not.
    pub fn stored(&self) -> Result<Option<String>, TokenError> {
        match self.entry()?.get_password() {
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

    /// An empty token removes the stored one. A new token is refused while [`ENV`] is set, since it would
    /// never be sent.
    pub fn save(&self, token: &str) -> Result<(), TokenError> {
        let entry = self.entry()?;
        if !token.is_empty() {
            if self.env.is_some() {
                return Err(TokenError::Overridden);
            }
            return Ok(entry.set_password(token)?);
        }
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
