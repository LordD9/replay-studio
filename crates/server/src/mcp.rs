use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

use studio::{Coaching, Game, Knowledge, Language, MatchScope};

use crate::analysis::begin_review;
use crate::api::{ApiError, AppState, Limit};
use crate::frames::{FrameView, clock, colour_legend, frame_at, is_recorded};
use crate::parses::{KeystoneLevel, Spec, compare_loadout, reference_build};

/// A call returns at most this many frames, so an answer stays small enough for a model to read.
const MAX_FRAMES: usize = 6;

const INSTRUCTIONS: &str = "Match history of a competitive game player, read only. \
Call list_matches to see recent matches, then get_match for one match in depth. \
Before coaching a match, call get_knowledge with its game and id and ground your advice in those notes. \
Compare the notes' game_version with the match's version: if the match is newer, or the notes are more \
than 14 days older than the match, tell the player the notes may be out of date before any patch-sensitive advice. \
Write what you save in the `language` that get_knowledge returns. \
When the player asks for a review of a match, prefer start_review: the Studio runs it with the player's own \
review model, then read it with get_match once review_status says done. \
For a World of Warcraft Mythic+ key, ground advice on talents and gear in get_reference_build and quote its \
sample, never calling a `thin` build the meta. \
To hold a key's own talents and gear against it, call compare_loadout with the match id.";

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
    /// A match id from list_matches. The notes then cover the factions of its players, and for the local player the
    /// build orders and matchups against their opponents only.
    match_id: Option<String>,
    /// Faction or class ids, as in the `role` field of a match's players. Used when no match_id is given.
    /// Omit both to get every note of the game.
    roles: Option<Vec<String>>,
    /// The map or dungeon, as in the `map` field of a match, for example `murder_row`. Used when no match_id is
    /// given: the notes of that map come with those of the roles.
    map: Option<String>,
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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ReviewParams {
    /// Game id of the match, for example `dow4`.
    game: String,
    /// Match id from list_matches.
    match_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetReferenceBuildParams {
    /// The specialisation: its Blizzard id (`252`) or its name (`Unholy Death Knight`). A spec name that exists for
    /// several classes, like `Frost`, needs the class.
    spec: String,
    /// The key level of the run, 2 or more.
    keystone_level: u32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct CompareLoadoutParams {
    /// Id of a World of Warcraft match, as returned in the `id` field of list_matches.
    match_id: String,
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
        frame (0 to 100, origin top left). Prefer tactical diagrams, `{ \"kind\": \"tactical\", \"title\", \"zones\", \"groups\", \"arrows\", \"notes\" }`: \
        positions on the map in percent (0 to 100, origin top left), which the Studio draws in its own colours with \
        its own label layout. Groups have a side (you, ally, enemy), a label and a size (small, medium, large); \
        arrows have a side, from, to and a kind (move, retreat, attack); zones are rectangles inside the map. \
        See the schema for the caps. `{ \"kind\": \"svg\", \"title\", \"svg\" }` still takes a self-contained SVG \
        document (viewBox 0 0 800 460) with a transparent background. \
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
            if !is_recorded(&found.media) {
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
                match frame_at(&self.state, game, &p.match_id, t, &filter).await? {
                    Some(jpeg) => {
                        blocks.push(ContentBlock::text(format!("match {} ({t} s)", clock(t))));
                        blocks.push(ContentBlock::image(BASE64.encode(jpeg), "image/jpeg"));
                    }
                    None => blocks.push(ContentBlock::text(format!("no video at {}", clock(t)))),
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
        matchup, cut to the local player's opponents; for World of Warcraft that includes the notes of its dungeon. \
        Without a match_id, `roles` and `map` (a dungeon id such as `murder_row`) pick the same notes. The answer carries game_version, build and updated_at of the notes, `language`, the player's \
        language (en or fr), and `docs`, a list of markdown documents. Returns a JSON object.")]
    async fn get_knowledge(&self, Parameters(p): Parameters<GetKnowledgeParams>) -> Result<CallToolResult, ErrorData> {
        let found = async {
            let game: Game = p.game.parse()?;
            let scope = match p.match_id {
                Some(id) => MatchScope::for_match(&self.state.get(game, id).await?.summary),
                None => MatchScope::Unknown { local: None, roles: p.roles.unwrap_or_default(), map: p.map },
            };
            let language = self.state.preferences().await?.language;
            Ok::<_, ApiError>(KnowledgeAnswer { language, knowledge: game.knowledge().select_for(&scope) })
        };
        reply(found.await)
    }

    #[tool(description = "Get what players of a World of Warcraft spec actually run in Mythic+ at a key level, from \
        parses.gg (open WoW logs): the most played talent builds, each with its in-game import `export_code`, how \
        many parses ran it (`count`) and its `share` of the sample, and the most worn items, enchants and gems per \
        gear slot. `sample` is the number of player parses behind every share, and `bracket` says where it comes \
        from: parses.gg groups keys in bands (`b10` is key levels 10 to 19) or, in older seasons, exact levels (`k12`); \
        when `bracket.contains_level` is false it is the nearest bracket, not the level asked for. Always quote \
        `sample` and `bracket` when you cite it. When `thin` is true the sample is under 20 parses: say it is what \
        a few players ran, never call it the meta. A most played build is the most common one, not a recommendation, \
        and its share is often low (the pool is small and builds vary). `spec` is an id like `252` or a name like \
        `Unholy Death Knight`. Returns `{\"status\": \"found\", ...}`, or `{\"status\": \"no_data\", \"reason\"}` \
        (`no_mythic_plus_parses`, `no_build_published`) when parses.gg has nothing for that spec, which is not an \
        error: say there is no reference. An unreachable parses.gg is a tool error.")]
    async fn get_reference_build(
        &self,
        Parameters(p): Parameters<GetReferenceBuildParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let asked = || -> Result<(&'static Spec, KeystoneLevel), ApiError> {
            let spec = Spec::find(&p.spec).map_err(|e| ApiError::BadRequest(e.to_string()))?;
            let level = KeystoneLevel::new(p.keystone_level).map_err(|e| ApiError::BadRequest(e.to_string()))?;
            Ok((spec, level))
        };
        let (spec, level) = match asked() {
            Ok(asked) => asked,
            Err(e) => return failure(e),
        };
        let unavailable = |why: String| CallToolResult::error(vec![ContentBlock::text(format!("parses.gg: {why}"))]);
        let client = match self.state.parses() {
            Ok(client) => client,
            Err(why) => return Ok(unavailable(why.to_owned())),
        };
        match reference_build(client, spec, level).await {
            Ok(answer) => reply(Ok::<_, ApiError>(answer)),
            Err(e) => Ok(unavailable(e.to_string())),
        }
    }

    #[tool(description = "Compare the loadout of the local player of a World of Warcraft Mythic+ key, read from the \
        log's COMBATANT_INFO at their latest boss pull, with what players of the same spec ran at that key level on \
        parses.gg (the data of get_reference_build). `reference` carries `source`, `spec`, `keystone_level`, \
        `bracket`, `cohort`, `sample` and `thin`: always quote `sample` and `bracket`, and when `thin` is true say it \
        is what a few players ran, never the meta. `talents` holds the most played build (`reference`, with its \
        `count` and `share`, often low) and the picks by talent node and entry the player lacks (`missing`), has \
        beyond it (`extra`), and has with another number of points (`rank_differs`), and `shared`, the picks that \
        match. A choice node the player filled with the other entry is in both `missing` and `extra`. Talent nodes \
        have no names here: say which differ and how many, and point to the build's `export_code` to import. `gear` \
        has one entry per slot: the most worn item with its `share`, what the player wears (`player`, with `enchant`, \
        `temp_enchant` and `gems`), `player_item_share` when the player's item is one of the most worn, \
        `missing_enchant` (the slot's most used enchant, for a slot most parses enchant, when the piece carries none) \
        and `missing_gems`. A slot with a `reference_worn_share` under 1 can be left empty. This is a comparison with \
        what others play, not a verdict. Returns `{\"status\": \"compared\", ...}`, `{\"status\": \"no_data\", \
        \"reason\"}` when parses.gg has nothing for that spec (say there is no reference), or `{\"status\": \
        \"no_loadout\", \"reason\"}` when the key holds no loadout of the player. An unreachable parses.gg is a \
        tool error.")]
    async fn compare_loadout(
        &self,
        Parameters(p): Parameters<CompareLoadoutParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let stored = match self.state.get(Game::Wow, p.match_id).await {
            Ok(stored) => stored,
            Err(e) => return failure(e),
        };
        let unavailable = |why: String| CallToolResult::error(vec![ContentBlock::text(format!("parses.gg: {why}"))]);
        let client = match self.state.parses() {
            Ok(client) => client,
            Err(why) => return Ok(unavailable(why.to_owned())),
        };
        match compare_loadout(client, &stored.detail).await {
            Ok(answer) => reply(Ok::<_, ApiError>(answer)),
            Err(e) => Ok(unavailable(e.to_string())),
        }
    }

    #[tool(description = "Ask Replay Studio to review a match with the player's own review model: it builds a \
        dossier of the match, and looks at minimap frames of the turning-point fight only if the model asks for \
        them. The review runs in the background for a minute or a few and costs the player's model tokens, so \
        call this once per match and only when the player asks for a review. Then poll `review_status` until it \
        is `done` or `failed`, and read the saved review with `get_match`, under `coaching`. Returns the status \
        as a JSON object: `running` with `started_at`, which a review already running also returns. Without a \
        review model, it is an error: the player sets one in the Studio settings.")]
    async fn start_review(&self, Parameters(p): Parameters<ReviewParams>) -> Result<CallToolResult, ErrorData> {
        let started = async { begin_review(&self.state, p.game.parse()?, p.match_id).await };
        reply(started.await)
    }

    #[tool(description = "Get the state of the review of a match, started by `start_review`: `{\"state\": \
        \"idle\"}` when none ran since the server started, `{\"state\": \"running\", \"started_at\"}`, \
        `{\"state\": \"done\", \"finished_at\", \"usage\"}` or `{\"state\": \"failed\", \"finished_at\", \
        \"reason\", \"usage\"}`, where `usage` is the `prompt_tokens` and `completion_tokens` the model used. \
        Times are Unix seconds. Poll it every 15 seconds or so; when `done`, the review is saved on the match. \
        Returns a JSON object.")]
    async fn review_status(&self, Parameters(p): Parameters<ReviewParams>) -> Result<CallToolResult, ErrorData> {
        let found = async {
            let game: Game = p.game.parse()?;
            self.state.get(game, p.match_id.clone()).await?;
            Ok::<_, ApiError>(self.state.analyses().status(game, &p.match_id))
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
