use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A recorder that starts when the log shows the match starts a few seconds after it, and stops a few
/// seconds after its end.
const SLACK: Duration = Duration::from_secs(30);

/// When a video was recorded. A recorder writes the file until the recording stops, so its last write is
/// the end, and its start is that end minus the length the MP4 header gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoSpan {
    pub started: SystemTime,
    pub ended: SystemTime,
}

#[derive(Debug, thiserror::Error)]
pub enum VideoError {
    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("{} is not an MP4 video with a length", path.display())]
    NoDuration { path: PathBuf },
}

impl VideoSpan {
    pub fn read(path: &Path) -> Result<Self, VideoError> {
        let io = |source| VideoError::Io { path: path.to_owned(), source };
        let mut file = File::open(path).map_err(io)?;
        let ended = file.metadata().and_then(|m| m.modified()).map_err(io)?;
        let length = mp4_duration(&mut file).map_err(io)?;
        let started = length.and_then(|length| ended.checked_sub(length));
        started.map(|started| Self { started, ended }).ok_or_else(|| VideoError::NoDuration { path: path.to_owned() })
    }

    /// Video second at which match second 0 happens. Negative when the match started before the video.
    pub fn match_start_offset_s(&self, match_start: SystemTime) -> f64 {
        match match_start.duration_since(self.started) {
            Ok(after) => after.as_secs_f64(),
            Err(before) => -before.duration().as_secs_f64(),
        }
    }

    /// Holds the match from `start` to `end`, give or take [`SLACK`] at each end.
    pub fn covers(&self, start: SystemTime, end: SystemTime) -> bool {
        start.checked_add(SLACK).is_some_and(|start| self.started <= start)
            && self.ended.checked_add(SLACK).is_some_and(|ended| ended >= end)
    }
}

/// The local wall-clock time a game log writes, `YYYY-MM-DDTHH:mm:ss`, on this PC's time zone.
pub fn local_time(timestamp: &str) -> Option<SystemTime> {
    let civil: jiff::civil::DateTime = timestamp.parse().ok()?;
    let zoned = civil.to_zoned_datetime(jiff::tz::TimeZone::system()).ok()?;
    SystemTime::try_from(zoned.timestamp()).ok()
}

/// From the `mvhd` box inside `moov`. `None` when the file has none or gives no length.
fn mp4_duration(file: &mut (impl Read + Seek)) -> io::Result<Option<Duration>> {
    let len = file.seek(SeekFrom::End(0))?;
    let Some((moov, moov_end)) = find_box(file, 0, len, b"moov")? else { return Ok(None) };
    let Some((mvhd, mvhd_end)) = find_box(file, moov, moov_end, b"mvhd")? else { return Ok(None) };
    let mut header = vec![0; usize::try_from(mvhd_end - mvhd).unwrap_or(0).min(32)];
    file.seek(SeekFrom::Start(mvhd))?;
    file.read_exact(&mut header)?;
    let u32_at = |at: usize| header.get(at..at + 4).and_then(|b| b.try_into().ok()).map(u32::from_be_bytes);
    let u64_at = |at: usize| header.get(at..at + 8).and_then(|b| b.try_into().ok()).map(u64::from_be_bytes);
    let (timescale, duration) = match header.first() {
        Some(1) => (u32_at(20), u64_at(24)),
        Some(0) => (u32_at(12), u32_at(16).map(u64::from)),
        _ => (None, None),
    };
    Ok(match (timescale, duration) {
        (Some(timescale), Some(duration)) if timescale > 0 && duration > 0 => {
            Duration::try_from_secs_f64(duration as f64 / f64::from(timescale)).ok()
        }
        _ => None,
    })
}

/// Payload start and end of the first `name` box between `from` and `to`.
fn find_box(file: &mut (impl Read + Seek), from: u64, to: u64, name: &[u8; 4]) -> io::Result<Option<(u64, u64)>> {
    let mut at = from;
    while at + 8 <= to {
        let mut head = [0; 8];
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(&mut head)?;
        let [s0, s1, s2, s3, k0, k1, k2, k3] = head;
        let (header, size) = match u32::from_be_bytes([s0, s1, s2, s3]) {
            0 => (8, to - at),
            1 => {
                let mut large = [0; 8];
                file.read_exact(&mut large)?;
                (16, u64::from_be_bytes(large))
            }
            n => (8, u64::from(n)),
        };
        let Some(end) = at.checked_add(size).filter(|end| size >= header && *end <= to) else { return Ok(None) };
        if [k0, k1, k2, k3] == *name {
            return Ok(Some((at + header, end)));
        }
        at = end;
    }
    Ok(None)
}
