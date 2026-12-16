use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use store::{MediaKind, MediaRequest, Sha256Hex};
use studio::Game;

use crate::client::{Append, Client, ClientError};
use crate::game_watch::GameWatch;

const CHUNK_BYTES: u64 = 8 * 1024 * 1024;
/// A file that keeps failing its checksum is likely changing on disk. Stop rather than loop.
const MAX_CORRUPT_RETRIES: u32 = 2;

/// A recording waiting for upload. Lives as one JSON file in the queue directory until the server has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub game: Game,
    pub match_id: String,
    pub kind: MediaKind,
    pub file: PathBuf,
    pub sha256: Sha256Hex,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadOutcome {
    /// Every job reached the server and its local file is deleted.
    Drained,
    /// A game started. Jobs stay queued and resume from the server's offset next time.
    PausedForGame,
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

    /// Hashes the recording and queues it. Queuing the same file twice keeps one job.
    pub fn push(&self, game: Game, match_id: &str, kind: MediaKind, file: &Path) -> Result<Job, QueueError> {
        let (sha256, size) = hash_file(file)?;
        let job = Job { game, match_id: match_id.to_owned(), kind, file: file.to_owned(), sha256, size };
        let path = self.job_path(&job.sha256);
        let tmp = path.with_extension("tmp");
        let mut f = File::create(&tmp)?;
        f.write_all(&serde_json::to_vec(&job)?)?;
        f.sync_all()?;
        fs::rename(tmp, path)?;
        Ok(job)
    }

    /// Oldest first, by the time the job was queued.
    pub fn jobs(&self) -> Result<Vec<Job>, QueueError> {
        let mut entries: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                entries.push((fs::metadata(&path)?.modified()?, path));
            }
        }
        entries.sort();
        entries.into_iter().map(|(_, p)| Ok(serde_json::from_slice(&fs::read(p)?)?)).collect()
    }

    /// Uploads every job, oldest first, unless a game is running. Checks the game between chunks.
    pub async fn upload_all(&self, client: &Client, watch: &mut impl GameWatch) -> Result<UploadOutcome, QueueError> {
        for job in self.jobs()? {
            if watch.game_running() {
                return Ok(UploadOutcome::PausedForGame);
            }
            if !self.upload(client, watch, &job).await? {
                return Ok(UploadOutcome::PausedForGame);
            }
            fs::remove_file(self.job_path(&job.sha256))?;
            match fs::remove_file(&job.file) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        Ok(UploadOutcome::Drained)
    }

    /// `true` once the server holds the whole file, `false` when paused for a game.
    async fn upload(&self, client: &Client, watch: &mut impl GameWatch, job: &Job) -> Result<bool, QueueError> {
        let request = MediaRequest {
            game: job.game,
            match_id: job.match_id.clone(),
            kind: job.kind,
            sha256: job.sha256.clone(),
            size: job.size,
        };
        let mut remote = client.begin(&request).await?;
        let mut corrupt = 0;
        let mut file = File::open(&job.file)?;
        while !remote.complete {
            if watch.game_running() {
                return Ok(false);
            }
            let len = CHUNK_BYTES.min(job.size - remote.offset);
            let mut chunk = vec![0; usize::try_from(len).unwrap_or(usize::MAX)];
            file.seek(SeekFrom::Start(remote.offset))?;
            file.read_exact(&mut chunk)?;
            match client.append(&job.sha256, remote.offset, chunk).await? {
                Append::Accepted(next) => remote = next,
                Append::ResumeAt(offset) => remote.offset = offset,
                Append::Corrupted if corrupt < MAX_CORRUPT_RETRIES => {
                    corrupt += 1;
                    remote.offset = 0;
                }
                Append::Corrupted => return Err(QueueError::Unstable(job.file.clone())),
            }
        }
        Ok(true)
    }

    fn job_path(&self, sha256: &Sha256Hex) -> PathBuf {
        self.dir.join(format!("{sha256}.json"))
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
