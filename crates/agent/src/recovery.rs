use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use store::Sha256Hex;
use studio::Game;
use ts_rs::TS;

use crate::recorder::videos;
use crate::video::VideoSpan;

/// The last recording the recorder did not find, so the settings can name the folder it searched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PickupMiss {
    pub match_id: String,
    pub gallery: PathBuf,
    /// Unix seconds.
    pub at: u64,
}

/// A video on this PC that covers a match whose recording was not found. Uploaded only when the user
/// attaches it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Suggestion {
    pub game: Game,
    pub match_id: String,
    pub file: PathBuf,
}

/// What the agent remembers about lost recordings, one JSON file each, read by the app.
#[derive(Debug, Clone)]
pub struct Recovery {
    dir: PathBuf,
}

const LAST_MISS: &str = "last-miss.json";
const SUGGESTIONS: &str = "suggestions";

impl Recovery {
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir.join(SUGGESTIONS))?;
        Ok(Self { dir: dir.to_owned() })
    }

    pub fn record_miss(&self, miss: &PickupMiss) -> io::Result<()> {
        write_json(&self.dir.join(LAST_MISS), miss)
    }

    /// A recording was found, so the last miss no longer says anything about the gallery.
    pub fn clear_miss(&self) -> io::Result<()> {
        remove(&self.dir.join(LAST_MISS))
    }

    pub fn last_miss(&self) -> io::Result<Option<PickupMiss>> {
        read_json(&self.dir.join(LAST_MISS))
    }

    pub fn suggest(&self, suggestion: &Suggestion) -> io::Result<()> {
        write_json(&self.suggestion_path(&suggestion.match_id), suggestion)
    }

    /// Ordered by match id.
    pub fn suggestions(&self) -> io::Result<Vec<Suggestion>> {
        let mut found = Vec::new();
        for entry in fs::read_dir(self.dir.join(SUGGESTIONS))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json")
                && let Some(suggestion) = read_json::<Suggestion>(&path)?
            {
                found.push(suggestion);
            }
        }
        found.sort_by(|a, b| a.match_id.cmp(&b.match_id));
        Ok(found)
    }

    /// The user attached a video or turned the suggestion down.
    pub fn dismiss(&self, match_id: &str) -> io::Result<()> {
        remove(&self.suggestion_path(match_id))
    }

    fn suggestion_path(&self, match_id: &str) -> PathBuf {
        self.dir.join(SUGGESTIONS).join(format!("{}.json", Sha256Hex::of(match_id.as_bytes())))
    }
}

/// The `.mp4` in `folders` or their subfolders, three levels down, that covers the match from `start` to `end`. Of
/// several, the one that starts closest to the match.
pub fn find_covering(folders: &[PathBuf], start: SystemTime, end: SystemTime) -> Option<PathBuf> {
    folders
        .iter()
        .flat_map(|folder| videos(folder))
        .filter(|video| video.modified >= start)
        .filter_map(|video| Some((VideoSpan::read(&video.path).ok()?, video.path)))
        .filter(|(span, _)| span.covers(start, end))
        .min_by(|(a, _), (b, _)| a.match_start_offset_s(start).abs().total_cmp(&b.match_start_offset_s(start).abs()))
        .map(|(_, path)| path)
}

fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(value).map_err(io::Error::other)?)?;
    fs::rename(tmp, path)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
