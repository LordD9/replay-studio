use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use flate2::Compression;
use flate2::write::GzEncoder;
use wow::{Cut, KeyCutter};

/// Bytes read from the log at a time.
const CHUNK_BYTES: usize = 1 << 20;
/// Bytes compared at the start of the log to tell a new file from a grown one.
const HEAD_BYTES: usize = 512;
const LOG_PREFIX: &str = "WoWCombatLog";

/// The log being followed: how far it was read, and its first bytes.
#[derive(Debug)]
struct Followed {
    path: PathBuf,
    offset: u64,
    head: Vec<u8>,
}

/// Follows the newest `WoWCombatLog*.txt` of the `Logs` folder and hands what the game appends to a `KeyCutter`, so a
/// log of a whole evening, gigabytes long, never sits in memory. A log that shrank, starts with other bytes, or is
/// replaced by a newer file in the folder is a new log: the key open in the old one is abandoned and reading starts
/// again at its first byte.
#[derive(Debug)]
pub(crate) struct KeyTail {
    source: PathBuf,
    followed: Option<Followed>,
    cutter: KeyCutter,
    chunk: Vec<u8>,
}

impl KeyTail {
    /// `source` is the `Logs` folder, or one log file. A key longer than `max_key_bytes` loses its combat lines past it.
    pub(crate) fn new(source: PathBuf, max_key_bytes: usize) -> Self {
        Self { source, followed: None, cutter: KeyCutter::new(max_key_bytes), chunk: vec![0; CHUNK_BYTES] }
    }

    pub(crate) fn key_open(&self) -> bool {
        self.cutter.is_open()
    }

    /// The game closed: a key still open is over.
    pub(crate) fn end_of_log(&mut self) -> Option<Cut> {
        self.cutter.end_of_log()
    }

    /// Reads everything the game appended since the last call. Nothing to read, or no log yet, is no cut.
    pub(crate) fn poll(&mut self) -> io::Result<Vec<Cut>> {
        let mut cuts = Vec::new();
        let Some(path) = newest_log(&self.source)? else { return Ok(cuts) };
        let mut file = match File::open(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(cuts),
            file => file?,
        };
        let len = file.metadata()?.len();
        let old = self.followed.as_ref().map(|f| (f.path.clone(), f.offset, f.head.clone()));
        if let Some((old_path, offset, head)) = old
            && (old_path != path || len < offset || !same_head(&mut file, &head)?)
        {
            if old_path != path {
                self.read_to_end(&old_path, offset, &mut cuts)?;
            }
            cuts.extend(self.cutter.end_of_log());
            self.followed = None;
        }
        let followed = self.followed.get_or_insert_with(|| Followed { path, offset: 0, head: Vec::new() });
        let (offset, head) = (followed.offset, followed.head.len());
        file.seek(SeekFrom::Start(offset))?;
        let (read, first) = self.drain(&mut file, head, &mut cuts)?;
        if let Some(followed) = &mut self.followed {
            followed.offset += read;
            followed.head.extend_from_slice(&first);
        }
        Ok(cuts)
    }

    /// What the old log gained between the last poll and the game starting another.
    fn read_to_end(&mut self, path: &Path, offset: u64, cuts: &mut Vec<Cut>) -> io::Result<()> {
        let mut file = match File::open(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            file => file?,
        };
        file.seek(SeekFrom::Start(offset))?;
        self.drain(&mut file, HEAD_BYTES, cuts).map(|_| ())
    }

    /// Reads `file` to its end into the cutter. Returns the bytes read, and those of them that complete the log's head
    /// when it holds fewer than `HEAD_BYTES` (`head` is how many it holds).
    fn drain(&mut self, file: &mut File, head: usize, cuts: &mut Vec<Cut>) -> io::Result<(u64, Vec<u8>)> {
        let (mut read, mut first) = (0u64, Vec::new());
        loop {
            let n = file.read(&mut self.chunk)?;
            if n == 0 {
                return Ok((read, first));
            }
            let missing = HEAD_BYTES.saturating_sub(head + first.len());
            first.extend_from_slice(&self.chunk[..n.min(missing)]);
            read += n as u64;
            cuts.extend(self.cutter.push(&self.chunk[..n]));
        }
    }
}

fn same_head(file: &mut File, head: &[u8]) -> io::Result<bool> {
    let mut now = vec![0; head.len()];
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut now)?;
    Ok(now == head)
}

/// The log the game wrote last: the file itself when `source` is one, else the most recently written
/// `WoWCombatLog*.txt` of the folder, the later name winning a tie (names carry the date and time).
fn newest_log(source: &Path) -> io::Result<Option<PathBuf>> {
    if source.is_file() {
        return Ok(Some(source.to_owned()));
    }
    let entries = match fs::read_dir(source) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        entries => entries?,
    };
    let mut newest: Option<(SystemTime, PathBuf)> = None;
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with(LOG_PREFIX) || !name.ends_with(".txt") {
            continue;
        }
        let written = entry.metadata()?.modified()?;
        if newest.as_ref().is_none_or(|(at, path)| (written, entry.path()) > (*at, path.clone())) {
            newest = Some((written, entry.path()));
        }
    }
    Ok(newest.map(|(_, path)| path))
}

/// Gzip at its fastest level: a key's log is text, which gives about 15 to 1 at this level.
pub(crate) fn gzip(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes)?;
    encoder.finish()
}
