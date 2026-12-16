use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Base URL of a Replay Studio server: `http` or `https`, a host, an optional port and path, no query, no
/// credentials, no trailing slash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(try_from = "String", into = "String")]
#[ts(export, type = "string")]
pub struct ServerUrl(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a server address, write it like http://homeserver:17420")]
pub struct BadServerUrl(String);

impl ServerUrl {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ServerUrl {
    type Error = BadServerUrl;

    fn try_from(raw: String) -> Result<Self, BadServerUrl> {
        let url = raw.trim().trim_end_matches('/');
        let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://"));
        let host = rest.map(|rest| rest.split('/').next().unwrap_or_default());
        let valid = rest.is_some_and(|rest| !rest.contains(['?', '#', ' ']))
            && host.is_some_and(|host| !host.is_empty() && !host.contains('@') && !host.starts_with(':'));
        if valid { Ok(Self(url.to_owned())) } else { Err(BadServerUrl(raw)) }
    }
}

impl std::str::FromStr for ServerUrl {
    type Err = BadServerUrl;

    fn from_str(s: &str) -> Result<Self, BadServerUrl> {
        Self::try_from(s.to_owned())
    }
}

impl From<ServerUrl> for String {
    fn from(url: ServerUrl) -> Self {
        url.0
    }
}

impl fmt::Display for ServerUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where the matches live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Mode {
    /// The server runs in this app, on this PC. A struct variant, since serde ignores the fields of a unit
    /// variant and would accept a stray `url`.
    AllInOne {},
    /// The matches go to a Replay Studio server elsewhere, usually a home server. Its token is in the OS
    /// credential store, never here.
    Remote { url: ServerUrl },
}

/// Everything the desktop app remembers, in one file in the OS config folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct Settings {
    pub mode: Mode,
    /// Where NVIDIA App saves its recordings.
    pub gallery: PathBuf,
    pub player_log: PathBuf,
    pub launch_at_login: bool,
    /// Off: matches are still uploaded, without video.
    pub recording: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{path} is not valid settings: {source}")]
    Invalid { path: PathBuf, source: serde_json::Error },
}

impl Settings {
    /// `None` on first run, when the file does not exist yet.
    pub fn load(path: &Path) -> Result<Option<Self>, SettingsError> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(SettingsError::Io { path: path.to_owned(), source }),
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|source| SettingsError::Invalid { path: path.to_owned(), source })
    }

    /// Writes a temporary file next to `path`, then renames it over, so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> Result<(), SettingsError> {
        let io_error = |source| SettingsError::Io { path: path.to_owned(), source };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io_error)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|e| io_error(io::Error::other(e)))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(io_error)?;
        std::fs::rename(&tmp, path).map_err(io_error)
    }
}
