//! Still frames of a match's recording and the colour legend that explains them. The MCP tool `get_frames`
//! and the server-driven review cut them the same way.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;
use std::{fs, io};

use rmcp::schemars;
use serde::Deserialize;
use store::{MediaInfo, MediaState};
use studio::{Game, MinimapBox, MinimapColours, PlayerSummary, Rgb};

use crate::api::{ApiError, AppState};

/// The longest side of a minimap frame, in pixels.
const MINIMAP_PX: u32 = 480;

/// The most screen stills kept on disk, at about 100 to 300 kB each. The oldest go first.
const CACHE_MAX_FILES: usize = 500;

/// What part of the screen a frame shows.
#[derive(Debug, Clone, Copy, Default, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FrameView {
    /// The minimap alone, at most 480 px a side: every visible unit and structure by team colour, and the camera box.
    #[default]
    Minimap,
    /// The whole screen, at most 1280 px wide.
    Screen,
}

impl FrameView {
    /// The FFmpeg filter. `minimap` is the box the player drew over their video, if any.
    pub(crate) fn filter(self, minimap: Option<MinimapBox>) -> String {
        match (self, minimap) {
            (Self::Minimap, Some(b)) => format!(
                "crop=iw*{}:ih*{}:iw*{}:ih*{},scale={MINIMAP_PX}:{MINIMAP_PX}:force_original_aspect_ratio=decrease",
                b.width() / 100.0,
                b.height() / 100.0,
                b.left() / 100.0,
                b.top() / 100.0,
            ),
            // The DoW4 HUD draws the minimap as a square of 0.4 screen heights in the bottom-left corner at the
            // Medium HUD Scale, whatever the aspect ratio.
            (Self::Minimap, None) => format!("crop=ih*0.4:ih*0.4:0:ih*0.6,scale={MINIMAP_PX}:-2"),
            (Self::Screen, _) => "scale=w='min(1280,iw)':h=-2".to_owned(),
        }
    }
}

/// The first block of a minimap answer: which colour is whose. The player fixed six colours in the game;
/// the match's format tells which of them it uses: the allies are the other players of the local player's
/// team, the enemies everyone else.
pub(crate) fn colour_legend(colours: Option<&MinimapColours>, players: &[PlayerSummary]) -> String {
    let Some(colours) = colours else {
        return "minimap colours not set: tell groups apart by colour but do not say which side is the player's"
            .to_owned();
    };
    let list = |colours: &[Rgb]| match colours {
        [] => "none".to_owned(),
        some => some.iter().map(Rgb::to_string).collect::<Vec<_>>().join(" "),
    };
    let Some(local) = players.iter().find(|p| p.is_local) else {
        return format!(
            "minimap colours: you {}, allies {}, enemies {} (match format unknown: the colours that show are the ones in use)",
            colours.you,
            list(&colours.allies),
            list(&colours.enemies)
        );
    };
    let allies = players.iter().filter(|p| !p.is_local && p.team == local.team).count();
    let enemies = players.iter().filter(|p| p.team != local.team).count();
    format!(
        "minimap colours: you {}, allies {}, enemies {}",
        colours.you,
        list(&colours.allies[..allies.min(colours.allies.len())]),
        list(&colours.enemies[..enemies.min(colours.enemies.len())])
    )
}

/// `m:ss` of a match second, whole seconds rounded down.
pub(crate) fn clock(match_s: f64) -> String {
    let whole = match_s.max(0.0) as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// A recording that was not dropped by retention exists. It may still not cover a given second.
pub(crate) fn is_recorded(media: &[MediaInfo]) -> bool {
    media.iter().any(|m| m.state != MediaState::Dropped)
}

/// A JPEG of match second `t_s` cut with `filter`. `None` when no recording covers that second.
pub(crate) async fn frame_at(
    state: &AppState,
    game: Game,
    match_id: &str,
    t_s: f64,
    filter: &str,
) -> Result<Option<Vec<u8>>, ApiError> {
    let id = match_id.to_owned();
    let Some((file, video_s)) = state.with_store(move |s| s.frame_source(game, &id, t_s)).await? else {
        return Ok(None);
    };
    cut(state, &file, video_s, filter).await
}

async fn cut(state: &AppState, file: &Path, video_s: f64, filter: &str) -> Result<Option<Vec<u8>>, ApiError> {
    state.ffmpeg().frame(file, video_s, filter).await.map_err(|e| {
        tracing::error!(error = e, "could not cut a frame");
        ApiError::Frame
    })
}

/// The whole screen at match second `t_s`, rounded to a tenth. Stills are kept in the store's frame cache,
/// named by the recording file and the video second they were cut from, so another recording of the match
/// never answers with an old picture. `None` when no recording covers that second.
pub(crate) async fn screen_frame(
    state: &AppState,
    game: Game,
    match_id: &str,
    t_s: f64,
) -> Result<Option<Vec<u8>>, ApiError> {
    let t_s = (t_s * 10.0).round() / 10.0;
    let id = match_id.to_owned();
    let found = state.with_store(move |s| Ok((s.frame_source(game, &id, t_s)?, s.frame_cache_dir()))).await?;
    let (Some((file, video_s)), cache) = found else {
        return Ok(None);
    };
    let cached = cache_path(&cache, &file, video_s);
    if let Some(jpeg) = cached.as_deref().and_then(read_cached) {
        return Ok(Some(jpeg));
    }
    let Some(jpeg) = cut(state, &file, video_s, &FrameView::Screen.filter(None)).await? else {
        return Ok(None);
    };
    if let Some(path) = cached {
        let to_keep = jpeg.clone();
        let stored = tokio::task::spawn_blocking(move || store_cached(&cache, &path, &to_keep)).await;
        if !matches!(stored, Ok(Ok(()))) {
            tracing::warn!("could not keep a frame in the cache");
        }
    }
    Ok(Some(jpeg))
}

/// `<cache>/<recording file>/<video tenth-seconds>.jpg`. `None` for a file without a name.
fn cache_path(cache: &Path, file: &Path, video_s: f64) -> Option<PathBuf> {
    let tenths = (video_s * 10.0).round() as i64;
    Some(cache.join(file.file_name()?).join(format!("{tenths}.jpg")))
}

fn read_cached(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok().filter(|jpeg| !jpeg.is_empty())
}

static WRITES: AtomicU64 = AtomicU64::new(0);

/// Writes `jpeg` at `path` in one rename, then removes the oldest stills past [`CACHE_MAX_FILES`].
fn store_cached(cache: &Path, path: &Path, jpeg: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", WRITES.fetch_add(1, Ordering::Relaxed)));
    fs::write(&temporary, jpeg)?;
    fs::rename(&temporary, path)?;
    evict_oldest(cache)
}

fn evict_oldest(cache: &Path) -> io::Result<()> {
    let mut stills: Vec<(SystemTime, PathBuf)> = Vec::new();
    for dir in fs::read_dir(cache)? {
        let dir = dir?.path();
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "jpg") {
                stills.push((fs::metadata(&path)?.modified()?, path));
            }
        }
    }
    stills.sort();
    let surplus = stills.len().saturating_sub(CACHE_MAX_FILES);
    for (_, path) in stills.into_iter().take(surplus) {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_cache_keeps_the_newest_stills_up_to_its_limit() -> Result<(), Box<dyn std::error::Error>> {
        let cache = tempfile::tempdir()?;
        let recording = cache.path().join("a1");
        fs::create_dir_all(&recording)?;
        let epoch = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        for n in 0..CACHE_MAX_FILES {
            let file = fs::File::create(recording.join(format!("{n}.jpg")))?;
            file.set_modified(epoch + Duration::from_secs(n as u64))?;
        }

        let newest = recording.join("new.jpg");
        store_cached(cache.path(), &newest, b"jpeg")?;

        assert_eq!(fs::read_dir(&recording)?.count(), CACHE_MAX_FILES);
        assert!(!recording.join("0.jpg").exists());
        assert!(recording.join("1.jpg").exists());
        assert_eq!(fs::read(newest)?, b"jpeg");
        Ok(())
    }

    #[test]
    fn a_still_is_named_after_its_recording_and_its_video_tenth() {
        let path = cache_path(Path::new("/cache"), Path::new("/data/media/ab/abcdef"), 12.34);
        assert_eq!(path, Some(PathBuf::from("/cache/abcdef/123.jpg")));
    }
}
