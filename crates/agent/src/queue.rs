use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, Sha256Hex};
use studio::Game;
use tokio_util::sync::CancellationToken;

use crate::client::{Append, Client, ClientError};
use crate::game_watch::GameWatch;

const CHUNK_BYTES: u64 = 8 * 1024 * 1024;
/// A file that keeps failing its checksum is likely changing on disk. Stop rather than loop.
const MAX_CORRUPT_RETRIES: u32 = 2;

/// A recording waiting for upload. Lives as one JSON file in the queue directory until the server has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub game: Game,
    pub match_id: String,
    pub kind: MediaKind,
    pub file: PathBuf,
    pub sha256: Sha256Hex,
    pub size: u64,
    /// Video second at which match second 0 happens, from [`crate::VideoSpan`].
    #[serde(default)]
    pub match_start_offset_s: Option<f64>,
    #[serde(default)]
    pub origin: Origin,
}

/// Where a recording comes from, which decides how it reaches the server and what happens to its file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "snake_case")]
pub enum Origin {
    /// Recorded by the agent. The file is deleted once the server has it.
    #[default]
    Recorder,
    /// Chosen by the user for a match already on the server. The file stays where it is. Without `replace`,
    /// the server refuses it when the match has a video, and the job is dropped.
    Picked { replace: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadOutcome {
    /// Every job reached the server and its local file is deleted.
    Drained,
    /// A game started. Jobs stay queued and resume from the server's offset next time.
    PausedForGame,
    /// The stop token was cancelled. Jobs stay queued and resume from the server's offset next time.
    Stopped,
}

#[derive(Debug, thiserror::Error)]
pub enum QueueError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("{0} keeps failing its checksum, is it still being written?")]
    Unstable(PathBuf),
}

/// Durable FIFO of recordings to upload. Closing the agent at any point loses nothing.
#[derive(Debug)]
pub struct Queue {
    dir: PathBuf,
}

impl Queue {
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self { dir: dir.to_owned() })
    }

    /// Hashes the recording and queues it for the match. Queuing the same file twice for one match keeps one
    /// job, and one file may be queued for several matches.
    pub fn push(
        &self,
        game: Game,
        match_id: &str,
        file: &Path,
        match_start_offset_s: Option<f64>,
        origin: Origin,
    ) -> Result<Job, QueueError> {
        let (sha256, size) = hash_file(file)?;
        let job = Job {
            game,
            match_id: match_id.to_owned(),
            kind: MediaKind::Recording,
            file: file.to_owned(),
            sha256,
            size,
            match_start_offset_s,
            origin,
        };
        let path = self.job_path(&job);
        let tmp = path.with_extension("tmp");
        let mut f = File::create(&tmp)?;
        f.write_all(&serde_json::to_vec(&job)?)?;
        f.sync_all()?;
        fs::rename(tmp, path)?;
        Ok(job)
    }

    /// Oldest first, by the time the job was queued.
    pub fn jobs(&self) -> Result<Vec<Job>, QueueError> {
        Ok(self.entries()?.into_iter().map(|(_, job)| job).collect())
    }

    /// Each job with the file that holds it, oldest first.
    fn entries(&self) -> Result<Vec<(PathBuf, Job)>, QueueError> {
        let mut entries: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                entries.push((fs::metadata(&path)?.modified()?, path));
            }
        }
        entries.sort();
        entries.into_iter().map(|(_, p)| Ok((p.clone(), serde_json::from_slice(&fs::read(p)?)?))).collect()
    }

    /// Uploads every job, oldest first, unless a game is running. Checks the game between chunks. Cancelling
    /// `stop` drops the request in flight and returns at once: the server keeps what it acknowledged.
    pub async fn upload_all(
        &self,
        client: &Client,
        watch: &mut impl GameWatch,
        stop: &CancellationToken,
    ) -> Result<UploadOutcome, QueueError> {
        for (path, job) in self.entries()? {
            match self.upload(client, watch, stop, &job).await {
                Ok(UploadOutcome::Drained) => {}
                Ok(gave_way) => return Ok(gave_way),
                Err(QueueError::Client(ClientError::Rejected { status: StatusCode::CONFLICT, message }))
                    if job.origin != Origin::Recorder =>
                {
                    tracing::warn!(match_id = %job.match_id, file = %job.file.display(), "video not attached: {message}");
                    fs::remove_file(path)?;
                    continue;
                }
                Err(e) => return Err(e),
            }
            fs::remove_file(path)?;
            if job.origin == Origin::Recorder && !self.jobs()?.iter().any(|other| other.file == job.file) {
                match fs::remove_file(&job.file) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                    _ => {}
                }
            }
        }
        Ok(UploadOutcome::Drained)
    }

    /// `Drained` once the server holds the whole file.
    async fn upload(
        &self,
        client: &Client,
        watch: &mut impl GameWatch,
        stop: &CancellationToken,
        job: &Job,
    ) -> Result<UploadOutcome, QueueError> {
        if watch.game_running() {
            return Ok(UploadOutcome::PausedForGame);
        }
        let request = MediaRequest {
            game: job.game,
            match_id: job.match_id.clone(),
            kind: job.kind,
            sha256: job.sha256.clone(),
            size: job.size,
            match_start_offset_s: job.match_start_offset_s,
        };
        let begun = match job.origin {
            Origin::Recorder => stop.run_until_cancelled(client.begin(&request)).await,
            Origin::Picked { replace } => stop.run_until_cancelled(client.attach(&request, replace)).await,
        };
        let Some(begun) = begun else { return Ok(UploadOutcome::Stopped) };
        let mut remote = begun?;
        let mut corrupt = 0;
        let mut file = File::open(&job.file)?;
        while !remote.complete {
            if watch.game_running() {
                return Ok(UploadOutcome::PausedForGame);
            }
            let len = CHUNK_BYTES.min(job.size - remote.offset);
            let mut chunk = vec![0; usize::try_from(len).unwrap_or(usize::MAX)];
            file.seek(SeekFrom::Start(remote.offset))?;
            file.read_exact(&mut chunk)?;
            let appended = stop.run_until_cancelled(client.append(&job.sha256, remote.offset, chunk)).await;
            let Some(appended) = appended else { return Ok(UploadOutcome::Stopped) };
            match appended? {
                Append::Accepted(next) => remote = next,
                Append::ResumeAt(offset) => remote.offset = offset,
                Append::Corrupted if corrupt < MAX_CORRUPT_RETRIES => {
                    corrupt += 1;
                    remote.offset = 0;
                }
                Append::Corrupted => return Err(QueueError::Unstable(job.file.clone())),
            }
        }
        Ok(UploadOutcome::Drained)
    }

    fn job_path(&self, job: &Job) -> PathBuf {
        self.dir.join(format!("{}.json", Sha256Hex::of(format!("{}\n{}", job.sha256, job.match_id).as_bytes())))
    }
}

fn hash_file(path: &Path) -> Result<(Sha256Hex, u64), QueueError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    let mut size = 0;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        hasher.update(&buf[..n]);
    }
    let hex: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let sha256 = hex.parse().map_err(|e: store::InvalidSha256| io::Error::other(e.to_string()))?;
    Ok((sha256, size))
}
