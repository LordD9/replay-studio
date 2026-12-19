use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

use store::MediaState;
use studio::{Coaching, Game, Knowledge, Language, MinimapBox, MinimapColours, PlayerSummary, Rgb};

use crate::api::{ApiError, AppState, Limit};

/// A call returns at most this many frames, so an answer stays small enough for a model to read.
const MAX_FRAMES: usize = 6;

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
    fn filter(self, minimap: Option<MinimapBox>) -> String {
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
fn colour_legend(colours: Option<&MinimapColours>, players: &[PlayerSummary]) -> String {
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

const INSTRUCTIONS: &str = "Match history of a competitive game player, read only. \
Call list_matches to see recent matches, then get_match for one match in depth. \
Before coaching a match, call get_knowledge with its game and id and ground your advice in those notes. \
Compare the notes' game_version with the match's version: if the match is newer, or the notes are more \
than 14 days older than the match, tell the player the notes may be out of date before any patch-sensitive advice. \
Write what you save in the `language` that get_knowledge returns.";

#[derive(Clone)]
pub(crate) struct StudioMcp {
    state: AppState,
    tool_router: ToolRouter<Self>,
}

impl StudioMcp {
    pub(crate) fn new(state: AppState) -> Self {
        Self { state, tool_router: Self::tool_router() }
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListMatchesParams {
    /// Game id to filter on, for example `dow4`. Omit it to list matches of every game.
    game: Option<String>,
    /// How many matches to return, from 1 to 500. Defaults to 50.
    limit: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetMatchParams {
    /// Game id of the match, for example `dow4`.
    game: String,
    /// Match id, as returned in the `id` field of list_matches.
    id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetKnowledgeParams {
    /// Game id, for example `dow4`.
    game: String,
    /// A match id from list_matches. The notes then cover the factions of its players.
    match_id: Option<String>,
    /// Faction or class ids, as in the `role` field of a match's players. Used when no match_id is given.
    /// Omit both to get every note of the game.
    roles: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SaveCoachingParams {
    /// Game id of the match, for example `dow4`.
    game: String,
    /// Match id from list_matches.
    match_id: String,
    coaching: Coaching,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetFramesParams {
    /// Game id of the match, for example `dow4`.
    game: String,
    /// Match id from list_matches.
    match_id: String,
    /// Match seconds to look at, 1 to 6 of them, in the order you want them back.
    times_s: Vec<f64>,
    /// `minimap` (the default) or `screen`.
    #[serde(default)]
    view: FrameView,
}

#[derive(Serialize)]
struct KnowledgeAnswer {
    language: Language,
    #[serde(flatten)]
    knowledge: Knowledge,
}

#[tool_router]
impl StudioMcp {
    #[tool(description = "List the player's recent matches, newest first. Each entry is a summary: game, id, \
        start time, duration in seconds, outcome (win, loss or incomplete), mode, map, the players with their \
        team and faction, markers, which are the fights worth a closer look with their start and end in \
        game seconds, and the local player's progression: `tiers` with the time each tier was reached, only for \
        factions that have tiers, else `milestones`, the first completion of each production or research \
        building in build order. Never speak of tiers for a faction whose progression is milestones. \
        Use it to find a match to coach, or to spot trends across matches. \
        Returns a JSON array.")]
    async fn list_matches(&self, Parameters(p): Parameters<ListMatchesParams>) -> Result<CallToolResult, ErrorData> {
        let listed = async {
            let game = p.game.as_deref().map(str::parse).transpose()?;
            self.state.list(game, Limit::clamped(p.limit)).await
        };
        reply(listed.await)
    }

    #[tool(description = "Get one match in full: the same summary as list_matches under `summary`, and under \
        `detail` the game's own analysis, such as the event timeline, resource curves, detected fights and KPIs. \
        Use the game and id from list_matches. Returns a JSON object.")]
    async fn get_match(&self, Parameters(p): Parameters<GetMatchParams>) -> Result<CallToolResult, ErrorData> {
        let found = async { self.state.get(p.game.parse()?, p.id).await };
        reply(found.await)
    }

    #[tool(description = "Save your review of a match so the player sees it in the Studio, played over the \
        video. Give a short verdict, then chapters on the moments that decided the match: start_s and end_s are \
        match seconds, as in the fight markers of get_match. Annotations draw over the video in percent of the \
        frame (0 to 100, origin top left). Diagrams are self-contained SVG documents (viewBox 0 0 800 460) with a transparent \
        background: the Studio draws them on its own dark surface. \
        Write the summary, chapter titles, notes, annotation labels and diagram titles in the `language` that \
        get_knowledge returns. \
        Every review is kept; get_match returns them under `coaching`, oldest first. Returns the new review id.")]
    async fn save_coaching(&self, Parameters(p): Parameters<SaveCoachingParams>) -> Result<CallToolResult, ErrorData> {
        let saved = async {
            let id = self.state.save_coaching(p.game.parse()?, p.match_id, p.coaching).await?;
            Ok::<_, ApiError>(serde_json::json!({ "id": id }))
        };
        reply(saved.await)
    }

    #[tool(description = "Get still frames of the match video at the match seconds you give, on the same clock \
        as the fights and markers of get_match. Use it to see where the armies stand during a fight, for example \
        to judge whether it was winnable or what to do instead. `view` picks what you see: `minimap` (the \
        default, small and cheap) shows every visible unit and structure of both teams by colour and the camera \
        box, cropped where the player calibrated their minimap in the Studio, else at the default HUD Scale; \
        `screen` shows the player's whole screen, with unit models and the HUD, but only where the camera \
        looks, and costs about five times more. Give 1 to 6 times in `times_s`. For each, in order, you get a \
        text block `match m:ss (<seconds> s)` then a JPEG image, or the text `no video at m:ss` when no \
        recording covers that second. With `minimap`, the first block of the answer is the colour legend, before \
        those blocks: either `minimap colours: you #rrggbb, allies #rrggbb, enemies #rrggbb #rrggbb`, the team \
        colours the player fixed in the game's options, as many as this match's format uses (`allies none` in a \
        1v1; `match format unknown` and all six colours when the local player is not known), or `minimap colours \
        not set`, in which case tell groups apart by \
        colour but do not say which side is the player's. `screen` has no legend block. \
        A match with no recording is an error.")]
    async fn get_frames(&self, Parameters(p): Parameters<GetFramesParams>) -> Result<CallToolResult, ErrorData> {
        let framed = async {
            let game: Game = p.game.parse()?;
            if !(1..=MAX_FRAMES).contains(&p.times_s.len()) {
                return Err(ApiError::BadRequest(format!(
                    "times_s needs 1 to {MAX_FRAMES} match seconds, got {}",
                    p.times_s.len()
                )));
            }
            if let Some(t) = p.times_s.iter().find(|t| !t.is_finite() || **t < 0.0) {
                return Err(ApiError::BadRequest(format!("times_s must be match seconds of 0 or more, got {t}")));
            }
            let found = self.state.get(game, p.match_id.clone()).await?;
            let id = p.match_id.clone();
            let recorded = self
                .state
                .with_store(move |s| Ok(s.match_media(game, &id)?.iter().any(|m| m.state != MediaState::Dropped)))
                .await?;
            if !recorded {
                return Err(ApiError::Missing("no recording for this match"));
            }
            let preferences = self.state.preferences().await?;
            let filter = p.view.filter(preferences.minimap);
            let mut blocks = Vec::with_capacity(2 * p.times_s.len() + 1);
            if matches!(p.view, FrameView::Minimap) {
                blocks.push(ContentBlock::text(colour_legend(
                    preferences.minimap_colours.as_ref(),
                    &found.summary.players,
                )));
            }
            for t in p.times_s {
                let id = p.match_id.clone();
                let source = self.state.with_store(move |s| s.frame_source(game, &id, t)).await?;
                let frame = match source {
                    Some((file, video_s)) => self.state.ffmpeg().frame(&file, video_s, &filter).await,
                    None => Ok(None),
                };
                match frame {
                    Ok(Some(jpeg)) => {
                        blocks.push(ContentBlock::text(format!("match {} ({t} s)", clock(t))));
                        blocks.push(ContentBlock::image(BASE64.encode(jpeg), "image/jpeg"));
                    }
                    Ok(None) => blocks.push(ContentBlock::text(format!("no video at {}", clock(t)))),
                    Err(e) => {
                        tracing::error!(error = e, "could not cut a frame");
                        return Err(ApiError::Frame);
                    }
                }
            }
            Ok(blocks)
        };
        match framed.await {
            Ok(blocks) => Ok(CallToolResult::success(blocks)),
            Err(e) => failure(e),
        }
    }

    #[tool(description = "Get the coaching notes for a game: patch notes, core mechanics, a replay review \
        rubric, and the playbooks of the factions involved. Pass match_id to get the notes for that match's \
        matchup. The answer carries game_version, build and updated_at of the notes, `language`, the player's \
        language (en or fr), and `docs`, a list of markdown documents. Returns a JSON object.")]
    async fn get_knowledge(&self, Parameters(p): Parameters<GetKnowledgeParams>) -> Result<CallToolResult, ErrorData> {
        let found = async {
            let game: Game = p.game.parse()?;
            let roles = match p.match_id {
                Some(id) => self.state.get(game, id).await?.summary.players.into_iter().map(|pl| pl.role).collect(),
                None => p.roles.unwrap_or_default(),
            };
            let roles: Vec<&str> = roles.iter().map(String::as_str).collect();
            let language = self.state.preferences().await?.language;
            Ok::<_, ApiError>(KnowledgeAnswer { language, knowledge: game.knowledge().select(&roles) })
        };
        reply(found.await)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for StudioMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(INSTRUCTIONS)
    }
}

fn reply<T: Serialize>(result: Result<T, ApiError>) -> Result<CallToolResult, ErrorData> {
    match result {
        Ok(value) => {
            let json = serde_json::to_string(&value).map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
            Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
        }
        Err(e) => failure(e),
    }
}

/// A caller mistake is a tool error the model can read and correct. A storage failure is a protocol error.
fn failure(e: ApiError) -> Result<CallToolResult, ErrorData> {
    if e.status().is_client_error() {
        Ok(CallToolResult::error(vec![ContentBlock::text(e.message())]))
    } else {
        Err(ErrorData::internal_error(e.message(), None))
    }
}

/// `m:ss` of a match second, whole seconds rounded down.
fn clock(match_s: f64) -> String {
    let whole = match_s.max(0.0) as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}
