//! Still frames of a match's recording and the colour legend that explains them. The MCP tool `get_frames`
//! and the server-driven review cut them the same way.

use rmcp::schemars;
use serde::Deserialize;
use store::{MediaInfo, MediaState};
use studio::{Game, MinimapBox, MinimapColours, PlayerSummary, Rgb};

use crate::api::{ApiError, AppState};

/// The longest side of a minimap frame, in pixels.
const MINIMAP_PX: u32 = 480;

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
    state.ffmpeg().frame(&file, video_s, filter).await.map_err(|e| {
        tracing::error!(error = e, "could not cut a frame");
        ApiError::Frame
    })
}
