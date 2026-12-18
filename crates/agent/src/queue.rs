use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, Sha256Hex};
use studio::Game;
use tokio_util::sync::CancellationToken;

use crate::client::{Append, Client, ClientError};
use crate::game_watch::GameWatch;
use crate::monitor::UploadMonitor;

const CHUNK_BYTES: u64 = 8 * 1024 * 1024;
/// A file that keeps failing its checksum is likely changing on disk. Stop rather than loop.
const MAX_CORRUPT_RETRIES: u32 = 2;
/// Present in the queue folder while the user paused the uploads, so a restart keeps them paused.
const PAUSED: &str = "paused";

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

impl Job {
    /// Names the job: one per file and match.
    pub fn id(&self) -> Sha256Hex {
        Sha256Hex::of(format!("{}\n{}", self.sha256, self.match_id).as_bytes())
    }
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
    /// The user paused the uploads. Jobs stay queued and resume from the server's offset once resumed.
    Paused,
    /// The stop token was cancelled. Jobs stay queued and resume from the server's offset next time.
    Stopped,
}

/// How the upload of one job ended.
enum JobEnd {
    Uploaded,
    /// The user removed the job while it uploaded. Its file stays.
    Removed,
    GaveWay(UploadOutcome),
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
    monitor: UploadMonitor,
}

impl Queue {
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self { dir: dir.to_owned(), monitor: UploadMonitor::default() })
    }

    /// Reports the progress of uploads to `monitor`, which the window reads.
    pub fn with_monitor(mut self, monitor: UploadMonitor) -> Self {
        self.monitor = monitor;
        self
    }

    pub fn monitor(&self) -> &UploadMonitor {
        &self.monitor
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
        let path = self.job_path(&job.id());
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

    /// Takes the job out of the queue. The video file stays on disk, whatever its origin. `false` when no
    /// job has this id.
    pub fn remove(&self, id: &Sha256Hex) -> io::Result<bool> {
        match fs::remove_file(self.job_path(id)) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub fn paused(&self) -> bool {
        self.dir.join(PAUSED).exists()
    }

    /// Pausing lets the chunk in flight finish. It lasts across restarts until resumed.
    pub fn set_paused(&self, paused: bool) -> io::Result<()> {
        let marker = self.dir.join(PAUSED);
        if paused {
            File::create(marker)?.sync_all()
        } else {
            match fs::remove_file(marker) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            }
        }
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

    /// Uploads every job, oldest first, unless a game is running or the user paused. Checks both between
    /// chunks. Cancelling `stop` drops the request in flight and returns at once: the server keeps what it
    /// acknowledged.
    pub async fn upload_all(
        &self,
        client: &Client,
        watch: &mut impl GameWatch,
        stop: &CancellationToken,
    ) -> Result<UploadOutcome, QueueError> {
        for (path, job) in self.entries()? {
            if !path.exists() {
                continue;
            }
            match self.upload(client, watch, stop, &path, &job).await {
                Ok(JobEnd::Uploaded) => {}
                Ok(JobEnd::Removed) => {
                    self.monitor.idle();
                    continue;
                }
                Ok(JobEnd::GaveWay(outcome)) => {
                    self.monitor.idle();
                    return Ok(outcome);
                }
                Err(QueueError::Client(ClientError::Rejected { status: StatusCode::CONFLICT, message }))
                    if job.origin != Origin::Recorder =>
                {
                    tracing::warn!(match_id = %job.match_id, file = %job.file.display(), "video not attached: {message}");
                    self.monitor.idle();
                    self.remove(&job.id())?;
                    continue;
                }
                Err(e) => {
                    self.monitor.failed(&job, e.to_string());
                    return Err(e);
                }
            }
            self.monitor.finished(&job);
            self.remove(&job.id())?;
            if job.origin == Origin::Recorder && !self.jobs()?.iter().any(|other| other.file == job.file) {
                match fs::remove_file(&job.file) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                    _ => {}
                }
            }
        }
        Ok(UploadOutcome::Drained)
    }

    /// The reason to stop between two chunks, if any.
    fn give_way(&self, watch: &mut impl GameWatch, path: &Path) -> Option<JobEnd> {
        if watch.game_running() {
            Some(JobEnd::GaveWay(UploadOutcome::PausedForGame))
        } else if self.paused() {
            Some(JobEnd::GaveWay(UploadOutcome::Paused))
        } else if !path.exists() {
            Some(JobEnd::Removed)
        } else {
            None
        }
    }

    async fn upload(
        &self,
        client: &Client,
        watch: &mut impl GameWatch,
        stop: &CancellationToken,
        path: &Path,
        job: &Job,
    ) -> Result<JobEnd, QueueError> {
        if let Some(end) = self.give_way(watch, path) {
            return Ok(end);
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
        let Some(begun) = begun else { return Ok(JobEnd::GaveWay(UploadOutcome::Stopped)) };
        let mut remote = begun?;
        self.monitor.sent(job, remote.offset, Instant::now());
        let mut corrupt = 0;
        let mut file = File::open(&job.file)?;
        while !remote.complete {
            if let Some(end) = self.give_way(watch, path) {
                return Ok(end);
            }
            let len = CHUNK_BYTES.min(job.size - remote.offset);
            let mut chunk = vec![0; usize::try_from(len).unwrap_or(usize::MAX)];
            file.seek(SeekFrom::Start(remote.offset))?;
            file.read_exact(&mut chunk)?;
            let appended = stop.run_until_cancelled(client.append(&job.sha256, remote.offset, chunk)).await;
            let Some(appended) = appended else { return Ok(JobEnd::GaveWay(UploadOutcome::Stopped)) };
            match appended? {
                Append::Accepted(next) => remote = next,
                Append::ResumeAt(offset) => remote.offset = offset,
                Append::Corrupted if corrupt < MAX_CORRUPT_RETRIES => {
                    corrupt += 1;
                    remote.offset = 0;
                }
                Append::Corrupted => return Err(QueueError::Unstable(job.file.clone())),
            }
            self.monitor.sent(job, remote.offset, Instant::now());
        }
        Ok(JobEnd::Uploaded)
    }

    fn job_path(&self, id: &Sha256Hex) -> PathBuf {
        self.dir.join(format!("{id}.json"))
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
