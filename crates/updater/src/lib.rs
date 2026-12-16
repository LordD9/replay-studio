//! Replaces the running `replay-studio` with the newest GitHub release, once its zipsign signature checks
//! out against the release key.

use std::cmp::Ordering;
use std::convert::Infallible;
use std::fmt;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use self_update::backends::github;

pub use self_update::VerifyingKey;

/// Name of the binary inside every release archive, without `.exe`.
const BIN: &str = "replay-studio";
/// Per HTTP request, the archive download included.
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0:?} is not an owner/repo GitHub repository")]
    Repo(String),
    #[error("{0:?} is not a version: {1}")]
    Version(String, semver::Error),
    #[error("the GitHub repository has no release")]
    NoRelease,
    #[error(transparent)]
    Update(#[from] self_update::errors::Error),
}

/// The GitHub repository releases come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    owner: String,
    name: String,
}

impl Default for Repo {
    fn default() -> Self {
        Self { owner: "LordD9".to_owned(), name: "replay-studio".to_owned() }
    }
}

impl FromStr for Repo {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let valid = |part: &str| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        match s.split_once('/') {
            Some((owner, name)) if valid(owner) && valid(name) => {
                Ok(Self { owner: owner.to_owned(), name: name.to_owned() })
            }
            _ => Err(Error::Repo(s.to_owned())),
        }
    }
}

impl fmt::Display for Repo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// A release compared to the running version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Upgrade,
    Same,
    /// Never installed.
    Downgrade,
}

/// Compares semver versions, with or without a leading `v` as in tags.
pub fn compare(current: &str, release: &str) -> Result<Verdict, Error> {
    let parse =
        |v: &str| semver::Version::parse(v.trim_start_matches('v')).map_err(|e| Error::Version(v.to_owned(), e));
    Ok(match parse(release)?.cmp(&parse(current)?) {
        Ordering::Greater => Verdict::Upgrade,
        Ordering::Equal => Verdict::Same,
        Ordering::Less => Verdict::Downgrade,
    })
}

/// Checks the zipsign signature of a `.tar.gz` or `.zip` archive. The archive keeps the file name it was
/// signed under, since the signature covers it.
pub fn verify(archive: &Path, key: &VerifyingKey) -> Result<(), Error> {
    Ok(self_update::verify_signature(archive, std::slice::from_ref(key))?)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The newest release is this version or older.
    Kept { latest: String, verdict: Verdict },
    /// The binary on disk is now this version. The running process is still the old one.
    Installed { version: String },
}

#[derive(Debug, Clone)]
pub struct Updater {
    repo: Repo,
    current: String,
    key: VerifyingKey,
}

impl Updater {
    pub fn new(repo: Repo, current: &str, key: VerifyingKey) -> Self {
        Self { repo, current: current.to_owned(), key }
    }

    pub fn repo(&self) -> &Repo {
        &self.repo
    }

    /// Blocking. Installs the newest release of this platform if it is newer and correctly signed.
    /// A token in `GH_TOKEN` or `GITHUB_TOKEN` is used to read a private repository.
    pub fn check_and_install(&self) -> Result<Outcome, Error> {
        let update = github::Update::configure()
            .repo_owner(&self.repo.owner)
            .repo_name(&self.repo.name)
            .bin_name(BIN)
            .current_version(&self.current)
            .verifying_keys([self.key])
            .unattended()
            .show_download_progress(false)
            .timeout(TIMEOUT)
            .build()?;
        let latest = update.get_latest_release()?.latest().map(|r| r.version().to_owned()).ok_or(Error::NoRelease)?;
        match compare(&self.current, &latest)? {
            Verdict::Upgrade => {}
            verdict => return Ok(Outcome::Kept { latest, verdict }),
        }
        match update.update_extended()?.into_updated_release() {
            Some(release) => Ok(Outcome::Installed { version: release.version().to_owned() }),
            None => Ok(Outcome::Kept { latest, verdict: Verdict::Same }),
        }
    }
}

/// Replaces this process with the installed binary, same arguments. Returns only on failure.
pub fn restart() -> Result<Infallible, Error> {
    self_update::restart::restart().map_err(Error::from)
}
