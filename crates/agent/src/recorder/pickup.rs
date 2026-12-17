use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use super::RecorderError;

/// Where and how long to look for the video a recorder just finished.
#[derive(Debug, Clone)]
pub struct Pickup {
    /// Searched with its direct subfolders, since NVIDIA App files each game under `<gallery>\<game name>\`.
    pub gallery: PathBuf,
    pub poll: Duration,
    /// How long the size must stay the same before the file counts as finished.
    pub settle: Duration,
    pub timeout: Duration,
}

impl Pickup {
    pub fn new(gallery: impl Into<PathBuf>) -> Self {
        Self {
            gallery: gallery.into(),
            poll: Duration::from_secs(1),
            settle: Duration::from_secs(5),
            timeout: Duration::from_secs(120),
        }
    }

    /// The NVIDIA App gallery default, `%USERPROFILE%\Videos`.
    pub fn user_videos() -> Option<Self> {
        std::env::var_os("USERPROFILE").map(|home| Self::new(Path::new(&home).join("Videos")))
    }

    /// The newest `.mp4` last written at or after `since`, once its size has settled.
    pub(crate) async fn finished_since(&self, since: SystemTime) -> Result<PathBuf, RecorderError> {
        let started = Instant::now();
        let mut settling: Option<(Video, Instant)> = None;
        loop {
            let now = Instant::now();
            match (newest(videos(&self.gallery), since), &settling) {
                (Some(v), Some((s, from))) if v == *s => {
                    if v.size > 0 && now.duration_since(*from) >= self.settle {
                        return Ok(v.path);
                    }
                }
                (found, _) => settling = found.map(|v| (v, now)),
            }
            if now.duration_since(started) >= self.timeout {
                return Err(RecorderError::NoFile { gallery: self.gallery.clone(), waited: self.timeout });
            }
            tokio::time::sleep(self.poll).await;
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Video {
    pub(crate) path: PathBuf,
    size: u64,
    pub(crate) modified: SystemTime,
}

fn newest(videos: Vec<Video>, since: SystemTime) -> Option<Video> {
    videos.into_iter().filter(|v| v.modified >= since).max_by_key(|v| v.modified)
}

/// The `.mp4` files in `gallery` and its direct subfolders.
pub(crate) fn videos(gallery: &Path) -> Vec<Video> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(gallery).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(std::fs::read_dir(&path).into_iter().flatten().flatten().filter_map(|e| video(e.path())));
        } else {
            found.extend(video(path));
        }
    }
    found
}

fn video(path: PathBuf) -> Option<Video> {
    let mp4 = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4"));
    let meta = std::fs::metadata(&path).ok().filter(|m| mp4 && m.is_file())?;
    Some(Video { size: meta.len(), modified: meta.modified().ok()?, path })
}
